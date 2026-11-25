use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::inventory::v1::{
    warehouses_client::WarehousesClient, GetWarehouseRequest, Warehouse, WarehouseStatus,
};

use super::{Peer, PeerClients};

/// The tenant's warehouse and whether it can take new documents, from
/// inventory; `None` when the tenant has none with this id. Never
/// `Unspecified` or `NotFound`.
///
/// # Errors
///
/// `503 inventory_unavailable`.
pub async fn warehouse(
    ctx: &AppContext,
    tenant_id: Uuid,
    warehouse_id: Uuid,
) -> Result<Option<(WarehouseStatus, Warehouse)>, Problem> {
    let mut client = WarehousesClient::new(PeerClients::require(ctx, Peer::Inventory)?.inventory);
    let reply = client
        .get_warehouse(GetWarehouseRequest {
            tenant_id: tenant_id.to_string(),
            warehouse_id: warehouse_id.to_string(),
        })
        .await
        .map_err(|status| Peer::Inventory.failed(&status))?
        .into_inner();
    match reply.status() {
        WarehouseStatus::Unspecified => Err(Peer::Inventory.broken("no warehouse status")),
        WarehouseStatus::NotFound => Ok(None),
        status => reply
            .warehouse
            .map(|warehouse| Some((status, warehouse)))
            .ok_or_else(|| Peer::Inventory.broken("no warehouse")),
    }
}
