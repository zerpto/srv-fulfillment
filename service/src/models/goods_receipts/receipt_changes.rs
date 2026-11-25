use chrono::NaiveDate;

use super::NewLine;

/// A change to a draft receipt; only the fields set change.
#[derive(Debug, Default)]
pub struct ReceiptChanges {
    /// API ids.
    pub vendor_id: Option<String>,
    pub warehouse_id: Option<String>,
    pub received_date: Option<NaiveDate>,
    /// Replaces the whole list.
    pub lines: Option<Vec<NewLine>>,
}
