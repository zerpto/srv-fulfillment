use zerpto_core::{http::problem::Problem, storage::file_links::FileLinks};

/// The signed download link of a file kept with a receipt (its delivery note
/// or an evidence file), served by
/// `GET /v1/purchasing/receipt-files/{id}/download?token=`. The link works
/// without signing in for 15 minutes, and only for that file.
#[derive(Debug, Clone, Copy)]
pub struct ReceiptFileLink;

impl ReceiptFileLink {
    /// Keeps a link to a receipt file from opening any other kind of file.
    pub const PURPOSE: &'static str = "receipt-file";
    /// Where the files are served.
    pub const ROUTE: &'static str = "/v1/purchasing/receipt-files";

    /// The link to the file with API id `id`.
    ///
    /// # Errors
    ///
    /// When the link cannot be signed.
    pub fn url(links: &FileLinks<'_>, id: &str) -> Result<String, Problem> {
        links.download_url(id, Self::PURPOSE, Self::ROUTE)
    }
}
