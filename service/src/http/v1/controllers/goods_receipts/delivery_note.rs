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

/// `POST /v1/purchasing/receipts/{id}/delivery-note`: attach the delivery
/// note, replacing the one there. With an `Idempotency-Key`, a retry returns
/// the receipt as it is.
#[debug_handler]
pub async fn delivery_note(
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
        &format!("goods-receipt-delivery-note:{}", receipt.id),
        &tenant_id.to_string(),
    )?;
    if let Some(key) = &key {
        if key.recall(&ctx).await?.is_some() {
            return respond(&ctx, StatusCode::OK, receipt).await;
        }
    }

    let mut files = MultipartFiles::new(&mut multipart, &["file"])
        .read()
        .await?;
    if files.is_empty() {
        return Err(
            Problem::bad_request("missing_file", "Send the file in the `file` field.")
                .field("file"),
        );
    }
    let (filename, bytes) = files.swap_remove(0);
    receipt
        .attach_delivery_note(&ctx.db, &ctx.storage, &filename, &bytes)
        .await?
        .map_err(|err| err.problem())?;
    if let Some(key) = &key {
        key.remember(&ctx, &receipt.id.to_string()).await?;
    }
    respond(&ctx, StatusCode::OK, receipt).await
}
