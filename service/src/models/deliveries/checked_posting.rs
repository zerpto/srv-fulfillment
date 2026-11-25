use sea_orm::prelude::{DateTimeWithTimeZone, Decimal};
use uuid::Uuid;

use crate::models::posting::StockPosting;

/// A draft the peers allowed to be posted.
#[derive(Debug)]
pub struct CheckedPosting {
    /// When the draft that was checked last changed.
    pub updated_at: DateTimeWithTimeZone,
    /// (order line, quantity, quantity ordered) of each line.
    pub asked: Vec<(Uuid, Decimal, Decimal)>,
    pub posting: StockPosting,
}
