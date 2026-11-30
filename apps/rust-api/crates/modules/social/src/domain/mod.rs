//! Pure social domain rules (no I/O, no framework types).

pub mod errors;
pub mod friends;
pub mod guild;
pub mod house;
pub mod moderation;
pub mod party;

pub use errors::SocialError;
pub use friends::{
    FRIEND_REQUEST_RATE, FRIEND_REQUEST_WINDOW_SECS, FRIEND_REQUESTS_IN_MAX,
    FRIEND_REQUESTS_OUT_MAX, FRIENDS_MAX, FriendNoticeKind,
};
pub use guild::{GuildRank, normalize_guild_name, validate_guild_tag};
pub use house::{HOUSE_CHANGE_COST, HOUSE_MIN_LEVEL, House, RepTier};
pub use moderation::{CHAT_RETENTION_DAYS, ReportReason, ReportStatus, SanctionKind};
pub use party::{INVITE_TTL_SECS, LootRule, PARTY_MAX, PartyKind, RAID_MAX};
