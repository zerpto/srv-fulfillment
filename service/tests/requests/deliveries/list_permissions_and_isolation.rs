use loco_rs::testing::prelude::*;
use serde_json::Value;
use serial_test::serial;
use uuid::Uuid;
use zerpto_fulfillment::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::{create::create, delivery_body::delivery_body};

#[tokio::test]
#[serial]
async fn list_permissions_and_isolation() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let lines = [(Fixture::SoldPaperLine, "1")];
        let (confirm, _) = create(&request, &token, Fixture::Warehouse, &lines).await;
        create(&request, &token, Fixture::Warehouse, &lines).await;
        call(&request, "POST", &confirm, &token, None, None).await;
        let path = "/v1/sales/deliveries";

        let by_order = format!("?sales_order_id={}&sort=number", Fixture::SalesOrder.id());
        let customer = format!("?customer_id={}&sort=number", Fixture::Customer.id());
        let posted_of_customer = format!("{customer}&status=posted");
        let other_customer = format!("?customer_id=cus-{}", Uuid::now_v7());
        let bare_customer = format!("?customer_id={}", Fixture::Customer.uuid());
        for (query, expected) in [
            ("", vec!["DN-2026-00002", "DN-2026-00001"]),
            ("?status=posted", vec!["DN-2026-00001"]),
            ("?status=draft", vec!["DN-2026-00002"]),
            (
                "?sort=delivery_date",
                vec!["DN-2026-00001", "DN-2026-00002"],
            ),
            (by_order.as_str(), vec!["DN-2026-00001", "DN-2026-00002"]),
            ("?sales_order_id=nonsense", vec![]),
            (customer.as_str(), vec!["DN-2026-00001", "DN-2026-00002"]),
            (posted_of_customer.as_str(), vec!["DN-2026-00001"]),
            (other_customer.as_str(), vec![]),
            (bare_customer.as_str(), vec![]),
            ("?customer_id=nonsense", vec![]),
            ("?customer_id=", vec![]),
            ("?per_page=1&page=2", vec!["DN-2026-00001"]),
        ] {
            let target = format!("{path}{query}");
            let (status, resp) = call(&request, "GET", &target, &token, None, None).await;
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
            "?status=cancelled",
            "?sort=customer",
            "?created_after=yesterday",
        ] {
            let target = format!("{path}{query}");
            let (status, _) = call(&request, "GET", &target, &token, None, None).await;
            assert_eq!(status, 400, "{query}");
        }

        let reader = token_for(&ctx, Fixture::Reader, Some(Uuid::now_v7()));
        let (status, resp) = call(&request, "GET", path, &reader, None, None).await;
        assert_eq!(status, 200);
        assert_eq!(resp["meta"]["pagination"]["total_items"], 0);
        let target = format!("{path}{customer}");
        let (status, resp) = call(&request, "GET", &target, &reader, None, None).await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["meta"]["pagination"]["total_items"], 0);
        let body = delivery_body(Fixture::Warehouse, &lines);
        for (target, body) in [(path, Some(body)), (confirm.as_str(), None)] {
            let (status, _) = call(&request, "POST", target, &reader, body, None).await;
            assert_eq!(status, 403, "{target}");
        }
        let stranger = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let (status, _) = call(&request, "POST", &confirm, &stranger, None, None).await;
        assert_eq!(status, 404);
        let outsider = token_for(&ctx, Fixture::Outsider, Some(tenant));
        let (status, _) = call(&request, "GET", path, &outsider, None, None).await;
        assert_eq!(status, 403);
        assert_eq!(request.get(path).await.status_code(), 401);
    })
    .await;
}
