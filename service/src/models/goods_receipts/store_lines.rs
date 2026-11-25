use loco_rs::prelude::*;

use super::{CheckedLine, Model};
use crate::models::goods_receipt_lines::ActiveModel as Line;

impl Model {
    pub(super) async fn store_lines<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        receipt_id: Uuid,
        lines: &[CheckedLine],
    ) -> Result<(), DbErr> {
        for (position, line) in (1_i64..).zip(lines) {
            Line {
                tenant_id: ActiveValue::set(tenant_id),
                goods_receipt_id: ActiveValue::set(receipt_id),
                position: ActiveValue::set(position),
                purchase_order_id: ActiveValue::set(line.purchase_order_id),
                purchase_order_line_id: ActiveValue::set(line.purchase_order_line_id),
                item_id: ActiveValue::set(line.item_id),
                quantity: ActiveValue::set(line.quantity),
                ..Default::default()
            }
            .insert(db)
            .await?;
        }
        Ok(())
    }
}
