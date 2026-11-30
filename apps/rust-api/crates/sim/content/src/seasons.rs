//! Seasons (mmo.md §14.5, P26): the rows of `content/seasons.json`. A season is realm
//! `number`: characters made in it play apart from the eternal realm until the season ends, then
//! the job `season.merge` moves them, their items, gold and mail to the eternal realm.
//!
//! The API reads this table through its own mirror (`rb_mod_characters::domain::season`; a module
//! may not depend on `crates/sim`), kept in step by a test. The sim does not read it.
//!
//! Text: `season.<id>.name`, `season.<id>.theme`, and `season.<id>.goal.<goal>` per journey goal.

use serde::{Deserialize, Serialize};

use crate::ids::{ItemBaseId, TitleId};

/// Journey goals one season may have.
pub const SEASON_GOALS_MAX: usize = 16;

/// The most ladder ranks that get a reward on one board.
pub const LADDER_REWARD_TOP_MAX: u16 = 100;

/// One season.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeasonDef {
    #[serde(rename = "id")]
    pub key: String,
    /// The realm of its characters, 1, 2, … in row order.
    pub number: u16,
    /// UTC start and end, `YYYY-MM-DDTHH:MM:SSZ`. Seasons do not overlap.
    pub starts: String,
    pub ends: String,
    /// The season journey (§14.5): goals a seasonal character reaches and claims once each.
    #[serde(default)]
    pub journey: Vec<SeasonGoalDef>,
    /// Rewards of the frozen ladders, mailed at the season's end.
    #[serde(default)]
    pub ladder: Vec<LadderRewardDef>,
    /// The title every member of the house that won the season's cup gets (§11.4).
    #[serde(default)]
    pub cup_title: Option<TitleId>,
}

/// One goal of a season journey.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeasonGoalDef {
    /// Local to the season: the text key `season.<season>.goal.<id>` and the claim's name.
    pub id: String,
    pub goal: SeasonGoal,
    /// Gold mailed on the claim.
    #[serde(default)]
    pub gold: u32,
    /// A title mailed on the claim.
    #[serde(default)]
    pub title: Option<TitleId>,
}

/// What a seasonal character must have reached.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum SeasonGoal {
    /// Character level.
    Level(u16),
    /// The highest world tier unlocked.
    WorldTier(u8),
    /// Mastery level.
    Mastery(u16),
    /// A rift key level cleared (the rift ladders of the season).
    Keystone(u16),
}

/// The ladder whose ranks a reward follows.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum LadderBoard {
    LevelRace,
    RiftSolo,
    RiftParty,
    Mastery,
}

/// The top `top` of one board (per class for the solo rift board) get `title`.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LadderRewardDef {
    pub board: LadderBoard,
    pub top: u16,
    pub title: TitleId,
    /// A unique item base given with the title (the season's mount, `mmo.md` §13.3).
    #[serde(default)]
    pub item: Option<ItemBaseId>,
}
