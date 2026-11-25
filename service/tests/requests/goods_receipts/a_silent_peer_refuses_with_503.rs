use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_fulfillment::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::{create::create, receipt_body::receipt_body};

#[tokio::test]
#[serial]
async fn a_silent_peer_refuses_with_503() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let (path, gr) = create(&request, &token, &[(Fixture::PaperLine, "10")]).await;
        stubs.set_peers_down(true);

        for (method, target, body) in [
            (
                "POST",
                "/v1/purchasing/receipts".to_string(),
                Some(receipt_body(&[(Fixture::PaperLine, "1")])),
            ),
            (
                "PATCH",
                path.clone(),
                Some(json!({"received_date": "2026-10-18"})),
            ),
            ("POST", format!("{path}/confirm"), None),
            ("GET", format!("{path}?include=vendor"), None),
        ] {
            let (status, resp) = call(&request, method, &target, &token, body, None).await;
            assert_eq!(status, 503, "{target}: {resp}");
        }

        // Nothing changed, and what needs no peer still works.
        let (status, got) = call(&request, "GET", &path, &token, None, None).await;
        assert_eq!(status, 200);
        assert_eq!(got["data"], gr);
        let cancel = format!("{path}/cancel");
        let (status, resp) = call(&request, "POST", &cancel, &token, None, None).await;
        assert_eq!(status, 200, "{resp}");
    })
    .await;
}
