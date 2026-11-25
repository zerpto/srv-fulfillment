use loco_rs::{model::query::PageResponse, prelude::*};
use sea_orm::sea_query::Query;

use super::{Column, Entity, Filter, Model};
use crate::models::{goods_receipt_lines as lines, Sort, SortField};

impl Model {
    /// A page of the tenant's receipts.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn list_for_tenant(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        filter: &Filter,
        sort: Sort,
        pagination: &query::PaginationQuery,
    ) -> ModelResult<PageResponse<Self>> {
        let mut condition = Condition::all().add(Column::TenantId.eq(tenant_id));
        if let Some(statuses) = filter.statuses {
            condition = condition.add(Column::Status.is_in(statuses.iter().map(|s| s.as_str())));
        }
        if let Some(order_id) = filter.purchase_order_id {
            let mut covering = Query::select();
            covering
                .column(lines::Column::GoodsReceiptId)
                .from(lines::Entity)
                .and_where(lines::Column::TenantId.eq(tenant_id))
                .and_where(lines::Column::PurchaseOrderId.eq(order_id));
            condition = condition.add(Column::Id.in_subquery(covering));
        }
        if let Some(vendor_id) = filter.vendor_id {
            condition = condition.add(Column::VendorId.eq(vendor_id));
        }
        // TODO(invoicing): no bill is known here, so every receipt is
        // unbilled.
        if filter.billed == Some(true) {
            condition = condition.add(Column::Id.is_null());
        }
        if let Some(after) = filter.created_after {
            condition = condition.add(Column::CreatedAt.gt(after.fixed_offset()));
        }
        if let Some(before) = filter.created_before {
            condition = condition.add(Column::CreatedAt.lt(before.fixed_offset()));
        }
        let column = match sort.field {
            SortField::CreatedAt => Column::CreatedAt,
            SortField::DocumentDate => Column::ReceivedDate,
            SortField::Number => Column::Number,
        };
        let order = if sort.descending {
            Order::Desc
        } else {
            Order::Asc
        };
        // `id` breaks ties so pages never overlap.
        let select = Entity::find()
            .order_by(column, order.clone())
            .order_by(Column::Id, order);
        query::paginate(db, select, Some(condition), pagination)
            .await
            .map_err(ModelError::wrap)
    }
}
