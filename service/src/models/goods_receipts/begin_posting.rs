use loco_rs::prelude::*;

use super::{CheckedPosting, Model, ReceiptError, Status};
use crate::models::posting::{lock_tenant, Attempt};

impl Model {
    /// Moves a checked draft to `posting` and stores what inventory will be
    /// asked. From here its quantities count as received.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why it was refused; the outer error is a failed
    /// query.
    pub async fn begin_posting(
        &self,
        db: &DatabaseConnection,
        checked: CheckedPosting,
    ) -> ModelResult<Result<Attempt, ReceiptError>> {
        let txn = db.begin().await?;
        lock_tenant(&txn, self.tenant_id).await?;
        let current = Self::lock(&txn, self.tenant_id, self.id).await?;
        match Status::parse(&current.status) {
            Some(Status::Draft) => {}
            Some(Status::Posting) => return Ok(Err(ReceiptError::PostingInProgress)),
            _ => return Ok(Err(ReceiptError::NotDraft)),
        }
        if current.updated_at != checked.updated_at {
            return Ok(Err(ReceiptError::Changed));
        }
        if Self::over_receipt(&txn, self.tenant_id, &checked.asked, Some(self.id)).await? {
            return Ok(Err(ReceiptError::OverReceipt));
        }
        let attempt = Attempt::new(checked.posting);
        let request = serde_json::to_value(&attempt.posting).map_err(ModelError::wrap)?;
        let mut receipt = current.into_active_model();
        receipt.status = ActiveValue::set(Status::Posting.as_str().to_string());
        receipt.posting_request = ActiveValue::set(Some(request));
        receipt.posting_attempt = ActiveValue::set(Some(attempt.token));
        receipt.posting_claimed_until = ActiveValue::set(Some(Attempt::expiry()));
        receipt.update(&txn).await?;
        txn.commit().await?;
        Ok(Ok(attempt))
    }
}
