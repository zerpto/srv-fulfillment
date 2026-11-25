use loco_rs::prelude::*;

use super::{Model, Status};
use crate::models::posting::Attempt;

impl Model {
    /// Returns a receipt inventory refused to draft. Does nothing when
    /// another attempt has taken the receipt up since.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn revert_posting(
        &self,
        db: &DatabaseConnection,
        attempt: &Attempt,
    ) -> ModelResult<()> {
        let txn = db.begin().await?;
        let current = Self::lock(&txn, self.tenant_id, self.id).await?;
        if current.status != Status::Posting.as_str()
            || current.posting_attempt != Some(attempt.token)
        {
            return Ok(());
        }
        let mut receipt = current.into_active_model();
        receipt.status = ActiveValue::set(Status::Draft.as_str().to_string());
        receipt.posting_request = ActiveValue::set(None);
        receipt.posting_attempt = ActiveValue::set(None);
        receipt.posting_claimed_until = ActiveValue::set(None);
        receipt.update(&txn).await?;
        txn.commit().await?;
        Ok(())
    }
}
