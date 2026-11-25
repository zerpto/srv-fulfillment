use sea_orm::{sea_query::Expr, DatabaseConnection, EntityTrait};
use uuid::Uuid;
use zerpto_fulfillment::models::deliveries::{Column, Entity};

/// Leaves every delivery without a stored customer, as the ones made before it
/// was kept are.
pub async fn forget_customers(db: &DatabaseConnection) {
    Entity::update_many()
        .col_expr(Column::CustomerId, Expr::value(Option::<Uuid>::None))
        .exec(db)
        .await
        .unwrap();
}
