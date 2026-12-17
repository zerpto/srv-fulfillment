use loco_rs::{app::AppContext, model::ModelError};
use tonic::{Request, Response, Status};
use uuid::Uuid;
use zerpto_proto::fulfillment::v1::{
    deliveries_server::Deliveries, GetDeliveryRequest, GetDeliveryResponse,
    ListPostedDeliveryLinesRequest, ListPostedDeliveryLinesResponse,
};

use super::{
    describe_delivery::describe_delivery, describe_line::describe_line, wire_status::wire_status,
};
use crate::{
    grpc::{parse_id::parse_id, peers, query_failed::query_failed},
    models::deliveries,
};

/// The most delivery ids one `ListPostedDeliveryLines` may ask about.
pub const MAX_DELIVERY_IDS: usize = 100;

/// Serves `zerpto.fulfillment.v1.Deliveries`.
///
/// Reads only, scoped by the request's tenant. An unknown, foreign or malformed id is a normal answer
/// without the record; too many ids is `INVALID_ARGUMENT`, a failed query
/// `INTERNAL`. `GetDelivery` asks order for the customer of a delivery that has
/// none stored, and answers `UNAVAILABLE` when order cannot name it.
pub struct DeliveriesService {
    ctx: AppContext,
}

impl DeliveriesService {
    /// The context holds the database and the clients of the peers.
    #[must_use]
    pub const fn new(ctx: AppContext) -> Self {
        Self { ctx }
    }

    /// The customer of the tenant's sales order, asked from order.
    async fn customer_of(&self, tenant_id: Uuid, sales_order_id: Uuid) -> Result<Uuid, Status> {
        let unavailable = || Status::unavailable("The sales order could not be read.");
        peers::sales_order(&self.ctx, tenant_id, sales_order_id)
            .await
            // The peer client has logged why.
            .map_err(|_| unavailable())?
            .and_then(|order| order.customer_id)
            .ok_or_else(|| {
                tracing::error!(%sales_order_id, "order names no customer for a delivery's order");
                unavailable()
            })
    }
}

#[tonic::async_trait]
impl Deliveries for DeliveriesService {
    async fn list_posted_delivery_lines(
        &self,
        request: Request<ListPostedDeliveryLinesRequest>,
    ) -> Result<Response<ListPostedDeliveryLinesResponse>, Status> {
        let request = request.into_inner();
        if request.delivery_ids.len() > MAX_DELIVERY_IDS {
            return Err(Status::invalid_argument(
                "delivery_ids must hold at most 100 ids",
            ));
        }
        let (Some(tenant_id), Some(sales_order_id)) = (
            parse_id(&request.tenant_id),
            parse_id(&request.sales_order_id),
        ) else {
            return Ok(Response::new(ListPostedDeliveryLinesResponse::default()));
        };
        // Decided by what was sent: ids that are all malformed name no
        // delivery, they do not ask for every posted one.
        let only = (!request.delivery_ids.is_empty()).then(|| {
            request
                .delivery_ids
                .iter()
                .filter_map(|id| parse_id(id))
                .collect()
        });
        let failed = |err: ModelError| query_failed("list_posted_delivery_lines", &err);
        let found =
            deliveries::Model::list_for_order(&self.ctx.db, tenant_id, sales_order_id, only)
                .await
                .map_err(failed)?;
        let details = deliveries::Model::details(&self.ctx.db, tenant_id, found)
            .await
            .map_err(failed)?;
        let mut lines = Vec::new();
        for detail in details {
            let status = wire_status(&detail.delivery.status)?;
            lines.extend(
                detail
                    .lines
                    .into_iter()
                    .map(|line| describe_line(&detail.delivery, status, &line)),
            );
        }
        Ok(Response::new(ListPostedDeliveryLinesResponse { lines }))
    }

    async fn get_delivery(
        &self,
        request: Request<GetDeliveryRequest>,
    ) -> Result<Response<GetDeliveryResponse>, Status> {
        let request = request.into_inner();
        let (Some(tenant_id), Some(id)) =
            (parse_id(&request.tenant_id), parse_id(&request.delivery_id))
        else {
            return Ok(Response::new(GetDeliveryResponse::default()));
        };
        let failed = |err: ModelError| query_failed("get_delivery", &err);
        let Some(delivery) = deliveries::Model::find_for_tenant(&self.ctx.db, tenant_id, id)
            .await
            .map_err(failed)?
        else {
            return Ok(Response::new(GetDeliveryResponse::default()));
        };
        let customer_id = match delivery.customer_id {
            Some(customer_id) => customer_id,
            // Not backfilled yet.
            None => self.customer_of(tenant_id, delivery.sales_order_id).await?,
        };
        let detail = deliveries::Model::detail(&self.ctx.db, delivery)
            .await
            .map_err(failed)?;
        Ok(Response::new(GetDeliveryResponse {
            delivery: Some(describe_delivery(detail, customer_id)?),
        }))
    }
}
