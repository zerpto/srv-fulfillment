use zerpto_core::http::problem::Problem;

use crate::models::deliveries::DeliveryError;

impl From<DeliveryError> for Problem {
    fn from(err: DeliveryError) -> Self {
        match err {
            DeliveryError::UnknownSalesOrder => {
                Self::unprocessable("unknown_sales_order", "This sales order does not exist.")
                    .field("sales_order_id")
            }
            DeliveryError::OrderNotConfirmed => Self::conflict(
                "order_not_confirmed",
                "Only a confirmed or partially delivered order takes deliveries.",
            ),
            DeliveryError::UnknownWarehouse => Self::unprocessable(
                "unknown_warehouse",
                "This warehouse does not exist or is archived.",
            )
            .field("warehouse_id"),
            DeliveryError::UnknownOrderLine => Self::unprocessable(
                "unknown_order_line",
                "A line is not a line of this sales order.",
            )
            .field("lines"),
            DeliveryError::OverDelivery => Self::unprocessable(
                "over_delivery",
                "A line would deliver more than the order asked for.",
            )
            .field("lines"),
            DeliveryError::NotPostable => Self::conflict(
                "delivery_not_postable",
                "Only a draft delivery can be posted.",
            ),
            DeliveryError::InsufficientStock => Self::unprocessable(
                "insufficient_stock",
                "The warehouse holds less of an item than the delivery sends.",
            )
            .field("lines"),
            DeliveryError::PeriodClosed => Self::unprocessable(
                "period_closed",
                "The period of the delivery date is closed.",
            )
            .field("delivery_date"),
            DeliveryError::UnknownItem => {
                Self::unprocessable("unknown_item", "An item of a line does not exist any more.")
                    .field("lines")
            }
            DeliveryError::Changed => Self::conflict(
                "delivery_changed",
                "The delivery changed meanwhile. Read it and try again.",
            ),
            DeliveryError::PostingInProgress => Self::conflict(
                "delivery_posting_in_progress",
                "This delivery is being posted. Try again shortly.",
            ),
            DeliveryError::PostingConflict => Self::conflict(
                "delivery_posting_conflict",
                "The stock recorded for this delivery does not match it. Contact support.",
            ),
        }
    }
}
