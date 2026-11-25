use serde::Serialize;
use uuid::Uuid;

/// A document line in a posted event. Part of the event contract: only add
/// fields.
#[derive(Debug, Clone, Serialize)]
pub struct PostedLine {
    pub line_id: Uuid,
    pub order_id: Uuid,
    pub order_line_id: Uuid,
    pub item_id: Option<Uuid>,
    pub quantity: String,
}
