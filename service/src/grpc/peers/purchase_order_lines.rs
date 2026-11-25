use std::collections::HashMap;

use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::order::v1::{
    purchase_orders_client::PurchaseOrdersClient, BatchGetPurchaseOrderLinesRequest,
    PurchaseOrderStatus,
};

use super::{Peer, PeerClients, PeerOrderLine};

/// The tenant's purchase order lines among `line_ids` (no duplicates, at most
/// 500), from order. An id the tenant does not have is left out.
///
/// # Errors
///
/// `503 order_unavailable`.
pub async fn purchase_order_lines(
    ctx: &AppContext,
    tenant_id: Uuid,
    line_ids: &[Uuid],
) -> Result<HashMap<Uuid, PeerOrderLine>, Problem> {
    let mut found = HashMap::new();
    if line_ids.is_empty() {
        return Ok(found);
    }
    let mut client = PurchaseOrdersClient::new(PeerClients::require(ctx, Peer::Order)?.order);
    let reply = client
        .batch_get_purchase_order_lines(BatchGetPurchaseOrderLinesRequest {
            tenant_id: tenant_id.to_string(),
            line_ids: line_ids.iter().map(Uuid::to_string).collect(),
        })
        .await
        .map_err(|status| Peer::Order.failed(&status))?
        .into_inner();
    for line in reply.lines {
        let receivable = match line.status() {
            PurchaseOrderStatus::Unspecified => {
                return Err(Peer::Order.broken("no purchase order status"))
            }
            PurchaseOrderStatus::Approved | PurchaseOrderStatus::PartiallyReceived => true,
            _ => false,
        };
        found.insert(
            Peer::Order.uuid(&line.line_id)?,
            PeerOrderLine {
                purchase_order_id: Peer::Order.uuid(&line.purchase_order_id)?,
                receivable,
                vendor_id: Peer::Order.uuid(&line.vendor_id)?,
                item_id: line
                    .item_id
                    .as_deref()
                    .map(|id| Peer::Order.uuid(id))
                    .transpose()?,
                quantity: Peer::Order.decimal(&line.quantity)?,
                line_subtotal: Peer::Order.decimal(&line.line_subtotal)?,
                currency: line.currency,
            },
        );
    }
    Ok(found)
}
