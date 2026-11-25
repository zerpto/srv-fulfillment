use std::collections::HashMap;

use loco_rs::prelude::*;

use super::{Detail, Model};
use crate::models::delivery_lines::{self, Column, Entity};

impl Model {
    /// Loads the lines of each of the tenant's deliveries, in the order given.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn details<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        deliveries: Vec<Self>,
    ) -> ModelResult<Vec<Detail>> {
        if deliveries.is_empty() {
            return Ok(Vec::new());
        }
        let ids: Vec<Uuid> = deliveries.iter().map(|d| d.id).collect();
        let mut stored: HashMap<Uuid, Vec<delivery_lines::Model>> = HashMap::new();
        for line in Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::DeliveryId.is_in(ids))
            .order_by_asc(Column::Position)
            .all(db)
            .await?
        {
            stored.entry(line.delivery_id).or_default().push(line);
        }
        Ok(deliveries
            .into_iter()
            .map(|delivery| Detail {
                lines: stored.remove(&delivery.id).unwrap_or_default(),
                delivery,
            })
            .collect())
    }

    /// [`Model::details`] of one delivery.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn detail<C: ConnectionTrait>(db: &C, delivery: Self) -> ModelResult<Detail> {
        Self::details(db, delivery.tenant_id, vec![delivery])
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| ModelError::msg("the delivery was not stored"))
    }
}
