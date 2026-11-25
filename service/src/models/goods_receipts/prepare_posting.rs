use std::collections::BTreeSet;

use loco_rs::app::AppContext;
use sea_orm::prelude::Decimal;
use uuid::Uuid;
use zerpto_core::{helpers::format_amount, http::problem::Problem};

use super::{CheckedPosting, Model, ReceiptError};
use crate::{
    grpc::peers,
    models::posting::{PostingLine, StockPosting},
};

impl Model {
    /// Asks accounting whether the period is open and order whether every line
    /// can still be received, and writes down what inventory will be asked.
    /// Calls peers, so never run it inside a database transaction.
    ///
    /// # Errors
    ///
    /// `422 period_closed`, `409 order_not_receivable`, `503` when a peer
    /// cannot answer.
    pub async fn prepare_posting(&self, ctx: &AppContext) -> Result<CheckedPosting, Problem> {
        if peers::period_closed(ctx, self.tenant_id, self.received_date).await? {
            return Err(ReceiptError::PeriodClosed.into());
        }
        let lines = self.lines(&ctx.db).await?;
        let ids: Vec<Uuid> = lines
            .iter()
            .map(|l| l.purchase_order_line_id)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let found = peers::purchase_order_lines(ctx, self.tenant_id, &ids).await?;
        let mut asked = Vec::with_capacity(lines.len());
        let mut posted = Vec::with_capacity(lines.len());
        for line in lines {
            // An order line that is gone can take nothing.
            let ordered = found
                .get(&line.purchase_order_line_id)
                .filter(|ordered| ordered.receivable)
                .ok_or(ReceiptError::OrderNotReceivable)?;
            asked.push((line.purchase_order_line_id, line.quantity, ordered.quantity));
            // It comes in at what the order priced it, before tax.
            let unit_cost = (ordered.quantity > Decimal::ZERO).then(|| {
                format!(
                    "{:.4}",
                    (ordered.line_subtotal / ordered.quantity).round_dp(4)
                )
            });
            posted.push(PostingLine {
                line_id: line.id,
                order_id: line.purchase_order_id,
                order_line_id: line.purchase_order_line_id,
                item_id: line.item_id,
                quantity: format_amount(&line.quantity),
                currency: unit_cost.as_ref().map(|_| ordered.currency.clone()),
                unit_cost,
            });
        }
        Ok(CheckedPosting {
            updated_at: self.updated_at,
            asked,
            posting: StockPosting {
                date: self.received_date,
                warehouse_id: self.warehouse_id,
                lines: posted,
            },
        })
    }
}
