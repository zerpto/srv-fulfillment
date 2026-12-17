use async_trait::async_trait;
use loco_rs::{
    prelude::*,
    task::{Task, TaskInfo, Vars},
};

use crate::{
    grpc::peers::{self, PeerClients},
    models::deliveries::Model,
};

/// `cargo loco task deliveries:backfill_customer_id` stores the customer on the
/// deliveries made before it was kept, asking order once for each sales order.
///
/// Safe to run again: only rows without a customer are touched. Those order
/// cannot answer for are logged and left for the next run.
pub struct BackfillDeliveryCustomers;

#[async_trait]
impl Task for BackfillDeliveryCustomers {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "deliveries:backfill_customer_id".to_string(),
            detail: "Store the customer on deliveries that have none, asked from order."
                .to_string(),
        }
    }

    async fn run(&self, ctx: &AppContext, _vars: &Vars) -> Result<()> {
        // A task runs without the initializers, which register the clients.
        if ctx.shared_store.get::<PeerClients>().is_none() {
            ctx.shared_store.insert(PeerClients::build(ctx)?);
        }
        let mut filled = 0;
        let mut left = 0_u64;
        for (tenant_id, sales_order_id) in Model::orders_without_customer(&ctx.db).await? {
            // The peer client has logged why an answer failed.
            let customer_id = peers::sales_order(ctx, tenant_id, sales_order_id)
                .await
                .ok()
                .flatten()
                .and_then(|order| order.customer_id);
            let Some(customer_id) = customer_id else {
                tracing::warn!(
                    %tenant_id,
                    %sales_order_id,
                    "order gave no customer; its deliveries are left without one"
                );
                left += 1;
                continue;
            };
            filled += Model::set_missing_customer(&ctx.db, tenant_id, sales_order_id, customer_id)
                .await?;
        }
        tracing::info!(
            deliveries_filled = filled,
            sales_orders_left = left,
            "delivery customer backfill done"
        );
        Ok(())
    }
}
