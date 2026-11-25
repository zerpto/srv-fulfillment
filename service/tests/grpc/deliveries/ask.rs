use loco_rs::app::AppContext;
use tonic::Status;
use zerpto_fulfillment::grpc::deliveries::DeliveriesService;
use zerpto_proto::fulfillment::v1::{
    deliveries_server::Deliveries, Delivery, DeliveryLineRef, GetDeliveryRequest,
    ListPostedDeliveryLinesRequest,
};

/// `ListPostedDeliveryLines` as a caller sees it, without a network.
pub async fn lines(
    ctx: &AppContext,
    tenant: &str,
    sales_order_id: &str,
    delivery_ids: &[&str],
) -> Result<Vec<DeliveryLineRef>, Status> {
    DeliveriesService::new(ctx.clone())
        .list_posted_delivery_lines(tonic::Request::new(ListPostedDeliveryLinesRequest {
            tenant_id: tenant.to_string(),
            sales_order_id: sales_order_id.to_string(),
            delivery_ids: delivery_ids.iter().map(ToString::to_string).collect(),
        }))
        .await
        .map(|response| response.into_inner().lines)
}

/// `GetDelivery` as a caller sees it, without a network.
pub async fn delivery(
    ctx: &AppContext,
    tenant: &str,
    delivery_id: &str,
) -> Result<Option<Delivery>, Status> {
    DeliveriesService::new(ctx.clone())
        .get_delivery(tonic::Request::new(GetDeliveryRequest {
            tenant_id: tenant.to_string(),
            delivery_id: delivery_id.to_string(),
        }))
        .await
        .map(|response| response.into_inner().delivery)
}
