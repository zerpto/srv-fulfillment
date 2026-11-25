use serde_json::{json, Value};

use crate::requests::support::Fixture;

/// A receipt of `lines` into the stocked warehouse.
pub fn receipt_body(lines: &[(Fixture, &str)]) -> Value {
    json!({
        "vendor_id": Fixture::Vendor.id(),
        "warehouse_id": Fixture::Warehouse.id(),
        "received_date": "2026-10-17",
        "lines": lines
            .iter()
            .map(|(line, quantity)| json!({"po_line_id": line.id(), "quantity": quantity}))
            .collect::<Vec<_>>(),
    })
}
