use axum::http::StatusCode;
use loco_rs::app::AppContext;
use zerpto_core::{
    helpers::json,
    http::{envelope::EmptyMeta, problem::ApiResult},
};

use crate::{http::v1::response::goods_receipts::GoodsReceipt, models::goods_receipts::Model};

/// One receipt with its lines.
pub(super) async fn respond(ctx: &AppContext, status: StatusCode, receipt: Model) -> ApiResult {
    let detail = Model::detail(&ctx.db, receipt).await?;
    Ok(json(
        status,
        GoodsReceipt::new(&detail),
        EmptyMeta::default(),
    ))
}
