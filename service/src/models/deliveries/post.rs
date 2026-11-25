use loco_rs::app::AppContext;
use zerpto_core::http::problem::Problem;

use super::{DeliveryError, Model, Status};
use crate::{
    grpc::peers::{self, Peer},
    models::posting::{PostedEvent, PostingAnswer, Refusal, Source},
};

impl Model {
    /// Posts a draft, or finishes a delivery left in `posting`: the quantities
    /// leave the warehouse and `delivery.posted` is published. See
    /// `models::posting` for the steps. No database transaction is open while
    /// a peer is asked.
    ///
    /// # Errors
    ///
    /// `409` or `422` when refused (the delivery is a draft), `503` when a peer
    /// cannot answer (once inventory was asked, the delivery stays in
    /// `posting` and the same call finishes it).
    pub async fn post(&self, ctx: &AppContext) -> Result<Self, Problem> {
        let attempt = match Status::parse(&self.status) {
            Some(Status::Draft) => {
                let checked = self.prepare_posting(ctx).await?;
                self.begin_posting(&ctx.db, checked).await??
            }
            // The stored posting is sent as it is: the stock may have moved
            // already, so nothing is checked again.
            Some(Status::Posting) => self.claim_posting(&ctx.db).await??,
            _ => return Err(DeliveryError::NotPostable.into()),
        };
        let source = Source::Delivery;
        let answer =
            peers::post_stock_movements(ctx, self.tenant_id, source, self.id, &attempt.posting)
                .await;
        let movements = match answer {
            Ok(PostingAnswer::Posted(movements)) => movements,
            Ok(PostingAnswer::Refused(refusal)) => {
                self.revert_posting(&ctx.db, &attempt).await?;
                return Err(match refusal {
                    Refusal::InsufficientStock => DeliveryError::InsufficientStock,
                    Refusal::UnknownWarehouse => DeliveryError::UnknownWarehouse,
                    Refusal::UnknownItem => DeliveryError::UnknownItem,
                }
                .into());
            }
            Ok(PostingAnswer::Conflict) => {
                tracing::error!(
                    delivery_id = %self.id,
                    "inventory holds a different stock posting for this delivery"
                );
                self.release_posting(&ctx.db, &attempt).await?;
                return Err(DeliveryError::PostingConflict.into());
            }
            Err(problem) => {
                self.release_posting(&ctx.db, &attempt).await?;
                return Err(problem);
            }
        };
        let Some(event) = PostedEvent::new(
            self.tenant_id,
            self.id,
            &self.number,
            None,
            &attempt.posting,
            &movements,
        ) else {
            self.release_posting(&ctx.db, &attempt).await?;
            return Err(Peer::Inventory.broken("movements that fit no line"));
        };
        match self.finalize_posting(&ctx.db, &attempt, &event).await {
            Ok(posted) => Ok(posted?),
            Err(err) => {
                // So a retry need not wait for the hold to run out. If this
                // fails too, it runs out by itself.
                if let Err(release) = self.release_posting(&ctx.db, &attempt).await {
                    tracing::warn!(error = %release, "could not release a posting");
                }
                Err(err.into())
            }
        }
    }
}
