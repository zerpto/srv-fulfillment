use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::inventory::v1::{
    stock_postings_client::StockPostingsClient, PostStockMovementsRequest, StockMovementLine,
    StockPostingOutcome, StockSourceType,
};

use super::{Peer, PeerClients};
use crate::models::posting::{Movement, PostingAnswer, Refusal, Source, StockPosting};

/// Asks inventory to apply a document's stock movements.
///
/// The same source and
/// posting always send the same request, which inventory applies at most once,
/// so a call whose answer was lost is repeated to learn it.
///
/// # Errors
///
/// `503 inventory_unavailable`, in which case whether the stock moved is
/// unknown.
pub async fn post_stock_movements(
    ctx: &AppContext,
    tenant_id: Uuid,
    source: Source,
    source_id: Uuid,
    posting: &StockPosting,
) -> Result<PostingAnswer, Problem> {
    let mut client =
        StockPostingsClient::new(PeerClients::require(ctx, Peer::Inventory)?.inventory);
    let source_type = match source {
        Source::GoodsReceipt => StockSourceType::GoodsReceipt,
        Source::Delivery => StockSourceType::Delivery,
    };
    let lines = posting
        .lines
        .iter()
        .filter_map(|line| {
            line.item_id.map(|item_id| StockMovementLine {
                item_id: item_id.to_string(),
                quantity: source.signed(&line.quantity),
                unit_cost: line.unit_cost.clone(),
            })
        })
        .collect();
    let reply = client
        .post_stock_movements(PostStockMovementsRequest {
            tenant_id: tenant_id.to_string(),
            source_type: source_type.into(),
            source_id: source_id.to_string(),
            date: posting.date.format("%Y-%m-%d").to_string(),
            warehouse_id: posting.warehouse_id.to_string(),
            lines,
        })
        .await
        .map_err(|status| Peer::Inventory.failed(&status))?
        .into_inner();
    Ok(match reply.outcome() {
        StockPostingOutcome::Posted => {
            let mut movements = Vec::with_capacity(reply.movements.len());
            for movement in reply.movements {
                movements.push(Movement {
                    item_id: Peer::Inventory.uuid(&movement.item_id)?,
                    quantity: movement.quantity,
                    unit_cost: movement.unit_cost,
                    value: movement.value,
                });
            }
            PostingAnswer::Posted(movements)
        }
        StockPostingOutcome::InsufficientStock => {
            PostingAnswer::Refused(Refusal::InsufficientStock)
        }
        StockPostingOutcome::UnknownWarehouse => PostingAnswer::Refused(Refusal::UnknownWarehouse),
        StockPostingOutcome::UnknownItem => PostingAnswer::Refused(Refusal::UnknownItem),
        StockPostingOutcome::SourceConflict => PostingAnswer::Conflict,
        StockPostingOutcome::Unspecified => {
            return Err(Peer::Inventory.broken("no posting outcome"))
        }
    })
}
