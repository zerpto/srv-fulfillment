use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::helpers::format_amount;

use crate::{http::IdKind, models::delivery_lines::Model};

/// A line of a delivery.
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct DeliveryLine {
    pub id: String,
    pub so_line_id: String,
    /// `null` for a line without an item.
    pub item_id: Option<String>,
    pub quantity: String,
}

impl From<Model> for DeliveryLine {
    fn from(line: Model) -> Self {
        Self {
            id: IdKind::DeliveryLine.ids().encode(&line.id),
            so_line_id: IdKind::SalesOrderLine
                .ids()
                .encode(&line.sales_order_line_id),
            item_id: line.item_id.map(|id| IdKind::Item.ids().encode(&id)),
            quantity: format_amount(&line.quantity),
        }
    }
}
