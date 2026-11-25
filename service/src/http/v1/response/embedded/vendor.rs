use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::http::problem::Problem;
use zerpto_proto::partner::v1::{Vendor as PeerVendor, VendorStatus};

use super::{peer_id::peer_id, time::time, Address};
use crate::{grpc::peers::Peer, http::IdKind};

/// A vendor (`BusinessPartner` in the API contract), from partner.
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct Vendor {
    pub id: String,
    pub code: String,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub tax_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub address: Option<Address>,
    pub payment_terms_days: u32,
    /// `active` or `archived`.
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub updated_at: Option<DateTime<Utc>>,
}

impl Vendor {
    /// # Errors
    ///
    /// `503 partner_unavailable` for a malformed answer.
    pub fn from_peer(status: VendorStatus, vendor: PeerVendor) -> Result<Self, Problem> {
        Ok(Self {
            id: peer_id(Peer::Partner, IdKind::Vendor, &vendor.vendor_id)?,
            code: vendor.code,
            name: vendor.name,
            email: vendor.email,
            phone: vendor.phone,
            tax_id: vendor.tax_id,
            address: vendor
                .address
                .map(|address| Address::from_peer(Peer::Partner, address))
                .transpose()?,
            payment_terms_days: vendor.payment_terms_days,
            status: match status {
                VendorStatus::Active => "active",
                VendorStatus::Archived => "archived",
                VendorStatus::NotFound | VendorStatus::Unspecified => {
                    return Err(Peer::Partner.broken("no vendor status"))
                }
            }
            .to_string(),
            created_at: time(vendor.created_at),
            updated_at: time(vendor.updated_at),
        })
    }
}
