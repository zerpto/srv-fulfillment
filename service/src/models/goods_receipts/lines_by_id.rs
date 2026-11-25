use std::collections::HashMap;

use loco_rs::prelude::*;

use super::{Column, Entity, Model, ReceiptLine};
use crate::models::goods_receipt_lines as lines;

impl Model {
    /// The tenant's receipt lines among `line_ids`, each with its receipt,
    /// whatever its status. An id the tenant does not have is left out.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn lines_by_id<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        line_ids: Vec<Uuid>,
    ) -> ModelResult<Vec<ReceiptLine>> {
        if line_ids.is_empty() {
            return Ok(Vec::new());
        }
        let found = lines::Entity::find()
            .filter(lines::Column::TenantId.eq(tenant_id))
            .filter(lines::Column::Id.is_in(line_ids))
            .all(db)
            .await?;
        let receipts: HashMap<Uuid, Self> = Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Id.is_in(found.iter().map(|line| line.goods_receipt_id)))
            .all(db)
            .await?
            .into_iter()
            .map(|receipt| (receipt.id, receipt))
            .collect();
        Ok(found
            .into_iter()
            .filter_map(|line| {
                let receipt = receipts.get(&line.goods_receipt_id)?.clone();
                Some(ReceiptLine { receipt, line })
            })
            .collect())
    }
}
