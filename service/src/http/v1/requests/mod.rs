//! `/v1` request bodies and queries. Rules go on the fields; `ValidatedJson`
//! checks them before the handler runs, and `into_domain` parses the checked
//! body into what the models take.

pub mod deliveries;
pub mod goods_receipts;
mod parse_date;
mod parse_quantity;
mod parse_sort;
pub mod rules;
