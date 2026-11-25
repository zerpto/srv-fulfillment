use loco_rs::prelude::*;
use zerpto_core::{
    helpers::inline_response,
    http::problem::{ApiResult, Problem},
    storage::file_links::FileLinks,
};

use super::DownloadQuery;
use crate::{
    http::{v1::response::goods_receipts::ReceiptFileLink, IdKind},
    models::{goods_receipt_delivery_notes as notes, goods_receipt_evidences as evidences},
};

/// `GET /v1/purchasing/receipt-files/{id}/download`: a delivery note or an
/// evidence file, for whoever holds a live link from a receipt. No session:
/// the signed token names the file.
#[debug_handler]
pub async fn download(
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
    Query(query): Query<DownloadQuery>,
) -> ApiResult {
    FileLinks::new(&ctx).verify(&query.token, &id, ReceiptFileLink::PURPOSE)?;
    let missing = || Problem::not_found("No such file.");
    let (filename, content_type, bytes) =
        if let Some(note_id) = IdKind::DeliveryNote.ids().parse(&id) {
            let note = notes::Model::find_for_link(&ctx.db, note_id)
                .await?
                .ok_or_else(missing)?;
            let bytes = note.read(&ctx.storage).await?;
            (note.filename, note.content_type, bytes)
        } else {
            let evidence_id = IdKind::Evidence.ids().parse(&id).ok_or_else(missing)?;
            let evidence = evidences::Model::find_for_link(&ctx.db, evidence_id)
                .await?
                .ok_or_else(missing)?;
            let bytes = evidence.read(&ctx.storage).await?;
            (evidence.filename, evidence.content_type, bytes)
        };
    Ok(inline_response(&filename, &content_type, bytes))
}
