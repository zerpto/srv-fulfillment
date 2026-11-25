use super::Model;
use crate::models::{goods_receipt_delivery_notes, goods_receipt_evidences, goods_receipt_lines};

/// A receipt with what an API response needs.
#[derive(Debug)]
pub struct Detail {
    pub receipt: Model,
    pub lines: Vec<goods_receipt_lines::Model>,
    pub delivery_note: Option<goods_receipt_delivery_notes::Model>,
    pub evidences: Vec<goods_receipt_evidences::Model>,
}
