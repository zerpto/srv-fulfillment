use tonic::{Request, Response, Status};
use zerpto_proto::partner::v1::{
    vendors_server::Vendors, BatchGetVendorsRequest, BatchGetVendorsResponse, GetVendorRequest,
    GetVendorResponse, Vendor, VendorStatus,
};

use super::{stub::Stub, Fixture};

#[tonic::async_trait]
impl Vendors for Stub {
    async fn get_vendor(
        &self,
        request: Request<GetVendorRequest>,
    ) -> Result<Response<GetVendorResponse>, Status> {
        self.peer()?;
        let id = request.into_inner().vendor_id;
        let known = [Fixture::Vendor, Fixture::OtherVendor]
            .iter()
            .any(|vendor| id == vendor.uuid().to_string());
        let (status, vendor) = if known {
            let vendor = Vendor {
                vendor_id: id,
                code: "V-1".to_string(),
                name: "Toko Maju".to_string(),
                payment_terms_days: 30,
                ..Default::default()
            };
            (VendorStatus::Active, Some(vendor))
        } else {
            (VendorStatus::NotFound, None)
        };
        Ok(Response::new(GetVendorResponse {
            status: status.into(),
            vendor,
        }))
    }

    /// Fulfillment asks for one vendor at a time.
    async fn batch_get_vendors(
        &self,
        _request: Request<BatchGetVendorsRequest>,
    ) -> Result<Response<BatchGetVendorsResponse>, Status> {
        Err(Status::unimplemented("not used by fulfillment"))
    }
}
