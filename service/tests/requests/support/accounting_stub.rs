use tonic::{Request, Response, Status};
use zerpto_proto::accounting::v1::{
    periods_server::Periods, GetPeriodForDateRequest, GetPeriodForDateResponse, PeriodStatus,
};

use super::stub::Stub;

#[tonic::async_trait]
impl Periods for Stub {
    async fn get_period_for_date(
        &self,
        _request: Request<GetPeriodForDateRequest>,
    ) -> Result<Response<GetPeriodForDateResponse>, Status> {
        self.peer()?;
        let status = if self.0.lock().unwrap().period_closed {
            PeriodStatus::Closed
        } else {
            PeriodStatus::Open
        };
        Ok(Response::new(GetPeriodForDateResponse {
            status: status.into(),
        }))
    }
}
