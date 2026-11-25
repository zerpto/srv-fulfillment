use sea_orm::prelude::Decimal;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::helpers::format_amount;

use crate::{http::IdKind, models::goods_receipt_lines::Model};

/// A line of a goods receipt.
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct GoodsReceiptLine {
    pub id: String,
    /// The purchase order line the goods were received against.
    pub po_line_id: String,
    /// `null` for a line without an item.
    pub item_id: Option<String>,
    pub quantity: String,
    /// Sum over posted returns.
    pub returned_quantity: String,
}

impl From<&Model> for GoodsReceiptLine {
    fn from(line: &Model) -> Self {
        Self {
            id: IdKind::GoodsReceiptLine.ids().encode(&line.id),
            po_line_id: IdKind::PurchaseOrderLine
                .ids()
                .encode(&line.purchase_order_line_id),
            item_id: line.item_id.map(|id| IdKind::Item.ids().encode(&id)),
            quantity: format_amount(&line.quantity),
            // TODO(fulfillment): purchase returns are not built yet.
            returned_quantity: format_amount(&Decimal::ZERO),
        }
    }
}
