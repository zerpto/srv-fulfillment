use std::collections::HashMap;

use loco_rs::prelude::*;

use super::{Detail, Model};
use crate::models::{
    goods_receipt_delivery_notes as notes, goods_receipt_evidences as evidences,
    goods_receipt_lines as lines,
};

impl Model {
    /// Loads the lines and files of each of the tenant's receipts, in the
    /// order given.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn details<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        receipts: Vec<Self>,
    ) -> ModelResult<Vec<Detail>> {
        if receipts.is_empty() {
            return Ok(Vec::new());
        }
        let ids: Vec<Uuid> = receipts.iter().map(|r| r.id).collect();
        let mut stored: HashMap<Uuid, Vec<lines::Model>> = HashMap::new();
        for line in lines::Entity::find()
            .filter(lines::Column::TenantId.eq(tenant_id))
            .filter(lines::Column::GoodsReceiptId.is_in(ids.clone()))
            .order_by_asc(lines::Column::Position)
            .all(db)
            .await?
        {
            stored.entry(line.goods_receipt_id).or_default().push(line);
        }
        let mut delivery_notes: HashMap<Uuid, notes::Model> = notes::Entity::find()
            .filter(notes::Column::TenantId.eq(tenant_id))
            .filter(notes::Column::GoodsReceiptId.is_in(ids.clone()))
            .all(db)
            .await?
            .into_iter()
            .map(|note| (note.goods_receipt_id, note))
            .collect();
        let mut proofs: HashMap<Uuid, Vec<evidences::Model>> = HashMap::new();
        for evidence in evidences::Entity::find()
            .filter(evidences::Column::TenantId.eq(tenant_id))
            .filter(evidences::Column::GoodsReceiptId.is_in(ids))
            .order_by_asc(evidences::Column::Id)
            .all(db)
            .await?
        {
            proofs
                .entry(evidence.goods_receipt_id)
                .or_default()
                .push(evidence);
        }
        Ok(receipts
            .into_iter()
            .map(|receipt| Detail {
                lines: stored.remove(&receipt.id).unwrap_or_default(),
                delivery_note: delivery_notes.remove(&receipt.id),
                evidences: proofs.remove(&receipt.id).unwrap_or_default(),
                receipt,
            })
            .collect())
    }

    /// [`Model::details`] of one receipt.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn detail<C: ConnectionTrait>(db: &C, receipt: Self) -> ModelResult<Detail> {
        Self::details(db, receipt.tenant_id, vec![receipt])
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| ModelError::msg("the receipt was not stored"))
    }
}
