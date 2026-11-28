// Ported from Brushwild (MIT) src/game/systems/stakes.ts and environment.ts — see THIRD_PARTY_NOTICES.md
//! Stakes (`docs/specs/mmo.md` §8.3 step 1, M15): the shared world clock and night factor,
//! nightfall and daybreak, and what a death costs: a fifth of the purse drops as a satchel that
//! its owner can pick back up. Night also raises aggro (`ai.rs`), damage (`combat.rs`), the
//! elite ("night elder") chance (`spawner.rs`) and the loot bonuses (`rpg::loot`).

use crate::zone::systems::economy::{self, GoldReason};
use rb_sim_math::{sin_cos, sqrt};

use crate::zone::state::NONE;
use crate::zone::systems::loot::{self, DropPayload};
use crate::zone::world::{ZoneEvent, ZoneEventKind, ZoneKind, ZoneWorld};

/// Share of the purse lost on a death (`LOSS`).
pub const LOSS: f32 = 0.2;
/// One game day in real seconds (M15).
pub const DAY_SECONDS: u64 = 7200;
const DAY_MS: u64 = DAY_SECONDS * 1000;
/// One world hour in real seconds.
const HOUR_MS: u64 = DAY_MS / 24;
/// Night is "dark" past this factor (`night() > 0.5`).
pub(crate) const DARK: f32 = 0.5;

/// The gold an avatar dropped where it fell (`journey.satchel`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Satchel {
    pub x: f32,
    pub z: f32,
    pub n: u32,
    /// The drop that holds it.
    pub drop: u32,
}

/// Night state of the zone and one satchel per avatar.
#[derive(Clone, Debug)]
pub struct Stakes {
    /// Whether it was dark at the last step (`None` until the first step).
    pub dark: Option<bool>,
    pub satchels: Vec<Option<Satchel>>,
}

impl Stakes {
    pub(crate) fn new(max_avatars: usize) -> Self {
        Self {
            dark: None,
            satchels: vec![None; max_avatars],
        }
    }
}

/// The night factor the rules use: the zone's night in the overworld, never in a dungeon.
#[inline]
pub fn night(w: &ZoneWorld) -> f32 {
    if w.cfg.kind == ZoneKind::Overworld {
        w.night
    } else {
        0.0
    }
}

/// `world_hour = ((unix_ms / 1000) % 7200) / 300` (M15).
#[inline]
pub fn world_hour(unix_ms: u64) -> f32 {
    (unix_ms % DAY_MS) as f32 / HOUR_MS as f32
}

#[inline]
fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `updateEnv`: `night = 1 - smoothstep(-0.08, 0.12, sun height)` for a world hour.
pub fn night_factor(hour: f32) -> f32 {
    let d = (hour - 5.5) / 15.0;
    let ang = d * core::f32::consts::PI;
    let up = (0.0..=1.0).contains(&d);
    let (s, c) = sin_cos(ang);
    let (sy, vx, vz) = if up {
        (s * 1.05, c * 0.9, 0.42 * rb_sim_math::cos(ang * 0.5) + 0.2)
    } else {
        (-0.3, 0.0, 0.4)
    };
    if !up {
        return 1.0 - smoothstep(-0.08, 0.12, sy);
    }
    let height = sy / sqrt(vx * vx + sy * sy + vz * vz);
    1.0 - smoothstep(-0.08, 0.12, height)
}

/// Sets the shared clock from `unix_ms`: world hour, world day and night factor (M15). The
/// room calls it before every tick; `set_night` overrides the factor for tests.
pub fn set_clock(w: &mut ZoneWorld, unix_ms: u64) {
    w.unix_ms = unix_ms;
    let hour = world_hour(unix_ms);
    w.night = if w.cfg.kind == ZoneKind::Overworld {
        night_factor(hour)
    } else {
        0.0
    };
}

/// The satchel avatar `slot` has to recover.
#[inline]
pub fn satchel(w: &ZoneWorld, slot: u16) -> Option<&Satchel> {
    w.stakes
        .satchels
        .get(slot as usize)
        .and_then(Option::as_ref)
}

/// A fresh satchel state for avatar `a` (it joined).
pub(crate) fn reset(w: &mut ZoneWorld, a: usize) {
    if let Some(s) = w.stakes.satchels.get_mut(a) {
        *s = None;
    }
}

/// The satchel drop was taken: its gold is back.
pub(crate) fn recovered(w: &mut ZoneWorld, a: usize) {
    let n = w.stakes.satchels[a].map_or(0, |s| s.n);
    w.stakes.satchels[a] = None;
    let v = w.avatars.mv[a];
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Recovered, a as u16, NONE)
            .at(v.x, v.z)
            .value(n),
    );
}

/// Drops `n` gold of avatar `a` at `(x, z)` as its satchel. `false` when the drop pool is full.
fn leave_satchel(w: &mut ZoneWorld, a: usize, x: f32, z: f32, n: u32) -> bool {
    let payload = DropPayload::Gold(n);
    let Some(id) = loot::spawn(w, payload, a as u16, x, z, x, z, true) else {
        return false;
    };
    if let Some(d) = w.drops.list.last_mut() {
        d.satchel = true;
    }
    w.stakes.satchels[a] = Some(Satchel { x, z, n, drop: id });
    true
}

/// Puts the satchel of a loaded save back on the ground (the reference's `reset`). Replaces the
/// one avatar `slot` has out; `false` when there is no such avatar or no room.
pub fn restore_satchel(w: &mut ZoneWorld, slot: u16, x: f32, z: f32, n: u32) -> bool {
    let a = slot as usize;
    if !w.avatars.used.get(a).copied().unwrap_or(false) || n == 0 {
        return false;
    }
    discard_satchel(w, a);
    leave_satchel(w, a, x, z, n)
}

fn discard_satchel(w: &mut ZoneWorld, a: usize) {
    if let Some(old) = w.stakes.satchels[a].take() {
        w.drops.list.retain(|d| d.id != old.drop);
    }
}

/// `fall`: a death in the overworld drops `LOSS` of the purse where the avatar fell. A second
/// death while a satchel is out loses the first one for good. With no room for the drop the
/// purse is kept. Called from `combat::fall`.
pub(crate) fn fall(w: &mut ZoneWorld, a: usize) {
    let v = w.avatars.mv[a];
    let (x, z) = (v.x, v.z);
    discard_satchel(w, a);
    let mut lost = if w.cfg.kind == ZoneKind::Overworld {
        (w.goods[a].gold as f32 * LOSS).floor() as u32
    } else {
        0
    };
    if lost >= 1 && leave_satchel(w, a, x, z, lost) {
        w.goods[a].gold -= lost;
        economy::note(w, a, GoldReason::Satchel, -i64::from(lost));
    } else {
        lost = 0;
    }
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Fallen, a as u16, NONE)
            .at(x, z)
            .value(lost),
    );
}

/// The stakes step: day and night, and satchels that are gone.
pub fn run(w: &mut ZoneWorld) {
    let dark = night(w) > DARK;
    if w.stakes.dark != Some(dark) {
        let first = w.stakes.dark.is_none();
        w.stakes.dark = Some(dark);
        if !first && w.cfg.kind == ZoneKind::Overworld {
            let kind = if dark {
                ZoneEventKind::Nightfall
            } else {
                ZoneEventKind::Daybreak
            };
            w.events.push(ZoneEvent::new(kind, NONE, NONE));
        }
    }
    for a in 0..w.stakes.satchels.len() {
        if w.stakes.satchels[a].is_some_and(|s| w.drops.find(s.drop).is_none()) {
            w.stakes.satchels[a] = None;
        }
    }
}

/// Hashes the night state and the satchels.
pub(crate) fn hash_state(h: &mut crate::StateHasher, w: &ZoneWorld) {
    h.u32(u32::from(w.stakes.dark == Some(true)));
    for s in &w.stakes.satchels {
        match s {
            Some(s) => {
                h.f32(s.x);
                h.f32(s.z);
                h.u32(s.n);
                h.u32(s.drop);
            }
            None => h.u32(u32::MAX),
        }
    }
}
