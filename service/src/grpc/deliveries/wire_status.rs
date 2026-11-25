use tonic::Status;
use zerpto_proto::fulfillment::v1::DeliveryStatus;

use crate::models::deliveries;

/// A stored delivery status as the contract writes it. A delivery being posted
/// is still a draft: inventory has not confirmed that the goods left.
///
/// # Errors
///
/// `INTERNAL` for a stored value no code writes: the contract forbids sending
/// `DELIVERY_STATUS_UNSPECIFIED`.
pub fn wire_status(stored: &str) -> Result<DeliveryStatus, Status> {
    use deliveries::Status as Stored;

    let Some(status) = Stored::parse(stored) else {
        tracing::error!(status = stored, "delivery with an unknown status");
        return Err(Status::internal("A delivery has an unknown status."));
    };
    Ok(match status {
        Stored::Draft | Stored::Posting => DeliveryStatus::Draft,
        Stored::Posted => DeliveryStatus::Posted,
    })
}
