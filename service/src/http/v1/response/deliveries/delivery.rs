use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::DeliveryLine;
use crate::{
    http::IdKind,
    models::deliveries::{Detail, Status},
};

/// Goods sent against a sales order.
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct Delivery {
    pub id: String,
    pub number: String,
    pub sales_order_id: String,
    pub warehouse_id: String,
    pub delivery_date: NaiveDate,
    /// `draft` or `posted`.
    pub status: String,
    pub lines: Vec<DeliveryLine>,
    /// Set once accounting has booked the delivery.
    pub journal_entry_id: Option<String>,
    pub created_at: DateTime<Utc>,
}

impl From<Detail> for Delivery {
    fn from(detail: Detail) -> Self {
        let delivery = detail.delivery;
        Self {
            id: IdKind::Delivery.ids().encode(&delivery.id),
            number: delivery.number,
            sales_order_id: IdKind::SalesOrder.ids().encode(&delivery.sales_order_id),
            warehouse_id: IdKind::Warehouse.ids().encode(&delivery.warehouse_id),
            delivery_date: delivery.delivery_date,
            status: Status::parse(&delivery.status)
                .map_or(delivery.status.as_str(), |status| status.api())
                .to_string(),
            lines: detail.lines.into_iter().map(Into::into).collect(),
            // TODO(accounting): accounting books the journal from the event
            // and cannot be asked for it yet.
            journal_entry_id: None,
            created_at: delivery.created_at.with_timezone(&Utc),
        }
    }
}
