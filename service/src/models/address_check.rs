//! Checking an address against the region tree, for the `Regions/ResolveAddress`
//! gRPC call (`zerpto.referencedata.v1`).
//!
//! Reference-data owns the rule for how deep an address must reach; callers
//! (IAM, later warehouses and partners) only ask. A bad address is a normal
//! answer, [`AddressOutcome`], never an error: errors here are failed queries.

use loco_rs::prelude::*;
use uuid::Uuid;

use super::regions;

/// Whether an address is acceptable, and if not, why.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressOutcome {
    Ok,
    /// The region id is not the id of any region, or is not a UUID.
    UnknownRegion,
    /// The country has region data but no region was given.
    RegionRequired,
    /// The region is shallower than its country requires.
    RegionTooShallow,
    /// No region, and the country is empty or unknown.
    CountryRequired,
}

/// The region fields of a checked address. Empty for a level the tree does
/// not reach, and everything but `country` is empty for an address typed by hand.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ResolvedAddress {
    /// ISO 3166-1 alpha-2.
    pub country: String,
    pub province: String,
    /// Depth 3: kabupaten/kota in Indonesia.
    pub district: String,
    /// Depth 4: kecamatan in Indonesia.
    pub sub_district: String,
    /// Depth 5: kelurahan/desa in Indonesia.
    pub village: String,
    pub postal_code: String,
}

/// The answer to one check. `address` is only filled when `outcome` is
/// [`AddressOutcome::Ok`].
#[derive(Debug)]
pub struct AddressCheck {
    pub outcome: AddressOutcome,
    pub address: ResolvedAddress,
}

impl AddressCheck {
    fn refused(outcome: AddressOutcome) -> Self {
        Self {
            outcome,
            address: ResolvedAddress::default(),
        }
    }

    /// Checks an address. `region_id` is the plain UUID of the deepest region
    /// picked, or empty when the address is typed by hand; `country` is an
    /// ISO 3166-1 alpha-2 code, only read when `region_id` is empty (with a
    /// region, the country comes from the region).
    ///
    /// - With a region: it must exist, and reach the `required_depth` of its
    ///   country when that country has region data. The names come from the
    ///   region and the ones above it, and the postal code from the deepest
    ///   region that has one.
    /// - Without: the country must exist and have no region data.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn resolve<C: ConnectionTrait>(
        db: &C,
        region_id: &str,
        country: &str,
    ) -> ModelResult<Self> {
        let region_id = region_id.trim();
        if region_id.is_empty() {
            return Self::typed_by_hand(db, country).await;
        }
        let Ok(id) = Uuid::parse_str(region_id) else {
            return Ok(Self::refused(AddressOutcome::UnknownRegion));
        };
        let Some(region) = regions::Entity::find_by_id(id).one(db).await? else {
            return Ok(Self::refused(AddressOutcome::UnknownRegion));
        };

        // Deepest first, up to the country.
        let chain = region.chain(db).await?;
        let deepest = chain.first().map_or(0, |region| region.depth);
        if let Some(required) = chain.last().and_then(|country| country.required_depth) {
            if deepest < required {
                return Ok(Self::refused(AddressOutcome::RegionTooShallow));
            }
        }

        let mut address = ResolvedAddress::default();
        for region in chain.iter().rev() {
            match region.depth {
                1 => address.country.clone_from(&region.code),
                2 => address.province.clone_from(&region.name),
                3 => address.district.clone_from(&region.name),
                4 => address.sub_district.clone_from(&region.name),
                5 => address.village.clone_from(&region.name),
                _ => {}
            }
            if let Some(postal_code) = &region.postal_code {
                address.postal_code.clone_from(postal_code);
            }
        }
        Ok(Self {
            outcome: AddressOutcome::Ok,
            address,
        })
    }

    async fn typed_by_hand<C: ConnectionTrait>(db: &C, country: &str) -> ModelResult<Self> {
        let code = country.trim().to_uppercase();
        if code.is_empty() {
            return Ok(Self::refused(AddressOutcome::CountryRequired));
        }
        let Some(country) = regions::Model::find_country(db, &code).await? else {
            return Ok(Self::refused(AddressOutcome::CountryRequired));
        };
        if country.required_depth.is_some() {
            return Ok(Self::refused(AddressOutcome::RegionRequired));
        }
        Ok(Self {
            outcome: AddressOutcome::Ok,
            address: ResolvedAddress {
                country: country.code,
                ..ResolvedAddress::default()
            },
        })
    }
}
