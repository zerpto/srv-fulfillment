use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Goods receipt headers. `vendor_id` and `warehouse_id` are other services'
/// records: plain UUIDs with no foreign key. `posting` is a draft whose stock
/// move was asked of inventory and is not yet known to be recorded here.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared(
            "CREATE TABLE goods_receipts (
                created_at timestamptz NOT NULL DEFAULT now(),
                updated_at timestamptz NOT NULL DEFAULT now(),
                id uuid PRIMARY KEY,
                tenant_id uuid NOT NULL,
                vendor_id uuid NOT NULL,
                warehouse_id uuid NOT NULL,
                number varchar NOT NULL,
                status varchar NOT NULL CHECK (status IN ('draft', 'posting', 'posted', 'cancelled')),
                received_date date NOT NULL,
                posting_request jsonb NULL,
                posting_attempt uuid NULL,
                posting_claimed_until timestamptz NULL,
                CHECK ((status = 'posting') = (posting_request IS NOT NULL))
            )",
        )
        .await?;
        db.execute_unprepared(
            "CREATE UNIQUE INDEX idx_goods_receipts_tenant_number ON goods_receipts (tenant_id, number)",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_goods_receipts_tenant_status ON goods_receipts (tenant_id, status)",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_goods_receipts_tenant_vendor_id ON goods_receipts (tenant_id, vendor_id)",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_goods_receipts_tenant_created ON goods_receipts (tenant_id, created_at, id)",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS goods_receipts")
            .await?;
        Ok(())
    }
}
