use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::PostingLine;

/// What a document in `posting` asks of inventory, and what its event will
/// say. Stored with the document so that every retry sends the same request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockPosting {
    /// The received or delivery date.
    pub date: NaiveDate,
    pub warehouse_id: Uuid,
    /// All lines of the document, in order.
    pub lines: Vec<PostingLine>,
}
