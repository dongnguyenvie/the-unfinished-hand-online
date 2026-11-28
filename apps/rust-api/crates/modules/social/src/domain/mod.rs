//! Pure social domain rules (no I/O, no framework types).

pub mod errors;
pub mod guild;
pub mod house;
pub mod moderation;
pub mod party;

pub use errors::SocialError;
pub use guild::{GuildRank, normalize_guild_name, validate_guild_tag};
pub use house::{HOUSE_CHANGE_COST, HOUSE_MIN_LEVEL, House, RepTier};
pub use moderation::{CHAT_RETENTION_DAYS, ReportReason, ReportStatus, SanctionKind};
pub use party::{INVITE_TTL_SECS, LootRule, PARTY_MAX, PartyKind, RAID_MAX};
