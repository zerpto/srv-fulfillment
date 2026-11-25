use loco_rs::TestServer;
use serde_json::Value;

use crate::requests::support::{call, Fixture};

use super::receipt_body::receipt_body;

/// Creates a draft receipt and returns its path and body.
pub async fn create(
    request: &TestServer,
    token: &str,
    lines: &[(Fixture, &str)],
) -> (String, Value) {
    let (status, resp) = call(
        request,
        "POST",
        "/v1/purchasing/receipts",
        token,
        Some(receipt_body(lines)),
        None,
    )
    .await;
    assert_eq!(status, 201, "{resp}");
    let path = format!(
        "/v1/purchasing/receipts/{}",
        resp["data"]["id"].as_str().unwrap()
    );
    (path, resp["data"].clone())
}
