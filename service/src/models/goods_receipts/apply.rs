use loco_rs::prelude::*;

use super::{CheckedReceipt, Model, ReceiptError, Status};
use crate::models::{goods_receipt_lines as lines, posting::lock_tenant};

impl Model {
    /// Stores a change to a draft. `self` is the receipt as `receipt` was
    /// merged from it; `replace_lines` writes its lines over the old ones.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why the change was refused; the outer error is a
    /// failed query.
    pub async fn apply(
        &self,
        db: &DatabaseConnection,
        receipt: &CheckedReceipt,
        replace_lines: bool,
    ) -> ModelResult<Result<Self, ReceiptError>> {
        let txn = db.begin().await?;
        lock_tenant(&txn, self.tenant_id).await?;
        let current = Self::lock(&txn, self.tenant_id, self.id).await?;
        if current.status != Status::Draft.as_str() {
            return Ok(Err(ReceiptError::NotEditable));
        }
        if current.updated_at != self.updated_at {
            return Ok(Err(ReceiptError::Changed));
        }
        let asked: Vec<_> = receipt
            .lines
            .iter()
            .map(|l| (l.purchase_order_line_id, l.quantity, l.ordered))
            .collect();
        if Self::over_receipt(&txn, self.tenant_id, &asked, Some(self.id)).await? {
            return Ok(Err(ReceiptError::OverReceipt));
        }
        let mut changed = current.into_active_model();
        changed.vendor_id = ActiveValue::set(receipt.vendor_id);
        changed.warehouse_id = ActiveValue::set(receipt.warehouse_id);
        changed.received_date = ActiveValue::set(receipt.received_date);
        let changed = changed.update(&txn).await?;
        if replace_lines {
            lines::Entity::delete_many()
                .filter(lines::Column::TenantId.eq(self.tenant_id))
                .filter(lines::Column::GoodsReceiptId.eq(self.id))
                .exec(&txn)
                .await?;
            Self::store_lines(&txn, self.tenant_id, self.id, &receipt.lines).await?;
        }
        txn.commit().await?;
        Ok(Ok(changed))
    }
}
