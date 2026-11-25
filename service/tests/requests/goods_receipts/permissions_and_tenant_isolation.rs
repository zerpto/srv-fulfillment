use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_fulfillment::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::{create::create, receipt_body::receipt_body};

#[tokio::test]
#[serial]
async fn permissions_and_tenant_isolation() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let (path, _) = create(&request, &token, &[(Fixture::PaperLine, "1")]).await;
        let list = "/v1/purchasing/receipts";

        // A reader in another tenant sees nothing and changes nothing.
        let reader = token_for(&ctx, Fixture::Reader, Some(Uuid::now_v7()));
        let (status, resp) = call(&request, "GET", list, &reader, None, None).await;
        assert_eq!(status, 200);
        assert_eq!(resp["meta"]["pagination"]["total_items"], 0);
        let (status, _) = call(&request, "GET", &path, &reader, None, None).await;
        assert_eq!(status, 404);
        for (method, target, body) in [
            (
                "POST",
                list.to_string(),
                Some(receipt_body(&[(Fixture::PaperLine, "1")])),
            ),
            ("PATCH", path.clone(), Some(json!({}))),
            ("POST", format!("{path}/confirm"), None),
            ("POST", format!("{path}/cancel"), None),
        ] {
            let (status, resp) = call(&request, method, &target, &reader, body, None).await;
            assert_eq!(status, 403, "{method} {target}: {resp}");
        }

        // An owner of another tenant cannot reach the receipt either.
        let stranger = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        for action in ["confirm", "cancel"] {
            let target = format!("{path}/{action}");
            let (status, _) = call(&request, "POST", &target, &stranger, None, None).await;
            assert_eq!(status, 404, "{action}");
        }

        let outsider = token_for(&ctx, Fixture::Outsider, Some(tenant));
        let (status, _) = call(&request, "GET", list, &outsider, None, None).await;
        assert_eq!(status, 403);
        let newcomer = token_for(&ctx, Fixture::Owner, None);
        let (status, _) = call(&request, "GET", list, &newcomer, None, None).await;
        assert_eq!(status, 403);
        assert_eq!(request.get(list).await.status_code(), 401);
    })
    .await;
}
