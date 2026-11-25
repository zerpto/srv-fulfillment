use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_fulfillment::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::create::create;

#[tokio::test]
#[serial]
async fn a_draft_can_be_changed_and_cancelled() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let (path, gr) = create(&request, &token, &[(Fixture::PaperLine, "10")]).await;

        // The date alone: the lines and the number stay.
        let body = json!({"received_date": "2026-10-18"});
        let (status, resp) = call(&request, "PATCH", &path, &token, Some(body), None).await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["received_date"], "2026-10-18");
        assert_eq!(resp["data"]["number"], gr["number"]);
        assert_eq!(resp["data"]["lines"], gr["lines"]);

        // The lines are replaced as a whole, and can reach a second order.
        let body = json!({
            "warehouse_id": Fixture::EmptyWarehouse.id(),
            "lines": [
                {"po_line_id": Fixture::PaperLine.id(), "quantity": "100.00"},
                {"po_line_id": Fixture::SecondLine.id(), "quantity": "5"},
            ],
        });
        let (status, resp) = call(&request, "PATCH", &path, &token, Some(body), None).await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["warehouse_id"], Fixture::EmptyWarehouse.id());
        assert_eq!(
            resp["data"]["purchase_order_ids"],
            json!([
                Fixture::PurchaseOrder.id(),
                Fixture::SecondPurchaseOrder.id()
            ])
        );

        for body in [
            json!({"lines": []}),
            json!({"vendor_id": Fixture::OtherVendor.id()}),
            json!({"lines": [{"po_line_id": Fixture::PaperLine.id(), "quantity": "100.01"}]}),
        ] {
            let (status, resp) = call(&request, "PATCH", &path, &token, Some(body), None).await;
            assert_eq!(status, 422, "{resp}");
        }

        let cancel = format!("{path}/cancel");
        let (status, resp) = call(&request, "POST", &cancel, &token, None, Some("k-1")).await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["status"], "cancelled");
        let (status, _) = call(&request, "POST", &cancel, &token, None, Some("k-1")).await;
        assert_eq!(status, 200);
        for (method, target, body) in [
            ("POST", cancel, None),
            ("POST", format!("{path}/confirm"), None),
            ("PATCH", path, Some(json!({}))),
        ] {
            let (status, resp) = call(&request, method, &target, &token, body, None).await;
            assert_eq!(status, 409, "{target}: {resp}");
        }
    })
    .await;
}
