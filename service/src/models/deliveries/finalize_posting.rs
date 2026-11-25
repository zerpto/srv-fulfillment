use loco_rs::prelude::*;
use zerpto_core::events::{envelope::EventEnvelope, outbox};

use super::{DeliveryError, Model, Status};
use crate::models::posting::{Attempt, PostedEvent, Source};

impl Model {
    /// Records that inventory applied the attempt's posting: the delivery is
    /// posted and its event is put in the outbox, both or neither.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` when the delivery no longer holds this posting; the outer
    /// error is a failed query.
    pub async fn finalize_posting(
        &self,
        db: &DatabaseConnection,
        attempt: &Attempt,
        event: &PostedEvent,
    ) -> ModelResult<Result<Self, DeliveryError>> {
        let txn = db.begin().await?;
        let current = Self::lock(&txn, self.tenant_id, self.id).await?;
        if current.status == Status::Posted.as_str() {
            // A later attempt recorded it first, with its event.
            return Ok(Ok(current));
        }
        let sent = serde_json::to_value(&attempt.posting).map_err(ModelError::wrap)?;
        if current.status != Status::Posting.as_str() || current.posting_request != Some(sent) {
            return Ok(Err(DeliveryError::PostingConflict));
        }
        let mut delivery = current.into_active_model();
        delivery.status = ActiveValue::set(Status::Posted.as_str().to_string());
        delivery.posting_request = ActiveValue::set(None);
        delivery.posting_attempt = ActiveValue::set(None);
        delivery.posting_claimed_until = ActiveValue::set(None);
        let delivery = delivery.update(&txn).await?;
        let data = serde_json::to_value(event).map_err(ModelError::wrap)?;
        let source = Source::Delivery;
        outbox::Model::enqueue(
            &txn,
            source.subject(),
            &EventEnvelope::new(source.event_type(), Some(self.tenant_id.to_string()), data),
        )
        .await?;
        txn.commit().await?;
        Ok(Ok(delivery))
    }
}
