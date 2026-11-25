use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_fulfillment::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::receipt_body::receipt_body;

#[tokio::test]
#[serial]
async fn the_same_idempotency_key_acts_once() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let body = receipt_body(&[(Fixture::PaperLine, "10")]);
        let path = "/v1/purchasing/receipts";
        let (status, first) = call(
            &request,
            "POST",
            path,
            &token,
            Some(body.clone()),
            Some("k-1"),
        )
        .await;
        assert_eq!(status, 201, "{first}");
        let (status, again) = call(&request, "POST", path, &token, Some(body), Some("k-1")).await;
        assert_eq!(status, 201);
        assert_eq!(first["data"], again["data"]);
        let (_, list) = call(&request, "GET", path, &token, None, None).await;
        assert_eq!(list["meta"]["pagination"]["total_items"], 1);

        let confirm = format!("{path}/{}/confirm", first["data"]["id"].as_str().unwrap());
        let (status, posted) = call(&request, "POST", &confirm, &token, None, Some("k-2")).await;
        assert_eq!(status, 200, "{posted}");
        let (status, again) = call(&request, "POST", &confirm, &token, None, Some("k-2")).await;
        assert_eq!(status, 200);
        assert_eq!(posted["data"], again["data"]);
        assert_eq!(stubs.requests().len(), 1);
    })
    .await;
}
