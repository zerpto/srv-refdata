use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::models::regions;

/// One place in the hierarchy (`Region` in the API contract). `parent` is
/// only present when the request has `include`; it is `null` on a country.
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct Region {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(type = "Region | null", optional)]
    pub parent: Option<Option<Box<Self>>>,
    pub depth: i32,
    pub level_label: String,
    pub code: String,
    pub name: String,
    pub postal_code: Option<String>,
    pub has_children: bool,
    pub required_depth: Option<i32>,
    /// Digits only, no `+`. Set only on a country that has one.
    pub calling_code: Option<String>,
}

impl Region {
    /// `chain` is the region first, then the ones above it up to the country
    /// (`regions::Model::chain`). With `levels` of 0 there is no `parent`
    /// key; otherwise that many levels are nested, and a country's `parent`
    /// is `null`.
    #[must_use]
    pub fn from_chain(chain: &[regions::Model], levels: usize) -> Self {
        let region = &chain[0];
        let parent = (levels > 0).then(|| {
            (chain.len() > 1).then(|| Box::new(Self::from_chain(&chain[1..], levels - 1)))
        });
        Self {
            id: region.api_id(),
            parent,
            depth: region.depth,
            level_label: region.level_label.clone(),
            code: region.code.clone(),
            name: region.name.clone(),
            postal_code: region.postal_code.clone(),
            has_children: region.has_children,
            required_depth: region.required_depth,
            calling_code: region.calling_code.clone(),
        }
    }
}
