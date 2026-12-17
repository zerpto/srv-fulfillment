use axum::http::{HeaderMap, StatusCode};
use loco_rs::prelude::*;
use zerpto_core::{
    http::{idempotency::IdempotencyKey, problem::ApiResult, session::CurrentSession},
    validation::ValidatedJson,
};

use super::respond::respond;
use crate::{
    http::{
        v1::{controllers::Access, requests::deliveries::CreateDeliveryRequest},
        IdKind,
    },
    models::deliveries::Model,
};

/// `POST /v1/sales/deliveries`: record goods sent as a draft. With an
/// `Idempotency-Key`, a retry returns the same delivery.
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
    ValidatedJson(body): ValidatedJson<CreateDeliveryRequest>,
) -> ApiResult {
    let tenant_id = Access::SalesManage.require(&session, &ctx).await?;
    let new = body.into_domain()?;

    let key = IdempotencyKey::from_headers(&headers, "deliveries", &tenant_id.to_string())?;
    if let Some(key) = &key {
        if let Some(id) = key.recall(&ctx).await? {
            if let Some(id) = IdKind::Delivery.ids().parse(&id) {
                if let Some(delivery) = Model::find_for_tenant(&ctx.db, tenant_id, id).await? {
                    return respond(&ctx, StatusCode::CREATED, delivery).await;
                }
            }
        }
    }

    // The peers are asked before the transaction opens.
    let checked = new.check(&ctx, tenant_id).await?;
    let delivery = Model::create(&ctx.db, tenant_id, &checked).await??;
    if let Some(key) = &key {
        key.remember(&ctx, &IdKind::Delivery.ids().encode(&delivery.id))
            .await?;
    }
    respond(&ctx, StatusCode::CREATED, delivery).await
}
