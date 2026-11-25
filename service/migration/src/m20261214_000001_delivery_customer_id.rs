use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// The customer of a delivery's sales order, so the list can be filtered by it.
/// `customer_id` is partner's record: a plain UUID with no foreign key. It is
/// null on rows made before this column, until the task
/// `deliveries:backfill_customer_id` fills them.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared("ALTER TABLE deliveries ADD COLUMN customer_id uuid NULL")
            .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_deliveries_tenant_customer_id ON deliveries (tenant_id, customer_id)",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        // The index goes with the column.
        m.get_connection()
            .execute_unprepared("ALTER TABLE deliveries DROP COLUMN IF EXISTS customer_id")
            .await?;
        Ok(())
    }
}
