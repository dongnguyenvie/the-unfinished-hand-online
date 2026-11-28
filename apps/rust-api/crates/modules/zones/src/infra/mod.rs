//! Adapters: sqlx (`zone_instances`), the shared cache and the ticket key.

mod directory;
mod store;
mod ticket;

pub use directory::{CacheServerPicker, CacheZoneDirectory};
pub use store::PgInstances;
pub use ticket::Ed25519ZoneMinter;
