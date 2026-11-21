use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "regions",
            &[
                ("id", ColType::PkUuid),
                ("parent_id", ColType::UuidNull),
                ("depth", ColType::Integer),
                ("level_label", ColType::String),
                ("code", ColType::String),
                ("name", ColType::String),
                ("postal_code", ColType::StringNull),
                ("has_children", ColType::Boolean),
                ("required_depth", ColType::IntegerNull),
            ],
            &[],
        )
        .await?;
        // Children of a region are always listed by parent.
        m.create_index(
            Index::create()
                .name("idx_regions_parent_id")
                .table(Alias::new("regions"))
                .col(Alias::new("parent_id"))
                .to_owned(),
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "regions").await
    }
}
