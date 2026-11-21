use serde::Deserialize;
use zerpto_core::http::problem::Problem;

/// The filters of `GET /v1/ref/regions` (paging is `Paging`).
#[derive(Debug, Default, Deserialize)]
pub struct RegionFilter {
    /// Return the children of this region; omit it for the countries.
    pub parent_id: Option<String>,
    /// Only regions whose name contains this text.
    pub q: Option<String>,
    /// `parent`, `parent.parent`, ...: nest the regions above each result.
    pub include: Option<String>,
}

/// The `include` parameter of the region calls (`RegionInclude`):
/// `parent(.parent)*`, as the number of levels to nest.
///
/// # Errors
///
/// `400 invalid_include` for anything else.
pub fn parse_include(include: Option<&str>) -> Result<usize, Problem> {
    let Some(include) = include else {
        return Ok(0);
    };
    let levels = include.split('.').collect::<Vec<_>>();
    if levels.iter().all(|level| *level == "parent") {
        Ok(levels.len())
    } else {
        Err(Problem::bad_request(
            "invalid_include",
            "`include` must be `parent`, `parent.parent` and so on.",
        )
        .field("include"))
    }
}
