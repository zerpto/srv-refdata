use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::models::currencies;

/// A supported currency (`Currency` in the API contract).
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct Currency {
    pub code: String,
    pub name: String,
    pub decimals: u8,
}

impl From<&currencies::Currency> for Currency {
    fn from(currency: &currencies::Currency) -> Self {
        Self {
            code: currency.code.to_string(),
            name: currency.name.to_string(),
            decimals: currency.decimals,
        }
    }
}
