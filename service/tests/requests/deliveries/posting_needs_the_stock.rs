use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_fulfillment::app::App;
use zerpto_proto::order::v1::SalesOrderStatus;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::create::create;

#[tokio::test]
#[serial]
async fn posting_needs_the_stock() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let lines = [(Fixture::SoldPaperLine, "30")];
        let (short, _) = create(&request, &token, Fixture::EmptyWarehouse, &lines).await;
        let (other, _) = create(&request, &token, Fixture::Warehouse, &lines).await;

        stubs.close_period(true);
        let (status, _) = call(&request, "POST", &other, &token, None, None).await;
        assert_eq!(status, 422);
        stubs.close_period(false);
        stubs.set_sales_order_status(SalesOrderStatus::Cancelled);
        let (status, _) = call(&request, "POST", &other, &token, None, None).await;
        assert_eq!(status, 409);
        stubs.set_sales_order_status(SalesOrderStatus::Confirmed);

        let (status, resp) = call(&request, "POST", &short, &token, None, None).await;
        assert_eq!(status, 422, "{resp}");
        // The refused delivery is a draft again and holds nothing of the
        // order, so the other one fits.
        let (status, resp) = call(&request, "POST", &other, &token, None, None).await;
        assert_eq!(status, 200, "{resp}");
        // 30 of 50 are gone: the first no longer fits.
        let (status, _) = call(&request, "POST", &short, &token, None, None).await;
        assert_eq!(status, 422);
        assert_eq!(stubs.requests().len(), 2);
    })
    .await;
}
