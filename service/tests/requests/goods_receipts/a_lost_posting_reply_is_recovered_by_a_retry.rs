use loco_rs::testing::prelude::*;
use sea_orm::{prelude::Decimal, EntityTrait};
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_core::events::outbox;
use zerpto_fulfillment::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::{create::create, receipt_body::receipt_body};

/// Stock applied but not recorded here: the receipt reads as a draft, cannot
/// be edited or cancelled, still counts as received, and the same confirm
/// finishes it without moving the stock twice.
#[tokio::test]
#[serial]
async fn a_lost_posting_reply_is_recovered_by_a_retry() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let (path, _) = create(&request, &token, &[(Fixture::PaperLine, "60")]).await;
        let confirm = format!("{path}/confirm");
        stubs.lose_next_reply();
        let (status, resp) = call(&request, "POST", &confirm, &token, None, Some("k-1")).await;
        assert_eq!(status, 503, "{resp}");
        assert_eq!(stubs.on_hand(Fixture::Warehouse), Decimal::from(160));

        let (_, got) = call(&request, "GET", &path, &token, None, None).await;
        assert_eq!(got["data"]["status"], "draft");
        let (_, list) = call(
            &request,
            "GET",
            "/v1/purchasing/receipts?status=draft",
            &token,
            None,
            None,
        )
        .await;
        assert_eq!(list["meta"]["pagination"]["total_items"], 1);
        for (method, target, body) in [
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
        let (status, _) = call(
            &request,
            "POST",
            "/v1/purchasing/receipts",
            &token,
            Some(receipt_body(&[(Fixture::PaperLine, "40.01")])),
            None,
        )
        .await;
        assert_eq!(status, 422, "in progress counts as received");
        assert!(outbox::Entity::find()
            .all(&ctx.db)
            .await
            .unwrap()
            .is_empty());

        // A closed period no longer matters: the stock has moved.
        stubs.close_period(true);
        let (status, resp) = call(&request, "POST", &confirm, &token, None, Some("k-1")).await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["status"], "posted");
        assert_eq!(stubs.on_hand(Fixture::Warehouse), Decimal::from(160));
        let sent = stubs.requests();
        assert_eq!(sent.len(), 2);
        assert_eq!(sent[0], sent[1]);
        assert_eq!(outbox::Entity::find().all(&ctx.db).await.unwrap().len(), 1);
    })
    .await;
}
