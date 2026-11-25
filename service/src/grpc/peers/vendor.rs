use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::partner::v1::{
    vendors_client::VendorsClient, GetVendorRequest, Vendor, VendorStatus,
};

use super::{Peer, PeerClients};

/// The tenant's vendor and whether it can be used, from partner; `None` when
/// the tenant has none with this id. Never `Unspecified` or `NotFound`.
///
/// # Errors
///
/// `503 partner_unavailable`.
pub async fn vendor(
    ctx: &AppContext,
    tenant_id: Uuid,
    vendor_id: Uuid,
) -> Result<Option<(VendorStatus, Vendor)>, Problem> {
    let mut client = VendorsClient::new(PeerClients::require(ctx, Peer::Partner)?.partner);
    let reply = client
        .get_vendor(GetVendorRequest {
            tenant_id: tenant_id.to_string(),
            vendor_id: vendor_id.to_string(),
        })
        .await
        .map_err(|status| Peer::Partner.failed(&status))?
        .into_inner();
    match reply.status() {
        VendorStatus::Unspecified => Err(Peer::Partner.broken("no vendor status")),
        VendorStatus::NotFound => Ok(None),
        status => reply
            .vendor
            .map(|vendor| Some((status, vendor)))
            .ok_or_else(|| Peer::Partner.broken("no vendor")),
    }
}
