//! `SeaORM` entity for the `goods_receipts` table.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "goods_receipts")]
pub struct Model {
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub vendor_id: Uuid,
    pub warehouse_id: Uuid,
    pub number: String,
    pub status: String,
    pub received_date: Date,
    #[sea_orm(column_type = "JsonBinary", nullable)]
    pub posting_request: Option<Json>,
    pub posting_attempt: Option<Uuid>,
    pub posting_claimed_until: Option<DateTimeWithTimeZone>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}
