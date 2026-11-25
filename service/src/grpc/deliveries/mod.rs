//! Serves `zerpto.fulfillment.v1.Deliveries` (read by invoicing).

mod deliveries_service;
mod describe_delivery;
mod describe_line;
mod wire_status;

pub use deliveries_service::DeliveriesService;
