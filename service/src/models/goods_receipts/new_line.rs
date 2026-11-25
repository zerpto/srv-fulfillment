use sea_orm::prelude::Decimal;

/// A line as the client sends it, already checked for shape.
#[derive(Debug, Clone)]
pub struct NewLine {
    /// API id of the purchase order line.
    pub po_line_id: String,
    pub quantity: Decimal,
}
