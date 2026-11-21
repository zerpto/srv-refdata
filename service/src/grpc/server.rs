use loco_rs::{app::AppContext, Error, Result};
use tonic::transport::Server;
use zerpto_core::{
    grpc::{health::HealthService, pb::health_v1::health_server::HealthServer},
    settings::CoreSettings,
};
use zerpto_proto::referencedata::v1::regions_server::RegionsServer;

use super::regions::RegionsService;

/// Serves this service's gRPC API until the process stops. Add each service
/// this one owns with another `.add_service(...)` below.
///
/// # Errors
///
/// When the address is invalid or the server fails.
pub async fn serve(ctx: AppContext) -> Result<()> {
    let settings = CoreSettings::load(&ctx)?;
    let addr = settings.grpc.bind_addr()?;

    tracing::info!(%addr, "gRPC server listening");
    Server::builder()
        .add_service(HealthServer::new(HealthService {
            service: settings.service,
        }))
        .add_service(RegionsServer::new(RegionsService::new(ctx.db.clone())))
        .serve(addr)
        .await
        .map_err(|e| Error::string(&format!("gRPC server failed: {e}")))
}
