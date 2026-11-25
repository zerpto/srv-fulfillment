use serde::Deserialize;

/// The query of a signed download link.
#[derive(Debug, Deserialize)]
pub struct DownloadQuery {
    /// The signed token the receipt handed out with the link.
    pub token: String,
}
