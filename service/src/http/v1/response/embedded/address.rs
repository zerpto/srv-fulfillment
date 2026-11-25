use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::http::problem::Problem;
use zerpto_proto::common::v1::Address as PeerAddress;

use super::peer_id::peer_id;
use crate::{grpc::peers::Peer, http::IdKind};

/// A postal address as its owner stored it.
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct Address {
    pub region_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub line1: Option<String>,
    pub line2: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub country: Option<String>,
    pub province: Option<String>,
    pub district: Option<String>,
    pub sub_district: Option<String>,
    pub village: Option<String>,
    pub postal_code: Option<String>,
}

impl Address {
    /// # Errors
    ///
    /// `peer`'s `503` for a malformed id.
    pub fn from_peer(peer: Peer, address: PeerAddress) -> Result<Self, Problem> {
        Ok(Self {
            region_id: address
                .region_id
                .map(|id| peer_id(peer, IdKind::Region, &id))
                .transpose()?,
            line1: address.line1,
            line2: address.line2,
            country: address.country,
            province: address.province,
            district: address.district,
            sub_district: address.sub_district,
            village: address.village,
            postal_code: address.postal_code,
        })
    }
}
