use loco_rs::prelude::*;

use super::{ActiveModel, CheckedDelivery, DeliveryError, Model, Status};
use crate::models::{delivery_lines, posting::lock_tenant};

impl Model {
    /// Records goods to send against an order, as a draft.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why it was refused; the outer error is a failed
    /// query.
    pub async fn create(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        delivery: &CheckedDelivery,
    ) -> ModelResult<Result<Self, DeliveryError>> {
        let txn = db.begin().await?;
        lock_tenant(&txn, tenant_id).await?;
        let asked: Vec<_> = delivery
            .lines
            .iter()
            .map(|l| (l.sales_order_line_id, l.quantity, l.ordered))
            .collect();
        if Self::over_delivery(&txn, tenant_id, &asked, None).await? {
            return Ok(Err(DeliveryError::OverDelivery));
        }
        let number = Self::next_number(&txn, tenant_id, delivery.delivery_date).await?;
        let created = ActiveModel {
            tenant_id: ActiveValue::set(tenant_id),
            sales_order_id: ActiveValue::set(delivery.sales_order_id),
            customer_id: ActiveValue::set(delivery.customer_id),
            warehouse_id: ActiveValue::set(delivery.warehouse_id),
            number: ActiveValue::set(number),
            status: ActiveValue::set(Status::Draft.as_str().to_string()),
            delivery_date: ActiveValue::set(delivery.delivery_date),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
        for (position, line) in (1_i64..).zip(&delivery.lines) {
            delivery_lines::ActiveModel {
                tenant_id: ActiveValue::set(tenant_id),
                delivery_id: ActiveValue::set(created.id),
                position: ActiveValue::set(position),
                sales_order_line_id: ActiveValue::set(line.sales_order_line_id),
                item_id: ActiveValue::set(line.item_id),
                quantity: ActiveValue::set(line.quantity),
                ..Default::default()
            }
            .insert(&txn)
            .await?;
        }
        txn.commit().await?;
        Ok(Ok(created))
    }
}
