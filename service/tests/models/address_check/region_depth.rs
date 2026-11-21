use loco_rs::testing::prelude::*;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serial_test::serial;
use zerpto_refdata::{
    app::App,
    models::{
        _entities::regions,
        address_check::{AddressCheck, AddressOutcome},
    },
};

/// In Indonesia an address must reach depth 4: a province is too shallow, and a
/// depth-4 region is accepted with the names of every level above it.
#[tokio::test]
#[serial]
async fn indonesia_needs_depth_four() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;

    let province = regions::Entity::find()
        .filter(regions::Column::Depth.eq(2))
        .one(db)
        .await
        .unwrap()
        .expect("the seed has provinces");
    let check = AddressCheck::resolve(db, &province.id.to_string(), "")
        .await
        .unwrap();
    assert_eq!(check.outcome, AddressOutcome::RegionTooShallow);

    let district = regions::Entity::find()
        .filter(regions::Column::Depth.eq(4))
        .one(db)
        .await
        .unwrap()
        .expect("the seed has depth-4 regions");
    // The country is taken from the region, so the one passed in is ignored.
    let check = AddressCheck::resolve(db, &district.id.to_string(), "SG")
        .await
        .unwrap();
    assert_eq!(check.outcome, AddressOutcome::Ok);
    assert_eq!(check.address.country, "ID");
    assert!(!check.address.province.is_empty());
    assert!(!check.address.district.is_empty());
    assert_eq!(check.address.sub_district, district.name);
}
