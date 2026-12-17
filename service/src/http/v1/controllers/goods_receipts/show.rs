use axum::http::StatusCode;
use loco_rs::prelude::*;
use serde::Deserialize;
use zerpto_core::{
    helpers::json,
    http::{envelope::EmptyMeta, problem::ApiResult, session::CurrentSession},
};

use super::{embed::embed, find::find, include::Include};
use crate::{
    http::v1::{controllers::Access, response::goods_receipts::GoodsReceipt},
    models::goods_receipts::Model,
};

#[derive(Debug, Deserialize)]
pub struct ShowQuery {
    include: Option<String>,
}

/// `GET /v1/purchasing/receipts/{id}`: with `?include=`, the vendor, the
/// warehouse and the orders as full objects.
///
/// # Errors
///
/// Returns the problem response for a request that is refused or cannot be served:
/// no permission, an unknown record, an invalid body, a state the document is not in,
/// or a peer that cannot answer.
#[debug_handler]
pub async fn show(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
    Query(query): Query<ShowQuery>,
) -> ApiResult {
    let tenant_id = Access::PurchasingRead.require(&session, &ctx).await?;
    let include = Include::parse(query.include.as_deref())?;
    let receipt = find(&ctx, tenant_id, &id).await?;
    let detail = Model::detail(&ctx.db, receipt).await?;
    let mut rendered = GoodsReceipt::new(&detail);
    embed(&ctx, &detail, &mut rendered, include).await?;
    Ok(json(StatusCode::OK, rendered, EmptyMeta::default()))
}
