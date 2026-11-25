use loco_rs::prelude::*;

/// Takes the tenant's transaction-scoped advisory lock. Every transaction that
/// counts what is received or delivered and then writes holds it, so two never
/// count the same room on an order line.
///
/// # Errors
///
/// When the statement fails.
pub async fn lock_tenant<C: ConnectionTrait>(db: &C, tenant_id: Uuid) -> Result<(), DbErr> {
    // Only a UUID goes into the statement.
    db.execute_unprepared(&format!(
        "SELECT pg_advisory_xact_lock(hashtextextended('fulfillment:{tenant_id}', 0))"
    ))
    .await?;
    Ok(())
}
