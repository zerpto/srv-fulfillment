use loco_rs::{
    task::{Task, Vars},
    testing::prelude::*,
};
use serial_test::serial;
use uuid::Uuid;
use zerpto_fulfillment::{app::App, grpc::peers::PeerClients, tasks::BackfillDeliveryCustomers};

use crate::requests::support::{
    call, forget_customers, stored_customers, token_for, Fixture, Stubs,
};

#[tokio::test]
#[serial]
async fn backfill_delivery_customers() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let body = serde_json::json!({
            "sales_order_id": Fixture::SalesOrder.id(),
            "warehouse_id": Fixture::Warehouse.id(),
            "delivery_date": "2026-10-18",
            "lines": [{"so_line_id": Fixture::SoldPaperLine.id(), "quantity": "1"}],
        });
        let path = "/v1/sales/deliveries";
        let (status, resp) = call(&request, "POST", path, &token, Some(body), None).await;
        assert_eq!(status, 201, "{resp}");
        let filtered = format!("{path}?customer_id={}", Fixture::Customer.id());
        assert_eq!(
            stored_customers(&ctx.db).await,
            vec![Some(Fixture::Customer.uuid())]
        );
        forget_customers(&ctx.db).await;
        // As from the command line, where no initializer registers the clients.
        let _ = ctx.shared_store.remove::<PeerClients>();
        let task = BackfillDeliveryCustomers;

        stubs.set_peers_down(true);
        task.run(&ctx, &Vars::default()).await.unwrap();
        assert_eq!(stored_customers(&ctx.db).await, vec![None]);

        stubs.set_peers_down(false);
        for _ in 0..2 {
            task.run(&ctx, &Vars::default()).await.unwrap();
            assert_eq!(
                stored_customers(&ctx.db).await,
                vec![Some(Fixture::Customer.uuid())]
            );
        }
        let (status, resp) = call(&request, "GET", &filtered, &token, None, None).await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["meta"]["pagination"]["total_items"], 1);
    })
    .await;
}
