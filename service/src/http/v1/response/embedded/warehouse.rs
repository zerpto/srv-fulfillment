use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::http::problem::Problem;
use zerpto_proto::inventory::v1::{Warehouse as PeerWarehouse, WarehouseStatus};

use super::{peer_id::peer_id, time::time, Address};
use crate::{grpc::peers::Peer, http::IdKind};

/// A warehouse, from inventory.
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct Warehouse {
    pub id: String,
    pub code: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub address: Option<Address>,
    /// `active` or `archived`.
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub created_at: Option<DateTime<Utc>>,
}

impl Warehouse {
    /// # Errors
    ///
    /// `503 inventory_unavailable` for a malformed answer.
    pub fn from_peer(status: WarehouseStatus, warehouse: PeerWarehouse) -> Result<Self, Problem> {
        Ok(Self {
            id: peer_id(Peer::Inventory, IdKind::Warehouse, &warehouse.warehouse_id)?,
            code: warehouse.code,
            name: warehouse.name,
            address: warehouse
                .address
                .map(|address| Address::from_peer(Peer::Inventory, address))
                .transpose()?,
            status: match status {
                WarehouseStatus::Active => "active",
                WarehouseStatus::Archived => "archived",
                WarehouseStatus::NotFound | WarehouseStatus::Unspecified => {
                    return Err(Peer::Inventory.broken("no warehouse status"))
                }
            }
            .to_string(),
            created_at: time(warehouse.created_at),
        })
    }
}
