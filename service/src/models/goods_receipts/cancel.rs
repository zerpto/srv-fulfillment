use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::sea_query::Expr;

use super::{Column, Entity, Model, ReceiptError, Status};

impl Model {
    /// Drops a draft: nothing moves and nothing is booked. A receipt being
    /// posted is not a draft.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why it was refused; the outer error is a failed
    /// query.
    pub async fn cancel(&self, db: &DatabaseConnection) -> ModelResult<Result<Self, ReceiptError>> {
        let cancelled = Entity::update_many()
            .col_expr(Column::Status, Expr::value(Status::Cancelled.as_str()))
            .col_expr(Column::UpdatedAt, Expr::value(Utc::now().fixed_offset()))
            .filter(Column::TenantId.eq(self.tenant_id))
            .filter(Column::Id.eq(self.id))
            .filter(Column::Status.eq(Status::Draft.as_str()))
            .exec(db)
            .await?;
        if cancelled.rows_affected != 1 {
            return Ok(Err(ReceiptError::NotCancellable));
        }
        let receipt = Self::find_for_tenant(db, self.tenant_id, self.id)
            .await?
            .ok_or(ModelError::EntityNotFound)?;
        Ok(Ok(receipt))
    }
}
