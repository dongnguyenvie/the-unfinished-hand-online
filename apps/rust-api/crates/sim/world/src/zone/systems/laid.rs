//! What an avatar laid on the ground, for the Bramble (`docs/specs/mmo.md` §15.15, issue #403).
//!
//! **Laid again** (`layAgain`): for that long, a trap of the caster that springs, or a mark that
//! spent its `crossMax`, is laid again where it was, `layAgainMax` times in all.
//!
//! **Waiting doses** (`coefStep`): points of the owned tally ([`tally`]) that do nothing until their
//! foe steps into something of the writer: a trap that springs on it, a mark it crosses, a zone with
//! `laid`. Then all of them land at once, as a payout. They never tick.
//!
//! No allocation: fixed arrays, one per avatar.

use rb_sim_math::len2;

use crate::StateHasher;
use crate::zone::systems::behaviors::{self, Area};
use crate::zone::systems::skills::{CastCtx, ticks};
use crate::zone::systems::tally::{self, Debtor, TALLY_SLOTS};
use crate::zone::systems::{combat, riders};
use crate::zone::world::{MAX_AVATARS, ZoneWorld};

/// The times things are laid again when the row names none, and the most any row may give.
const AGAIN: f32 = 6.0;
const AGAIN_MAX: f32 = 64.0;
/// A trap laid again arms this long at the least, so one foe does not take all of them at once.
pub(crate) const AGAIN_ARM: f32 = 0.5;

/// The window of one avatar.
#[derive(Clone, Copy, Default, Debug)]
struct Window {
    until: u64,
    left: u8,
}

/// What the waiting doses of one avatar are worth, and which of their foes stood in a `laid` zone
/// of theirs at the last tick.
#[derive(Clone, Copy, Debug)]
struct Doses {
    /// The damage of one point, before the foe's defences, and the cast that set it.
    worth: f32,
    ctx: Option<CastCtx>,
    inside: [Option<(Debtor, bool)>; TALLY_SLOTS],
}

impl Doses {
    const NONE: Self = Self {
        worth: 0.0,
        ctx: None,
        inside: [None; TALLY_SLOTS],
    };
}

#[derive(Clone, Debug)]
pub(crate) struct Laid {
    again: Vec<Window>,
    doses: Vec<Doses>,
}

impl Laid {
    pub(crate) fn new(max_avatars: usize) -> Self {
        let n = max_avatars.min(MAX_AVATARS);
        Self {
            again: vec![Window::default(); n],
            doses: vec![Doses::NONE; n],
        }
    }

    /// Avatar `a` joined, left or fell: its window and its doses are over.
    pub(crate) fn reset(&mut self, a: usize) {
        if let Some(w) = self.again.get_mut(a) {
            *w = Window::default();
        }
        if let Some(d) = self.doses.get_mut(a) {
            *d = Doses::NONE;
        }
    }

    /// Only what is in use, so a zone without any of it hashes as before.
    pub(crate) fn hash(&self, h: &mut StateHasher) {
        for (a, w) in self.again.iter().enumerate().filter(|(_, w)| w.until > 0) {
            h.u32(a as u32);
            h.u64(w.until);
            h.u32(u32::from(w.left));
        }
        for (a, d) in self.doses.iter().enumerate().filter(|(_, d)| d.worth > 0.0) {
            h.u32(a as u32);
            h.f32(d.worth);
            for (_, inside) in d.inside.iter().flatten() {
                h.u32(u32::from(*inside));
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Laid again

/// `layAgain`: the window of the caster opens, or opens anew.
pub(crate) fn open(w: &mut ZoneWorld, ctx: &CastCtx) {
    let k = w.skills.keys;
    let seconds = ctx.val(k.lay_again);
    if seconds <= 0.0 {
        return;
    }
    let window = Window {
        until: w.tick + ticks(w, seconds),
        left: ctx.or(k.lay_again_max, AGAIN).round().clamp(0.0, AGAIN_MAX) as u8,
    };
    if let Some(slot) = w.skills.laid.again.get_mut(usize::from(ctx.owner)) {
        *slot = window;
    }
}

/// Something of avatar `a` sprang: true when it is to be laid again, which counts.
pub(crate) fn again(w: &mut ZoneWorld, a: usize) -> bool {
    let tick = w.tick;
    if w.avatars.life[a].dead {
        return false;
    }
    let Some(window) = w.skills.laid.again.get_mut(a) else {
        return false;
    };
    let on = tick < window.until && window.left > 0;
    if on {
        window.left -= 1;
    }
    on
}

/// How often avatar `a` may still have something laid again.
#[cfg(test)]
pub(crate) fn again_left(w: &ZoneWorld, a: usize) -> u8 {
    let window = w.skills.laid.again[a];
    if w.tick < window.until {
        window.left
    } else {
        0
    }
}

// ---------------------------------------------------------------------------------------------
// Waiting doses

/// `coefStep` of a cast that writes: from now on a point of its caster's tally is worth that much
/// weapon damage when its foe steps into something of theirs. The latest such cast decides.
pub(crate) fn wrote(w: &mut ZoneWorld, ctx: &CastCtx) {
    let coef = ctx.val(w.skills.keys.coef_step);
    if coef <= 0.0 {
        return;
    }
    let a = usize::from(ctx.owner);
    // The weapon's middle, not a roll: a dose is the same whenever it lands.
    let weapon = w.avatars.build[a].derived.weapon;
    let worth = combat::scaled(w, ctx, (weapon.min + weapon.max) * 0.5 * coef);
    if let Some(d) = w.skills.laid.doses.get_mut(a) {
        d.worth = worth;
        d.ctx = Some(*ctx);
    }
}

/// `who` stepped into something of avatar `a`: the doses waiting on it land.
pub(crate) fn step(w: &mut ZoneWorld, a: usize, who: Debtor) {
    let Some(d) = w.skills.laid.doses.get(a).copied() else {
        return;
    };
    let Some(ctx) = d.ctx.filter(|_| d.worth > 0.0) else {
        return;
    };
    match who {
        Debtor::Monster(r) => {
            let m = usize::from(r.slot);
            if w.monsters.life[m].dead || w.monsters.life[m].under {
                return;
            }
            let points = tally::take(w, a, who);
            if points > 0 {
                behaviors::payout(w, &ctx, m, d.worth * f32::from(points));
            }
        }
        Debtor::Avatar(b) => {
            let points = tally::take(w, a, who);
            if points > 0 {
                let raw = d.worth * f32::from(points);
                riders::payout(w, a, usize::from(b), raw, ctx.element);
            }
        }
    }
}

/// [`step`] for monster `m`.
pub(crate) fn step_monster(w: &mut ZoneWorld, a: usize, m: usize) {
    if let Some(r) = w.monster_ref(m as u16) {
        step(w, a, Debtor::Monster(r));
    }
}

/// Where a debtor stands, and the reach its body adds.
fn stands(w: &ZoneWorld, who: Debtor) -> (f32, f32, f32) {
    match who {
        Debtor::Monster(r) => {
            let m = usize::from(r.slot);
            let p = &w.monsters.pos[m];
            (p.x, p.z, w.monsters.info[m].radius)
        }
        Debtor::Avatar(b) => {
            let mv = &w.avatars.mv[usize::from(b)];
            (mv.x, mv.z, 0.0)
        }
    }
}

fn within(w: &ZoneWorld, who: Debtor, (x, z, r): (f32, f32, f32)) -> bool {
    let (px, pz, body) = stands(w, who);
    let reach = r + body;
    len2(px - x, pz - z) < reach * reach
}

/// A `laid` zone of avatar `a` was dropped on `circle`: who stands there did not step into it.
pub(crate) fn dropped(w: &mut ZoneWorld, a: usize, circle: (f32, f32, f32)) {
    if w.skills.laid.doses.get(a).is_none_or(|d| d.worth <= 0.0) {
        return;
    }
    let held = tally::held(w, a);
    for (i, who) in held.into_iter().enumerate() {
        if let Some(who) = who
            && within(w, who, circle)
        {
            w.skills.laid.doses[a].inside[i] = Some((who, true));
        }
    }
}

/// Lands the doses of every foe that stepped into a `laid` zone of their writer since the last tick.
pub(crate) fn run(w: &mut ZoneWorld) {
    if w.skills.laid.doses.iter().all(|d| d.worth <= 0.0) {
        return;
    }
    // A bit an entry of each avatar: its foe is in such a zone now.
    let mut now = [0_u8; MAX_AVATARS];
    let key = w.skills.keys.laid;
    for i in 0..w.skills.areas.len() {
        let Area { x, z, r, ctx, .. } = w.skills.areas[i];
        let a = usize::from(ctx.owner);
        if ctx.val(key) <= 0.0 || w.skills.laid.doses.get(a).is_none_or(|d| d.worth <= 0.0) {
            continue;
        }
        for (slot, who) in tally::held(w, a).into_iter().enumerate() {
            if who.is_some_and(|who| within(w, who, (x, z, r))) {
                now[a] |= 1 << slot;
            }
        }
    }
    for a in 0..w.skills.laid.doses.len() {
        if w.skills.laid.doses[a].worth <= 0.0 {
            continue;
        }
        for (slot, who) in tally::held(w, a).into_iter().enumerate() {
            let Some(who) = who else {
                continue;
            };
            let inside = now[a] & (1 << slot) != 0;
            // One first seen inside, a dose written on a foe that stood there, did not step in.
            let entered = inside
                && w.skills.laid.doses[a].inside[slot].is_some_and(|(o, was)| o == who && !was);
            w.skills.laid.doses[a].inside[slot] = Some((who, inside));
            if entered {
                step(w, a, who);
            }
        }
    }
}
