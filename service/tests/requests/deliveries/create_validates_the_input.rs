use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_fulfillment::app::App;
use zerpto_proto::order::v1::SalesOrderStatus;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::delivery_body::delivery_body;

#[tokio::test]
#[serial]
async fn create_validates_the_input() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let path = "/v1/sales/deliveries";
        let good = delivery_body(Fixture::Warehouse, &[(Fixture::SoldPaperLine, "1")]);
        let with = |field: &str, value: serde_json::Value| {
            let mut body = good.clone();
            body[field] = value;
            body
        };
        let line = |quantity: &str| json!({"so_line_id": Fixture::SoldPaperLine.id(), "quantity": quantity});
        for body in [
            with("delivery_date", json!("18/10/2026")),
            with("lines", json!([])),
            with("lines", json!([line("0")])),
            with("lines", json!([line("1.234")])),
            with("lines", json!([line("50.01")])),
            with("lines", json!([line("30"), line("21")])),
            with("lines", json!([{"so_line_id": "sol-00000000-0000-0000-0000-000000000000", "quantity": "1"}])),
            with("warehouse_id", json!(Fixture::ArchivedWarehouse.id())),
            with("sales_order_id", json!("so-00000000-0000-0000-0000-000000000000")),
        ] {
            let (status, resp) = call(&request, "POST", path, &token, Some(body.clone()), None).await;
            assert_eq!(status, 422, "{body}: {resp}");
        }
        for status in [SalesOrderStatus::Draft, SalesOrderStatus::Delivered, SalesOrderStatus::Cancelled] {
            stubs.set_sales_order_status(status);
            let (got, resp) = call(&request, "POST", path, &token, Some(good.clone()), None).await;
            assert_eq!(got, 409, "{status:?}: {resp}");
        }
        stubs.set_sales_order_status(SalesOrderStatus::PartiallyDelivered);
        let (status, first) = call(&request, "POST", path, &token, Some(good.clone()), Some("k-1")).await;
        assert_eq!(status, 201, "{first}");
        let (_, again) = call(&request, "POST", path, &token, Some(good.clone()), Some("k-1")).await;
        assert_eq!(first["data"], again["data"]);

        stubs.set_peers_down(true);
        let (status, _) = call(&request, "POST", path, &token, Some(good), None).await;
        assert_eq!(status, 503);
    })
    .await;
}
