pub use super::_entities::regions::{ActiveModel, Column, Entity, Model};
use loco_rs::prelude::*;
use sea_orm::{
    sea_query::{Expr, ExprTrait, Func},
    ActiveValue,
};
use uuid::Uuid;
use zerpto_core::http::ids::ApiIds;

use super::ids::REGION;

pub type Regions = Entity;

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    async fn before_save<C>(mut self, _db: &C, insert: bool) -> std::result::Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        if insert && self.id.is_not_set() {
            self.id = ActiveValue::Set(Uuid::now_v7());
        }
        if !insert && self.updated_at.is_unchanged() {
            self.updated_at = ActiveValue::Set(chrono::Utc::now().into());
        }
        Ok(self)
    }
}

impl Model {
    /// The API id: `reg-<uuid>`.
    #[must_use]
    pub fn api_id(&self) -> String {
        ApiIds::new(REGION).encode(&self.id)
    }

    /// The region an API id names; `None` for a malformed id or no such region.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find_by_api_id<C: ConnectionTrait>(db: &C, id: &str) -> ModelResult<Option<Self>> {
        let Some(id) = ApiIds::new(REGION).parse(id) else {
            return Ok(None);
        };
        Ok(Entity::find_by_id(id).one(db).await?)
    }

    /// The top-level region with this ISO 3166-1 alpha-2 code.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find_country<C: ConnectionTrait>(db: &C, code: &str) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::Depth.eq(1))
            .filter(Column::Code.eq(code))
            .one(db)
            .await?)
    }

    /// One level of the hierarchy, a page at a time: the children of
    /// `parent`, or the countries when `parent` is `None`. `q` keeps regions
    /// whose name contains it, ignoring case.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn list_children(
        db: &DatabaseConnection,
        parent: Option<Uuid>,
        q: Option<&str>,
        pagination: &query::PaginationQuery,
    ) -> ModelResult<query::PageResponse<Self>> {
        let mut condition = Condition::all()
            .add(parent.map_or_else(|| Column::ParentId.is_null(), |id| Column::ParentId.eq(id)));
        if let Some(q) = q.filter(|q| !q.is_empty()) {
            condition = condition
                .add(Func::lower(Expr::col(Column::Name)).like(format!("%{}%", q.to_lowercase())));
        }
        query::paginate(
            db,
            Entity::find().order_by_asc(Column::Name),
            Some(condition),
            pagination,
        )
        .await
        .map_err(|err| ModelError::Any(err.into()))
    }

    /// This region and the ones above it, deepest first, up to the country.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn chain<C: ConnectionTrait>(self, db: &C) -> ModelResult<Vec<Self>> {
        let mut chain = vec![self];
        while let Some(parent_id) = chain.last().and_then(|region| region.parent_id) {
            let parent = Entity::find_by_id(parent_id)
                .one(db)
                .await?
                .ok_or(ModelError::EntityNotFound)?;
            chain.push(parent);
        }
        Ok(chain)
    }
}
