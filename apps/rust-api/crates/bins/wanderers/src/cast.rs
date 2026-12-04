//! A cast: one kind of character the service plays, the wanderers (`docs/specs/mmo.md` §11.7)
//! or the Scrapers (§11.9). What sets a cast apart is here: its account slots, limits, names and
//! lines, level rule, zones, camp and behaviour. The director and the mind are the same code, run
//! once per cast; casts share no state, so each can be switched off alone, and one cast must be
//! played by one process only.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard};

use rb_sim_content::Content;
use rb_sim_content::world::AreaShape;

use crate::config::Config;
use crate::levels::{LevelRule, Roster};
use crate::pool::Pool;

/// The Scrapers' account slots start here (the wanderers' at 0).
pub const SCRAPER_FIRST_SLOT: u16 = 500;
/// The account slots end here (`rb_mod_auth` `WANDERER_SLOTS`).
pub const SLOT_END: u16 = 512;
/// The Scrapers' levels. This and [`SCRAPER_ZONE_BAND`] are the one place of the band, until the
/// content table `scraper_rules` holds it.
const SCRAPER_LEVELS: (u16, u16) = (8, 19);
/// The Scrapers play in the overworld zones whose monster band lies inside this.
const SCRAPER_ZONE_BAND: (u8, u8) = (10, 22);
/// The content area one Scraper keeps to.
const CAMP_AREA: &str = "scraper_camp";

/// What a cast's minds do beside the calm loop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Behaviour {
    /// A plain wanderer: greets, answers, says a line now and then.
    Quiet,
    /// A Scraper: hunts players and taunts them ([`crate::hunter`]), looking for one every
    /// `look_s` seconds on average.
    Hunter { look_s: u64 },
}

/// A place one of a cast keeps to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camp {
    pub zone: (i8, i8),
    /// World metres.
    pub at: (f32, f32),
    pub r: f32,
}

/// The realm and centre of a hunting ground.
type GroundAt = (u16, (f32, f32));

pub struct Cast {
    /// The prefix of its log lines.
    pub name: &'static str,
    pub behaviour: Behaviour,
    pub first_slot: u16,
    /// Playing at once, every zone together.
    pub max: u32,
    pub per_zone: u32,
    pub per_zone_min: u32,
    /// Its names and chat lines.
    pub pool: Pool,
    pub levels: LevelRule,
    /// The overworld zones it plays in; `None`: every one.
    zones: Option<Vec<(i8, i8)>>,
    camp: Option<Camp>,
    chat_every_s: u64,
    /// Per zone key: when the next unprompted line may be said there (µs).
    chat: Mutex<BTreeMap<String, u64>>,
    /// The character each slot plays and the names that rest (`levels`).
    roster: Mutex<Roster>,
    /// Per slot: the realm and centre of the hunting ground it walks to.
    grounds_held: Mutex<BTreeMap<u16, GroundAt>>,
}

impl Cast {
    pub fn wanderers(cfg: &Config, pool: Pool) -> Self {
        Self {
            name: "wanderer",
            behaviour: Behaviour::Quiet,
            first_slot: 0,
            max: cfg.max,
            per_zone: cfg.per_zone,
            per_zone_min: cfg.per_zone_min,
            pool,
            levels: LevelRule::Near,
            zones: None,
            camp: None,
            chat_every_s: cfg.chat_every_s,
            chat: Mutex::default(),
            roster: Mutex::default(),
            grounds_held: Mutex::default(),
        }
    }

    pub fn scrapers(cfg: &Config, pool: Pool, content: &Content) -> Self {
        Self {
            name: "scraper",
            behaviour: Behaviour::Hunter {
                look_s: cfg.scrapers_look_s,
            },
            first_slot: SCRAPER_FIRST_SLOT,
            max: cfg.scrapers_max,
            // One number: a zone with a player wants that many.
            per_zone: cfg.scrapers_per_zone,
            per_zone_min: cfg.scrapers_per_zone,
            levels: LevelRule::Window {
                band: SCRAPER_LEVELS,
            },
            zones: Some(zones_in_band(content, SCRAPER_ZONE_BAND)),
            camp: camp(content, CAMP_AREA),
            ..Self::wanderers(cfg, pool)
        }
    }

    /// Its account slots.
    pub fn slots(&self) -> impl Iterator<Item = u16> + use<> {
        let first = u32::from(self.first_slot);
        (first..first.saturating_add(self.max)).filter_map(|s| u16::try_from(s).ok())
    }

    /// How many zones it keeps to (`None`: every one), and whether it has a camp: for the log.
    pub fn grounds_kept(&self) -> (Option<usize>, bool) {
        (self.zones.as_ref().map(Vec::len), self.camp.is_some())
    }

    /// The cast plays in the zone of `key` (an overworld zone).
    pub fn plays_in(&self, key: &str) -> bool {
        let Some(zone) = crate::bot::parse_zone(key) else {
            return false;
        };
        self.zones.as_ref().is_none_or(|z| z.contains(&zone))
    }

    /// The slots' characters and the retired names.
    pub fn roster(&self) -> MutexGuard<'_, Roster> {
        self.roster.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn held(&self) -> MutexGuard<'_, BTreeMap<u16, GroundAt>> {
        self.grounds_held.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Slot `slot` hunts on the ground at `at` in `realm` from now on.
    pub fn claim_ground(&self, slot: u16, realm: u16, at: (f32, f32)) {
        self.held().insert(slot, (realm, at));
    }

    /// Slot `slot` takes the camp, when the cast has one in `zone` and nobody of `realm` keeps
    /// it.
    pub fn claim_camp(&self, slot: u16, realm: u16, zone: (i8, i8)) -> Option<Camp> {
        let camp = self.camp.filter(|c| c.zone == zone)?;
        let mut held = self.held();
        let taken = held
            .iter()
            .any(|(s, (r, at))| *s != slot && *r == realm && *at == camp.at);
        if taken {
            return None;
        }
        held.insert(slot, (realm, camp.at));
        Some(camp)
    }

    /// Slot `slot` logged off.
    pub fn release_ground(&self, slot: u16) {
        self.held().remove(&slot);
    }

    /// The grounds the other slots hunt on in `realm`.
    pub fn grounds_taken(&self, slot: u16, realm: u16) -> Vec<(f32, f32)> {
        self.held()
            .iter()
            .filter(|(s, (r, _))| **s != slot && *r == realm)
            .map(|(_, (_, at))| *at)
            .collect()
    }

    /// True when zone `zone` may hear an unprompted line now: then the next one waits
    /// `WANDERERS_CHAT_EVERY_S` × 0.5..1.5 (`unit` in `0..1`). Everyone of the cast in the zone
    /// shares it.
    pub fn chat_turn(&self, zone: &str, now: u64, unit: f32) -> bool {
        let every = self.chat_every_s.saturating_mul(1_000_000);
        let mut held = self.chat.lock().unwrap_or_else(|e| e.into_inner());
        let next = held.get(zone).copied().unwrap_or(0);
        if now < next {
            return false;
        }
        let wait = (every as f64 * (0.5 + f64::from(unit))) as u64;
        held.insert(zone.to_owned(), now + wait);
        true
    }
}

/// The placed overworld zones whose monster band lies inside `band`.
fn zones_in_band(content: &Content, band: (u8, u8)) -> Vec<(i8, i8)> {
    content
        .db
        .zones
        .rows()
        .iter()
        .filter(|z| z.band[0] >= band.0 && z.band[1] <= band.1)
        .filter_map(|z| z.at.map(|at| (at[0], at[1])))
        .collect()
}

/// The camp of area `key`, when the content has it: a circle or a box at fixed coordinates in a
/// placed zone.
fn camp(content: &Content, key: &str) -> Option<Camp> {
    let area = content.db.areas.get(content.db.areas.find(key)?)?;
    let zone = content.db.zones.get(area.zone.index())?.at?;
    let (at, r) = circle(&area.shape)?;
    Some(Camp {
        zone: (zone[0], zone[1]),
        at,
        r,
    })
}

fn circle(shape: &AreaShape) -> Option<((f32, f32), f32)> {
    match *shape {
        AreaShape::Circle { x, z, r } => Some(((x, z), r)),
        AreaShape::Rect { x0, z0, x1, z1 } => Some((
            ((x0 + x1) / 2.0, (z0 + z1) / 2.0),
            (x1 - x0).abs().min((z1 - z0).abs()) / 2.0,
        )),
        AreaShape::Site { .. } | AreaShape::Zone | AreaShape::Entrance { .. } => None,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn pool() -> Pool {
        serde_json::from_str(r#"{"names":["Muc"],"lines":{}}"#).unwrap_or_else(|e| {
            panic!("pool: {e}");
        })
    }

    #[test]
    fn the_casts_do_not_share_slots_or_zones() {
        let cfg = Config::from_vars(|_| None).unwrap_or_else(|e| panic!("{e}"));
        let w = Cast::wanderers(&cfg, pool());
        assert_eq!(w.slots().next(), Some(0));
        assert_eq!(w.slots().count(), 48);
        assert!(w.plays_in("ow:0:0") && !w.plays_in("dg:1:1:0:0"));
        let s = Cast {
            first_slot: SCRAPER_FIRST_SLOT,
            max: 12,
            zones: Some(vec![(1, 1)]),
            ..Cast::wanderers(&cfg, pool())
        };
        let slots: Vec<u16> = s.slots().collect();
        assert_eq!((slots[0], slots[11]), (500, SLOT_END - 1));
        assert!(s.plays_in("ow:1:1") && !s.plays_in("ow:0:0"));
    }

    #[test]
    fn one_of_a_cast_keeps_the_camp_of_its_zone() {
        let cfg = Config::from_vars(|_| None).unwrap_or_else(|e| panic!("{e}"));
        let camp = Camp {
            zone: (1, 1),
            at: (1100.0, 900.0),
            r: 14.0,
        };
        let c = Cast {
            camp: Some(camp),
            ..Cast::wanderers(&cfg, pool())
        };
        assert_eq!(c.claim_camp(500, 0, (0, 0)), None);
        assert_eq!(c.claim_camp(500, 0, (1, 1)), Some(camp));
        assert_eq!(c.claim_camp(501, 0, (1, 1)), None);
        // It may take it again (a transfer back), and another realm has its own.
        assert_eq!(c.claim_camp(500, 0, (1, 1)), Some(camp));
        assert_eq!(c.claim_camp(502, 1, (1, 1)), Some(camp));
        c.release_ground(500);
        assert_eq!(c.claim_camp(501, 0, (1, 1)), Some(camp));
        assert_eq!(
            circle(&AreaShape::Rect {
                x0: 0.0,
                z0: 0.0,
                x1: 40.0,
                z1: 20.0
            }),
            Some(((20.0, 10.0), 10.0))
        );
        assert_eq!(circle(&AreaShape::Zone), None);
    }
}
