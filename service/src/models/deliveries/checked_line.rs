use sea_orm::prelude::Decimal;
use uuid::Uuid;

/// A line that order confirmed.
#[derive(Debug, Clone, Copy)]
pub struct CheckedLine {
    pub sales_order_line_id: Uuid,
    pub item_id: Option<Uuid>,
    pub quantity: Decimal,
    /// What the order line asked for.
    pub ordered: Decimal,
}
