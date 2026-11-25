use loco_rs::testing::prelude::*;
use sea_orm::{prelude::Decimal, EntityTrait};
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;
use zerpto_core::events::outbox;
use zerpto_fulfillment::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::{create::create, receipt_body::receipt_body};

#[tokio::test]
#[serial]
async fn confirming_moves_stock_and_publishes_the_event() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let (path, _) = create(
            &request,
            &token,
            &[(Fixture::PaperLine, "60"), (Fixture::ServiceLine, "2")],
        )
        .await;
        let confirm = format!("{path}/confirm");
        let (status, resp) = call(&request, "POST", &confirm, &token, None, None).await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["status"], "posted");
        assert_eq!(resp["data"]["journal_entry_id"], Value::Null);
        assert_eq!(stubs.on_hand(Fixture::Warehouse), Decimal::from(160));
        let sent = stubs.requests();
        assert_eq!(sent[0].lines[0].quantity, "60.00");
        assert_eq!(sent[0].lines[0].unit_cost.as_deref(), Some("52000.0000"));

        let events = outbox::Entity::find().all(&ctx.db).await.unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].subject, "zerpto.fulfillment.goods_receipt.posted");
        let data = &events[0].payload["data"];
        assert_eq!(data["tenant_id"], tenant.to_string());
        assert_eq!(data["number"], "GR-2026-00001");
        assert_eq!(data["order_ids"], json!([Fixture::PurchaseOrder.uuid()]));
        assert_eq!(data["lines"].as_array().unwrap().len(), 2);
        // Only the stocked item moved.
        assert_eq!(data["movements"].as_array().unwrap().len(), 1);
        assert_eq!(data["movements"][0]["value"], "3120000.00");
        assert_eq!(data["movements"][0]["currency"], "IDR");

        // A posted receipt takes no second post, edit or cancel.
        for (method, target, body) in [
            ("POST", confirm, None),
            (
                "PATCH",
                path.clone(),
                Some(json!({"received_date": "2026-10-18"})),
            ),
            ("POST", format!("{path}/cancel"), None),
        ] {
            let (status, resp) = call(&request, method, &target, &token, body, None).await;
            assert_eq!(status, 409, "{target}: {resp}");
        }

        // 60 are in, so only 40 more fit.
        let (status, _) = call(
            &request,
            "POST",
            "/v1/purchasing/receipts",
            &token,
            Some(receipt_body(&[(Fixture::PaperLine, "40.01")])),
            None,
        )
        .await;
        assert_eq!(status, 422);
    })
    .await;
}
