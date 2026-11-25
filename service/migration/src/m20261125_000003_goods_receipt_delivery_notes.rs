use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// The delivery note of a receipt. A receipt has one; a new upload replaces it.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared(
            "CREATE TABLE goods_receipt_delivery_notes (
                created_at timestamptz NOT NULL DEFAULT now(),
                updated_at timestamptz NOT NULL DEFAULT now(),
                id uuid PRIMARY KEY,
                tenant_id uuid NOT NULL,
                goods_receipt_id uuid NOT NULL REFERENCES goods_receipts(id) ON UPDATE CASCADE ON DELETE CASCADE,
                filename varchar NOT NULL,
                content_type varchar NOT NULL,
                size bigint NOT NULL,
                storage_path varchar NOT NULL
            )",
        )
        .await?;
        db.execute_unprepared(
            "CREATE UNIQUE INDEX idx_goods_receipt_delivery_notes_receipt ON goods_receipt_delivery_notes (goods_receipt_id)",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS goods_receipt_delivery_notes")
            .await?;
        Ok(())
    }
}
