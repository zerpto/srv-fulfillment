use std::collections::BTreeSet;

use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::inventory::v1::WarehouseStatus;

use super::{CheckedLine, CheckedReceipt, NewReceipt, ReceiptError};
use crate::{grpc::peers, http::IdKind};

impl NewReceipt {
    /// Checks the vendor, the warehouse and the lines with their owners: every
    /// line must be on an order of the vendor that can take deliveries. Calls
    /// peers, so never run it inside a database transaction. How much the
    /// lines may still receive is checked when they are stored.
    ///
    /// # Errors
    ///
    /// `422` or `409` for a refused input, `503` when a peer cannot answer.
    pub async fn check(
        &self,
        ctx: &AppContext,
        tenant_id: Uuid,
    ) -> Result<CheckedReceipt, Problem> {
        let vendor_id = IdKind::Vendor
            .ids()
            .parse(&self.vendor_id)
            .ok_or(ReceiptError::UnknownVendor)?;
        peers::vendor(ctx, tenant_id, vendor_id)
            .await?
            .ok_or(ReceiptError::UnknownVendor)?;
        let warehouse_id = IdKind::Warehouse
            .ids()
            .parse(&self.warehouse_id)
            .ok_or(ReceiptError::UnknownWarehouse)?;
        peers::warehouse(ctx, tenant_id, warehouse_id)
            .await?
            .filter(|(status, _)| *status == WarehouseStatus::Active)
            .ok_or(ReceiptError::UnknownWarehouse)?;

        let line_ids: Vec<Uuid> = self
            .lines
            .iter()
            .map(|line| IdKind::PurchaseOrderLine.ids().parse(&line.po_line_id))
            .collect::<Option<_>>()
            .ok_or(ReceiptError::UnknownPoLine)?;
        let asked: Vec<Uuid> = line_ids
            .iter()
            .copied()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let found = peers::purchase_order_lines(ctx, tenant_id, &asked).await?;
        let mut lines = Vec::with_capacity(self.lines.len());
        let mut receivable = true;
        for (line, id) in self.lines.iter().zip(line_ids) {
            let ordered = found
                .get(&id)
                .filter(|ordered| ordered.vendor_id == vendor_id)
                .ok_or(ReceiptError::UnknownPoLine)?;
            receivable &= ordered.receivable;
            lines.push(CheckedLine {
                purchase_order_id: ordered.purchase_order_id,
                purchase_order_line_id: id,
                item_id: ordered.item_id,
                quantity: line.quantity,
                ordered: ordered.quantity,
            });
        }
        if !receivable {
            return Err(ReceiptError::OrderNotReceivable.into());
        }
        Ok(CheckedReceipt {
            vendor_id,
            warehouse_id,
            received_date: self.received_date,
            lines,
        })
    }
}
