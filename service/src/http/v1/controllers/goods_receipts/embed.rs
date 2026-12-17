use std::collections::{BTreeSet, HashMap};

use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;

use super::include::Include;
use crate::{
    grpc::peers::{self, Peer},
    http::v1::response::{
        embedded::{PurchaseOrder, Vendor, Warehouse},
        goods_receipts::GoodsReceipt,
    },
    models::goods_receipts::Detail,
};

/// Fills in the objects `include` asks for, from the services that own them.
/// A record its owner no longer has is left out.
///
/// # Errors
///
/// `503` when a peer cannot answer.
pub(super) async fn embed(
    ctx: &AppContext,
    detail: &Detail,
    receipt: &mut GoodsReceipt,
    include: Include,
) -> Result<(), Problem> {
    let tenant_id = detail.receipt.tenant_id;
    if include.vendor {
        if let Some((status, vendor)) =
            peers::vendor(ctx, tenant_id, detail.receipt.vendor_id).await?
        {
            receipt.vendor = Some(Vendor::from_peer(status, vendor)?);
        }
    }
    if include.warehouse {
        if let Some((status, warehouse)) =
            peers::warehouse(ctx, tenant_id, detail.receipt.warehouse_id).await?
        {
            receipt.warehouse = Some(Warehouse::from_peer(status, warehouse)?);
        }
    }
    if include.purchase_orders {
        let mut order_ids = Vec::new();
        for line in &detail.lines {
            if !order_ids.contains(&line.purchase_order_id) {
                order_ids.push(line.purchase_order_id);
            }
        }
        let mut found = peers::purchase_orders(ctx, tenant_id, &order_ids).await?;
        // The items of every line, asked for once.
        let items = if include.items {
            let mut item_ids = BTreeSet::new();
            for line in found.values().flat_map(|order| &order.lines) {
                if let Some(id) = &line.item_id {
                    item_ids.insert(Peer::Order.uuid(id)?);
                }
            }
            let item_ids: Vec<Uuid> = item_ids.into_iter().collect();
            peers::items(ctx, tenant_id, &item_ids).await?
        } else {
            HashMap::default()
        };
        receipt.purchase_orders = Some(
            order_ids
                .iter()
                .filter_map(|id| found.remove(id))
                .map(|order| PurchaseOrder::from_peer(order, &items))
                .collect::<Result<_, _>>()?,
        );
    }
    Ok(())
}
