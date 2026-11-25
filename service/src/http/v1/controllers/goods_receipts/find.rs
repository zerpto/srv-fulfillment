use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;

use crate::{http::IdKind, models::goods_receipts::Model};

/// The tenant's receipt the path names.
pub(super) async fn find(ctx: &AppContext, tenant_id: Uuid, id: &str) -> Result<Model, Problem> {
    let id = IdKind::GoodsReceipt.ids().require(id)?;
    Model::find_for_tenant(&ctx.db, tenant_id, id)
        .await?
        .ok_or_else(|| Problem::not_found("No such goods receipt."))
}
