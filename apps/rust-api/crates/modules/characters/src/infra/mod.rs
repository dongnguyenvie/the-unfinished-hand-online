//! Adapters: sqlx ([`PgStore`], with the market and mail tables in `market`), the cache uid
//! blocks ([`CacheUids`]), presence ([`CachePresence`]) and the mail notices
//! ([`PubSubMailBus`]).

mod bus;
mod economy;
mod market;
mod presence;
mod store;
mod uids;

pub use bus::PubSubMailBus;
pub use presence::CachePresence;
pub use store::PgStore;
pub use uids::CacheUids;
