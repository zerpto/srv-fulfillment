use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_fulfillment::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::create::create;

#[tokio::test]
#[serial]
async fn include_embeds_the_peers_records() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let (path, _) = create(&request, &token, &[(Fixture::PaperLine, "10")]).await;
        let get = |include: &str| {
            let path = format!("{path}?include={include}");
            let (request, token) = (&request, token.clone());
            async move { call(request, "GET", &path, &token, None, None).await }
        };

        let (status, resp) = get("vendor,warehouse").await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["vendor"]["id"], Fixture::Vendor.id());
        assert_eq!(resp["data"]["warehouse"]["code"], "WH-1");
        assert!(resp["data"].get("purchase_orders").is_none());

        let (_, resp) = get("purchase_orders").await;
        let orders = &resp["data"]["purchase_orders"];
        assert_eq!(orders[0]["id"], Fixture::PurchaseOrder.id());
        assert!(orders[0]["lines"][0].get("item").is_none());

        // The items come with their own request, and imply the orders.
        let (_, resp) = get("purchase_orders.items").await;
        let lines = &resp["data"]["purchase_orders"][0]["lines"];
        assert_eq!(lines[0]["item"]["sku"], "PAPER");

        let (status, _) = get("lines").await;
        assert_eq!(status, 400);
    })
    .await;
}
