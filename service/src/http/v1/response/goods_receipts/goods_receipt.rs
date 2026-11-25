use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{GoodsReceiptDeliveryNote, GoodsReceiptEvidence, GoodsReceiptLine};
use crate::{
    http::{
        v1::response::embedded::{PurchaseOrder, Vendor, Warehouse},
        IdKind,
    },
    models::goods_receipts::{Detail, Status},
};

/// A delivery of a vendor against its purchase orders.
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct GoodsReceipt {
    pub id: String,
    pub number: String,
    /// The distinct purchase orders the lines are on.
    pub purchase_order_ids: Vec<String>,
    /// The orders themselves; only with `?include=purchase_orders`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub purchase_orders: Option<Vec<PurchaseOrder>>,
    pub vendor_id: String,
    /// Only with `?include=vendor`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub vendor: Option<Vendor>,
    pub warehouse_id: String,
    /// Only with `?include=warehouse`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub warehouse: Option<Warehouse>,
    pub received_date: NaiveDate,
    /// `draft`, `posted` or `cancelled`.
    pub status: String,
    /// `billed` while a bill that is not void covers the receipt.
    pub billing_status: String,
    pub bill_id: Option<String>,
    pub lines: Vec<GoodsReceiptLine>,
    /// Always `null` while files are off.
    pub delivery_note: Option<GoodsReceiptDeliveryNote>,
    pub evidences: Vec<GoodsReceiptEvidence>,
    /// Set once accounting has booked the receipt.
    pub journal_entry_id: Option<String>,
    pub created_at: DateTime<Utc>,
}

impl GoodsReceipt {
    /// The receipt without the objects `?include=` embeds. Files are off, so
    /// it has no delivery note and no evidence.
    #[must_use]
    pub fn new(detail: &Detail) -> Self {
        let receipt = &detail.receipt;
        let mut purchase_order_ids: Vec<String> = Vec::new();
        for line in &detail.lines {
            let id = IdKind::PurchaseOrder.ids().encode(&line.purchase_order_id);
            if !purchase_order_ids.contains(&id) {
                purchase_order_ids.push(id);
            }
        }
        Self {
            id: IdKind::GoodsReceipt.ids().encode(&receipt.id),
            number: receipt.number.clone(),
            purchase_order_ids,
            purchase_orders: None,
            vendor_id: IdKind::Vendor.ids().encode(&receipt.vendor_id),
            vendor: None,
            warehouse_id: IdKind::Warehouse.ids().encode(&receipt.warehouse_id),
            warehouse: None,
            received_date: receipt.received_date,
            status: Status::parse(&receipt.status)
                .map_or(receipt.status.as_str(), |status| status.api())
                .to_string(),
            // TODO(invoicing): bills are invoicing's and cannot be asked for
            // yet, so every receipt reads unbilled.
            billing_status: "unbilled".to_string(),
            bill_id: None,
            lines: detail.lines.iter().map(Into::into).collect(),
            delivery_note: None,
            evidences: Vec::new(),
            // TODO(accounting): accounting books the journal from the event
            // and cannot be asked for it yet.
            journal_entry_id: None,
            created_at: receipt.created_at.with_timezone(&Utc),
        }
    }
}
