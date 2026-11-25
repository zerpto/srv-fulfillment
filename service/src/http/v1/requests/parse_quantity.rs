use sea_orm::prelude::Decimal;
use zerpto_core::{
    helpers::parse_amount,
    http::{envelope::ErrorDetail, problem::Problem},
};

/// Reads a validated line quantity.
///
/// # Errors
///
/// `422` when it does not parse.
pub(super) fn parse_quantity(value: &str) -> Result<Decimal, Problem> {
    parse_amount(value).ok_or_else(|| {
        Problem::validation(vec![ErrorDetail {
            field: Some("lines.quantity".to_string()),
            message: "Must be a number with at most two decimals.".to_string(),
        }])
    })
}
