use zerpto_core::http::problem::Problem;

use crate::{grpc::peers::Peer, http::IdKind};

/// The API id of a plain UUID `peer` sent.
pub(super) fn peer_id(peer: Peer, kind: IdKind, id: &str) -> Result<String, Problem> {
    Ok(kind.ids().encode(&peer.uuid(id)?))
}
