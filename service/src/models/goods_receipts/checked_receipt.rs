use chrono::NaiveDate;
use uuid::Uuid;

use super::CheckedLine;

/// A receipt the peers confirmed, ready to store.
#[derive(Debug)]
pub struct CheckedReceipt {
    pub vendor_id: Uuid,
    pub warehouse_id: Uuid,
    pub received_date: NaiveDate,
    pub lines: Vec<CheckedLine>,
}
