use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Supporting files of a receipt.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared(
            "CREATE TABLE goods_receipt_evidences (
                created_at timestamptz NOT NULL DEFAULT now(),
                updated_at timestamptz NOT NULL DEFAULT now(),
                id uuid PRIMARY KEY,
                tenant_id uuid NOT NULL,
                goods_receipt_id uuid NOT NULL REFERENCES goods_receipts(id) ON UPDATE CASCADE ON DELETE CASCADE,
                filename varchar NOT NULL,
                content_type varchar NOT NULL,
                size bigint NOT NULL,
                caption varchar NULL,
                storage_path varchar NOT NULL
            )",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_goods_receipt_evidences_receipt ON goods_receipt_evidences (goods_receipt_id, id)",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS goods_receipt_evidences")
            .await?;
        Ok(())
    }
}
