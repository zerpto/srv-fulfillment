use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::Status;

/// What to leave out of a list.
#[derive(Debug, Default)]
pub struct Filter {
    pub statuses: Option<&'static [Status]>,
    pub purchase_order_id: Option<Uuid>,
    pub vendor_id: Option<Uuid>,
    /// Whether a bill covers the receipt.
    pub billed: Option<bool>,
    pub created_after: Option<DateTime<Utc>>,
    pub created_before: Option<DateTime<Utc>>,
}
