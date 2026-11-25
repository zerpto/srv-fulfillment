use axum::body::Bytes;
use loco_rs::{prelude::*, storage::Storage};
use zerpto_core::{
    helpers::clean_filename,
    storage::{
        files::Files,
        sniff::{FileError, Sniffed},
    },
};

use super::{Model, MAX_DELIVERY_NOTE_SIZE};
use crate::models::goods_receipt_delivery_notes as notes;

impl Model {
    /// Attaches the delivery note, replacing the one there. Works on a
    /// receipt in any status.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why the file was refused; the outer error is a
    /// failed write or query.
    pub async fn attach_delivery_note(
        &self,
        db: &DatabaseConnection,
        storage: &Storage,
        filename: &str,
        bytes: &Bytes,
    ) -> ModelResult<Result<(), FileError>> {
        if bytes.len() > MAX_DELIVERY_NOTE_SIZE {
            return Ok(Err(FileError::TooLarge));
        }
        let Some(found) = Sniffed::document(bytes) else {
            return Ok(Err(FileError::UnsupportedFileType));
        };
        let files = Files::new(storage);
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
        let txn = db.begin().await?;
        // Two uploads at once replace one after the other.
        Self::lock(&txn, self.tenant_id, self.id).await?;
        let previous = notes::Entity::find()
            .filter(notes::Column::TenantId.eq(self.tenant_id))
            .filter(notes::Column::GoodsReceiptId.eq(self.id))
            .one(&txn)
            .await?;
        if let Some(previous) = &previous {
            notes::Entity::delete_by_id(previous.id).exec(&txn).await?;
        }
        notes::ActiveModel {
            id: ActiveValue::set(id),
            tenant_id: ActiveValue::set(self.tenant_id),
            goods_receipt_id: ActiveValue::set(self.id),
            filename: ActiveValue::set(clean_filename(filename, "delivery-note", found.extension)),
            content_type: ActiveValue::set(found.content_type.to_string()),
            size: ActiveValue::set(i64::try_from(bytes.len()).unwrap_or(i64::MAX)),
            storage_path: ActiveValue::set(path),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
        txn.commit().await?;
        if let Some(previous) = previous {
            files.remove(&previous.storage_path).await;
        }
        Ok(Ok(()))
    }
}
