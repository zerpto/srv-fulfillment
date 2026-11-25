use sea_orm::prelude::Decimal;
use tonic::transport::Server;
use zerpto_proto::{
    accounting::v1::periods_server::PeriodsServer,
    iam::v1::authorization_server::AuthorizationServer,
    inventory::v1::{
        items_server::ItemsServer, stock_postings_server::StockPostingsServer,
        warehouses_server::WarehousesServer, PostStockMovementsRequest,
    },
    order::v1::{
        purchase_orders_server::PurchaseOrdersServer, sales_orders_server::SalesOrdersServer,
        PurchaseOrderStatus, SalesOrderStatus,
    },
    partner::v1::vendors_server::VendorsServer,
};

use super::{stub::Stub, Fixture};

/// IAM and every peer, running until dropped.
pub struct Stubs {
    stub: Stub,
    server: tokio::task::JoinHandle<()>,
}

impl Stubs {
    pub async fn start() -> Self {
        let stub = Stub::default();
        let addr = "127.0.0.1:18810".parse().unwrap();
        let router = Server::builder()
            .add_service(AuthorizationServer::new(stub.clone()))
            .add_service(VendorsServer::new(stub.clone()))
            .add_service(PeriodsServer::new(stub.clone()))
            .add_service(ItemsServer::new(stub.clone()))
            .add_service(WarehousesServer::new(stub.clone()))
            .add_service(StockPostingsServer::new(stub.clone()))
            .add_service(PurchaseOrdersServer::new(stub.clone()))
            .add_service(SalesOrdersServer::new(stub.clone()));
        let server = tokio::spawn(async move {
            router.serve(addr).await.unwrap();
        });
        // Lets the server bind before the first call.
        tokio::task::yield_now().await;
        Self { stub, server }
    }

    pub fn set_peers_down(&self, down: bool) {
        self.stub.0.lock().unwrap().peers_down = down;
    }

    pub fn close_period(&self, closed: bool) {
        self.stub.0.lock().unwrap().period_closed = closed;
    }

    pub fn set_purchase_order_status(&self, status: PurchaseOrderStatus) {
        self.stub.0.lock().unwrap().purchase_order_status = status;
    }

    pub fn set_sales_order_status(&self, status: SalesOrderStatus) {
        self.stub.0.lock().unwrap().sales_order_status = status;
    }

    /// The next stock posting is applied, but the caller gets an error.
    pub fn lose_next_reply(&self) {
        self.stub.0.lock().unwrap().lose_next_reply = true;
    }

    /// The quantity of `Fixture::Item` in `warehouse`.
    pub fn on_hand(&self, warehouse: Fixture) -> Decimal {
        let state = self.stub.0.lock().unwrap();
        state
            .on_hand
            .get(&warehouse.uuid())
            .copied()
            .unwrap_or_default()
    }

    /// Every stock posting asked for.
    pub fn requests(&self) -> Vec<PostStockMovementsRequest> {
        self.stub.0.lock().unwrap().requests.clone()
    }
}

impl Drop for Stubs {
    fn drop(&mut self) {
        self.server.abort();
    }
}
