//! Adapters: sqlx ([`PgStore`]), the cache uid blocks ([`CacheUids`]) and presence
//! ([`CachePresence`]).

mod presence;
mod store;
mod uids;

pub use presence::CachePresence;
pub use store::PgStore;
pub use uids::CacheUids;
