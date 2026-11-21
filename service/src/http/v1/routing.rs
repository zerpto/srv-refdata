use axum::middleware::from_fn;
use loco_rs::prelude::*;
use zerpto_core::http::problem::with_request_id;

use super::controllers::{currencies, regions};

/// Every `/v1` route group of this service.
///
/// Mounted in `App::routes` with `AppRoutes::add_routes`. A group has one
/// prefix, and all of this service's routes share `/v1/ref`, so they are one
/// `Routes` with the request-id layer so errors quote it.
///
/// Loco's own `/_ping`, `/_health` and `/_readiness` are mounted by
/// `AppRoutes::with_default_routes()`; this service has no health route of its
/// own.
pub fn routes() -> Vec<Routes> {
    vec![Routes::new()
        .prefix("/v1/ref")
        .add("/regions", get(regions::list))
        .add("/regions/{id}", get(regions::show))
        .add("/currencies", get(currencies::list))
        .layer(from_fn(with_request_id))]
}
