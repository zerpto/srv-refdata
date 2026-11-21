use loco_rs::prelude::DatabaseConnection;
use tonic::{Request, Response, Status};
use zerpto_proto::referencedata::v1::{
    regions_server::Regions, Outcome, ResolveAddressRequest, ResolveAddressResponse,
};

use crate::models::address_check::{AddressCheck, AddressOutcome};

impl From<AddressOutcome> for Outcome {
    fn from(outcome: AddressOutcome) -> Self {
        match outcome {
            AddressOutcome::Ok => Self::Ok,
            AddressOutcome::UnknownRegion => Self::UnknownRegion,
            AddressOutcome::RegionRequired => Self::RegionRequired,
            AddressOutcome::RegionTooShallow => Self::RegionTooShallow,
            AddressOutcome::CountryRequired => Self::CountryRequired,
        }
    }
}

/// Serves `zerpto.referencedata.v1.Regions`. A bad address is an `Outcome` in
/// the reply; only a failed query is a gRPC error status.
pub struct RegionsService {
    db: DatabaseConnection,
}

impl RegionsService {
    #[must_use]
    pub const fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[tonic::async_trait]
impl Regions for RegionsService {
    async fn resolve_address(
        &self,
        request: Request<ResolveAddressRequest>,
    ) -> Result<Response<ResolveAddressResponse>, Status> {
        let request = request.into_inner();
        let check = AddressCheck::resolve(&self.db, &request.region_id, &request.country)
            .await
            .map_err(|err| {
                tracing::error!(error = %err, "resolve_address query failed");
                Status::internal("The address could not be checked.")
            })?;
        let address = check.address;
        Ok(Response::new(ResolveAddressResponse {
            outcome: Outcome::from(check.outcome).into(),
            country: address.country,
            province: address.province,
            district: address.district,
            sub_district: address.sub_district,
            village: address.village,
            postal_code: address.postal_code,
        }))
    }
}
