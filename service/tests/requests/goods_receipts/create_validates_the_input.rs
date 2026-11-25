use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_fulfillment::app::App;
use zerpto_proto::order::v1::PurchaseOrderStatus;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::receipt_body::receipt_body;

#[tokio::test]
#[serial]
async fn create_validates_the_input() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let good = receipt_body(&[(Fixture::PaperLine, "1")]);
        let with = |field: &str, value: serde_json::Value| {
            let mut body = good.clone();
            body[field] = value;
            body
        };
        let line = |quantity: &str| json!({"po_line_id": Fixture::PaperLine.id(), "quantity": quantity});
        for body in [
            with("received_date", json!("17/10/2026")),
            with("lines", json!([])),
            with("lines", json!([line("0")])),
            with("lines", json!([line("1.234")])),
            with("lines", json!([line("abc")])),
            with("lines", json!(vec![line("0.01"); 501])),
            with("vendor_id", json!("vnd-00000000-0000-0000-0000-000000000000")),
            // The lines are not this vendor's.
            with("vendor_id", json!(Fixture::OtherVendor.id())),
            with("warehouse_id", json!(Fixture::ArchivedWarehouse.id())),
            with("lines", json!([{"po_line_id": "pol-00000000-0000-0000-0000-000000000000", "quantity": "1"}])),
            with("lines", json!([line("100.01")])),
            // Over the two lines together.
            with("lines", json!([line("60"), line("40.01")])),
        ] {
            let (status, resp) = call(&request, "POST", "/v1/purchasing/receipts", &token, Some(body.clone()), None).await;
            assert_eq!(status, 422, "{body}: {resp}");
        }

        for status in [PurchaseOrderStatus::Draft, PurchaseOrderStatus::Closed, PurchaseOrderStatus::Received] {
            stubs.set_purchase_order_status(status);
            let (got, resp) = call(&request, "POST", "/v1/purchasing/receipts", &token, Some(good.clone()), None).await;
            assert_eq!(got, 409, "{status:?}: {resp}");
        }
        stubs.set_purchase_order_status(PurchaseOrderStatus::PartiallyReceived);
        let (status, resp) = call(&request, "POST", "/v1/purchasing/receipts", &token, Some(good), None).await;
        assert_eq!(status, 201, "{resp}");
        assert_eq!(request.post("/v1/purchasing/receipts").await.status_code(), 401);
    })
    .await;
}
