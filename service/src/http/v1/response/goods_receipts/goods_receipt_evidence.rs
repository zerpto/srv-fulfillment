use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
// use zerpto_core::{http::problem::Problem, storage::file_links::FileLinks};

// use super::ReceiptFileLink;
// use crate::{http::IdKind, models::goods_receipt_evidences::Model};

/// A supporting file of a receipt.
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct GoodsReceiptEvidence {
    pub id: String,
    pub filename: String,
    pub content_type: String,
    /// Bytes.
    #[ts(type = "number")]
    pub size: i64,
    pub caption: Option<String>,
    /// Short-lived; fetch the receipt again once it expires.
    pub download_url: String,
    pub created_at: DateTime<Utc>,
}

// Files are off: fulfillment has no object storage. They are to go through relay.
// impl GoodsReceiptEvidence {
//     /// The evidence with a fresh download link.
//     ///
//     /// # Errors
//     ///
//     /// When the link cannot be signed.
//     pub fn new(evidence: &Model, links: &FileLinks<'_>) -> Result<Self, Problem> {
//         let id = IdKind::Evidence.ids().encode(&evidence.id);
//         Ok(Self {
//             download_url: ReceiptFileLink::url(links, &id)?,
//             id,
//             filename: evidence.filename.clone(),
//             content_type: evidence.content_type.clone(),
//             size: evidence.size,
//             caption: evidence.caption.clone(),
//             created_at: evidence.created_at.with_timezone(&Utc),
//         })
//     }
// }
