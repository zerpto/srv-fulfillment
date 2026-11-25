use sea_orm::prelude::Decimal;
use uuid::Uuid;

/// A purchase order line and the facts of its order, as order answers now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeerOrderLine {
    pub purchase_order_id: Uuid,
    /// The order is approved or partially received.
    pub receivable: bool,
    pub vendor_id: Uuid,
    pub item_id: Option<Uuid>,
    /// Quantity ordered.
    pub quantity: Decimal,
    /// Price of the whole line before tax, in `currency`.
    pub line_subtotal: Decimal,
    pub currency: String,
}
