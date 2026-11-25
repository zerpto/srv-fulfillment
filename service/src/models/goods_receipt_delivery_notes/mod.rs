//! The delivery note file of a goods receipt.

mod active_model_behavior;
// Files are off: fulfillment has no object storage. They are to go through relay.
// mod find_for_link;
// mod read;

pub use super::_entities::goods_receipt_delivery_notes::{ActiveModel, Column, Entity, Model};
