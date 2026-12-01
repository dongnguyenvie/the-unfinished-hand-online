//! The ink flood (`docs/specs/mmo.md` §14.11): on a schedule one overworld zone of each band is
//! flooded for a while. There the packs are denser and elites commoner (inside the same monster
//! pool and training-spot `channel_cap`), a kill pays **ink drops** (a number on the character,
//! never a bag item) and ink chests stand around the zone, each opened once per hero for ink,
//! giving an item for the slot the hero picks. The ink and the opened chests end with the flood.
//!
//! The schedule is the world events' ([`events::minute_due`]), and which zone floods and where
//! its chests stand are pure functions of the clock, the content and the terrain: every channel
//! agrees, and a room made during a flood takes it up. The numbers are content
//! (`ink_flood.json`). Heap-free.

use rb_sim_content::ContentDb;
use rb_sim_content::common::{BaseSlot, MonsterRank, Rarity};
pub use rb_sim_content::events::INK_CHESTS_MAX;
use rb_sim_content::events::{FloodDef, FloodDensity, Schedule};
use rb_sim_content::ids::ZoneId;
use rb_sim_math::{TAU, cos, len2, sin};
use rb_sim_rng::Pcg32;

use crate::StateHasher;
use crate::rpg::items::{DropSource, RollOptions, generate_item};
use crate::zone::state::{MonsterInfo, NONE};
use crate::zone::systems::loot::{self, DropPayload};
use crate::zone::systems::quests::{self, InkPurse, events, quest_code};
use crate::zone::systems::spawner;
use crate::zone::systems::vendors::{nth_usable, usable_count};
use crate::zone::world::{ZoneKind, ZoneWorld};

/// What a [`quest_code::INK`] note says (its `quest` field). The first two are zone-wide.
pub mod step {
    /// This zone is flooded; `b` the seconds it lasts.
    pub const STARTED: u16 = 0;
    /// The flood here ended and the ink drops are gone.
    pub const ENDED: u16 = 1;
    /// A chest opened: `a` the chest, `b` the ink it took.
    pub const OPENED: u16 = 2;
    /// Refused, not enough ink: `a` the chest, `b` the ink it costs.
    pub const NO_INK: u16 = 3;
    /// Refused, the chest is out of reach.
    pub const FAR: u16 = 4;
    /// Refused, the hero already opened this chest.
    pub const ALREADY: u16 = 5;
    /// Refused, no flood here, no such chest or nothing in that slot for the hero.
    pub const NOTHING: u16 = 6;
}

/// Places tried for a chest before it is left out.
const CHEST_TRIES: u32 = 48;
/// A chest stands between these multiples of a training spot's radius from its centre.
const CHEST_BAND: (f32, f32) = (1.0, 4.0);

/// The flood running in this zone.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FloodRun {
    /// The minute (unix ms / 60 000) it started: the same on every channel, and no two floods
    /// share one.
    pub start_min: u32,
    pub ends_ms: u64,
    /// The tick it ends on, fixed when this room took it up.
    pub end_tick: u64,
}

/// The flood of this instance and its chests.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct FloodState {
    run: Option<FloodRun>,
    chests: [(f32, f32); INK_CHESTS_MAX],
    len: u8,
}

impl FloodState {
    #[inline]
    pub fn run(&self) -> Option<FloodRun> {
        self.run
    }

    /// Where the chests stand (none outside a flood).
    #[inline]
    pub fn chests(&self) -> &[(f32, f32)] {
        &self.chests[..usize::from(self.len)]
    }
}

/// The flood here, if one is on.
pub fn status(w: &ZoneWorld) -> Option<&FloodState> {
    w.flood.run.is_some().then_some(&w.flood)
}

/// The ink avatar `a` holds and the chests it opened (bit per chest), in the flood here. Zero
/// outside it: a purse of an older flood counts for nothing.
pub fn purse(w: &ZoneWorld, a: usize) -> (u16, u8) {
    match (w.flood.run, w.quests.logs.get(a)) {
        (Some(run), Some(log)) if log.ink.run == run.start_min => (log.ink.ink, log.ink.opened),
        _ => (0, 0),
    }
}

/// The zone occurrence `start_min` of `f` floods.
pub fn zone_of(f: &FloodDef, start_min: u64) -> Option<ZoneId> {
    let Schedule::Every { minutes, .. } = f.schedule else {
        return None;
    };
    let n = start_min / u64::from(minutes.max(1));
    f.zones
        .get((n % f.zones.len().max(1) as u64) as usize)
        .copied()
}

/// The last minute at or before `minute` that `f` starts on.
fn last_start(f: &FloodDef, minute: u64) -> Option<u64> {
    let Schedule::Every { minutes, offset } = f.schedule else {
        return None;
    };
    let p = u64::from(minutes.max(1));
    minute.checked_sub((minute % p + p - u64::from(offset) % p) % p)
}

/// The flood of `zone` that is on at `now_ms`: its start minute and its end.
pub fn active_at(db: &ContentDb, zone: ZoneId, now_ms: u64) -> Option<(u32, u64)> {
    let rules = &db.ink_flood;
    rules.floods.iter().find_map(|f| {
        let start = last_start(f, now_ms / 60_000)?;
        let ends = start * 60_000 + u64::from(rules.duration_s) * 1000;
        (now_ms < ends && zone_of(f, start) == Some(zone)).then_some((start as u32, ends))
    })
}

/// A flood can be here: the open world of a content zone, not a rift or an event instance.
fn flood_ground(w: &ZoneWorld) -> Option<ZoneId> {
    if w.cfg.kind != ZoneKind::Overworld || w.cfg.rift.is_some() || quests::in_event_instance(w) {
        return None;
    }
    w.quests.zone
}

/// How this zone spawns while it is flooded.
#[inline]
pub(crate) fn density(w: &ZoneWorld) -> Option<FloodDensity> {
    w.flood.run.map(|_| w.db.ink_flood.density)
}

/// Once a second, with the world events: the announcements (every room announces every band's
/// flood, so everyone in the world hears it), and this zone's flood starting and ending.
pub(crate) fn schedule(w: &mut ZoneWorld, now_ms: u64, new_minute: bool) {
    let db = w.db;
    let rules = &db.ink_flood;
    if new_minute {
        let starts = now_ms / 60_000 + u64::from(rules.warn_min);
        for (row, f) in rules.floods.iter().enumerate() {
            if events::minute_due(f.schedule, starts)
                && let Some(zone) = zone_of(f, starts)
            {
                quests::note(
                    w,
                    NONE,
                    quest_code::INK_WARN,
                    zone.0,
                    row as u16,
                    u32::from(rules.warn_min),
                );
            }
        }
    }
    let want = flood_ground(w).and_then(|zone| active_at(db, zone, now_ms));
    let have = w.flood.run.map(|r| r.start_min);
    if have == want.map(|(start, _)| start) {
        return;
    }
    if let Some(start) = have {
        end(w, start);
    }
    if let (Some((start_min, ends_ms)), Some(zone)) = (want, flood_ground(w)) {
        begin(w, zone, start_min, ends_ms, now_ms);
    }
}

fn begin(w: &mut ZoneWorld, zone: ZoneId, start_min: u32, ends_ms: u64, now_ms: u64) {
    let left_ms = ends_ms.saturating_sub(now_ms);
    w.flood = FloodState {
        run: Some(FloodRun {
            start_min,
            ends_ms,
            end_tick: w.tick + left_ms * u64::from(w.cfg.tick_hz.max(1)) / 1000,
        }),
        ..FloodState::default()
    };
    place_chests(w, zone, start_min);
    let secs = (left_ms / 1000) as u32;
    quests::note(w, NONE, quest_code::INK, step::STARTED, 0, secs);
}

/// The flood is over: its ink and its chests go.
fn end(w: &mut ZoneWorld, start_min: u32) {
    w.flood = FloodState::default();
    for log in &mut w.quests.logs {
        if log.ink.run == start_min {
            log.ink = InkPurse::EMPTY;
        }
    }
    quests::note(w, NONE, quest_code::INK, step::ENDED, 0, 0);
}

/// Chest `i` stands on open ground around training spot `i % spots`, at least `gap` from the
/// chests before it. Drawn from its own stream, so every channel places them alike.
fn place_chests(w: &mut ZoneWorld, zone: ZoneId, start_min: u32) {
    let db = w.db;
    let rules = db.ink_flood.chests;
    let spots = db.spots.rows().iter().filter(|s| s.zone == zone).count();
    if spots == 0 {
        return;
    }
    let count = usize::from(rules.count).min(INK_CHESTS_MAX);
    for i in 0..count {
        let Some(spot) = db
            .spots
            .rows()
            .iter()
            .filter(|s| s.zone == zone)
            .nth(i % spots)
        else {
            continue;
        };
        let mut rng = Pcg32::new(u64::from(start_min) << 16 | u64::from(zone.0), i as u64);
        for _ in 0..CHEST_TRIES {
            let ang = rng.next_f32() * TAU;
            let d = spot.r * rng.range_f32(CHEST_BAND.0, CHEST_BAND.1);
            // Half metres, as the wire carries them.
            let x = half_metres(spot.at[0] + cos(ang) * d);
            let z = half_metres(spot.at[1] + sin(ang) * d);
            let n = usize::from(w.flood.len);
            let spaced = w.flood.chests[..n]
                .iter()
                .all(|&(cx, cz)| len2(cx - x, cz - z) >= rules.gap * rules.gap);
            if spaced && spawner::clear(w, x, z) {
                w.flood.chests[n] = (x, z);
                w.flood.len += 1;
                break;
            }
        }
    }
}

#[inline]
fn half_metres(v: f32) -> f32 {
    (v * 2.0).round() / 2.0
}

/// Avatar `b` shares the kill of a monster `info`: in a flood it pays ink. A quest's own
/// monsters pay nothing.
pub(crate) fn on_kill(w: &mut ZoneWorld, b: usize, info: &MonsterInfo) {
    let Some(run) = w.flood.run else {
        return;
    };
    if info.personal_to != NONE {
        return;
    }
    let pay = w.db.ink_flood.ink;
    let n = match info.rank {
        MonsterRank::Normal => pay.normal,
        MonsterRank::Boss => pay.boss,
        _ => pay.elite,
    };
    let log = &mut w.quests.logs[b];
    if log.ink.run != run.start_min {
        log.ink = InkPurse {
            run: run.start_min,
            ..InkPurse::EMPTY
        };
    }
    log.ink.ink = log.ink.ink.saturating_add(n);
}

/// Avatar `a` pays for chest `chest` and takes an item for slot `slot` (a [`BaseSlot`] index).
pub(crate) fn open(w: &mut ZoneWorld, a: usize, chest: u8, slot: u8) {
    let rules = w.db.ink_flood.chests;
    let i = usize::from(chest);
    let say = |w: &mut ZoneWorld, step: u16, b: u32| {
        quests::note(w, a as u16, quest_code::INK, step, u16::from(chest), b);
    };
    let (Some(run), Some(&(x, z)), Some(&slot)) = (
        w.flood.run,
        w.flood.chests().get(i),
        // Mounts are bought, not rolled.
        BaseSlot::ALL
            .get(usize::from(slot))
            .filter(|&&s| s != BaseSlot::Mount),
    ) else {
        say(w, step::NOTHING, 0);
        return;
    };
    let v = w.avatars.mv[a];
    if len2(v.x - x, v.z - z) > rules.range * rules.range {
        say(w, step::FAR, 0);
        return;
    }
    let (ink, opened) = purse(w, a);
    if opened & (1 << i) != 0 {
        say(w, step::ALREADY, 0);
        return;
    }
    if ink < rules.cost {
        say(w, step::NO_INK, u32::from(rules.cost));
        return;
    }
    let db = w.db;
    let class_id = w.avatars.sheet[a].class_id;
    let Some(class) = db.classes.get(class_id.index()) else {
        say(w, step::NOTHING, 0);
        return;
    };
    // The hero's level, held inside the zone's band.
    let [lo, hi] = w
        .quests
        .zone
        .and_then(|z| db.zones.get(z.index()))
        .map_or([1, 99], |d| d.band);
    let ilvl = u16::from(w.avatars.sheet[a].level.clamp(lo, hi.max(lo)));
    let slots = core::slice::from_ref(&slot);
    let at = (
        ilvl,
        DropSource {
            zone: w.quests.zone,
            monster: None,
        },
    );
    let count = usable_count(db, class, slots, None, at);
    if count == 0 {
        say(w, step::NOTHING, 0);
        return;
    }
    let pick = w.rng_loot.below(count);
    let Some(base) = nth_usable(db, class, slots, None, at, pick) else {
        say(w, step::NOTHING, 0);
        return;
    };
    let roll = w.rng_loot.next_f32();
    let rarity = if roll < rules.legendary_chance {
        Rarity::Legendary
    } else if roll < rules.legendary_chance + rules.rare_chance {
        Rarity::Rare
    } else {
        Rarity::Magic
    };
    let uid = loot::take_uid(w);
    let tier = loot::world_tier(w);
    let item = generate_item(
        db,
        &mut w.rng_loot,
        uid,
        &RollOptions {
            ilvl,
            rarity: Some(rarity),
            base: Some(base),
            class_id: Some(class_id),
            tier,
            ..RollOptions::default()
        },
    );
    loot::scatter_one(w, DropPayload::Item(item), a as u16, x, z);
    w.quests.logs[a].ink = InkPurse {
        run: run.start_min,
        ink: ink - rules.cost,
        opened: opened | (1 << i),
    };
    say(w, step::OPENED, u32::from(rules.cost));
}

/// Hashes the flood and the purses.
pub(crate) fn hash_state(h: &mut StateHasher, w: &ZoneWorld) {
    if let Some(run) = w.flood.run {
        h.u32(run.start_min);
        for &(x, z) in w.flood.chests() {
            h.f32(x);
            h.f32(z);
        }
    }
    for a in 0..w.avatars.used.len() {
        if w.avatars.used[a] {
            let p = w.quests.logs[a].ink;
            if p != InkPurse::EMPTY {
                h.u32(p.run);
                h.u32(u32::from(p.ink) | u32::from(p.opened) << 16);
            }
        }
    }
}
