use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_fulfillment::app::App;
use zerpto_proto::fulfillment::v1::DeliveryStatus;

use super::{ask, delivery_of::delivery_of};
use crate::requests::support::{call, token_for, Fixture, Stubs};

#[tokio::test]
#[serial]
async fn a_delivery_being_posted_is_a_draft() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let lines = [(Fixture::SoldPaperLine, "1")];
        let (id, confirm) = delivery_of(&request, &token, "2026-10-18", &lines).await;
        stubs.lose_next_reply();
        let (status, resp) = call(&request, "POST", &confirm, &token, None, None).await;
        assert_eq!(status, 503, "{resp}");
        let tenant = tenant.to_string();
        let order = Fixture::SalesOrder.uuid().to_string();

        let delivery = ask::delivery(&ctx, &tenant, &id).await.unwrap().unwrap();
        assert_eq!(delivery.status(), DeliveryStatus::Draft);
        assert!(ask::lines(&ctx, &tenant, &order, &[])
            .await
            .unwrap()
            .is_empty());
        let asked = ask::lines(&ctx, &tenant, &order, &[id.as_str()])
            .await
            .unwrap();
        assert_eq!(asked[0].status(), DeliveryStatus::Draft);
    })
    .await;
}
