#![allow(elided_lifetimes_in_paths)]
#![allow(clippy::wildcard_imports)]
pub use sea_orm_migration::prelude::*;

mod m20261121_110909_regions;
mod m20261121_120000_seed_regions;
mod m20261219_090000_regions_calling_code;
pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            // Core migrations first (the transactional outbox).
            Box::new(zerpto_core::events::outbox::Migration),
            Box::new(m20261121_110909_regions::Migration),
            Box::new(m20261121_120000_seed_regions::Migration),
            Box::new(m20261219_090000_regions_calling_code::Migration),
            // inject-above (do not remove this comment)
        ]
    }
}
