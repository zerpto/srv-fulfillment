#![allow(elided_lifetimes_in_paths)]
#![allow(clippy::wildcard_imports)]
pub use sea_orm_migration::prelude::*;

mod m20261125_000001_goods_receipts;
mod m20261125_000002_goods_receipt_lines;
mod m20261125_000003_goods_receipt_delivery_notes;
mod m20261125_000004_goods_receipt_evidences;
mod m20261125_000005_deliveries;
mod m20261125_000006_delivery_lines;
mod m20261214_000001_delivery_customer_id;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            // Core migrations first (the transactional outbox).
            Box::new(zerpto_core::events::outbox::Migration),
            Box::new(m20261125_000001_goods_receipts::Migration),
            Box::new(m20261125_000002_goods_receipt_lines::Migration),
            Box::new(m20261125_000003_goods_receipt_delivery_notes::Migration),
            Box::new(m20261125_000004_goods_receipt_evidences::Migration),
            Box::new(m20261125_000005_deliveries::Migration),
            Box::new(m20261125_000006_delivery_lines::Migration),
            Box::new(m20261214_000001_delivery_customer_id::Migration),
            // inject-above (do not remove this comment)
        ]
    }
}
