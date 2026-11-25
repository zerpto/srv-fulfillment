use axum::body::Bytes;
use loco_rs::{prelude::*, storage::Storage};
use zerpto_core::{
    helpers::clean_filename,
    storage::{
        files::Files,
        sniff::{FileError, Sniffed},
    },
};

use super::{Model, MAX_EVIDENCE_SIZE};
use crate::models::goods_receipt_evidences as evidences;

impl Model {
    /// Adds evidence files to the receipt: each one is appended. Nothing is
    /// added unless every file is accepted.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why a file was refused; the outer error is a failed
    /// write or query.
    pub async fn add_evidences(
        &self,
        db: &DatabaseConnection,
        storage: &Storage,
        uploads: &[(String, Bytes)],
    ) -> ModelResult<Result<(), FileError>> {
        let mut checked = Vec::with_capacity(uploads.len());
        for (filename, bytes) in uploads {
            if bytes.len() > MAX_EVIDENCE_SIZE {
                return Ok(Err(FileError::TooLarge));
            }
            let Some(found) = Sniffed::evidence(bytes) else {
                return Ok(Err(FileError::UnsupportedFileType));
            };
            checked.push((filename, bytes, found));
        }
        let files = Files::new(storage);
        let txn = db.begin().await?;
        for (filename, bytes, found) in checked {
            let id = Uuid::now_v7();
            let path = files
                .store(
                    "goods-receipts",
                    &self.tenant_id,
                    &id,
                    found.extension,
                    bytes,
                )
                .await?;
            evidences::ActiveModel {
                id: ActiveValue::set(id),
                tenant_id: ActiveValue::set(self.tenant_id),
                goods_receipt_id: ActiveValue::set(self.id),
                filename: ActiveValue::set(clean_filename(filename, "evidence", found.extension)),
                content_type: ActiveValue::set(found.content_type.to_string()),
                size: ActiveValue::set(i64::try_from(bytes.len()).unwrap_or(i64::MAX)),
                storage_path: ActiveValue::set(path),
                ..Default::default()
            }
            .insert(&txn)
            .await?;
        }
        txn.commit().await?;
        Ok(Ok(()))
    }
}
