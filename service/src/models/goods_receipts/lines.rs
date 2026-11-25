use loco_rs::prelude::*;

use super::Model;
use crate::models::goods_receipt_lines::{self, Column, Entity};

impl Model {
    /// The receipt's lines, in order.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn lines<C: ConnectionTrait>(
        &self,
        db: &C,
    ) -> ModelResult<Vec<goods_receipt_lines::Model>> {
        Ok(Entity::find()
            .filter(Column::TenantId.eq(self.tenant_id))
            .filter(Column::GoodsReceiptId.eq(self.id))
            .order_by_asc(Column::Position)
            .all(db)
            .await?)
    }
}
