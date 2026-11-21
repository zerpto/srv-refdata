//! This service's models.
//!
//! Every table has a single `id` primary key, a `UUIDv7` generated in
//! `ActiveModelBehavior::before_save`; the pattern is in
//! `zerpto_core::events::outbox` (`entity.rs` and `model.rs`).
//!
//! `_entities` holds the plain `SeaORM` entities; each sibling file adds the
//! domain logic of one table.

// SeaORM entities declare `enum Relation {}` when a table has no relations.
// Allowed here because regenerating the entities overwrites `_entities/`.
#[allow(clippy::empty_enums)]
pub mod _entities;
pub mod address_check;
pub mod currencies;
pub mod ids;
pub mod outbox_events;
pub mod regions;
