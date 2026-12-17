use axum::http::{HeaderMap, StatusCode};
use loco_rs::prelude::*;
use zerpto_core::{
    http::{idempotency::IdempotencyKey, problem::ApiResult, session::CurrentSession},
    validation::ValidatedJson,
};

use super::respond::respond;
use crate::{
    http::{
        v1::{controllers::Access, requests::goods_receipts::CreateReceiptRequest},
        IdKind,
    },
    models::goods_receipts::Model,
};

/// `POST /v1/purchasing/receipts`: record a delivery as a draft. With an
/// `Idempotency-Key`, a retry returns the same receipt.
///
/// # Errors
///
/// Returns the problem response for a request that is refused or cannot be served:
/// no permission, an unknown record, an invalid body, a state the document is not in,
/// or a peer that cannot answer.
#[debug_handler]
pub async fn create(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    ValidatedJson(body): ValidatedJson<CreateReceiptRequest>,
) -> ApiResult {
    let tenant_id = Access::PurchasingManage.require(&session, &ctx).await?;
    let new = body.into_domain()?;

    let key = IdempotencyKey::from_headers(&headers, "goods-receipts", &tenant_id.to_string())?;
    if let Some(key) = &key {
        if let Some(id) = key.recall(&ctx).await? {
            if let Some(id) = IdKind::GoodsReceipt.ids().parse(&id) {
                if let Some(receipt) = Model::find_for_tenant(&ctx.db, tenant_id, id).await? {
                    return respond(&ctx, StatusCode::CREATED, receipt).await;
                }
            }
        }
    }

    // The peers are asked before the transaction opens.
    let checked = new.check(&ctx, tenant_id).await?;
    let receipt = Model::create(&ctx.db, tenant_id, &checked).await??;
    if let Some(key) = &key {
        key.remember(&ctx, &IdKind::GoodsReceipt.ids().encode(&receipt.id))
            .await?;
    }
    respond(&ctx, StatusCode::CREATED, receipt).await
}
