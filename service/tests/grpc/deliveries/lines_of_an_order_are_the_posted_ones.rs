use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_fulfillment::app::App;
use zerpto_proto::fulfillment::v1::DeliveryStatus;

use super::{ask, delivery_of::delivery_of};
use crate::requests::support::{call, token_for, Fixture, Stubs};

#[tokio::test]
#[serial]
async fn lines_of_an_order_are_the_posted_ones() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let both = [
            (Fixture::SoldPaperLine, "30"),
            (Fixture::SoldServiceLine, "2"),
        ];
        let paper = [(Fixture::SoldPaperLine, "5")];
        // Made later but dated earlier, so it is answered first.
        let (late, confirm_late) = delivery_of(&request, &token, "2026-10-18", &both).await;
        let (early, confirm_early) = delivery_of(&request, &token, "2026-10-17", &paper).await;
        let (draft, _) = delivery_of(&request, &token, "2026-10-19", &paper).await;
        for confirm in [confirm_late, confirm_early] {
            let (status, resp) = call(&request, "POST", &confirm, &token, None, None).await;
            assert_eq!(status, 200, "{resp}");
        }
        let tenant = tenant.to_string();
        let order = Fixture::SalesOrder.uuid().to_string();

        let lines = ask::lines(&ctx, &tenant, &order, &[]).await.unwrap();
        let answered: Vec<_> = lines
            .iter()
            .map(|line| (line.delivery_id.as_str(), line.quantity.as_str()))
            .collect();
        assert_eq!(
            answered,
            vec![
                (early.as_str(), "5.00"),
                (late.as_str(), "30.00"),
                (late.as_str(), "2.00"),
            ]
        );
        let first = &lines[1];
        assert_eq!(first.status(), DeliveryStatus::Posted);
        assert_eq!(first.delivery_number, "DN-2026-00001");
        assert_eq!(first.delivery_date, "2026-10-18");
        assert_eq!(first.sales_order_id, order);
        assert_eq!(
            first.sales_order_line_id,
            Fixture::SoldPaperLine.uuid().to_string()
        );
        assert_eq!(first.item_id, Some(Fixture::Item.uuid().to_string()));
        assert!(Uuid::try_parse(&first.line_id).is_ok(), "{}", first.line_id);

        // Asked by id, a draft is answered too; ids that name nothing are not.
        let stranger = Uuid::now_v7().to_string();
        let prefixed = format!("dn-{early}");
        let asked = [draft.as_str(), late.as_str(), &stranger, &prefixed];
        let lines = ask::lines(&ctx, &tenant, &order, &asked).await.unwrap();
        let answered: Vec<_> = lines
            .iter()
            .map(|line| (line.delivery_id.as_str(), line.status()))
            .collect();
        assert_eq!(
            answered,
            vec![
                (late.as_str(), DeliveryStatus::Posted),
                (late.as_str(), DeliveryStatus::Posted),
                (draft.as_str(), DeliveryStatus::Draft),
            ]
        );
    })
    .await;
}
