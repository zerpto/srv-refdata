use axum::http::StatusCode;
use loco_rs::prelude::*;
use zerpto_core::{
    helpers::json,
    http::{envelope::EmptyMeta, problem::ApiResult, session::CurrentSession},
};

use crate::{http::v1::response::currencies::Currency, models::currencies::SUPPORTED};

/// `GET /v1/ref/currencies`: the supported currencies.
///
/// # Errors
///
/// None today: the list is fixed.
#[debug_handler]
pub async fn list(State(_ctx): State<AppContext>, _session: CurrentSession) -> ApiResult {
    let currencies: Vec<Currency> = SUPPORTED.iter().map(Currency::from).collect();
    Ok(json(StatusCode::OK, currencies, EmptyMeta::default()))
}
