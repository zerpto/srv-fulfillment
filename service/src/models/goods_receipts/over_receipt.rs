use std::collections::HashMap;

use loco_rs::prelude::*;
use sea_orm::{prelude::Decimal, sea_query::Query};

use super::{Column, Entity, Model, Status};
use crate::models::goods_receipt_lines as lines;

impl Model {
    /// Whether adding `asked` (order line, quantity, quantity ordered) to what
    /// this service's posted receipts, and those being posted, already hold
    /// would pass an order line's quantity. `except` names a receipt to leave
    /// out. Run it in a transaction holding the tenant's lock.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub(super) async fn over_receipt<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        asked: &[(Uuid, Decimal, Decimal)],
        except: Option<Uuid>,
    ) -> Result<bool, DbErr> {
        let mut counted = Query::select();
        counted
            .column(Column::Id)
            .from(Entity)
            .and_where(Column::TenantId.eq(tenant_id))
            .and_where(Column::Status.is_in([Status::Posting.as_str(), Status::Posted.as_str()]));
        if let Some(id) = except {
            counted.and_where(Column::Id.ne(id));
        }
        let held = lines::Entity::find()
            .filter(lines::Column::TenantId.eq(tenant_id))
            .filter(lines::Column::PurchaseOrderLineId.is_in(asked.iter().map(|a| a.0)))
            .filter(lines::Column::GoodsReceiptId.in_subquery(counted))
            .all(db)
            .await?;
        let mut total: HashMap<Uuid, Decimal> = HashMap::new();
        for line in held {
            *total.entry(line.purchase_order_line_id).or_default() += line.quantity;
        }
        // A line can be asked for more than once.
        for (line_id, quantity, _) in asked {
            *total.entry(*line_id).or_default() += *quantity;
        }
        Ok(asked
            .iter()
            .any(|(line_id, _, ordered)| total[line_id] > *ordered))
    }
}
