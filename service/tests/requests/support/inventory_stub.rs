use sea_orm::prelude::Decimal;
use tonic::{Request, Response, Status};
use zerpto_proto::inventory::v1::{
    items_server::Items, stock_postings_server::StockPostings, warehouses_server::Warehouses,
    BatchGetItemsRequest, BatchGetItemsResponse, BatchGetWarehousesRequest,
    BatchGetWarehousesResponse, GetWarehouseRequest, GetWarehouseResponse, Item, ItemStatus,
    ItemType, PostStockMovementsRequest, PostStockMovementsResponse, PostedStockMovement,
    StockPostingOutcome, Warehouse, WarehouseStatus,
};

use super::{stub::Stub, Fixture};

#[tonic::async_trait]
impl Items for Stub {
    async fn batch_get_items(
        &self,
        request: Request<BatchGetItemsRequest>,
    ) -> Result<Response<BatchGetItemsResponse>, Status> {
        self.peer()?;
        let ids = request.into_inner().item_ids;
        let items = [
            (Fixture::Item, "PAPER", ItemType::Goods),
            (Fixture::ServiceItem, "SVC", ItemType::Service),
        ]
        .into_iter()
        .filter(|(item, ..)| ids.contains(&item.uuid().to_string()))
        .map(|(item, sku, item_type)| Item {
            item_id: item.uuid().to_string(),
            status: ItemStatus::Active.into(),
            is_stocked: item == Fixture::Item,
            sku: sku.to_string(),
            name: sku.to_string(),
            item_type: item_type.into(),
            ..Default::default()
        })
        .collect();
        Ok(Response::new(BatchGetItemsResponse { items }))
    }
}

#[tonic::async_trait]
impl Warehouses for Stub {
    async fn get_warehouse(
        &self,
        request: Request<GetWarehouseRequest>,
    ) -> Result<Response<GetWarehouseResponse>, Status> {
        self.peer()?;
        let id = request.into_inner().warehouse_id;
        let is = |fixture: Fixture| id == fixture.uuid().to_string();
        let status = if is(Fixture::Warehouse) || is(Fixture::EmptyWarehouse) {
            WarehouseStatus::Active
        } else if is(Fixture::ArchivedWarehouse) {
            WarehouseStatus::Archived
        } else {
            WarehouseStatus::NotFound
        };
        let warehouse = (status != WarehouseStatus::NotFound).then(|| Warehouse {
            warehouse_id: id,
            code: "WH-1".to_string(),
            name: "Gudang 1".to_string(),
            ..Default::default()
        });
        Ok(Response::new(GetWarehouseResponse {
            status: status.into(),
            warehouse,
        }))
    }

    /// Fulfillment asks for one warehouse at a time.
    async fn batch_get_warehouses(
        &self,
        _request: Request<BatchGetWarehousesRequest>,
    ) -> Result<Response<BatchGetWarehousesResponse>, Status> {
        Err(Status::unimplemented("not used by fulfillment"))
    }
}

/// Applies postings once per source, as the contract says.
#[tonic::async_trait]
impl StockPostings for Stub {
    async fn post_stock_movements(
        &self,
        request: Request<PostStockMovementsRequest>,
    ) -> Result<Response<PostStockMovementsResponse>, Status> {
        self.peer()?;
        let request = request.into_inner();
        let mut state = self.0.lock().unwrap();
        state.requests.push(request.clone());
        let outcome = |outcome: StockPostingOutcome| PostStockMovementsResponse {
            outcome: outcome.into(),
            ..Default::default()
        };
        if let Some((applied, reply)) = state.postings.get(&request.source_id) {
            return Ok(Response::new(if *applied == request {
                reply.clone()
            } else {
                outcome(StockPostingOutcome::SourceConflict)
            }));
        }
        let stocked = Fixture::Item.uuid().to_string();
        let warehouse = request.warehouse_id.parse().unwrap();
        let mut on_hand = state.on_hand.get(&warehouse).copied().unwrap_or_default();
        let mut movements = Vec::new();
        for line in request.lines.iter().filter(|l| l.item_id == stocked) {
            let quantity: Decimal = line.quantity.parse().unwrap();
            on_hand += quantity;
            if on_hand < Decimal::ZERO {
                return Ok(Response::new(outcome(
                    StockPostingOutcome::InsufficientStock,
                )));
            }
            let unit_cost = line
                .unit_cost
                .clone()
                .unwrap_or_else(|| "52000.0000".to_string());
            let value = quantity * unit_cost.parse::<Decimal>().unwrap();
            movements.push(PostedStockMovement {
                item_id: line.item_id.clone(),
                quantity: line.quantity.clone(),
                unit_cost: Some(unit_cost),
                value: Some(format!("{:.2}", value.round_dp(2))),
            });
        }
        state.on_hand.insert(warehouse, on_hand);
        let reply = PostStockMovementsResponse {
            outcome: StockPostingOutcome::Posted.into(),
            movements,
            ..Default::default()
        };
        state
            .postings
            .insert(request.source_id.clone(), (request, reply.clone()));
        if std::mem::take(&mut state.lose_next_reply) {
            return Err(Status::unavailable("the answer was lost"));
        }
        Ok(Response::new(reply))
    }
}
