//! Seasons (mmo.md §14.5, P26): `content/seasons.json` as data the API reads without the sim's
//! `ContentDb` (a module may not depend on `crates/sim`). The test below keeps it in step with
//! the content: a season added there needs its row here.
//!
//! A season is realm [`Season::number`]. Its characters, items, mail, listings and ladders carry
//! that realm and never meet the eternal realm (0) until the job `season.merge` moves them there.

use super::ladder::Board;

/// What a seasonal character must have reached for a journey goal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Goal {
    Level(u16),
    WorldTier(u8),
    Mastery(u16),
    /// A keystone rift of this level cleared (the season's rift ladders).
    Keystone(u16),
}

impl Goal {
    /// The API name of the goal's kind.
    pub const fn kind(self) -> &'static str {
        match self {
            Self::Level(_) => "level",
            Self::WorldTier(_) => "world_tier",
            Self::Mastery(_) => "mastery",
            Self::Keystone(_) => "keystone",
        }
    }

    pub const fn target(self) -> u32 {
        match self {
            Self::Level(n) | Self::Mastery(n) | Self::Keystone(n) => n as u32,
            Self::WorldTier(n) => n as u32,
        }
    }

    /// The character's value toward this goal.
    pub const fn progress(self, p: &Progress) -> u32 {
        match self {
            Self::Level(_) => p.level as u32,
            Self::WorldTier(_) => p.world_tier as u32,
            Self::Mastery(_) => p.mastery as u32,
            Self::Keystone(_) => p.keystone as u32,
        }
    }
}

/// One journey goal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JourneyGoal {
    /// Local to the season; text `season.<season>.goal.<id>`.
    pub id: &'static str,
    pub goal: Goal,
    pub gold: u32,
    /// A `titles` key.
    pub title: Option<&'static str>,
}

/// The top `top` of a board get `title` (per class on [`Board::RiftSolo`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LadderReward {
    pub board: Board,
    pub top: u16,
    pub title: &'static str,
}

/// One season.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Season {
    /// The content key, `seasons.name` in Postgres.
    pub key: &'static str,
    /// The realm, `seasons.id`.
    pub number: u16,
    /// UTC, `YYYY-MM-DDTHH:MM:SSZ`.
    pub starts: &'static str,
    pub ends: &'static str,
    pub journey: &'static [JourneyGoal],
    pub ladder: &'static [LadderReward],
    pub cup_title: Option<&'static str>,
}

/// The rows of `content/seasons.json`.
pub const SEASONS: &[Season] = &[Season {
    key: "season_embers",
    number: 1,
    starts: "2027-01-04T00:00:00Z",
    ends: "2027-04-05T00:00:00Z",
    journey: &[
        JourneyGoal {
            id: "reach_20",
            goal: Goal::Level(20),
            gold: 500,
            title: None,
        },
        JourneyGoal {
            id: "reach_40",
            goal: Goal::Level(40),
            gold: 2000,
            title: None,
        },
        JourneyGoal {
            id: "tier_2",
            goal: Goal::WorldTier(2),
            gold: 1500,
            title: None,
        },
        JourneyGoal {
            id: "tier_3",
            goal: Goal::WorldTier(3),
            gold: 4000,
            title: None,
        },
        JourneyGoal {
            id: "mastery_10",
            goal: Goal::Mastery(10),
            gold: 3000,
            title: None,
        },
        JourneyGoal {
            id: "keystone_5",
            goal: Goal::Keystone(5),
            gold: 2500,
            title: None,
        },
        JourneyGoal {
            id: "keystone_15",
            goal: Goal::Keystone(15),
            gold: 0,
            title: Some("ember_pathfinder"),
        },
    ],
    ladder: &[
        LadderReward {
            board: Board::LevelRace,
            top: 10,
            title: "ember_racer",
        },
        LadderReward {
            board: Board::RiftSolo,
            top: 10,
            title: "ember_riftwalker",
        },
        LadderReward {
            board: Board::RiftParty,
            top: 10,
            title: "ember_riftband",
        },
        LadderReward {
            board: Board::Mastery,
            top: 10,
            title: "ember_scholar",
        },
    ],
    cup_title: Some("ember_cup"),
}];

/// The season named `key` in Postgres (`seasons.name`).
pub fn season_by_key(key: &str) -> Option<&'static Season> {
    SEASONS.iter().find(|s| s.key == key)
}

/// What a seasonal character has reached, from its last save and the season's rift ladders.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Progress {
    pub level: u16,
    pub world_tier: u8,
    pub mastery: u16,
    pub keystone: u16,
}

/// `season_rewards.reward` of a journey goal.
pub fn journey_reward(goal: &str) -> String {
    format!("journey:{goal}")
}

/// `season_rewards.reward` of a ladder reward.
pub fn ladder_reward(board: Board) -> String {
    format!("ladder:{}", board.name())
}

/// `season_rewards.reward` of the house cup.
pub const CUP_REWARD: &str = "cup";

/// Minutes after a season's end before its characters move: the saves of the kicked characters
/// land first. The ladders freeze and their rewards go out at the end itself.
pub const MERGE_GRACE_MIN: i64 = 10;

/// Accounts one run of `season.merge` moves (each in its own transaction); the next run goes on.
pub const MERGE_ACCOUNTS_PER_RUN: i64 = 500;

/// Items one merge mail carries (the mail limit).
pub const MERGE_MAIL_ITEMS: usize = rb_game_ticket::mmo::MAIL_ITEMS_MAX;

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use serde_json::Value;

    /// The table above matches `content/seasons.json`, field by field.
    #[test]
    fn seasons_match_content() {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../../../content/seasons.json");
        let Ok(text) = std::fs::read_to_string(&p) else {
            eprintln!("skipped: content/ not found");
            return;
        };
        let rows: Vec<Value> = serde_json::from_str(&text).unwrap();
        assert_eq!(rows.len(), SEASONS.len(), "a season row per content row");
        for (r, s) in rows.iter().zip(SEASONS) {
            assert_eq!(r["id"], s.key);
            assert_eq!(r["number"], s.number);
            assert_eq!(r["starts"], s.starts);
            assert_eq!(r["ends"], s.ends);
            assert_eq!(r["cup_title"].as_str(), s.cup_title, "{}", s.key);
            let journey = r["journey"].as_array().cloned().unwrap_or_default();
            assert_eq!(journey.len(), s.journey.len(), "{}", s.key);
            for (j, g) in journey.iter().zip(s.journey) {
                assert_eq!(j["id"], g.id);
                let (kind, n) = j["goal"].as_object().unwrap().iter().next().unwrap();
                assert_eq!(
                    (kind.as_str(), n.as_u64().unwrap()),
                    (g.goal.kind(), u64::from(g.goal.target())),
                    "{}",
                    g.id
                );
                assert_eq!(
                    j["gold"].as_u64().unwrap_or(0),
                    u64::from(g.gold),
                    "{}",
                    g.id
                );
                assert_eq!(j["title"].as_str(), g.title, "{}", g.id);
            }
            let ladder = r["ladder"].as_array().cloned().unwrap_or_default();
            assert_eq!(ladder.len(), s.ladder.len(), "{}", s.key);
            for (l, w) in ladder.iter().zip(s.ladder) {
                assert_eq!(
                    l["board"].as_str().unwrap().replace('_', "-"),
                    w.board.name()
                );
                assert_eq!(l["top"], w.top);
                assert_eq!(l["title"], w.title);
            }
        }
    }

    #[test]
    fn goals_read_their_progress() {
        let p = Progress {
            level: 41,
            world_tier: 2,
            mastery: 3,
            keystone: 7,
        };
        let g = SEASONS[0].journey;
        let reached: Vec<&str> = g
            .iter()
            .filter(|j| j.goal.progress(&p) >= j.goal.target())
            .map(|j| j.id)
            .collect();
        assert_eq!(reached, ["reach_20", "reach_40", "tier_2", "keystone_5"]);
        assert_eq!(journey_reward("reach_20"), "journey:reach_20");
        assert_eq!(ladder_reward(Board::RiftSolo), "ladder:rift-solo");
    }
}
