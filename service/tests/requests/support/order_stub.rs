use tonic::{Request, Response, Status};
use zerpto_proto::order::v1::{
    purchase_orders_server::PurchaseOrders, sales_orders_server::SalesOrders,
    BatchGetPurchaseOrderLinesRequest, BatchGetPurchaseOrderLinesResponse,
    BatchGetPurchaseOrdersRequest, BatchGetPurchaseOrdersResponse, GetSalesOrderRequest,
    GetSalesOrderResponse, PurchaseOrder, PurchaseOrderLine, PurchaseOrderLineRef, SalesOrder,
    SalesOrderLine,
};

use super::{stub::Stub, Fixture};

/// (order, line, item, quantity, subtotal)
const PURCHASE_LINES: [(Fixture, Fixture, Fixture, &str, &str); 3] = [
    (
        Fixture::PurchaseOrder,
        Fixture::PaperLine,
        Fixture::Item,
        "100.00",
        "5200000.00",
    ),
    (
        Fixture::PurchaseOrder,
        Fixture::ServiceLine,
        Fixture::ServiceItem,
        "5.00",
        "500000.00",
    ),
    (
        Fixture::SecondPurchaseOrder,
        Fixture::SecondLine,
        Fixture::Item,
        "10.00",
        "520000.00",
    ),
];

#[tonic::async_trait]
impl PurchaseOrders for Stub {
    async fn batch_get_purchase_order_lines(
        &self,
        request: Request<BatchGetPurchaseOrderLinesRequest>,
    ) -> Result<Response<BatchGetPurchaseOrderLinesResponse>, Status> {
        self.peer()?;
        let ids = request.into_inner().line_ids;
        let status = self.0.lock().unwrap().purchase_order_status;
        let lines = PURCHASE_LINES
            .iter()
            .filter(|(_, line, ..)| ids.contains(&line.uuid().to_string()))
            .map(
                |(order, line, item, quantity, subtotal)| PurchaseOrderLineRef {
                    line_id: line.uuid().to_string(),
                    purchase_order_id: order.uuid().to_string(),
                    status: status.into(),
                    vendor_id: Fixture::Vendor.uuid().to_string(),
                    item_id: Some(item.uuid().to_string()),
                    quantity: (*quantity).to_string(),
                    line_subtotal: (*subtotal).to_string(),
                    currency: "IDR".to_string(),
                    ..Default::default()
                },
            )
            .collect();
        Ok(Response::new(BatchGetPurchaseOrderLinesResponse { lines }))
    }

    async fn batch_get_purchase_orders(
        &self,
        request: Request<BatchGetPurchaseOrdersRequest>,
    ) -> Result<Response<BatchGetPurchaseOrdersResponse>, Status> {
        self.peer()?;
        let ids = request.into_inner().purchase_order_ids;
        let status = self.0.lock().unwrap().purchase_order_status;
        let purchase_orders = [Fixture::PurchaseOrder, Fixture::SecondPurchaseOrder]
            .into_iter()
            .filter(|order| ids.contains(&order.uuid().to_string()))
            .map(|order| PurchaseOrder {
                purchase_order_id: order.uuid().to_string(),
                number: "PO-2026-00001".to_string(),
                vendor_id: Fixture::Vendor.uuid().to_string(),
                status: status.into(),
                order_date: "2026-10-10".to_string(),
                currency: "IDR".to_string(),
                lines: PURCHASE_LINES
                    .iter()
                    .filter(|(of, ..)| *of == order)
                    .map(|(_, line, item, quantity, subtotal)| PurchaseOrderLine {
                        line_id: line.uuid().to_string(),
                        item_id: Some(item.uuid().to_string()),
                        description: "Line".to_string(),
                        quantity: (*quantity).to_string(),
                        unit_price: "1.00".to_string(),
                        account_id: Fixture::Account.uuid().to_string(),
                        line_subtotal: (*subtotal).to_string(),
                        line_tax: "0.00".to_string(),
                        line_total: (*subtotal).to_string(),
                        received_quantity: "0.00".to_string(),
                        billed_quantity: "0.00".to_string(),
                        ..Default::default()
                    })
                    .collect(),
                subtotal: "0.00".to_string(),
                tax_total: "0.00".to_string(),
                total: "0.00".to_string(),
                down_payment_paid: "0.00".to_string(),
                down_payment_balance: "0.00".to_string(),
                ..Default::default()
            })
            .collect();
        Ok(Response::new(BatchGetPurchaseOrdersResponse {
            purchase_orders,
        }))
    }
}

#[tonic::async_trait]
impl SalesOrders for Stub {
    async fn get_sales_order(
        &self,
        request: Request<GetSalesOrderRequest>,
    ) -> Result<Response<GetSalesOrderResponse>, Status> {
        self.peer()?;
        let id = request.into_inner().sales_order_id;
        let status = self.0.lock().unwrap().sales_order_status;
        let line = |line: Fixture, item: Fixture, quantity: &str| SalesOrderLine {
            line_id: line.uuid().to_string(),
            item_id: Some(item.uuid().to_string()),
            quantity: quantity.to_string(),
            ..Default::default()
        };
        let sales_order = (id == Fixture::SalesOrder.uuid().to_string()).then(|| SalesOrder {
            sales_order_id: id,
            status: status.into(),
            customer_id: Fixture::Customer.uuid().to_string(),
            lines: vec![
                line(Fixture::SoldPaperLine, Fixture::Item, "50.00"),
                line(Fixture::SoldServiceLine, Fixture::ServiceItem, "2.00"),
            ],
            ..Default::default()
        });
        Ok(Response::new(GetSalesOrderResponse { sales_order }))
    }
}
