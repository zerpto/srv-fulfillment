use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::inventory::v1::WarehouseStatus;

use super::{CheckedDelivery, CheckedLine, DeliveryError, NewDelivery};
use crate::{grpc::peers, http::IdKind};

impl NewDelivery {
    /// Checks the order, the warehouse and the lines with their owners. Calls
    /// peers, so never run it inside a database transaction. How much the
    /// lines may still send is checked when they are stored.
    ///
    /// # Errors
    ///
    /// `422` or `409` for a refused input, `503` when a peer cannot answer.
    pub async fn check(
        &self,
        ctx: &AppContext,
        tenant_id: Uuid,
    ) -> Result<CheckedDelivery, Problem> {
        let sales_order_id = IdKind::SalesOrder
            .ids()
            .parse(&self.sales_order_id)
            .ok_or(DeliveryError::UnknownSalesOrder)?;
        let order = peers::sales_order(ctx, tenant_id, sales_order_id)
            .await?
            .ok_or(DeliveryError::UnknownSalesOrder)?;
        if !order.deliverable {
            return Err(DeliveryError::OrderNotConfirmed.into());
        }
        let warehouse_id = IdKind::Warehouse
            .ids()
            .parse(&self.warehouse_id)
            .ok_or(DeliveryError::UnknownWarehouse)?;
        peers::warehouse(ctx, tenant_id, warehouse_id)
            .await?
            .filter(|(status, _)| *status == WarehouseStatus::Active)
            .ok_or(DeliveryError::UnknownWarehouse)?;
        let mut lines = Vec::with_capacity(self.lines.len());
        for line in &self.lines {
            let (id, ordered) = IdKind::SalesOrderLine
                .ids()
                .parse(&line.so_line_id)
                .and_then(|id| order.lines.get(&id).map(|ordered| (id, ordered)))
                .ok_or(DeliveryError::UnknownOrderLine)?;
            lines.push(CheckedLine {
                sales_order_line_id: id,
                item_id: ordered.item_id,
                quantity: line.quantity,
                ordered: ordered.quantity,
            });
        }
        Ok(CheckedDelivery {
            sales_order_id,
            customer_id: order.customer_id,
            warehouse_id,
            delivery_date: self.delivery_date,
            lines,
        })
    }
}
