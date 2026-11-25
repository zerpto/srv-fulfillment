use super::Model;
use crate::models::goods_receipt_lines;

/// A receipt line with the receipt it is on.
#[derive(Debug)]
pub struct ReceiptLine {
    pub receipt: Model,
    pub line: goods_receipt_lines::Model,
}
