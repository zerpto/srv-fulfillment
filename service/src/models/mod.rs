//! This service's models.
//!
//! Every table has a single `id` primary key, a `UUIDv7`
//! generated in `ActiveModelBehavior::before_save`; the pattern is in
//! `zerpto_core::events::outbox` (`entity.rs` and `model.rs`). Other services'
//! records (vendors, warehouses, items, orders and their lines) are plain UUID
//! columns, checked over gRPC (`grpc::peers`).

pub mod _entities;
pub mod deliveries;
pub mod delivery_lines;
pub mod goods_receipt_delivery_notes;
pub mod goods_receipt_evidences;
pub mod goods_receipt_lines;
pub mod goods_receipts;
pub mod posting;
mod sort;
mod sort_field;

pub use sort::Sort;
pub use sort_field::SortField;
