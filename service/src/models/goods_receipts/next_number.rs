use chrono::NaiveDate;
use loco_rs::prelude::*;

use super::{Column, Entity, Model};

impl Model {
    /// The next number in the tenant's sequence for the year of `date`:
    /// `GR-2026-00021`. Run it in a transaction holding the tenant's lock.
    pub(super) async fn next_number<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        date: NaiveDate,
    ) -> Result<String, DbErr> {
        let prefix = format!("GR-{}-", date.format("%Y"));
        let last = Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Number.starts_with(&prefix))
            .order_by_desc(Column::Number)
            .one(db)
            .await?
            .and_then(|r| r.number[prefix.len()..].parse::<u64>().ok())
            .unwrap_or(0);
        Ok(format!("{prefix}{:05}", last + 1))
    }
}
