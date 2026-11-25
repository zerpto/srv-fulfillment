/// Why a receipt was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceiptError {
    /// A vendor that does not exist in the tenant.
    UnknownVendor,
    /// Only an approved or partially received order takes deliveries.
    OrderNotReceivable,
    /// A line that is not a line of an order of the vendor.
    UnknownPoLine,
    /// A warehouse that does not exist or is archived.
    UnknownWarehouse,
    /// More than the order asked for would have been received.
    OverReceipt,
    NotDraft,
    /// Only a draft can be changed.
    NotEditable,
    /// Only a draft can be cancelled.
    NotCancellable,
    PeriodClosed,
    /// Inventory does not have an item of a line.
    UnknownItem,
    /// Inventory refused the movement for lack of stock.
    InsufficientStock,
    /// The draft changed while it was being checked.
    Changed,
    /// Another request is posting this receipt now.
    PostingInProgress,
    /// Inventory holds a different stock move for this receipt.
    PostingConflict,
}
