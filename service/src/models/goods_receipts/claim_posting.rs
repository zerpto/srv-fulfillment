use loco_rs::prelude::*;

use super::{Model, ReceiptError, Status};
use crate::models::posting::{Attempt, StockPosting};

impl Model {
    /// Takes up a receipt left in `posting`, to send its stored posting again.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` when the receipt is no longer in `posting` or another
    /// request holds it; the outer error is a failed query.
    pub async fn claim_posting(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Result<Attempt, ReceiptError>> {
        let txn = db.begin().await?;
        let current = Self::lock(&txn, self.tenant_id, self.id).await?;
        if current.status != Status::Posting.as_str() {
            return Ok(Err(ReceiptError::NotDraft));
        }
        if Attempt::is_held(current.posting_claimed_until) {
            return Ok(Err(ReceiptError::PostingInProgress));
        }
        let posting: StockPosting = current
            .posting_request
            .clone()
            .ok_or_else(|| ModelError::msg("a posting receipt has no stored request"))
            .and_then(|value| serde_json::from_value(value).map_err(ModelError::wrap))?;
        let attempt = Attempt::new(posting);
        let mut receipt = current.into_active_model();
        receipt.posting_attempt = ActiveValue::set(Some(attempt.token));
        receipt.posting_claimed_until = ActiveValue::set(Some(Attempt::expiry()));
        receipt.update(&txn).await?;
        txn.commit().await?;
        Ok(Ok(attempt))
    }
}
