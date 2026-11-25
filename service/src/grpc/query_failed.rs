use tonic::Status;

/// The `INTERNAL` status for a failed read, logged with the rpc that ran it.
/// The caller fails closed on it.
#[must_use]
pub fn query_failed(rpc: &str, err: &impl std::fmt::Display) -> Status {
    tracing::error!(error = %err, rpc, "fulfillment gRPC query failed");
    Status::internal("The documents could not be read.")
}
