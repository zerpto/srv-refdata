use axum::{
    extract::{Path, Query},
    http::{StatusCode, Uri},
};
use loco_rs::prelude::*;
use zerpto_core::{
    helpers::json,
    http::{
        envelope::{EmptyMeta, PageListMeta, PagePagination},
        ids::ApiIds,
        paging::Paging,
        problem::{ApiResult, Problem},
        session::CurrentSession,
    },
};

use crate::{
    http::v1::{
        requests::regions::{parse_include, RegionFilter},
        response::regions::Region,
    },
    models::{ids::REGION, regions},
};

fn not_found() -> Problem {
    Problem::not_found("Region not found.")
}

/// `GET /v1/ref/regions`: one level of the hierarchy, a page at a time.
///
/// # Errors
///
/// When `include` or the paging is invalid, `parent_id` names no region, or a
/// query fails.
#[debug_handler]
pub async fn list(
    State(ctx): State<AppContext>,
    _session: CurrentSession,
    uri: Uri,
    Query(paging): Query<Paging>,
    Query(filter): Query<RegionFilter>,
) -> ApiResult {
    let levels = parse_include(filter.include.as_deref())?;
    let pagination = paging.resolve()?;
    let parent = match filter.parent_id.as_deref() {
        Some(id) => {
            let id = ApiIds::new(REGION).require(id)?;
            regions::Entity::find_by_id(id)
                .one(&ctx.db)
                .await?
                .ok_or_else(not_found)?;
            Some(id)
        }
        None => None,
    };

    let page =
        regions::Model::list_children(&ctx.db, parent, filter.q.as_deref(), &pagination).await?;
    let mut data = Vec::with_capacity(page.page.len());
    for region in page.page {
        let chain = if levels > 0 {
            region.chain(&ctx.db).await?
        } else {
            vec![region]
        };
        data.push(Region::from_chain(&chain, levels));
    }
    let meta = PageListMeta {
        pagination: PagePagination::new(&page.meta, &uri),
    };
    Ok(json(StatusCode::OK, data, meta))
}

/// `GET /v1/ref/regions/{id}`: one region, with its parents nested when
/// `include` asks for them.
///
/// # Errors
///
/// When `include` is invalid, `id` names no region, or a query fails.
#[debug_handler]
pub async fn show(
    State(ctx): State<AppContext>,
    _session: CurrentSession,
    Path(id): Path<String>,
    Query(filter): Query<RegionFilter>,
) -> ApiResult {
    let levels = parse_include(filter.include.as_deref())?;
    let id = ApiIds::new(REGION).require(&id)?;
    let region = regions::Entity::find_by_id(id)
        .one(&ctx.db)
        .await?
        .ok_or_else(not_found)?;
    let chain = region.chain(&ctx.db).await?;
    Ok(json(
        StatusCode::OK,
        Region::from_chain(&chain, levels),
        EmptyMeta::default(),
    ))
}
