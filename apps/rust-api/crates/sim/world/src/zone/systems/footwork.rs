//! Footwork (`docs/specs/mmo.md` §15.16, issue #403): what an avatar's own legs pay for. A
//! resource fed by the metres it ran (the `run` rule), more damage for a cast made after standing
//! still (`stillFor`), and a shot loaded by running without being hit that waits until it is fired
//! (`loadRun`).
//!
//! Only walked metres are run ones: not those of a dash, a leap, a swap or a mount.
//!
//! No allocation: one fixed record per avatar.

use rb_sim_content::combat::SkillDef;
use rb_sim_math::len2;

use crate::StateHasher;
use crate::rpg::build::CompiledParams;
use crate::zone::systems::combat;
use crate::zone::systems::resource;
use crate::zone::systems::rods;
use crate::zone::systems::skills::ticks;
use crate::zone::world::ZoneWorld;

/// A step shorter than this in one tick is standing still, in metres.
const STILL_M: f32 = 0.005;

/// One avatar's footwork.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Foot {
    /// Where it stood after its last move.
    x: f32,
    z: f32,
    /// The tick it last moved on.
    since: u64,
    /// Metres run since a blow reached it or it loaded.
    run: f32,
    loaded: bool,
}

impl Foot {
    pub(crate) const EMPTY: Self = Self {
        x: 0.0,
        z: 0.0,
        since: 0,
        run: 0.0,
        loaded: false,
    };

    pub(crate) fn hash(&self, h: &mut StateHasher) {
        h.u64(self.since);
        h.f32(self.run);
        h.u32(u32::from(self.loaded));
    }
}

/// Avatar `a` starts afresh where it stands: it joined, or fell.
pub(crate) fn reset(w: &mut ZoneWorld, a: usize) {
    let mv = w.avatars.mv[a];
    w.skills.footwork[a] = Foot {
        x: mv.x,
        z: mv.z,
        since: w.tick,
        ..Foot::EMPTY
    };
}

/// The movement step of avatar `a` is over, in which it walked `walked` metres on foot (0 for a
/// dash, and on a mount).
pub(crate) fn moved(w: &mut ZoneWorld, a: usize, walked: f32) {
    let (mv, tick) = (w.avatars.mv[a], w.tick);
    let f = &mut w.skills.footwork[a];
    if len2(mv.x - f.x, mv.z - f.z) > STILL_M * STILL_M {
        f.since = tick;
    }
    (f.x, f.z) = (mv.x, mv.z);
    if walked <= 0.0 {
        return;
    }
    if let Some((per_m, max_per_s)) = resource::run_rule(w, a) {
        let gain = (walked * per_m).min(max_per_s * w.dt);
        if gain > 0.0 {
            combat::gain(w, a, gain, false);
        }
    }
    let need = load_run(w, a);
    if need <= 0.0 {
        return;
    }
    let f = &mut w.skills.footwork[a];
    if !f.loaded {
        f.run += walked;
        if f.run >= need {
            f.run = 0.0;
            f.loaded = true;
        }
    }
}

/// A blow reached avatar `a` (not damage over time): the run towards a load starts again. A shot
/// already loaded stays.
#[inline]
pub(crate) fn struck(w: &mut ZoneWorld, a: usize) {
    w.skills.footwork[a].run = 0.0;
}

/// The metres avatar `a` runs unhit to load a shot: the `loadRun` of the first learned skill that
/// has it, 0 without one.
pub(crate) fn load_run(w: &ZoneWorld, a: usize) -> f32 {
    let key = w.skills.keys.load_run;
    w.avatars.build[a]
        .skills()
        .iter()
        .find_map(|s| s.params.get(key).filter(|v| *v > 0.0))
        .unwrap_or(0.0)
}

/// A cast of `def` with `params` by avatar `a` is about to be made. One of a skill with `loadRun`
/// fires the loaded shot: it is cast Steady. Any other leaves it loaded.
pub(crate) fn fire(
    w: &mut ZoneWorld,
    a: usize,
    def: &SkillDef,
    params: &CompiledParams,
    before: &mut resource::Before,
) {
    if w.skills.footwork[a].loaded && params.get(w.skills.keys.load_run).is_some_and(|v| v > 0.0) {
        w.skills.footwork[a].loaded = false;
        resource::steady_anyway(w, a, def, before);
    }
}

/// Avatar `a` has stood where it is for `seconds`.
pub(crate) fn still(w: &ZoneWorld, a: usize, seconds: f32) -> bool {
    let (mv, f) = (w.avatars.mv[a], &w.skills.footwork[a]);
    len2(mv.x - f.x, mv.z - f.z) <= STILL_M * STILL_M
        && w.tick.saturating_sub(f.since) > ticks(w, seconds)
}

/// `stillFor`: how much more a cast deals when its caster stood still that long (`stillMore`), or
/// less when it did not (`stillLess`). Within `stillRod` of an own rod it counts as having stood.
pub(crate) fn still_more(w: &ZoneWorld, a: usize, params: &CompiledParams) -> f32 {
    let k = w.skills.keys;
    let need = params.get(k.still_for).unwrap_or(0.0);
    if need <= 0.0 {
        0.0
    } else if still(w, a, need) || rods::beside(w, a, params.get(k.still_rod).unwrap_or(0.0)) {
        params.get(k.still_more).unwrap_or(0.0)
    } else {
        -params.get(k.still_less).unwrap_or(0.0).clamp(0.0, 1.0)
    }
}

impl ZoneWorld {
    /// Avatar `slot` has a shot loaded by running (`loadRun`).
    pub fn loaded_shot(&self, slot: u16) -> bool {
        self.skills
            .footwork
            .get(usize::from(slot))
            .is_some_and(|f| f.loaded)
    }
}
