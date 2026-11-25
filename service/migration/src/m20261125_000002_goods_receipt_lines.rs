use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Goods receipt lines. The purchase order, its line and the item are other
/// services' records: plain UUIDs with no foreign key.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared(
            "CREATE TABLE goods_receipt_lines (
                created_at timestamptz NOT NULL DEFAULT now(),
                updated_at timestamptz NOT NULL DEFAULT now(),
                id uuid PRIMARY KEY,
                tenant_id uuid NOT NULL,
                goods_receipt_id uuid NOT NULL REFERENCES goods_receipts(id) ON UPDATE CASCADE ON DELETE CASCADE,
                position bigint NOT NULL,
                purchase_order_id uuid NOT NULL,
                purchase_order_line_id uuid NOT NULL,
                item_id uuid NULL,
                quantity numeric(19,2) NOT NULL CHECK (quantity > 0)
            )",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_goods_receipt_lines_receipt ON goods_receipt_lines (goods_receipt_id, position)",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_goods_receipt_lines_order_line ON goods_receipt_lines (tenant_id, purchase_order_line_id)",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_goods_receipt_lines_order ON goods_receipt_lines (tenant_id, purchase_order_id)",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS goods_receipt_lines")
            .await?;
        Ok(())
    }
}
