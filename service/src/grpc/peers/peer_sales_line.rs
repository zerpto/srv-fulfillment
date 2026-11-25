use sea_orm::prelude::Decimal;
use uuid::Uuid;

/// A line of a sales order, as order answers now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PeerSalesLine {
    pub item_id: Option<Uuid>,
    /// Quantity ordered.
    pub quantity: Decimal,
}
