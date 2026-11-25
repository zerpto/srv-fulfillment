use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::{inventory::v1::Item as PeerItem, order::v1::PurchaseOrderLine as PeerLine};

use super::{peer_id::peer_id, Item};
use crate::{grpc::peers::Peer, http::IdKind};

/// A line of a purchase order, from order.
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct PurchaseOrderLine {
    pub id: String,
    pub item_id: Option<String>,
    /// Only bill lines have one.
    pub receipt_line_id: Option<String>,
    pub description: String,
    pub quantity: String,
    pub unit_price: String,
    pub tax_rate_id: Option<String>,
    pub account_id: String,
    pub line_subtotal: String,
    pub line_tax: String,
    pub line_total: String,
    /// As order has been told; it can lag behind a receipt just posted.
    pub received_quantity: String,
    pub billed_quantity: String,
    /// Only with `?include=purchase_orders.items`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub item: Option<Item>,
}

impl PurchaseOrderLine {
    /// The line, with its item when `items` has it.
    ///
    /// # Errors
    ///
    /// `503` for a malformed answer.
    pub fn from_peer(line: PeerLine, items: &HashMap<Uuid, PeerItem>) -> Result<Self, Problem> {
        let item_uuid = line
            .item_id
            .as_deref()
            .map(|id| Peer::Order.uuid(id))
            .transpose()?;
        Ok(Self {
            id: peer_id(Peer::Order, IdKind::PurchaseOrderLine, &line.line_id)?,
            item_id: item_uuid.map(|id| IdKind::Item.ids().encode(&id)),
            receipt_line_id: None,
            tax_rate_id: line
                .tax_rate_id
                .map(|id| peer_id(Peer::Order, IdKind::TaxRate, &id))
                .transpose()?,
            account_id: peer_id(Peer::Order, IdKind::Account, &line.account_id)?,
            description: line.description,
            quantity: line.quantity,
            unit_price: line.unit_price,
            line_subtotal: line.line_subtotal,
            line_tax: line.line_tax,
            line_total: line.line_total,
            received_quantity: line.received_quantity,
            billed_quantity: line.billed_quantity,
            item: item_uuid
                .and_then(|id| items.get(&id))
                .map(|item| Item::from_peer(item.clone()))
                .transpose()?,
        })
    }
}
