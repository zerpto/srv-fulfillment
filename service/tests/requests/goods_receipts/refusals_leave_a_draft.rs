use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_fulfillment::app::App;
use zerpto_proto::order::v1::PurchaseOrderStatus;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::create::create;

#[tokio::test]
#[serial]
async fn refusals_leave_a_draft() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        // Two drafts may ask for more than the order between them.
        let (first, _) = create(&request, &token, &[(Fixture::PaperLine, "60")]).await;
        let (second, _) = create(&request, &token, &[(Fixture::PaperLine, "60")]).await;

        stubs.close_period(true);
        let confirm = format!("{first}/confirm");
        let (status, _) = call(&request, "POST", &confirm, &token, None, None).await;
        assert_eq!(status, 422);
        stubs.close_period(false);
        stubs.set_purchase_order_status(PurchaseOrderStatus::Cancelled);
        let (status, _) = call(&request, "POST", &confirm, &token, None, None).await;
        assert_eq!(status, 409);
        stubs.set_purchase_order_status(PurchaseOrderStatus::Approved);
        assert!(stubs.requests().is_empty());

        let (status, resp) = call(&request, "POST", &confirm, &token, None, None).await;
        assert_eq!(status, 200, "{resp}");
        let confirm = format!("{second}/confirm");
        let (status, _) = call(&request, "POST", &confirm, &token, None, None).await;
        assert_eq!(status, 422, "over receipt");
        assert_eq!(stubs.requests().len(), 1);
        let (_, got) = call(&request, "GET", &second, &token, None, None).await;
        assert_eq!(got["data"]["status"], "draft");
    })
    .await;
}
