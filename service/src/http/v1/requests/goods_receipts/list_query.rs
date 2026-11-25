use serde::Deserialize;
use uuid::Uuid;
use zerpto_core::http::{filters::QueryParam, problem::Problem};

use crate::{
    http::{v1::requests::parse_sort::parse_sort, IdKind},
    models::{
        goods_receipts::{Filter, Status},
        Sort,
    },
};

/// The query of `GET /v1/purchasing/receipts`, besides the paging.
#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub status: Option<String>,
    pub purchase_order_id: Option<String>,
    pub vendor_id: Option<String>,
    pub billing_status: Option<String>,
    pub sort: Option<String>,
    pub created_after: Option<String>,
    pub created_before: Option<String>,
}

impl ListQuery {
    /// # Errors
    ///
    /// `400` for an unknown `status`, `billing_status` or `sort`, or a
    /// malformed time.
    pub fn into_domain(self) -> Result<(Filter, Sort), Problem> {
        let sort = parse_sort(self.sort.as_deref(), "received_date")?;
        let statuses = self
            .status
            .as_deref()
            .map(|value| {
                Status::shown_as(value).ok_or_else(|| {
                    Problem::bad_request(
                        "invalid_status",
                        "`status` must be `draft`, `posted` or `cancelled`.",
                    )
                    .field("status")
                })
            })
            .transpose()?;
        let billed = match self.billing_status.as_deref() {
            None => None,
            Some("billed") => Some(true),
            Some("unbilled") => Some(false),
            Some(_) => {
                return Err(Problem::bad_request(
                    "invalid_billing_status",
                    "`billing_status` must be `unbilled` or `billed`.",
                )
                .field("billing_status"))
            }
        };
        // An id that is not one of the right kind matches nothing.
        let id = |kind: IdKind, value: Option<String>| {
            value.map(|id| kind.ids().parse(&id).unwrap_or(Uuid::nil()))
        };
        let filter = Filter {
            statuses,
            purchase_order_id: id(IdKind::PurchaseOrder, self.purchase_order_id),
            vendor_id: id(IdKind::Vendor, self.vendor_id),
            billed,
            created_after: QueryParam::new(
                self.created_after.as_deref(),
                "created_after",
                "invalid_created_after",
            )
            .timestamp()?,
            created_before: QueryParam::new(
                self.created_before.as_deref(),
                "created_before",
                "invalid_created_before",
            )
            .timestamp()?,
        };
        Ok((filter, sort))
    }
}
