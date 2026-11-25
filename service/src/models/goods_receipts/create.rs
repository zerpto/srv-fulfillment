use loco_rs::prelude::*;

use super::{ActiveModel, CheckedReceipt, Model, ReceiptError, Status};
use crate::models::posting::lock_tenant;

impl Model {
    /// Records a delivery of one vendor as a draft.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why it was refused; the outer error is a failed
    /// query.
    pub async fn create(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        receipt: &CheckedReceipt,
    ) -> ModelResult<Result<Self, ReceiptError>> {
        let txn = db.begin().await?;
        lock_tenant(&txn, tenant_id).await?;
        let asked: Vec<_> = receipt
            .lines
            .iter()
            .map(|l| (l.purchase_order_line_id, l.quantity, l.ordered))
            .collect();
        if Self::over_receipt(&txn, tenant_id, &asked, None).await? {
            return Ok(Err(ReceiptError::OverReceipt));
        }
        let number = Self::next_number(&txn, tenant_id, receipt.received_date).await?;
        let created = ActiveModel {
            tenant_id: ActiveValue::set(tenant_id),
            vendor_id: ActiveValue::set(receipt.vendor_id),
            warehouse_id: ActiveValue::set(receipt.warehouse_id),
            number: ActiveValue::set(number),
            status: ActiveValue::set(Status::Draft.as_str().to_string()),
            received_date: ActiveValue::set(receipt.received_date),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
        Self::store_lines(&txn, tenant_id, created.id, &receipt.lines).await?;
        txn.commit().await?;
        Ok(Ok(created))
    }
}
