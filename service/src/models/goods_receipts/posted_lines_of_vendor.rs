use std::collections::HashMap;

use loco_rs::prelude::*;
use sea_orm::{Condition, QuerySelect};

use super::{Column, Entity, Model, ReceiptLine, Status};
use crate::models::goods_receipt_lines as lines;

impl Model {
    /// The lines of the tenant's posted receipts from one vendor, oldest
    /// `received_date` first, then by number, then as shown on the receipt: at
    /// most `limit` of them, after the line `after` (receipt id and position).
    /// The flag says whether more follow. An `after` that names no receipt of
    /// the vendor answers nothing.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn posted_lines_of_vendor<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        vendor_id: Uuid,
        after: Option<(Uuid, i64)>,
        limit: u64,
    ) -> ModelResult<(Vec<ReceiptLine>, bool)> {
        let of_vendor = Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::VendorId.eq(vendor_id))
            .filter(Column::Status.eq(Status::Posted.as_str()));
        let mut select = of_vendor.clone();
        if let Some((receipt_id, _)) = after {
            let Some(last) = of_vendor.filter(Column::Id.eq(receipt_id)).one(db).await? else {
                return Ok((Vec::new(), false));
            };
            select = select.filter(
                Condition::any()
                    .add(Column::ReceivedDate.gt(last.received_date))
                    .add(
                        Condition::all()
                            .add(Column::ReceivedDate.eq(last.received_date))
                            .add(Column::Number.gte(last.number)),
                    ),
            );
        }
        // Every receipt has a line: with the one the page starts in, which may
        // have none left, this is enough to fill the page and see past it.
        let receipts = select
            .order_by_asc(Column::ReceivedDate)
            .order_by_asc(Column::Number)
            .limit(limit + 2)
            .all(db)
            .await?;
        let mut stored: HashMap<Uuid, Vec<lines::Model>> = HashMap::new();
        for line in lines::Entity::find()
            .filter(lines::Column::TenantId.eq(tenant_id))
            .filter(lines::Column::GoodsReceiptId.is_in(receipts.iter().map(|r| r.id)))
            .order_by_asc(lines::Column::Position)
            .all(db)
            .await?
        {
            stored.entry(line.goods_receipt_id).or_default().push(line);
        }
        let mut found = Vec::new();
        for receipt in receipts {
            for line in stored.remove(&receipt.id).unwrap_or_default() {
                if after.is_some_and(|(id, position)| id == receipt.id && line.position <= position)
                {
                    continue;
                }
                found.push(ReceiptLine {
                    receipt: receipt.clone(),
                    line,
                });
            }
        }
        let limit = usize::try_from(limit).unwrap_or(usize::MAX);
        let more = found.len() > limit;
        found.truncate(limit);
        Ok((found, more))
    }
}
