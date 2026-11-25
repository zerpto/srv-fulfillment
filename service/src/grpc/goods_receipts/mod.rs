//! Serves `zerpto.fulfillment.v1.GoodsReceipts` (read by invoicing).

mod describe_line;
mod goods_receipts_service;
mod page_token;
mod wire_status;

pub use goods_receipts_service::GoodsReceiptsService;
