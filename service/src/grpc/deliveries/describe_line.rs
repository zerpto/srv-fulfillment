use zerpto_core::helpers::format_amount;
use zerpto_proto::fulfillment::v1::{DeliveryLineRef, DeliveryStatus};

use crate::models::{deliveries, delivery_lines};

/// A stored delivery line with the facts of its delivery, whose wire status is
/// `status`.
#[must_use]
pub fn describe_line(
    delivery: &deliveries::Model,
    status: DeliveryStatus,
    line: &delivery_lines::Model,
) -> DeliveryLineRef {
    DeliveryLineRef {
        line_id: line.id.to_string(),
        delivery_id: delivery.id.to_string(),
        delivery_number: delivery.number.clone(),
        delivery_date: delivery.delivery_date.format("%Y-%m-%d").to_string(),
        status: status.into(),
        sales_order_id: delivery.sales_order_id.to_string(),
        sales_order_line_id: line.sales_order_line_id.to_string(),
        item_id: line.item_id.map(|id| id.to_string()),
        quantity: format_amount(&line.quantity),
    }
}
