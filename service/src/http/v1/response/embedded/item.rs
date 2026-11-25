use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::http::problem::Problem;
use zerpto_proto::inventory::v1::{Item as PeerItem, ItemStatus, ItemType};

use super::{peer_id::peer_id, time::time, ItemUnit, Money};
use crate::{grpc::peers::Peer, http::IdKind};

/// An item, from inventory.
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct Item {
    pub id: String,
    pub sku: String,
    pub name: String,
    pub description: Option<String>,
    /// `goods` or `service`.
    #[serde(rename = "type")]
    #[ts(rename = "type")]
    pub item_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub unit: Option<String>,
    pub units: Vec<ItemUnit>,
    pub is_stocked: bool,
    pub default_warehouse_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub sales_price: Option<Money>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub purchase_price: Option<Money>,
    pub sales_account_id: Option<String>,
    pub purchase_account_id: Option<String>,
    pub tax_rate_id: Option<String>,
    /// `active` or `archived`.
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub updated_at: Option<DateTime<Utc>>,
}

impl Item {
    /// # Errors
    ///
    /// `503 inventory_unavailable` for a malformed answer.
    pub fn from_peer(item: PeerItem) -> Result<Self, Problem> {
        let id = |kind: IdKind, id: Option<&String>| {
            id.map(|id| peer_id(Peer::Inventory, kind, id)).transpose()
        };
        let item_type = match item.item_type() {
            ItemType::Goods => "goods",
            ItemType::Service => "service",
            ItemType::Unspecified => return Err(Peer::Inventory.broken("no item type")),
        };
        let status = match item.status() {
            ItemStatus::Active => "active",
            ItemStatus::Archived => "archived",
            ItemStatus::Unspecified => return Err(Peer::Inventory.broken("no item status")),
        };
        Ok(Self {
            id: peer_id(Peer::Inventory, IdKind::Item, &item.item_id)?,
            item_type: item_type.to_string(),
            status: status.to_string(),
            default_warehouse_id: id(IdKind::Warehouse, item.default_warehouse_id.as_ref())?,
            sales_account_id: id(IdKind::Account, item.sales_account_id.as_ref())?,
            purchase_account_id: id(IdKind::Account, item.purchase_account_id.as_ref())?,
            tax_rate_id: id(IdKind::TaxRate, item.tax_rate_id.as_ref())?,
            sku: item.sku,
            name: item.name,
            description: item.description,
            unit: item.unit,
            units: item.units.into_iter().map(Into::into).collect(),
            is_stocked: item.is_stocked,
            sales_price: item.sales_price.map(Into::into),
            purchase_price: item.purchase_price.map(Into::into),
            created_at: time(item.created_at),
            updated_at: time(item.updated_at),
        })
    }
}
