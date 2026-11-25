use loco_rs::testing::prelude::*;
use serde_json::Value;
use serial_test::serial;
use uuid::Uuid;
use zerpto_fulfillment::app::App;

use crate::requests::support::{local, token_for, upload, Fixture, Stubs};

use super::create::create;

const PDF: &[u8] = b"%PDF-1.4 delivery note";
const PNG: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0];
const MP4: &[u8] = b"\0\0\0\x18ftypmp42video";

#[tokio::test]
#[serial]
async fn files_are_checked_and_stored() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let (path, _) = create(&request, &token, &[(Fixture::PaperLine, "10")]).await;

        let note = format!("{path}/delivery-note");
        let (status, resp) = upload(
            &request,
            &note,
            &token,
            "file",
            &[("surat-jalan.pdf", PDF)],
            Some("k-1"),
        )
        .await;
        assert_eq!(status, 200, "{resp}");
        let first = resp["data"]["delivery_note"].clone();
        assert!(first["id"].as_str().unwrap().starts_with("grdn-"));
        assert_eq!(first["filename"], "surat-jalan.pdf");
        assert_eq!(first["content_type"], "application/pdf");
        assert_eq!(first["size"], PDF.len());
        // The link serves the file without a session, and only with its token.
        let url = local(first["download_url"].as_str().unwrap());
        assert!(url.starts_with("/v1/purchasing/receipt-files/grdn-"), "{url}");
        let file = request.get(&url).await;
        assert_eq!(file.status_code(), 200);
        assert_eq!(file.as_bytes().as_ref(), PDF);
        assert_eq!(file.header("content-type"), "application/pdf");
        assert_eq!(request.get(&format!("{url}x")).await.status_code(), 401);
        assert_eq!(
            request
                .get(url.split('?').next().unwrap())
                .await
                .status_code(),
            400
        );
        // A retry with the same key keeps the first file.
        let (_, again) = upload(
            &request,
            &note,
            &token,
            "file",
            &[("x.png", PNG)],
            Some("k-1"),
        )
        .await;
        assert_eq!(again["data"]["delivery_note"]["id"], first["id"]);
        let (_, replaced) = upload(&request, &note, &token, "file", &[("x.png", PNG)], None).await;
        assert_ne!(replaced["data"]["delivery_note"]["id"], first["id"]);

        // Video is for evidence, not the delivery note.
        for content in [b"hello".as_slice(), MP4] {
            let (status, _) =
                upload(&request, &note, &token, "file", &[("a", content)], None).await;
            assert_eq!(status, 422);
        }
        let mut big = PDF.to_vec();
        big.resize(10 * 1024 * 1024 + 1, b'x');
        let (status, _) = upload(
            &request,
            &note,
            &token,
            "file",
            &[("big.pdf", big.as_slice())],
            None,
        )
        .await;
        assert_eq!(status, 422);
        let (status, _) = upload(&request, &note, &token, "other", &[("a.pdf", PDF)], None).await;
        assert_eq!(status, 400);

        let evidences = format!("{path}/evidences");
        let batch = [("unboxing.mp4", MP4), ("foto.png", PNG)];
        let (status, resp) = upload(&request, &evidences, &token, "files", &batch, None).await;
        assert_eq!(status, 201, "{resp}");
        let added = resp["data"]["evidences"].as_array().unwrap();
        assert_eq!(added.len(), 2);
        assert!(added[0]["id"].as_str().unwrap().starts_with("gre-"));
        assert_eq!(added[0]["content_type"], "video/mp4");
        assert_eq!(added[0]["caption"], Value::Null);
        let video = request
            .get(&local(added[0]["download_url"].as_str().unwrap()))
            .await;
        assert_eq!(video.status_code(), 200);
        assert_eq!(video.as_bytes().as_ref(), MP4);
        assert_eq!(video.header("content-type"), "video/mp4");
        // A link is for one file: its token does not open another.
        let token = url.split("token=").nth(1).unwrap();
        let other = format!(
            "/v1/purchasing/receipt-files/{}/download?token={token}",
            added[1]["id"].as_str().unwrap()
        );
        assert_eq!(request.get(&other).await.status_code(), 401);
        // One bad file refuses the batch.
        let bad = [("ok.png", PNG), ("note.txt", b"hello".as_slice())];
        let (status, _) = upload(&request, &evidences, &token, "files", &bad, None).await;
        assert_eq!(status, 422);
        let (_, more) = upload(
            &request,
            &evidences,
            &token,
            "files",
            &[("s.pdf", PDF)],
            None,
        )
        .await;
        assert_eq!(more["data"]["evidences"].as_array().unwrap().len(), 3);

        let reader = token_for(&ctx, Fixture::Reader, Some(tenant));
        let (status, _) = upload(&request, &note, &reader, "file", &[("a.pdf", PDF)], None).await;
        assert_eq!(status, 403);
        let stranger = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let (status, _) = upload(&request, &note, &stranger, "file", &[("a.pdf", PDF)], None).await;
        assert_eq!(status, 404);
    })
    .await;
}
