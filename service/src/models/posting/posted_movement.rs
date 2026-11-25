use serde::Serialize;
use uuid::Uuid;

/// A stock movement in a posted event, tied to its document line. Part of the
/// event contract: only add fields.
#[derive(Debug, Clone, Serialize)]
pub struct PostedMovement {
    pub line_id: Uuid,
    pub order_line_id: Uuid,
    pub item_id: Uuid,
    /// Signed: negative on a delivery.
    pub quantity: String,
    pub unit_cost: Option<String>,
    pub value: Option<String>,
    /// The currency of `unit_cost` and `value`, `null` when not known here.
    pub currency: Option<String>,
}
