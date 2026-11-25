use loco_rs::prelude::*;
use sea_orm::sea_query::Expr;

use super::{Column, Entity, Model};
use crate::models::posting::Attempt;

impl Model {
    /// Gives up the attempt's hold, leaving the delivery in `posting`, so an
    /// identical confirm can be made at once.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn release_posting(
        &self,
        db: &DatabaseConnection,
        attempt: &Attempt,
    ) -> ModelResult<()> {
        Entity::update_many()
            .col_expr(
                Column::PostingClaimedUntil,
                Expr::value(Option::<chrono::DateTime<chrono::FixedOffset>>::None),
            )
            .filter(Column::TenantId.eq(self.tenant_id))
            .filter(Column::Id.eq(self.id))
            .filter(Column::PostingAttempt.eq(attempt.token))
            .exec(db)
            .await?;
        Ok(())
    }
}
