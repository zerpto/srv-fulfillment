use axum::http::{StatusCode, Uri};
use loco_rs::prelude::*;
use zerpto_core::{
    helpers::json,
    http::{
        envelope::{PageListMeta, PagePagination},
        paging::Paging,
        problem::ApiResult,
        session::CurrentSession,
    },
};

use crate::{
    http::v1::{
        controllers::Access, requests::deliveries::ListQuery, response::deliveries::Delivery,
    },
    models::deliveries::Model,
};

/// `GET /v1/sales/deliveries`: newest first, with lines.
///
/// # Errors
///
/// Returns the problem response for a request that is refused or cannot be served:
/// no permission, an unknown record, an invalid body, a state the document is not in,
/// or a peer that cannot answer.
#[debug_handler]
pub async fn list(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    uri: Uri,
    Query(query): Query<ListQuery>,
    Query(paging): Query<Paging>,
) -> ApiResult {
    let tenant_id = Access::SalesRead.require(&session, &ctx).await?;
    let pagination = paging.resolve()?;
    let (filter, sort) = query.into_domain()?;
    let page = Model::list_for_tenant(&ctx.db, tenant_id, &filter, sort, &pagination).await?;
    let deliveries: Vec<Delivery> = Model::details(&ctx.db, tenant_id, page.page)
        .await?
        .into_iter()
        .map(Into::into)
        .collect();
    Ok(json(
        StatusCode::OK,
        deliveries,
        PageListMeta {
            pagination: PagePagination::new(&page.meta, &uri),
        },
    ))
}
