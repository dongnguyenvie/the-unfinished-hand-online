//! The numbers of the Scrapers, the hostile faction (`content/scraper_rules.json`, mmo.md §11.9).

use serde::{Deserialize, Serialize};

use crate::ids::MonsterId;

/// One block, not rows. Ranges are in metres, times in seconds.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScraperRules {
    /// The levels of a Scraper that may hunt, first and last.
    pub levels: [u8; 2],
    /// The row a slain Scraper pays as, at its own level, as an elite. It never spawns.
    pub monster: Option<MonsterId>,
    /// A hunt begins at most this far from the player, who has more than `target_life` of their
    /// life.
    pub hunt_range: f32,
    pub target_life: f32,
    /// The warning before a hunter may strike.
    pub warn_s: f32,
    /// How long a player is left alone after a hunt.
    pub rest_s: f32,
    /// Scrapers fighting one player, above which none begins or joins (0: no hunts).
    pub hunters: u8,
    /// A calm one this near a player who provoked another may join without the warning, one a
    /// fight.
    pub join_range: f32,
    /// The player got away: this far apart for `escape_s`.
    pub escape_range: f32,
    pub escape_s: f32,
    /// The player got away: this far from where the hunt began, or from where they last hurt it.
    pub retreat_range: f32,
    /// A provoked Scraper of a higher level than the player stops this far from them.
    pub outmatched_range: f32,
    /// A fight without a blow ends after this.
    pub quiet_s: f32,
    /// The share of a Scraper's blow a player takes, and of a player's blow a Scraper takes.
    pub dealt: f32,
    pub taken: f32,
    /// The most one blow takes of a full life, a player's and a Scraper's. Blows soon after one
    /// another take less and less.
    pub blow_cap_player: f32,
    pub blow_cap_scraper: f32,
    /// The share of a full life blows can take a second, for as long as they keep coming: a player's
    /// and a Scraper's.
    pub pace_player: f32,
    pub pace_scraper: f32,
    /// What each level the player is above the Scraper adds to `blow_cap_scraper` and
    /// `pace_scraper` (0.1 is a tenth).
    pub per_level: f32,
}

impl Default for ScraperRules {
    /// No hunts, and blows that do nothing: what a missing or broken file loads as.
    fn default() -> Self {
        Self {
            levels: [0, 0],
            monster: None,
            hunt_range: 0.0,
            target_life: 1.0,
            warn_s: 0.0,
            rest_s: 0.0,
            hunters: 0,
            join_range: 0.0,
            escape_range: 0.0,
            escape_s: 0.0,
            retreat_range: 0.0,
            outmatched_range: 0.0,
            quiet_s: 0.0,
            dealt: 0.0,
            taken: 0.0,
            blow_cap_player: 0.0,
            blow_cap_scraper: 0.0,
            pace_player: 0.0,
            pace_scraper: 0.0,
            per_level: 0.0,
        }
    }
}
