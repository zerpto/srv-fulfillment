use tonic::{Request, Response, Status};
use zerpto_proto::iam::v1::{
    authorization_server::Authorization, AuthorizeRequest, AuthorizeResponse, Decision,
};

use super::{stub::Stub, Fixture};

#[tonic::async_trait]
impl Authorization for Stub {
    async fn authorize(
        &self,
        request: Request<AuthorizeRequest>,
    ) -> Result<Response<AuthorizeResponse>, Status> {
        let request = request.into_inner();
        let allowed = if request.user_id == Fixture::Outsider.id() {
            false
        } else if request.user_id == Fixture::Reader.id() {
            request.permission_keys.iter().any(|k| k.ends_with(".read"))
        } else {
            true
        };
        let decision = if allowed {
            Decision::Allowed
        } else {
            Decision::Denied
        };
        Ok(Response::new(AuthorizeResponse {
            decision: decision.into(),
            feature_key: String::new(),
            feature_name: String::new(),
        }))
    }
}
