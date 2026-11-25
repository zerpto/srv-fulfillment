use chrono::NaiveDate;

use super::NewLine;

/// A receipt as the client sends it, already checked for shape.
#[derive(Debug)]
pub struct NewReceipt {
    /// API ids. Every line must be on an order of this vendor.
    pub vendor_id: String,
    pub warehouse_id: String,
    pub received_date: NaiveDate,
    pub lines: Vec<NewLine>,
}
