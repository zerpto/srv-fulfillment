use loco_rs::app::AppContext;
use zerpto_core::{helpers::format_amount, http::problem::Problem};

use super::{CheckedPosting, DeliveryError, Model};
use crate::{
    grpc::peers,
    models::posting::{PostingLine, StockPosting},
};

impl Model {
    /// Asks accounting whether the period is open and order whether it still
    /// takes deliveries, and writes down what inventory will be asked. Calls
    /// peers, so never run it inside a database transaction.
    ///
    /// # Errors
    ///
    /// `422 period_closed` or `unknown_order_line`, `409
    /// order_not_confirmed`, `503` when a peer cannot answer.
    pub async fn prepare_posting(&self, ctx: &AppContext) -> Result<CheckedPosting, Problem> {
        if peers::period_closed(ctx, self.tenant_id, self.delivery_date).await? {
            return Err(DeliveryError::PeriodClosed.into());
        }
        let order = peers::sales_order(ctx, self.tenant_id, self.sales_order_id)
            .await?
            .filter(|order| order.deliverable)
            .ok_or(DeliveryError::OrderNotConfirmed)?;
        let lines = self.lines(&ctx.db).await?;
        let mut asked = Vec::with_capacity(lines.len());
        let mut posted = Vec::with_capacity(lines.len());
        for line in lines {
            let ordered = order
                .lines
                .get(&line.sales_order_line_id)
                .ok_or(DeliveryError::UnknownOrderLine)?;
            asked.push((line.sales_order_line_id, line.quantity, ordered.quantity));
            posted.push(PostingLine {
                line_id: line.id,
                order_id: self.sales_order_id,
                order_line_id: line.sales_order_line_id,
                item_id: line.item_id,
                quantity: format_amount(&line.quantity),
                // Inventory values what leaves at its average cost.
                unit_cost: None,
                currency: None,
            });
        }
        Ok(CheckedPosting {
            updated_at: self.updated_at,
            asked,
            posting: StockPosting {
                date: self.delivery_date,
                warehouse_id: self.warehouse_id,
                lines: posted,
            },
        })
    }
}
