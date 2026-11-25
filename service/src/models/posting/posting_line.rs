use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// One document line of a [`super::StockPosting`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostingLine {
    pub line_id: Uuid,
    pub order_id: Uuid,
    pub order_line_id: Uuid,
    /// A line without an item moves no stock.
    pub item_id: Option<Uuid>,
    /// Positive, two decimals.
    pub quantity: String,
    /// Receipts only: the order line's price before tax per unit, four
    /// decimals.
    pub unit_cost: Option<String>,
    /// The currency of `unit_cost`.
    pub currency: Option<String>,
}
