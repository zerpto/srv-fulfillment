use sea_orm::{DatabaseConnection, EntityTrait};
use uuid::Uuid;
use zerpto_fulfillment::models::deliveries::Entity;

/// The customer stored on each delivery.
pub async fn stored_customers(db: &DatabaseConnection) -> Vec<Option<Uuid>> {
    Entity::find()
        .all(db)
        .await
        .unwrap()
        .into_iter()
        .map(|delivery| delivery.customer_id)
        .collect()
}
