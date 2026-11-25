use loco_rs::testing::prelude::*;
use serde_json::Value;
use serial_test::serial;
use uuid::Uuid;
use zerpto_fulfillment::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::create::create;

#[tokio::test]
#[serial]
async fn list_filters_sorts_and_pages() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let (first, _) = create(&request, &token, &[(Fixture::PaperLine, "1")]).await;
        create(&request, &token, &[(Fixture::SecondLine, "2")]).await;
        let confirm = format!("{first}/confirm");
        call(&request, "POST", &confirm, &token, None, None).await;

        let second_order = format!("?purchase_order_id={}", Fixture::SecondPurchaseOrder.id());
        let vendor = format!("?vendor_id={}&sort=number", Fixture::Vendor.id());
        for (query, expected) in [
            ("", vec!["GR-2026-00002", "GR-2026-00001"]),
            ("?status=posted", vec!["GR-2026-00001"]),
            ("?status=draft", vec!["GR-2026-00002"]),
            ("?status=cancelled", vec![]),
            ("?billing_status=billed", vec![]),
            (
                "?billing_status=unbilled&sort=number",
                vec!["GR-2026-00001", "GR-2026-00002"],
            ),
            (second_order.as_str(), vec!["GR-2026-00002"]),
            (vendor.as_str(), vec!["GR-2026-00001", "GR-2026-00002"]),
            ("?vendor_id=nonsense", vec![]),
            ("?per_page=1&page=2", vec!["GR-2026-00001"]),
        ] {
            let path = format!("/v1/purchasing/receipts{query}");
            let (status, resp) = call(&request, "GET", &path, &token, None, None).await;
            assert_eq!(status, 200, "{query}: {resp}");
            let numbers: Vec<&str> = resp["data"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|r: &Value| r["number"].as_str())
                .collect();
            assert_eq!(numbers, expected, "{query}");
        }
        for query in [
            "?status=posting",
            "?billing_status=paid",
            "?sort=vendor",
            "?created_after=yesterday",
            "?created_before=yesterday",
        ] {
            let path = format!("/v1/purchasing/receipts{query}");
            let (status, _) = call(&request, "GET", &path, &token, None, None).await;
            assert_eq!(status, 400, "{query}");
        }
    })
    .await;
}
