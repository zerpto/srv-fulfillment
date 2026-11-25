use loco_rs::testing::prelude::*;
use serial_test::serial;
use tonic::Code;
use uuid::Uuid;
use zerpto_fulfillment::app::App;

use super::{ask, delivery_of::delivery_of};
use crate::requests::support::{call, forget_customers, token_for, Fixture, Stubs};

#[tokio::test]
#[serial]
async fn unknown_foreign_and_malformed_ids_are_absent() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let lines = [(Fixture::SoldPaperLine, "1")];
        let (id, confirm) = delivery_of(&request, &token, "2026-10-18", &lines).await;
        let (status, resp) = call(&request, "POST", &confirm, &token, None, None).await;
        assert_eq!(status, 200, "{resp}");
        let tenant = tenant.to_string();
        let order = Fixture::SalesOrder.uuid().to_string();
        let stranger = Uuid::now_v7().to_string();

        for (tenant, id) in [
            (tenant.clone(), stranger.clone()),
            (stranger.clone(), id.clone()),
            (tenant.clone(), format!("dn-{id}")),
            (format!("ten-{tenant}"), id.clone()),
            (tenant.clone(), String::new()),
        ] {
            let delivery = ask::delivery(&ctx, &tenant, &id).await.unwrap();
            assert!(delivery.is_none(), "{tenant} {id}");
        }
        for (tenant, order, ids) in [
            (stranger.clone(), order.clone(), vec![]),
            (stranger.clone(), order.clone(), vec![id.clone()]),
            (tenant.clone(), stranger.clone(), vec![id.clone()]),
            (tenant.clone(), format!("so-{order}"), vec![]),
            // Ids that are all malformed do not ask for every posted delivery.
            (tenant.clone(), order.clone(), vec![format!("dn-{id}")]),
        ] {
            let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
            let lines = ask::lines(&ctx, &tenant, &order, &ids).await.unwrap();
            assert!(lines.is_empty(), "{tenant} {order} {ids:?}");
        }

        let too_many = vec![id.as_str(); 101];
        let refused = ask::lines(&ctx, &tenant, &order, &too_many).await;
        assert_eq!(refused.unwrap_err().code(), Code::InvalidArgument);

        // Only the customer of a delivery that has none stored needs order.
        stubs.set_peers_down(true);
        assert_eq!(
            ask::lines(&ctx, &tenant, &order, &[]).await.unwrap().len(),
            1
        );
        assert!(ask::delivery(&ctx, &tenant, &stranger)
            .await
            .unwrap()
            .is_none());
        let stored = ask::delivery(&ctx, &tenant, &id).await.unwrap().unwrap();
        assert_eq!(stored.customer_id, Fixture::Customer.uuid().to_string());
        forget_customers(&ctx.db).await;
        let failed = ask::delivery(&ctx, &tenant, &id).await;
        assert_eq!(failed.unwrap_err().code(), Code::Unavailable);
    })
    .await;
}
