use loco_rs::TestServer;
use serde_json::Value;

use crate::requests::support::{call, Fixture};

use super::delivery_body::delivery_body;

/// Creates a draft delivery and returns its confirm path and body.
pub async fn create(
    request: &TestServer,
    token: &str,
    warehouse: Fixture,
    lines: &[(Fixture, &str)],
) -> (String, Value) {
    let (status, resp) = call(
        request,
        "POST",
        "/v1/sales/deliveries",
        token,
        Some(delivery_body(warehouse, lines)),
        None,
    )
    .await;
    assert_eq!(status, 201, "{resp}");
    let path = format!(
        "/v1/sales/deliveries/{}/confirm",
        resp["data"]["id"].as_str().unwrap()
    );
    (path, resp["data"].clone())
}
