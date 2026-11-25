use chrono::NaiveDate;
use uuid::Uuid;

use super::CheckedLine;

/// A delivery the peers confirmed, ready to store.
#[derive(Debug)]
pub struct CheckedDelivery {
    pub sales_order_id: Uuid,
    /// The customer of the sales order; `None` when order named none.
    pub customer_id: Option<Uuid>,
    pub warehouse_id: Uuid,
    pub delivery_date: NaiveDate,
    pub lines: Vec<CheckedLine>,
}
