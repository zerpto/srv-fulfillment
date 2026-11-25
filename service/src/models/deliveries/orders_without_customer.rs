use loco_rs::prelude::*;
use sea_orm::QuerySelect;

use super::{Column, Entity, Model};

impl Model {
    /// Every `(tenant_id, sales_order_id)` with a delivery that has no customer
    /// stored, one tenant after the other. It reads across tenants: only for
    /// the backfill task.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn orders_without_customer(
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<(Uuid, Uuid)>> {
        Ok(Entity::find()
            .select_only()
            .column(Column::TenantId)
            .column(Column::SalesOrderId)
            .filter(Column::CustomerId.is_null())
            .distinct()
            .order_by_asc(Column::TenantId)
            .order_by_asc(Column::SalesOrderId)
            .into_tuple::<(Uuid, Uuid)>()
            .all(db)
            .await?)
    }
}
