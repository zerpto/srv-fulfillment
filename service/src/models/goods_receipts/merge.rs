use loco_rs::prelude::*;

use super::{Model, NewLine, NewReceipt, ReceiptChanges, ReceiptError, Status};
use crate::http::IdKind;

impl Model {
    /// The draft as it would read with `changes`: what is not sent is what it
    /// has now.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` when it is not a draft; the outer error is a failed
    /// query.
    pub async fn merge<C: ConnectionTrait>(
        &self,
        db: &C,
        changes: ReceiptChanges,
    ) -> ModelResult<Result<NewReceipt, ReceiptError>> {
        if self.status != Status::Draft.as_str() {
            return Ok(Err(ReceiptError::NotEditable));
        }
        let lines = match changes.lines {
            Some(lines) => lines,
            None => self
                .lines(db)
                .await?
                .into_iter()
                .map(|line| NewLine {
                    po_line_id: IdKind::PurchaseOrderLine
                        .ids()
                        .encode(&line.purchase_order_line_id),
                    quantity: line.quantity,
                })
                .collect(),
        };
        Ok(Ok(NewReceipt {
            vendor_id: changes
                .vendor_id
                .unwrap_or_else(|| IdKind::Vendor.ids().encode(&self.vendor_id)),
            warehouse_id: changes
                .warehouse_id
                .unwrap_or_else(|| IdKind::Warehouse.ids().encode(&self.warehouse_id)),
            received_date: changes.received_date.unwrap_or(self.received_date),
            lines,
        }))
    }
}
