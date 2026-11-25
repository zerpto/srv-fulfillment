//! Handlers of the signed download links of receipt files
//! (`/v1/purchasing/receipt-files`).

mod download;
mod download_query;

pub use download::download;
pub use download_query::DownloadQuery;
