use sea_orm::prelude::Decimal;
use validator::ValidationError;
use zerpto_core::{helpers::parse_amount, validation::failure};

/// A decimal above zero with at most two decimals, small enough to store.
/// Code `invalid_line`.
///
/// # Errors
///
/// `invalid_line`.
pub fn quantity(value: &str) -> Result<(), ValidationError> {
    // `numeric(19,2)` holds 17 digits before the point.
    let limit = Decimal::from(100_000_000_000_000_000_i64);
    parse_amount(value)
        .filter(|quantity| *quantity > Decimal::ZERO && *quantity < limit)
        .map(|_| ())
        .ok_or_else(|| {
            failure(
                "invalid_line",
                "Quantity must be a decimal above zero with at most two decimals.",
            )
        })
}
