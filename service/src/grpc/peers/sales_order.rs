use std::collections::HashMap;

use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::order::v1::{
    sales_orders_client::SalesOrdersClient, GetSalesOrderRequest, SalesOrderStatus,
};

use super::{Peer, PeerClients, PeerSalesLine, PeerSalesOrder};

/// The tenant's sales order, from order; `None` when the tenant has none with
/// this id.
///
/// # Errors
///
/// `503 order_unavailable`.
pub async fn sales_order(
    ctx: &AppContext,
    tenant_id: Uuid,
    sales_order_id: Uuid,
) -> Result<Option<PeerSalesOrder>, Problem> {
    let mut client = SalesOrdersClient::new(PeerClients::require(ctx, Peer::Order)?.order);
    let reply = client
        .get_sales_order(GetSalesOrderRequest {
            tenant_id: tenant_id.to_string(),
            sales_order_id: sales_order_id.to_string(),
        })
        .await
        .map_err(|status| Peer::Order.failed(&status))?
        .into_inner();
    let Some(order) = reply.sales_order else {
        return Ok(None);
    };
    let deliverable = match order.status() {
        SalesOrderStatus::Unspecified => return Err(Peer::Order.broken("no sales order status")),
        SalesOrderStatus::Confirmed | SalesOrderStatus::PartiallyDelivered => true,
        _ => false,
    };
    let customer_id = Some(order.customer_id.as_str())
        .filter(|id| !id.is_empty())
        .map(|id| Peer::Order.uuid(id))
        .transpose()?;
    let mut lines = HashMap::new();
    for line in order.lines {
        lines.insert(
            Peer::Order.uuid(&line.line_id)?,
            PeerSalesLine {
                item_id: line
                    .item_id
                    .as_deref()
                    .map(|id| Peer::Order.uuid(id))
                    .transpose()?,
                quantity: Peer::Order.decimal(&line.quantity)?,
            },
        );
    }
    Ok(Some(PeerSalesOrder {
        deliverable,
        customer_id,
        lines,
    }))
}
