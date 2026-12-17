use axum::middleware::from_fn;
use loco_rs::prelude::*;
use zerpto_core::http::problem::with_request_id;

use super::controllers::{deliveries, goods_receipts};

/// Every `/v1` route group of this service, mounted in `App::routes` with
/// `AppRoutes::add_routes`.
///
/// A group has one prefix, so each controller gets its
/// own `Routes` here, with the request-id layer so errors quote it.
///
/// Health checks are not here: Loco's `/_health`, `/_ping` and `/_readiness`
/// are mounted by `AppRoutes::with_default_routes()`.
pub fn routes() -> Vec<Routes> {
    vec![
        Routes::new()
            .prefix("/v1/purchasing/receipts")
            .add("/", get(goods_receipts::list).post(goods_receipts::create))
            .add(
                "/{id}",
                get(goods_receipts::show).patch(goods_receipts::update),
            )
            .add("/{id}/confirm", post(goods_receipts::confirm))
            .add("/{id}/cancel", post(goods_receipts::cancel))
            // Files are off: fulfillment has no object storage. The delivery
            // note, evidence and download routes come back with relay's files.
            .layer(from_fn(with_request_id)),
        Routes::new()
            .prefix("/v1/sales/deliveries")
            .add("/", get(deliveries::list).post(deliveries::create))
            .add("/{id}/confirm", post(deliveries::confirm))
            .layer(from_fn(with_request_id)),
    ]
}
