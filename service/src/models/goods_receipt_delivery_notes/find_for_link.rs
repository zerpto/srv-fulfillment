use loco_rs::prelude::*;

use super::{Entity, Model};

impl Model {
    /// The delivery note with this `id` in any tenant, for a signed download link,
    /// which already proves the right to read it.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find_for_link<C: ConnectionTrait>(db: &C, id: Uuid) -> ModelResult<Option<Self>> {
        Ok(Entity::find_by_id(id).one(db).await?)
    }
}
