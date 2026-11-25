//! `/v1` route handlers: parse, call a model method, render.

mod access;
pub mod deliveries;
pub mod goods_receipts;
mod problems;
// Files are off: fulfillment has no object storage. They are to go through relay.
// pub mod receipt_files;

pub use access::Access;
