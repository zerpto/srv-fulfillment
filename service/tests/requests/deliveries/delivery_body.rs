use serde_json::{json, Value};

use crate::requests::support::Fixture;

/// A delivery of `lines` out of `warehouse`.
pub fn delivery_body(warehouse: Fixture, lines: &[(Fixture, &str)]) -> Value {
    json!({
        "sales_order_id": Fixture::SalesOrder.id(),
        "warehouse_id": warehouse.id(),
        "delivery_date": "2026-10-18",
        "lines": lines
            .iter()
            .map(|(line, quantity)| json!({"so_line_id": line.id(), "quantity": quantity}))
            .collect::<Vec<_>>(),
    })
}
