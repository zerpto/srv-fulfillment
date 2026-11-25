use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Delivery lines. The sales order line and the item are other services'
/// records: plain UUIDs with no foreign key.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared(
            "CREATE TABLE delivery_lines (
                created_at timestamptz NOT NULL DEFAULT now(),
                updated_at timestamptz NOT NULL DEFAULT now(),
                id uuid PRIMARY KEY,
                tenant_id uuid NOT NULL,
                delivery_id uuid NOT NULL REFERENCES deliveries(id) ON UPDATE CASCADE ON DELETE CASCADE,
                position bigint NOT NULL,
                sales_order_line_id uuid NOT NULL,
                item_id uuid NULL,
                quantity numeric(19,2) NOT NULL CHECK (quantity > 0)
            )",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_delivery_lines_delivery ON delivery_lines (delivery_id, position)",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_delivery_lines_order_line ON delivery_lines (tenant_id, sales_order_line_id)",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS delivery_lines")
            .await?;
        Ok(())
    }
}
