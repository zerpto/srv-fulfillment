use loco_rs::prelude::*;

use super::Model;
use crate::models::delivery_lines::{self, Column, Entity};

impl Model {
    /// The delivery's lines, in order.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn lines<C: ConnectionTrait>(
        &self,
        db: &C,
    ) -> ModelResult<Vec<delivery_lines::Model>> {
        Ok(Entity::find()
            .filter(Column::TenantId.eq(self.tenant_id))
            .filter(Column::DeliveryId.eq(self.id))
            .order_by_asc(Column::Position)
            .all(db)
            .await?)
    }
}
