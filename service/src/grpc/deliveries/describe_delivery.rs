use tonic::Status;
use uuid::Uuid;
use zerpto_proto::fulfillment::v1::Delivery;

use super::{describe_line::describe_line, wire_status::wire_status};
use crate::models::deliveries::Detail;

/// A stored delivery with its lines, in position order, as `GetDelivery`
/// answers it. The customer is the sales order's, which order holds.
///
/// # Errors
///
/// `INTERNAL` when the delivery's status is unknown.
pub fn describe_delivery(detail: Detail, customer_id: Uuid) -> Result<Delivery, Status> {
    let Detail { delivery, lines } = detail;
    let status = wire_status(&delivery.status)?;
    Ok(Delivery {
        delivery_id: delivery.id.to_string(),
        delivery_number: delivery.number.clone(),
        delivery_date: delivery.delivery_date.format("%Y-%m-%d").to_string(),
        status: status.into(),
        sales_order_id: delivery.sales_order_id.to_string(),
        customer_id: customer_id.to_string(),
        lines: lines
            .into_iter()
            .map(|line| describe_line(&delivery, status, &line))
            .collect(),
    })
}
