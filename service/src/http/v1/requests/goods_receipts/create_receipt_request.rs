use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;
use zerpto_core::http::problem::Problem;

use super::ReceiptLineRequest;
use crate::{http::v1::requests::parse_date::parse_date, models::goods_receipts::NewReceipt};

/// `POST /v1/purchasing/receipts`
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct CreateReceiptRequest {
    /// The vendor the goods came from. Every `po_line_id` must be on an order
    /// of this vendor.
    pub vendor_id: String,
    /// Where the goods arrived.
    pub warehouse_id: String,
    #[validate(custom(function = "zerpto_core::validation::rules::date"))]
    pub received_date: String,
    /// Lines can mix purchase order lines of several orders of the vendor.
    /// At most 500: what inventory moves in one call.
    #[validate(
        length(min = 1, max = 500, message = "A receipt needs 1 to 500 lines."),
        nested
    )]
    pub lines: Vec<ReceiptLineRequest>,
}

impl CreateReceiptRequest {
    /// The checked body as the model takes it.
    ///
    /// # Errors
    ///
    /// `422` for a value that does not parse.
    pub fn into_domain(self) -> Result<NewReceipt, Problem> {
        Ok(NewReceipt {
            received_date: parse_date(&self.received_date, "received_date")?,
            vendor_id: self.vendor_id,
            warehouse_id: self.warehouse_id,
            lines: self
                .lines
                .into_iter()
                .map(ReceiptLineRequest::into_domain)
                .collect::<Result<_, _>>()?,
        })
    }
}
