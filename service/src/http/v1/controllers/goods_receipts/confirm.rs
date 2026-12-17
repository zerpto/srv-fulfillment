use axum::http::{HeaderMap, StatusCode};
use loco_rs::prelude::*;
use zerpto_core::http::{idempotency::IdempotencyKey, problem::ApiResult, session::CurrentSession};

use super::{find::find, respond::respond};
use crate::http::v1::controllers::Access;

/// `POST /v1/purchasing/receipts/{id}/confirm`: post a draft, or finish one
/// whose posting was cut short. With an `Idempotency-Key`, a retry returns the
/// receipt as it is.
///
/// # Errors
///
/// Returns the problem response for a request that is refused or cannot be served:
/// no permission, an unknown record, an invalid body, a state the document is not in,
/// or a peer that cannot answer.
#[debug_handler]
pub async fn confirm(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> ApiResult {
    let tenant_id = Access::PurchasingManage.require(&session, &ctx).await?;
    let receipt = find(&ctx, tenant_id, &id).await?;

    let key = IdempotencyKey::from_headers(
        &headers,
        &format!("goods-receipt-confirm:{}", receipt.id),
        &tenant_id.to_string(),
    )?;
    if let Some(key) = &key {
        if key.recall(&ctx).await?.is_some() {
            return respond(&ctx, StatusCode::OK, receipt).await;
        }
    }

    let posted = receipt.post(&ctx).await?;
    if let Some(key) = &key {
        key.remember(&ctx, &posted.id.to_string()).await?;
    }
    respond(&ctx, StatusCode::OK, posted).await
}
