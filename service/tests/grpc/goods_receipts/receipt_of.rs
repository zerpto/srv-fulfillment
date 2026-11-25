use loco_rs::TestServer;
use serde_json::{json, Value};

use crate::requests::support::{call, Fixture};

/// Creates a draft receipt of `lines` through the API, and returns its path and
/// body.
pub async fn receipt_of(
    request: &TestServer,
    token: &str,
    lines: &[(Fixture, &str)],
) -> (String, Value) {
    let body = json!({
        "vendor_id": Fixture::Vendor.id(),
        "warehouse_id": Fixture::Warehouse.id(),
        "received_date": "2026-10-17",
        "lines": lines
            .iter()
            .map(|(line, quantity)| json!({"po_line_id": line.id(), "quantity": quantity}))
            .collect::<Vec<_>>(),
    });
    let (status, resp) = call(
        request,
        "POST",
        "/v1/purchasing/receipts",
        token,
        Some(body),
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
