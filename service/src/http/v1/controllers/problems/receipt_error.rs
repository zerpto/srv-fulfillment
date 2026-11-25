use zerpto_core::http::problem::Problem;

use crate::models::goods_receipts::ReceiptError;

impl From<ReceiptError> for Problem {
    fn from(err: ReceiptError) -> Self {
        match err {
            ReceiptError::UnknownVendor => {
                Self::unprocessable("unknown_vendor", "This vendor does not exist.")
                    .field("vendor_id")
            }
            ReceiptError::OrderNotReceivable => Self::conflict(
                "order_not_receivable",
                "Every order must be approved or partially received to take deliveries.",
            ),
            ReceiptError::UnknownPoLine => Self::unprocessable(
                "unknown_po_line",
                "A line is not a line of an approved purchase order of this vendor.",
            )
            .field("lines"),
            ReceiptError::UnknownWarehouse => Self::unprocessable(
                "unknown_warehouse",
                "This warehouse does not exist or is archived.",
            )
            .field("warehouse_id"),
            ReceiptError::OverReceipt => Self::unprocessable(
                "over_receipt",
                "A line would receive more than the order asked for.",
            )
            .field("lines"),
            ReceiptError::NotDraft => {
                Self::conflict("receipt_not_draft", "Only a draft receipt can be posted.")
            }
            ReceiptError::NotEditable => Self::conflict(
                "receipt_not_editable",
                "Only a draft receipt that is not being posted can be changed.",
            ),
            ReceiptError::NotCancellable => Self::conflict(
                "receipt_not_cancellable",
                "Only a draft receipt that is not being posted can be cancelled.",
            ),
            ReceiptError::PeriodClosed => Self::unprocessable(
                "period_closed",
                "The period of the received date is closed.",
            )
            .field("received_date"),
            ReceiptError::UnknownItem => {
                Self::unprocessable("unknown_item", "An item of a line does not exist any more.")
                    .field("lines")
            }
            ReceiptError::InsufficientStock => Self::unprocessable(
                "insufficient_stock",
                "Inventory refused the stock movement.",
            )
            .field("lines"),
            ReceiptError::Changed => Self::conflict(
                "receipt_changed",
                "The receipt changed meanwhile. Read it and try again.",
            ),
            ReceiptError::PostingInProgress => Self::conflict(
                "receipt_posting_in_progress",
                "This receipt is being posted. Try again shortly.",
            ),
            ReceiptError::PostingConflict => Self::conflict(
                "receipt_posting_conflict",
                "The stock recorded for this receipt does not match it. Contact support.",
            ),
        }
    }
}
