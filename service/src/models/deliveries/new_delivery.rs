use chrono::NaiveDate;

use super::NewLine;

/// A delivery as the client sends it, already checked for shape.
#[derive(Debug)]
pub struct NewDelivery {
    /// API ids.
    pub sales_order_id: String,
    pub warehouse_id: String,
    pub delivery_date: NaiveDate,
    pub lines: Vec<NewLine>,
}
