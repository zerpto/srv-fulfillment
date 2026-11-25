use uuid::Uuid;

/// A movement inventory applied, as it answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Movement {
    pub item_id: Uuid,
    /// Signed.
    pub quantity: String,
    pub unit_cost: Option<String>,
    pub value: Option<String>,
}
