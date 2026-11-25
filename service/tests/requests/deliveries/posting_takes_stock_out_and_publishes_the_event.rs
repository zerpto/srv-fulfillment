use loco_rs::testing::prelude::*;
use sea_orm::{prelude::Decimal, EntityTrait};
use serde_json::Value;
use serial_test::serial;
use uuid::Uuid;
use zerpto_core::events::outbox;
use zerpto_fulfillment::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::{create::create, delivery_body::delivery_body};

#[tokio::test]
#[serial]
async fn posting_takes_stock_out_and_publishes_the_event() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let (confirm, draft) = create(
            &request,
            &token,
            Fixture::Warehouse,
            &[
                (Fixture::SoldPaperLine, "30"),
                (Fixture::SoldServiceLine, "2"),
            ],
        )
        .await;
        assert!(draft["id"].as_str().unwrap().starts_with("dn-"));
        assert_eq!(draft["number"], "DN-2026-00001");
        assert_eq!(draft["status"], "draft");
        assert_eq!(draft["lines"][0]["so_line_id"], Fixture::SoldPaperLine.id());
        assert_eq!(draft["lines"][0]["quantity"], "30.00");

        let (status, resp) = call(&request, "POST", &confirm, &token, None, Some("k-1")).await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["status"], "posted");
        assert_eq!(resp["data"]["journal_entry_id"], Value::Null);
        assert_eq!(stubs.on_hand(Fixture::Warehouse), Decimal::from(70));
        assert_eq!(stubs.requests()[0].lines[0].quantity, "-30.00");
        assert_eq!(stubs.requests()[0].lines[0].unit_cost, None);

        let events = outbox::Entity::find().all(&ctx.db).await.unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].subject, "zerpto.fulfillment.delivery.posted");
        let movement = &events[0].payload["data"]["movements"][0];
        assert_eq!(movement["quantity"], "-30.00");
        assert_eq!(movement["value"], "-1560000.00");
        assert_eq!(movement["currency"], Value::Null);

        let (status, again) = call(&request, "POST", &confirm, &token, None, Some("k-1")).await;
        assert_eq!(status, 200);
        assert_eq!(again["data"], resp["data"]);
        let (status, _) = call(&request, "POST", &confirm, &token, None, None).await;
        assert_eq!(status, 409);

        // 30 are out, so only 20 more fit.
        let body = delivery_body(Fixture::Warehouse, &[(Fixture::SoldPaperLine, "20.01")]);
        let (status, _) = call(
            &request,
            "POST",
            "/v1/sales/deliveries",
            &token,
            Some(body),
            None,
        )
        .await;
        assert_eq!(status, 422);
    })
    .await;
}
