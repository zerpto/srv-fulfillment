use std::collections::HashMap;

use sea_orm::prelude::Decimal;
use uuid::Uuid;
use zerpto_proto::{
    inventory::v1::{PostStockMovementsRequest, PostStockMovementsResponse},
    order::v1::{PurchaseOrderStatus, SalesOrderStatus},
};

use super::Fixture;

/// What a test can change or look at while the stand-ins run.
#[derive(Debug)]
pub struct StubState {
    /// Every peer but IAM answers `unimplemented`, as while those services do
    /// not serve their contracts.
    pub peers_down: bool,
    pub period_closed: bool,
    pub purchase_order_status: PurchaseOrderStatus,
    pub sales_order_status: SalesOrderStatus,
    /// The quantity of `Fixture::Item` in each warehouse.
    pub on_hand: HashMap<Uuid, Decimal>,
    /// The applied postings, by source id.
    pub postings: HashMap<String, (PostStockMovementsRequest, PostStockMovementsResponse)>,
    /// Every posting request received.
    pub requests: Vec<PostStockMovementsRequest>,
    /// The next posting is applied but its answer is lost.
    pub lose_next_reply: bool,
}

impl Default for StubState {
    fn default() -> Self {
        Self {
            peers_down: false,
            period_closed: false,
            purchase_order_status: PurchaseOrderStatus::Approved,
            sales_order_status: SalesOrderStatus::Confirmed,
            on_hand: HashMap::from([(Fixture::Warehouse.uuid(), Decimal::from(100))]),
            postings: HashMap::new(),
            requests: Vec::new(),
            lose_next_reply: false,
        }
    }
}
