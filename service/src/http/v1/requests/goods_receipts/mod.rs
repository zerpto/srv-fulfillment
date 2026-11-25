//! Requests of the goods receipts.

mod create_receipt_request;
mod list_query;
mod receipt_line_request;
mod update_receipt_request;

pub use create_receipt_request::CreateReceiptRequest;
pub use list_query::ListQuery;
pub use receipt_line_request::ReceiptLineRequest;
pub use update_receipt_request::UpdateReceiptRequest;
