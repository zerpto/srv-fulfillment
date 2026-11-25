use loco_rs::testing::prelude::*;
use sea_orm::{prelude::Decimal, EntityTrait};
use serial_test::serial;
use uuid::Uuid;
use zerpto_core::events::outbox;
use zerpto_fulfillment::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::create::create;

#[tokio::test]
#[serial]
async fn a_lost_posting_reply_is_recovered_by_a_retry() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let lines = [(Fixture::SoldPaperLine, "30")];
        let (confirm, _) = create(&request, &token, Fixture::Warehouse, &lines).await;
        stubs.lose_next_reply();
        let (status, _) = call(&request, "POST", &confirm, &token, None, None).await;
        assert_eq!(status, 503);
        let (_, list) = call(
            &request,
            "GET",
            "/v1/sales/deliveries?status=draft",
            &token,
            None,
            None,
        )
        .await;
        assert_eq!(list["data"][0]["status"], "draft");

        let (status, resp) = call(&request, "POST", &confirm, &token, None, None).await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["status"], "posted");
        assert_eq!(stubs.on_hand(Fixture::Warehouse), Decimal::from(70));
        assert_eq!(outbox::Entity::find().all(&ctx.db).await.unwrap().len(), 1);
    })
    .await;
}
