use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_fulfillment::app::App;
use zerpto_proto::fulfillment::v1::DeliveryStatus;

use super::{ask, delivery_of::delivery_of};
use crate::requests::support::{call, token_for, Fixture, Stubs};

#[tokio::test]
#[serial]
async fn a_delivery_comes_with_its_lines_and_customer() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let lines = [
            (Fixture::SoldPaperLine, "30"),
            (Fixture::SoldServiceLine, "2"),
        ];
        let (id, confirm) = delivery_of(&request, &token, "2026-10-18", &lines).await;
        let tenant = tenant.to_string();

        let draft = ask::delivery(&ctx, &tenant, &id).await.unwrap().unwrap();
        assert_eq!(draft.status(), DeliveryStatus::Draft);
        let (status, resp) = call(&request, "POST", &confirm, &token, None, None).await;
        assert_eq!(status, 200, "{resp}");

        let delivery = ask::delivery(&ctx, &tenant, &id).await.unwrap().unwrap();
        assert_eq!(delivery.status(), DeliveryStatus::Posted);
        assert_eq!(delivery.delivery_id, id);
        assert_eq!(delivery.delivery_number, "DN-2026-00001");
        assert_eq!(delivery.delivery_date, "2026-10-18");
        assert_eq!(
            delivery.sales_order_id,
            Fixture::SalesOrder.uuid().to_string()
        );
        assert_eq!(delivery.customer_id, Fixture::Customer.uuid().to_string());
        let quantities: Vec<_> = delivery
            .lines
            .iter()
            .map(|line| line.quantity.as_str())
            .collect();
        assert_eq!(quantities, vec!["30.00", "2.00"]);
        for line in &delivery.lines {
            assert_eq!(line.delivery_id, id);
            assert_eq!(line.status(), DeliveryStatus::Posted);
        }
    })
    .await;
}
