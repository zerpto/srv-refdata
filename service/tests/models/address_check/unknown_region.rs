use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_refdata::{
    app::App,
    models::address_check::{AddressCheck, AddressOutcome},
};

/// A region id that is not a region, or not even a UUID, is `UnknownRegion`.
#[tokio::test]
#[serial]
async fn missing_or_malformed_region_is_unknown() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;

    for region_id in [Uuid::now_v7().to_string(), "not-a-uuid".to_string()] {
        let check = AddressCheck::resolve(db, &region_id, "ID").await.unwrap();
        assert_eq!(check.outcome, AddressOutcome::UnknownRegion, "{region_id}");
        assert!(check.address.country.is_empty());
    }
}
