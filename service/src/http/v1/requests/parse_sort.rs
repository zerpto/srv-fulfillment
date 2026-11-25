use zerpto_core::http::problem::Problem;

use crate::models::Sort;

/// `?sort=` of a list whose documents' own date is called `date_name`.
///
/// # Errors
///
/// `400 invalid_sort`.
pub(super) fn parse_sort(value: Option<&str>, date_name: &str) -> Result<Sort, Problem> {
    value.map_or_else(
        || Ok(Sort::default()),
        |value| {
            Sort::parse(value, date_name).ok_or_else(|| {
                Problem::bad_request(
                    "invalid_sort",
                    format!(
                        "`sort` must be `created_at`, `{date_name}` or `number`, with `-` in front for descending."
                    ),
                )
                .field("sort")
            })
        },
    )
}
