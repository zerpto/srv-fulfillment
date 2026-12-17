use axum::http::StatusCode;
use loco_rs::prelude::*;
use zerpto_core::{
    http::{problem::ApiResult, session::CurrentSession},
    validation::ValidatedJson,
};

use super::{find::find, respond::respond};
use crate::http::v1::{controllers::Access, requests::goods_receipts::UpdateReceiptRequest};

/// `PATCH /v1/purchasing/receipts/{id}`: change a draft; `lines` replaces the
/// whole list. The result is checked as a new receipt would be.
///
/// # Errors
///
/// Returns the problem response for a request that is refused or cannot be served:
/// no permission, an unknown record, an invalid body, a state the document is not in,
/// or a peer that cannot answer.
#[debug_handler]
pub async fn update(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
    ValidatedJson(body): ValidatedJson<UpdateReceiptRequest>,
) -> ApiResult {
    let tenant_id = Access::PurchasingManage.require(&session, &ctx).await?;
    let changes = body.into_domain()?;
    let receipt = find(&ctx, tenant_id, &id).await?;

    let replace_lines = changes.lines.is_some();
    let merged = receipt.merge(&ctx.db, changes).await??;
    // The peers are asked before the transaction opens.
    let checked = merged.check(&ctx, tenant_id).await?;
    let saved = receipt.apply(&ctx.db, &checked, replace_lines).await??;
    respond(&ctx, StatusCode::OK, saved).await
}
