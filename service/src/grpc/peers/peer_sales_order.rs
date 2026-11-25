use std::collections::HashMap;

use uuid::Uuid;

use super::PeerSalesLine;

/// What this service needs to know about one of order's sales orders.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeerSalesOrder {
    /// The order is confirmed or partially delivered.
    pub deliverable: bool,
    /// Who the goods go to; `None` when order's answer names none.
    pub customer_id: Option<Uuid>,
    /// By line id.
    pub lines: HashMap<Uuid, PeerSalesLine>,
}
