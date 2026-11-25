use axum::body::Bytes;
use loco_rs::{prelude::*, storage::Storage};
use zerpto_core::storage::files::Files;

use super::Model;

impl Model {
    /// The file's content.
    ///
    /// # Errors
    ///
    /// When the file cannot be read.
    pub async fn read(&self, storage: &Storage) -> ModelResult<Bytes> {
        Files::new(storage).read(&self.storage_path).await
    }
}
