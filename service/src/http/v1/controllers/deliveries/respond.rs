use axum::http::StatusCode;
use loco_rs::app::AppContext;
use zerpto_core::{
    helpers::json,
    http::{envelope::EmptyMeta, problem::ApiResult},
};

use crate::{http::v1::response::deliveries::Delivery, models::deliveries::Model};

/// One delivery with its lines.
pub(super) async fn respond(ctx: &AppContext, status: StatusCode, delivery: Model) -> ApiResult {
    let detail = Model::detail(&ctx.db, delivery).await?;
    Ok(json(status, Delivery::from(detail), EmptyMeta::default()))
}
