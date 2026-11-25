use loco_rs::prelude::*;

use super::{CheckedPosting, DeliveryError, Model, Status};
use crate::models::posting::{lock_tenant, Attempt};

impl Model {
    /// Moves a checked draft to `posting` and stores what inventory will be
    /// asked. From here its quantities count as delivered.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why it was refused; the outer error is a failed
    /// query.
    pub async fn begin_posting(
        &self,
        db: &DatabaseConnection,
        checked: CheckedPosting,
    ) -> ModelResult<Result<Attempt, DeliveryError>> {
        let txn = db.begin().await?;
        lock_tenant(&txn, self.tenant_id).await?;
        let current = Self::lock(&txn, self.tenant_id, self.id).await?;
        match Status::parse(&current.status) {
            Some(Status::Draft) => {}
            Some(Status::Posting) => return Ok(Err(DeliveryError::PostingInProgress)),
            _ => return Ok(Err(DeliveryError::NotPostable)),
        }
        if current.updated_at != checked.updated_at {
            return Ok(Err(DeliveryError::Changed));
        }
        if Self::over_delivery(&txn, self.tenant_id, &checked.asked, Some(self.id)).await? {
            return Ok(Err(DeliveryError::OverDelivery));
        }
        let attempt = Attempt::new(checked.posting);
        let request = serde_json::to_value(&attempt.posting).map_err(ModelError::wrap)?;
        let mut delivery = current.into_active_model();
        delivery.status = ActiveValue::set(Status::Posting.as_str().to_string());
        delivery.posting_request = ActiveValue::set(Some(request));
        delivery.posting_attempt = ActiveValue::set(Some(attempt.token));
        delivery.posting_claimed_until = ActiveValue::set(Some(Attempt::expiry()));
        delivery.update(&txn).await?;
        txn.commit().await?;
        Ok(Ok(attempt))
    }
}
