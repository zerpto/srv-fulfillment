use loco_rs::TestServer;
use serde_json::json;

use crate::requests::support::{call, Fixture};

/// Creates a draft delivery of `SalesOrder` dated `date` through the API, and
/// returns its plain id and its confirm path.
pub async fn delivery_of(
    request: &TestServer,
    token: &str,
    date: &str,
    lines: &[(Fixture, &str)],
) -> (String, String) {
    let body = json!({
        "sales_order_id": Fixture::SalesOrder.id(),
        "warehouse_id": Fixture::Warehouse.id(),
        "delivery_date": date,
        "lines": lines
            .iter()
            .map(|(line, quantity)| json!({"so_line_id": line.id(), "quantity": quantity}))
            .collect::<Vec<_>>(),
    });
    let (status, resp) = call(
        request,
        "POST",
        "/v1/sales/deliveries",
        token,
        Some(body),
        None,
    )
    .await;
    assert_eq!(status, 201, "{resp}");
    let id = resp["data"]["id"].as_str().unwrap();
    (
        id.strip_prefix("dn-").unwrap().to_string(),
        format!("/v1/sales/deliveries/{id}/confirm"),
    )
}
