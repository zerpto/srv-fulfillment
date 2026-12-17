use loco_rs::{app::AppContext, model::ModelError};
use tonic::{Request, Response, Status};
use zerpto_proto::fulfillment::v1::{
    goods_receipts_server::GoodsReceipts, BatchGetGoodsReceiptLinesRequest,
    BatchGetGoodsReceiptLinesResponse, ListPostedGoodsReceiptLinesRequest,
    ListPostedGoodsReceiptLinesResponse,
};

use super::{describe_line::describe_line, page_token};
use crate::{
    grpc::{parse_id::parse_id, query_failed::query_failed},
    models::goods_receipts,
};

/// The most line ids one `BatchGetGoodsReceiptLines` may ask about, and the
/// most lines of one page of `ListPostedGoodsReceiptLines`.
pub const MAX_LINES: usize = 500;

/// Serves `zerpto.fulfillment.v1.GoodsReceipts`.
///
/// Reads only, scoped by the request's tenant. An unknown, foreign or malformed id is a normal answer
/// without the record; too many ids or a page token this service did not
/// write is `INVALID_ARGUMENT`, a failed query `INTERNAL`.
pub struct GoodsReceiptsService {
    ctx: AppContext,
}

impl GoodsReceiptsService {
    /// The context holds the database.
    #[must_use]
    pub const fn new(ctx: AppContext) -> Self {
        Self { ctx }
    }
}

#[tonic::async_trait]
impl GoodsReceipts for GoodsReceiptsService {
    async fn batch_get_goods_receipt_lines(
        &self,
        request: Request<BatchGetGoodsReceiptLinesRequest>,
    ) -> Result<Response<BatchGetGoodsReceiptLinesResponse>, Status> {
        let request = request.into_inner();
        if request.line_ids.len() > MAX_LINES {
            return Err(Status::invalid_argument(
                "line_ids must hold at most 500 ids",
            ));
        }
        let Some(tenant_id) = parse_id(&request.tenant_id) else {
            return Ok(Response::new(BatchGetGoodsReceiptLinesResponse::default()));
        };
        let ids = request
            .line_ids
            .iter()
            .filter_map(|id| parse_id(id))
            .collect();
        let lines = goods_receipts::Model::lines_by_id(&self.ctx.db, tenant_id, ids)
            .await
            .map_err(|err: ModelError| query_failed("batch_get_goods_receipt_lines", &err))?
            .into_iter()
            .map(describe_line)
            .collect::<Result<_, _>>()?;
        Ok(Response::new(BatchGetGoodsReceiptLinesResponse { lines }))
    }

    async fn list_posted_goods_receipt_lines(
        &self,
        request: Request<ListPostedGoodsReceiptLinesRequest>,
    ) -> Result<Response<ListPostedGoodsReceiptLinesResponse>, Status> {
        let request = request.into_inner();
        let size = match usize::try_from(request.page_size).unwrap_or(MAX_LINES) {
            0 => MAX_LINES,
            size if size <= MAX_LINES => size,
            _ => return Err(Status::invalid_argument("page_size must be at most 500")),
        };
        let after = match request.page_token.as_str() {
            "" => None,
            token => Some(
                page_token::read(token)
                    .ok_or_else(|| Status::invalid_argument("page_token is not valid"))?,
            ),
        };
        let (Some(tenant_id), Some(vendor_id)) =
            (parse_id(&request.tenant_id), parse_id(&request.vendor_id))
        else {
            return Ok(Response::new(ListPostedGoodsReceiptLinesResponse::default()));
        };
        let (found, more) = goods_receipts::Model::posted_lines_of_vendor(
            &self.ctx.db,
            tenant_id,
            vendor_id,
            after,
            size as u64,
        )
        .await
        .map_err(|err: ModelError| query_failed("list_posted_goods_receipt_lines", &err))?;
        let next_page_token = found
            .last()
            .filter(|_| more)
            .map(|last| page_token::write(last.receipt.id, last.line.position))
            .unwrap_or_default();
        let lines = found
            .into_iter()
            .map(describe_line)
            .collect::<Result<_, _>>()?;
        Ok(Response::new(ListPostedGoodsReceiptLinesResponse {
            lines,
            next_page_token,
        }))
    }
}
