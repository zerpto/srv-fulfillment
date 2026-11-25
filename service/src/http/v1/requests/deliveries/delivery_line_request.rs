use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;
use zerpto_core::http::problem::Problem;

use crate::{http::v1::requests::parse_quantity::parse_quantity, models::deliveries::NewLine};

/// A line of a delivery.
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct DeliveryLineRequest {
    pub so_line_id: String,
    /// Quantity delivered now.
    #[validate(custom(function = "crate::http::v1::requests::rules::quantity"))]
    pub quantity: String,
}

impl DeliveryLineRequest {
    /// The checked line as the model takes it.
    ///
    /// # Errors
    ///
    /// `422` for a number that does not parse.
    pub fn into_domain(self) -> Result<NewLine, Problem> {
        Ok(NewLine {
            quantity: parse_quantity(&self.quantity)?,
            so_line_id: self.so_line_id,
        })
    }
}
