//! Adapters: sqlx ([`PgStore`], with the market and mail tables in `market` and the anti-cheat
//! ones in `ops`), the cache uid
//! blocks ([`CacheUids`]), presence ([`CachePresence`]) and the mail notices
//! ([`PubSubMailBus`]).

mod bus;
mod economy;
mod ladder;
mod market;
mod ops;
mod presence;
mod season;
mod store;
mod uids;

pub use bus::{PubSubGmBus, PubSubMailBus};
pub use presence::CachePresence;
pub use store::{PgStore, uid_db, uid_of};
pub use uids::CacheUids;
