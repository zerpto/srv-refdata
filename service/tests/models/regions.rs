use loco_rs::testing::prelude::*;
use sea_orm::EntityTrait;
use serial_test::serial;
use zerpto_refdata::{app::App, models::_entities::regions};

macro_rules! configure_insta {
    ($($expr:expr),*) => {
        let mut settings = insta::Settings::clone_current();
        settings.set_prepend_module_to_snapshot(false);
        let _guard = settings.bind_to_scope();
    };
}

/// The `Regions` entity matches the table its migration created.
///
/// Selecting every column is the cheapest assertion that says something true:
/// it fails if the migration and the entity disagree — a renamed column, a
/// type that does not round-trip, a migration that never ran — which is the
/// most common way a generated model breaks. Extend it as the model grows.
#[tokio::test]
#[serial]
async fn can_query_regions() {
    configure_insta!();

    let boot = boot_test::<App>().await.unwrap();
    seed::<App>(&boot.app_context).await.unwrap();

    // The query is the assertion. Bind the result and compare it once you have
    // seed data to compare against, e.g.:
    //
    // let items = regions::Entity::find().all(&boot.app_context.db).await.unwrap();
    // assert_debug_snapshot!(items);
    regions::Entity::find()
        .all(&boot.app_context.db)
        .await
        .expect("`regions` should be queryable — entity and migration must agree");
}

/// Indonesia carries its calling code, a province has none, and a country
/// without one (Antarctica) stays null.
#[tokio::test]
#[serial]
async fn calling_code_is_set_on_countries_only() {
    use sea_orm::{ColumnTrait, QueryFilter};

    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;

    let country = |code: &'static str| async move {
        regions::Entity::find()
            .filter(regions::Column::Depth.eq(1))
            .filter(regions::Column::Code.eq(code))
            .one(db)
            .await
            .unwrap()
            .expect("the seed has every country")
    };
    assert_eq!(country("ID").await.calling_code.as_deref(), Some("62"));
    assert_eq!(country("US").await.calling_code.as_deref(), Some("1"));
    assert_eq!(country("AQ").await.calling_code, None);

    let province = regions::Entity::find()
        .filter(regions::Column::Depth.eq(2))
        .one(db)
        .await
        .unwrap()
        .expect("the seed has provinces");
    assert_eq!(province.calling_code, None);
}
