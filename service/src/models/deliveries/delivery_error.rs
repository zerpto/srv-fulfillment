/// Why a delivery was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeliveryError {
    UnknownSalesOrder,
    /// Only a confirmed or partially delivered order takes deliveries.
    OrderNotConfirmed,
    /// A warehouse that does not exist or is archived.
    UnknownWarehouse,
    /// A line that is not a line of the order.
    UnknownOrderLine,
    /// More than the order asked for would have been delivered.
    OverDelivery,
    NotPostable,
    /// The warehouse holds less of a stocked item than the delivery sends.
    InsufficientStock,
    PeriodClosed,
    /// Inventory does not have an item of a line.
    UnknownItem,
    /// The draft changed while it was being checked.
    Changed,
    /// Another request is posting this delivery now.
    PostingInProgress,
    /// Inventory holds a different stock move for this delivery.
    PostingConflict,
}
