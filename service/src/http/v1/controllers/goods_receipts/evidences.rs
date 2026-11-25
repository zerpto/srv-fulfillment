use axum::{
    extract::Multipart,
    http::{HeaderMap, StatusCode},
};
use loco_rs::prelude::*;
use zerpto_core::{
    http::{
        idempotency::IdempotencyKey,
        problem::{ApiResult, Problem},
        session::CurrentSession,
    },
    storage::uploads::MultipartFiles,
};

use super::{find::find, respond::respond};
use crate::http::v1::controllers::Access;

/// `POST /v1/purchasing/receipts/{id}/evidences`: add evidence files; each
/// one is appended. With an `Idempotency-Key`, a retry adds nothing.
#[debug_handler]
pub async fn evidences(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
    mut multipart: Multipart,
) -> ApiResult {
    let tenant_id = Access::PurchasingManage.require(&session, &ctx).await?;
    let receipt = find(&ctx, tenant_id, &id).await?;
    let key = IdempotencyKey::from_headers(
        &headers,
        &format!("goods-receipt-evidences:{}", receipt.id),
        &tenant_id.to_string(),
    )?;
    if let Some(key) = &key {
        if key.recall(&ctx).await?.is_some() {
            return respond(&ctx, StatusCode::CREATED, receipt).await;
        }
    }

    let files = MultipartFiles::new(&mut multipart, &["files", "files[]"])
        .read()
        .await?;
    if files.is_empty() {
        return Err(Problem::bad_request(
            "missing_file",
            "Send at least one file in the `files` field.",
        )
        .field("files"));
    }
    receipt
        .add_evidences(&ctx.db, &ctx.storage, &files)
        .await?
        .map_err(|err| err.problem())?;
    if let Some(key) = &key {
        key.remember(&ctx, &receipt.id.to_string()).await?;
    }
    respond(&ctx, StatusCode::CREATED, receipt).await
}
