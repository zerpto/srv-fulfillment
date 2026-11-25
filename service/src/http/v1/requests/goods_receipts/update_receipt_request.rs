use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;
use zerpto_core::http::problem::Problem;

use super::ReceiptLineRequest;
use crate::{http::v1::requests::parse_date::parse_date, models::goods_receipts::ReceiptChanges};

/// `PATCH /v1/purchasing/receipts/{id}`: only the fields sent change, and only
/// on a draft.
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct UpdateReceiptRequest {
    /// Every line must be on an order of this vendor.
    pub vendor_id: Option<String>,
    pub warehouse_id: Option<String>,
    #[validate(custom(function = "zerpto_core::validation::rules::date"))]
    pub received_date: Option<String>,
    /// Replaces the whole list: send every line to keep.
    /// At most 500: what inventory moves in one call.
    #[validate(
        length(min = 1, max = 500, message = "A receipt needs 1 to 500 lines."),
        nested
    )]
    pub lines: Option<Vec<ReceiptLineRequest>>,
}

impl UpdateReceiptRequest {
    /// The checked body as the model takes it.
    ///
    /// # Errors
    ///
    /// `422` for a value that does not parse.
    pub fn into_domain(self) -> Result<ReceiptChanges, Problem> {
        Ok(ReceiptChanges {
            vendor_id: self.vendor_id,
            warehouse_id: self.warehouse_id,
            received_date: self
                .received_date
                .map(|date| parse_date(&date, "received_date"))
                .transpose()?,
            lines: self
                .lines
                .map(|lines| {
                    lines
                        .into_iter()
                        .map(ReceiptLineRequest::into_domain)
                        .collect::<Result<_, _>>()
                })
                .transpose()?,
        })
    }
}
