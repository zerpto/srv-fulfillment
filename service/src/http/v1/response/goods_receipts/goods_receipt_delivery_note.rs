use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
// use zerpto_core::{http::problem::Problem, storage::file_links::FileLinks};

// use super::ReceiptFileLink;
// use crate::{http::IdKind, models::goods_receipt_delivery_notes::Model};

/// The delivery note of a receipt (`FileAttachment` in the API contract).
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct GoodsReceiptDeliveryNote {
    pub id: String,
    pub filename: String,
    pub content_type: String,
    /// Bytes.
    #[ts(type = "number")]
    pub size: i64,
    /// Short-lived; fetch the receipt again once it expires.
    pub download_url: String,
    pub created_at: DateTime<Utc>,
}

// Files are off: fulfillment has no object storage. They are to go through relay.
// impl GoodsReceiptDeliveryNote {
//     /// The note with a fresh download link.
//     ///
//     /// # Errors
//     ///
//     /// When the link cannot be signed.
//     pub fn new(note: &Model, links: &FileLinks<'_>) -> Result<Self, Problem> {
//         let id = IdKind::DeliveryNote.ids().encode(&note.id);
//         Ok(Self {
//             download_url: ReceiptFileLink::url(links, &id)?,
//             id,
//             filename: note.filename.clone(),
//             content_type: note.content_type.clone(),
//             size: note.size,
//             created_at: note.created_at.with_timezone(&Utc),
//         })
//     }
// }
