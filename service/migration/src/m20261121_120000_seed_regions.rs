//! Loads the regions: every ISO 3166-1 country, and Indonesia's provinces,
//! regencies/cities (kabupaten/kota) and districts (kecamatan) from
//! `migration/data/id_regions.tsv.gz`.
//!
//! A country with no sub-regions loaded has `has_children = false` and no
//! `required_depth`, so an address in it is typed by hand. Indonesia gets
//! `required_depth = 4`: an address there must reach the district. Levels
//! sit under the country: province 2, regency/city (kabupaten/kota) 3, district
//! (kecamatan) 4, village (kelurahan/desa) 5.
//! The source file has codes and names only, so regions carry no postal code.

use std::{
    collections::{HashMap, HashSet},
    io::Read,
};

use flate2::read::GzDecoder;
use sea_orm_migration::{prelude::*, sea_orm::Value};
use uuid::Uuid;

const DATA: &[u8] = include_bytes!("../data/id_regions.tsv.gz");

/// Depth an Indonesian address must reach: the district (kecamatan).
const REQUIRED_DEPTH: i32 = 4;
/// Rows per insert, well under Postgres's bind limit.
const BATCH: usize = 1000;
const LABELS: [&str; 4] = ["Province", "Regency/City", "District", "Village"];

#[derive(DeriveMigrationName)]
pub struct Migration;

struct Row {
    /// 1 = province … 4 = village.
    level: usize,
    /// The source's dotted code, e.g. `31.74.09`.
    code: String,
    name: String,
}

fn parse() -> Vec<Row> {
    let mut text = String::new();
    GzDecoder::new(DATA)
        .read_to_string(&mut text)
        .expect("id_regions.tsv.gz is valid gzip");
    text.lines()
        .map(|line| {
            let mut parts = line.splitn(3, '\t');
            let (level, code, name) = (parts.next(), parts.next(), parts.next());
            Row {
                level: level.and_then(|l| l.parse().ok()).expect("level"),
                code: code.expect("code").to_string(),
                name: name.expect("name").to_string(),
            }
        })
        .collect()
}

fn columns() -> [Alias; 8] {
    [
        Alias::new("id"),
        Alias::new("parent_id"),
        Alias::new("depth"),
        Alias::new("level_label"),
        Alias::new("code"),
        Alias::new("name"),
        Alias::new("has_children"),
        Alias::new("required_depth"),
    ]
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        // Countries.
        let mut indonesia = None;
        let mut insert = Query::insert();
        insert.into_table(Alias::new("regions")).columns(columns());
        for country in rust_iso3166::ALL {
            let id = Uuid::now_v7();
            let is_indonesia = country.alpha2 == "ID";
            if is_indonesia {
                indonesia = Some(id);
            }
            insert.values_panic([
                id.into(),
                Value::Uuid(None).into(),
                1_i32.into(),
                "Country".into(),
                country.alpha2.into(),
                country.name.into(),
                is_indonesia.into(),
                if is_indonesia {
                    Some(REQUIRED_DEPTH)
                } else {
                    None
                }
                .into(),
            ]);
        }
        m.exec_stmt(insert).await?;
        let country = indonesia.expect("ISO 3166-1 has Indonesia");

        // Indonesia. Parents come before children in the file, so every row
        // can name its parent without a lookup per row.
        let rows = parse();
        let ids: HashMap<&str, Uuid> = rows
            .iter()
            .map(|row| (row.code.as_str(), Uuid::now_v7()))
            .collect();
        let parent_of = |row: &Row| -> Uuid {
            match row.code.rsplit_once('.') {
                None => country,
                Some((parent, _)) => *ids
                    .get(parent)
                    .unwrap_or_else(|| panic!("region {} has no parent {parent}", row.code)),
            }
        };
        let parents: HashSet<Uuid> = rows.iter().map(parent_of).collect();

        for chunk in rows.chunks(BATCH) {
            let mut insert = Query::insert();
            insert.into_table(Alias::new("regions")).columns(columns());
            for row in chunk {
                let id = ids[row.code.as_str()];
                let depth = <i32 as std::convert::TryFrom<usize>>::try_from(row.level + 1)
                    .expect("region depth fits in i32");
                insert.values_panic([
                    id.into(),
                    parent_of(row).into(),
                    depth.into(),
                    LABELS[row.level - 1].into(),
                    // `31.74.09` is stored as `317409`.
                    row.code.replace('.', "").into(),
                    row.name.clone().into(),
                    parents.contains(&id).into(),
                    Option::<i32>::None.into(),
                ]);
            }
            m.exec_stmt(insert).await?;
        }
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.exec_stmt(Query::delete().from_table(Alias::new("regions")).to_owned())
            .await
    }
}
