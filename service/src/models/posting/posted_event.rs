use chrono::NaiveDate;
use serde::Serialize;
use uuid::Uuid;

use super::{Movement, PostedLine, PostedMovement, StockPosting};

/// The `data` of `goods_receipt.posted` and `delivery.posted`. Ids are plain
/// UUIDs and quantities and amounts decimal strings. Part of the event
/// contract: only add fields.
#[derive(Debug, Clone, Serialize)]
pub struct PostedEvent {
    pub tenant_id: Uuid,
    pub document_id: Uuid,
    pub number: String,
    pub date: NaiveDate,
    pub warehouse_id: Uuid,
    /// Goods receipts only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vendor_id: Option<Uuid>,
    /// The orders of the lines, in the order they first appear.
    pub order_ids: Vec<Uuid>,
    pub lines: Vec<PostedLine>,
    pub movements: Vec<PostedMovement>,
}

impl PostedEvent {
    /// The event of a document posted as `posting` said. Inventory answers one
    /// movement per line of a stocked item, in request order, which ties each
    /// movement to its line. `None` when the movements do not fit the lines.
    #[must_use]
    pub fn new(
        tenant_id: Uuid,
        document_id: Uuid,
        number: &str,
        vendor_id: Option<Uuid>,
        posting: &StockPosting,
        movements: &[Movement],
    ) -> Option<Self> {
        let mut order_ids = Vec::new();
        for line in &posting.lines {
            if !order_ids.contains(&line.order_id) {
                order_ids.push(line.order_id);
            }
        }
        let mut pending = movements.iter().peekable();
        let mut tied = Vec::with_capacity(movements.len());
        for line in &posting.lines {
            // An item is stocked or not on every line of it, so the next
            // movement belongs to the next line of its item.
            let Some(movement) = pending.next_if(|m| Some(m.item_id) == line.item_id) else {
                continue;
            };
            tied.push(PostedMovement {
                line_id: line.line_id,
                order_line_id: line.order_line_id,
                item_id: movement.item_id,
                quantity: movement.quantity.clone(),
                unit_cost: movement.unit_cost.clone(),
                value: movement.value.clone(),
                currency: movement
                    .unit_cost
                    .as_ref()
                    .and_then(|_| line.currency.clone()),
            });
        }
        if pending.next().is_some() {
            return None;
        }
        Some(Self {
            tenant_id,
            document_id,
            number: number.to_string(),
            date: posting.date,
            warehouse_id: posting.warehouse_id,
            vendor_id,
            order_ids,
            lines: posting
                .lines
                .iter()
                .map(|line| PostedLine {
                    line_id: line.line_id,
                    order_id: line.order_id,
                    order_line_id: line.order_line_id,
                    item_id: line.item_id,
                    quantity: line.quantity.clone(),
                })
                .collect(),
            movements: tied,
        })
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use uuid::Uuid;

    use super::PostedEvent;
    use crate::models::posting::{Movement, PostingLine, StockPosting};

    fn line(number: u128, item: u128) -> PostingLine {
        PostingLine {
            line_id: Uuid::from_u128(number),
            order_id: Uuid::from_u128(100),
            order_line_id: Uuid::from_u128(200 + number),
            item_id: Some(Uuid::from_u128(item)),
            quantity: "1.00".to_string(),
            unit_cost: Some("2.0000".to_string()),
            currency: Some("IDR".to_string()),
        }
    }

    fn movement(item: u128) -> Movement {
        Movement {
            item_id: Uuid::from_u128(item),
            quantity: "1.00".to_string(),
            unit_cost: Some("2.0000".to_string()),
            value: Some("2.00".to_string()),
        }
    }

    fn event(movements: &[Movement]) -> Option<PostedEvent> {
        let posting = StockPosting {
            date: NaiveDate::from_ymd_opt(2026, 10, 17).unwrap(),
            warehouse_id: Uuid::from_u128(1),
            lines: vec![line(1, 7), line(2, 8), line(3, 7)],
        };
        PostedEvent::new(
            Uuid::nil(),
            Uuid::nil(),
            "GR-2026-00001",
            None,
            &posting,
            movements,
        )
    }

    #[test]
    fn movements_are_tied_to_their_lines() {
        // Item 8 is not stocked.
        let event = event(&[movement(7), movement(7)]).unwrap();
        let lines: Vec<Uuid> = event.movements.iter().map(|m| m.line_id).collect();
        assert_eq!(lines, [Uuid::from_u128(1), Uuid::from_u128(3)]);
        assert_eq!(event.order_ids, [Uuid::from_u128(100)]);
    }

    #[test]
    fn movements_that_fit_no_line_are_refused() {
        assert!(event(&[movement(9)]).is_none());
    }
}
