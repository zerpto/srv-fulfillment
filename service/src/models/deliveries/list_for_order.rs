use loco_rs::prelude::*;

use super::{Column, Entity, Model, Status};

impl Model {
    /// The tenant's deliveries of one sales order, oldest `delivery_date`
    /// first, then by number. Without `only` they are the posted ones; with it,
    /// those of the order among these ids, whatever their status.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn list_for_order<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        sales_order_id: Uuid,
        only: Option<Vec<Uuid>>,
    ) -> ModelResult<Vec<Self>> {
        let select = Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::SalesOrderId.eq(sales_order_id));
        let select = match only {
            Some(ids) => select.filter(Column::Id.is_in(ids)),
            None => select.filter(Column::Status.eq(Status::Posted.as_str())),
        };
        Ok(select
            .order_by_asc(Column::DeliveryDate)
            .order_by_asc(Column::Number)
            .all(db)
            .await?)
    }
}
