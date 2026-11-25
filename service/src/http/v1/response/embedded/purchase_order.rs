use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::{
    inventory::v1::Item as PeerItem,
    order::v1::{PurchaseOrder as PeerOrder, PurchaseOrderStatus},
};

use super::{peer_id::peer_id, time::time, PurchaseOrderLine};
use crate::{grpc::peers::Peer, http::IdKind};

/// A purchase order with its lines and totals, from order.
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct PurchaseOrder {
    pub id: String,
    pub number: String,
    pub vendor_id: String,
    pub status: String,
    pub order_date: String,
    pub expected_date: Option<String>,
    pub currency: String,
    pub notes: Option<String>,
    pub lines: Vec<PurchaseOrderLine>,
    pub subtotal: String,
    pub tax_total: String,
    pub total: String,
    pub down_payment_paid: String,
    pub down_payment_balance: String,
    pub approval_id: Option<String>,
    pub rfq_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub updated_at: Option<DateTime<Utc>>,
}

impl PurchaseOrder {
    /// The order, with the items of its lines that `items` has.
    ///
    /// # Errors
    ///
    /// `503` for a malformed answer.
    pub fn from_peer(order: PeerOrder, items: &HashMap<Uuid, PeerItem>) -> Result<Self, Problem> {
        let status = match order.status() {
            PurchaseOrderStatus::Draft => "draft",
            PurchaseOrderStatus::PendingApproval => "pending_approval",
            PurchaseOrderStatus::Approved => "approved",
            PurchaseOrderStatus::PartiallyReceived => "partially_received",
            PurchaseOrderStatus::Received => "received",
            PurchaseOrderStatus::Closed => "closed",
            PurchaseOrderStatus::Cancelled => "cancelled",
            PurchaseOrderStatus::Unspecified => {
                return Err(Peer::Order.broken("no purchase order status"))
            }
        };
        let id = |kind: IdKind, id: &str| peer_id(Peer::Order, kind, id);
        Ok(Self {
            id: id(IdKind::PurchaseOrder, &order.purchase_order_id)?,
            vendor_id: id(IdKind::Vendor, &order.vendor_id)?,
            status: status.to_string(),
            approval_id: order
                .approval_id
                .as_deref()
                .map(|v| id(IdKind::Approval, v))
                .transpose()?,
            rfq_id: order
                .rfq_id
                .as_deref()
                .map(|v| id(IdKind::Rfq, v))
                .transpose()?,
            number: order.number,
            order_date: order.order_date,
            expected_date: order.expected_date,
            currency: order.currency,
            notes: order.notes,
            lines: order
                .lines
                .into_iter()
                .map(|line| PurchaseOrderLine::from_peer(line, items))
                .collect::<Result<_, _>>()?,
            subtotal: order.subtotal,
            tax_total: order.tax_total,
            total: order.total,
            down_payment_paid: order.down_payment_paid,
            down_payment_balance: order.down_payment_balance,
            created_at: time(order.created_at),
            updated_at: time(order.updated_at),
        })
    }
}
