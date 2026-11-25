use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;
use zerpto_core::http::problem::Problem;

use super::DeliveryLineRequest;
use crate::{http::v1::requests::parse_date::parse_date, models::deliveries::NewDelivery};

/// `POST /v1/sales/deliveries`
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct CreateDeliveryRequest {
    pub sales_order_id: String,
    /// Where the goods leave from.
    pub warehouse_id: String,
    #[validate(custom(function = "zerpto_core::validation::rules::date"))]
    pub delivery_date: String,
    /// At most 500: what inventory moves in one call.
    #[validate(
        length(min = 1, max = 500, message = "A delivery needs 1 to 500 lines."),
        nested
    )]
    pub lines: Vec<DeliveryLineRequest>,
}

impl CreateDeliveryRequest {
    /// The checked body as the model takes it.
    ///
    /// # Errors
    ///
    /// `422` for a value that does not parse.
    pub fn into_domain(self) -> Result<NewDelivery, Problem> {
        Ok(NewDelivery {
            delivery_date: parse_date(&self.delivery_date, "delivery_date")?,
            sales_order_id: self.sales_order_id,
            warehouse_id: self.warehouse_id,
            lines: self
                .lines
                .into_iter()
                .map(DeliveryLineRequest::into_domain)
                .collect::<Result<_, _>>()?,
        })
    }
}
