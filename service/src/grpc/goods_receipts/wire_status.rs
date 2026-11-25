use tonic::Status;
use zerpto_proto::fulfillment::v1::GoodsReceiptStatus;

use crate::models::goods_receipts;

/// A stored receipt status as the contract writes it. A receipt being posted
/// is still a draft: inventory has not confirmed that the goods arrived.
///
/// # Errors
///
/// `INTERNAL` for a stored value no code writes: the contract forbids sending
/// `GOODS_RECEIPT_STATUS_UNSPECIFIED`.
pub fn wire_status(stored: &str) -> Result<GoodsReceiptStatus, Status> {
    use goods_receipts::Status as Stored;

    let Some(status) = Stored::parse(stored) else {
        tracing::error!(status = stored, "goods receipt with an unknown status");
        return Err(Status::internal("A goods receipt has an unknown status."));
    };
    Ok(match status {
        Stored::Draft | Stored::Posting => GoodsReceiptStatus::Draft,
        Stored::Posted => GoodsReceiptStatus::Posted,
        Stored::Cancelled => GoodsReceiptStatus::Cancelled,
    })
}
