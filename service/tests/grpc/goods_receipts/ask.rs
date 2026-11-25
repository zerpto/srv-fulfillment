use loco_rs::app::AppContext;
use tonic::Status;
use zerpto_fulfillment::grpc::goods_receipts::GoodsReceiptsService;
use zerpto_proto::fulfillment::v1::{
    goods_receipts_server::GoodsReceipts, BatchGetGoodsReceiptLinesRequest, GoodsReceiptLineRef,
    ListPostedGoodsReceiptLinesRequest, ListPostedGoodsReceiptLinesResponse,
};

/// `BatchGetGoodsReceiptLines` as a caller sees it, without a network.
pub async fn by_id(
    ctx: &AppContext,
    tenant: &str,
    line_ids: &[&str],
) -> Result<Vec<GoodsReceiptLineRef>, Status> {
    GoodsReceiptsService::new(ctx.clone())
        .batch_get_goods_receipt_lines(tonic::Request::new(BatchGetGoodsReceiptLinesRequest {
            tenant_id: tenant.to_string(),
            line_ids: line_ids.iter().map(ToString::to_string).collect(),
        }))
        .await
        .map(|response| response.into_inner().lines)
}

/// One page of `ListPostedGoodsReceiptLines`.
pub async fn posted(
    ctx: &AppContext,
    tenant: &str,
    vendor: &str,
    page_size: u32,
    page_token: &str,
) -> Result<ListPostedGoodsReceiptLinesResponse, Status> {
    GoodsReceiptsService::new(ctx.clone())
        .list_posted_goods_receipt_lines(tonic::Request::new(ListPostedGoodsReceiptLinesRequest {
            tenant_id: tenant.to_string(),
            vendor_id: vendor.to_string(),
            page_size,
            page_token: page_token.to_string(),
        }))
        .await
        .map(tonic::Response::into_inner)
}
