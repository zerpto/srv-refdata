//! The API id prefixes of this service's records.
//!
//! The core defines none: the owning service does. A prefix is registered once
//! and never reused for another kind of record across services (the list of
//! record is the `com.zerpto.openapi` specs).

/// A region: `reg-<uuid>`.
pub const REGION: &str = "reg";
