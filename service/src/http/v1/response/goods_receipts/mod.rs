//! Responses of the goods receipts.

mod goods_receipt;
mod goods_receipt_delivery_note;
mod goods_receipt_evidence;
mod goods_receipt_line;
// Files are off: fulfillment has no object storage. They are to go through relay.
// mod receipt_file_link;

pub use goods_receipt::GoodsReceipt;
pub use goods_receipt_delivery_note::GoodsReceiptDeliveryNote;
pub use goods_receipt_evidence::GoodsReceiptEvidence;
pub use goods_receipt_line::GoodsReceiptLine;
// pub use receipt_file_link::ReceiptFileLink;
