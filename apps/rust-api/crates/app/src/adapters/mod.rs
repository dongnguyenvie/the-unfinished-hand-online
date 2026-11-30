//! Adapters between modules: a consumer declares in its own crate the trait it needs;
//! the adapter here implements that trait on the provider module's `*_port`, so modules never
//! depend on each other. One file per consumer–provider pair: `adapters/<consumer>_<provider>.rs`.

mod admin_metrics;
mod admin_users;
mod appconfig_admin;
mod auth_appconfig;
mod auth_users;
mod characters_admin;
mod characters_social;
mod perf_admin;
mod social_admin;
mod social_auth;
mod social_characters;
mod users_auth;
mod users_characters;
mod zones_characters;
mod zones_social;

pub use admin_metrics::metric_sources;
pub use admin_users::consumers as admin_users_consumers;
pub use appconfig_admin::AppConfigAdmin;
pub use auth_appconfig::AuthAppConfig;
pub use auth_users::AuthUsers;
pub use characters_admin::CharactersAdmin;
pub use characters_social::CharactersSocial;
pub use perf_admin::PerfAdmin;
pub use social_admin::SocialAdmin;
pub use social_auth::SocialAuth;
pub use social_characters::SocialCharacters;
pub use users_auth::UsersAuth;
pub use users_characters::UsersCharacters;
pub use zones_characters::ZonesCharacters;
pub use zones_social::ZonesSocial;
