//! Character rules without IO: names, the starter kit, save validation, GM gifts, the hourly
//! review's thresholds and errors.

pub mod arena;
pub mod economy;
pub mod errors;
pub mod gm;
pub mod ladder;
pub mod market;
pub mod name;
pub mod review;
pub mod save;
pub mod season;
pub mod starter;
pub mod wanderer;
pub mod weekly;

pub use arena::{START_RATING, elo_change};
pub use economy::{EconomyRow, Flow, RealmTotals, flow_of, totals};
pub use errors::CharactersError;
pub use gm::{GiftItem, gift_items, validate_gift};
pub use ladder::{Board, LADDER_TOP, MAX_KEYSTONE, RACE_LEVEL, RiftRun, WEEKLY_NAME};
pub use market::{claim_matches, listing_fee, strip_claims, validate_market};
pub use name::{NameError, name_key, normalize_name};
pub use review::{HourGain, KILL_TRADE_RUN, TRADE_AUDIT_GOLD, alternating_run, over_limits};
pub use save::{SaveError, strip_aborted, trade_entries, validate_pair, validate_save};
pub use season::{Goal, Progress, SEASONS, Season, season_by_key};
pub use starter::{CLASSES, LOOKS, StarterClass, starter_items, starter_state};
pub use wanderer::{WANDERER_LEVEL_MAX, missing_gear, wanderer_items};

/// Live characters per account and realm.
pub const MAX_PER_REALM: usize = 8;
/// The eternal realm; a season is realm [`Season::number`] (M16, P26).
pub const ETERNAL_REALM: u16 = 0;
/// `characters.data_version` this code writes.
pub const DATA_VERSION: i16 = 1;
/// The longest a save may be (items in bag + equipment, stash, ledger, quests).
pub const MAX_LEDGER: usize = 4096;
pub const MAX_QUESTS: usize = 1024;
pub const MAX_PK_KILLS: usize = 256;
/// Live vendettas of one character (mmo.md §15.8: three at once).
pub const MAX_VENDETTAS: usize = 3;
