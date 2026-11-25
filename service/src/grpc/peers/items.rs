use std::collections::HashMap;

use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::inventory::v1::{items_client::ItemsClient, BatchGetItemsRequest, Item};

use super::{Peer, PeerClients};

/// The tenant's items among `item_ids` (no duplicates), from inventory. An id
/// the tenant does not have is left out. Nothing is asked for an empty list.
///
/// # Errors
///
/// `503 inventory_unavailable`.
pub async fn items(
    ctx: &AppContext,
    tenant_id: Uuid,
    item_ids: &[Uuid],
) -> Result<HashMap<Uuid, Item>, Problem> {
    // The most ids the contract takes in one call.
    const BATCH: usize = 500;

    let mut found = HashMap::new();
    if item_ids.is_empty() {
        return Ok(found);
    }
    let mut client = ItemsClient::new(PeerClients::require(ctx, Peer::Inventory)?.inventory);
    for batch in item_ids.chunks(BATCH) {
        let reply = client
            .batch_get_items(BatchGetItemsRequest {
                tenant_id: tenant_id.to_string(),
                item_ids: batch.iter().map(Uuid::to_string).collect(),
            })
            .await
            .map_err(|status| Peer::Inventory.failed(&status))?
            .into_inner();
        for item in reply.items {
            found.insert(Peer::Inventory.uuid(&item.item_id)?, item);
        }
    }
    Ok(found)
}
