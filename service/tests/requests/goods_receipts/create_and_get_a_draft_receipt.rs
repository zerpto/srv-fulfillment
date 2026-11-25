use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;
use zerpto_fulfillment::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::create::create;

#[tokio::test]
#[serial]
async fn create_and_get_a_draft_receipt() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let (path, gr) = create(
            &request,
            &token,
            &[(Fixture::PaperLine, "60.00"), (Fixture::ServiceLine, "2")],
        )
        .await;
        assert!(gr["id"].as_str().unwrap().starts_with("gr-"));
        assert_eq!(gr["number"], "GR-2026-00001");
        assert_eq!(
            gr["purchase_order_ids"],
            json!([Fixture::PurchaseOrder.id()])
        );
        assert!(gr.get("purchase_orders").is_none() && gr.get("vendor").is_none());
        assert_eq!(gr["vendor_id"], Fixture::Vendor.id());
        assert_eq!(gr["warehouse_id"], Fixture::Warehouse.id());
        assert_eq!(gr["received_date"], "2026-10-17");
        assert_eq!(gr["status"], "draft");
        assert_eq!(gr["billing_status"], "unbilled");
        assert_eq!(gr["bill_id"], Value::Null);
        assert_eq!(gr["journal_entry_id"], Value::Null);
        assert_eq!(gr["delivery_note"], Value::Null);
        assert_eq!(gr["evidences"], json!([]));
        let line = &gr["lines"][0];
        assert!(line["id"].as_str().unwrap().starts_with("grl-"));
        assert_eq!(line["po_line_id"], Fixture::PaperLine.id());
        assert_eq!(line["item_id"], Fixture::Item.id());
        assert_eq!(line["quantity"], "60.00");
        assert_eq!(line["returned_quantity"], "0.00");
        assert_eq!(gr["lines"][1]["quantity"], "2.00");

        // A draft moves nothing.
        assert!(stubs.requests().is_empty());

        let (status, got) = call(&request, "GET", &path, &token, None, None).await;
        assert_eq!(status, 200);
        assert_eq!(got["data"], gr);
        for missing in ["gr-00000000-0000-0000-0000-000000000000", "nonsense"] {
            let path = format!("/v1/purchasing/receipts/{missing}");
            let (status, _) = call(&request, "GET", &path, &token, None, None).await;
            assert_eq!(status, 404);
        }

        // The next one in the year gets the next number.
        let (_, second) = create(&request, &token, &[(Fixture::PaperLine, "1")]).await;
        assert_eq!(second["number"], "GR-2026-00002");
    })
    .await;
}
