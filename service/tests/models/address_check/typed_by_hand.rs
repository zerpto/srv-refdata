use loco_rs::testing::prelude::*;
use serial_test::serial;
use zerpto_refdata::{
    app::App,
    models::address_check::{AddressCheck, AddressOutcome},
};

/// Without a region, the country decides: one without region data is typed by
/// hand, one with data needs a region, and an empty or unknown one is refused.
#[tokio::test]
#[serial]
async fn country_decides_when_no_region_is_given() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;

    let singapore = AddressCheck::resolve(db, "", "sg").await.unwrap();
    assert_eq!(singapore.outcome, AddressOutcome::Ok);
    assert_eq!(singapore.address.country, "SG");
    assert!(singapore.address.province.is_empty());

    for (country, expected) in [
        ("ID", AddressOutcome::RegionRequired),
        ("ZZ", AddressOutcome::CountryRequired),
        ("", AddressOutcome::CountryRequired),
        ("  ", AddressOutcome::CountryRequired),
    ] {
        let check = AddressCheck::resolve(db, "", country).await.unwrap();
        assert_eq!(check.outcome, expected, "country {country:?}");
    }
}
