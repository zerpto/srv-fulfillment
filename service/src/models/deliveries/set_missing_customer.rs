use loco_rs::prelude::*;
use sea_orm::sea_query::Expr;

use super::{Column, Entity, Model};

impl Model {
    /// Stores the customer on the tenant's deliveries of one sales order that
    /// have none; the others and `updated_at` are left as they are. Returns how
    /// many were filled.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn set_missing_customer(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        sales_order_id: Uuid,
        customer_id: Uuid,
    ) -> ModelResult<u64> {
        let filled = Entity::update_many()
            .col_expr(Column::CustomerId, Expr::value(customer_id))
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::SalesOrderId.eq(sales_order_id))
            .filter(Column::CustomerId.is_null())
            .exec(db)
            .await?;
        Ok(filled.rows_affected)
    }
}
