use tonic::Status;
use zerpto_core::helpers::format_amount;
use zerpto_proto::fulfillment::v1::GoodsReceiptLineRef;

use super::wire_status::wire_status;
use crate::models::goods_receipts::ReceiptLine;

/// A stored receipt line with the facts of its receipt.
///
/// # Errors
///
/// `INTERNAL` when the receipt's status is unknown.
pub fn describe_line(found: ReceiptLine) -> Result<GoodsReceiptLineRef, Status> {
    let ReceiptLine { receipt, line } = found;
    Ok(GoodsReceiptLineRef {
        line_id: line.id.to_string(),
        goods_receipt_id: receipt.id.to_string(),
        status: wire_status(&receipt.status)?.into(),
        purchase_order_id: line.purchase_order_id.to_string(),
        purchase_order_line_id: line.purchase_order_line_id.to_string(),
        item_id: line.item_id.map(|id| id.to_string()),
        quantity: format_amount(&line.quantity),
        received_date: receipt.received_date.format("%Y-%m-%d").to_string(),
        vendor_id: receipt.vendor_id.to_string(),
        goods_receipt_number: receipt.number,
    })
}
