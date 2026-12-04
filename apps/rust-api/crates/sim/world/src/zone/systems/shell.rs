//! The Barrier that bursts (`docs/specs/mmo.md` §15.15, issue #403): a cast with `coefBreak` that
//! raised a Barrier bursts around its caster when damage takes the last of that Barrier. One that
//! runs out or is spent does not. The caster's own burn is damage like any other: the Barrier takes
//! it before life, and may break on it.
//!
//! No allocation: one cast per avatar.

use crate::StateHasher;
use crate::zone::systems::behaviors::{self, PendingKind};
use crate::zone::systems::skills::{self, CastCtx};
use crate::zone::world::{MAX_AVATARS, ZoneWorld};

/// The reach of the burst when the row names neither `breakRadius` nor `radius`.
const RADIUS: f32 = 3.0;

/// The cast each avatar's Barrier bursts with.
#[derive(Clone, Debug)]
pub(crate) struct Shells {
    armed: Vec<Option<CastCtx>>,
}

impl Shells {
    pub(crate) fn new(max_avatars: usize) -> Self {
        Self {
            armed: vec![None; max_avatars.min(MAX_AVATARS)],
        }
    }

    /// Avatar `a`'s Barrier bursts no more: a new one is raised from nothing, or it joined, left or
    /// fell.
    pub(crate) fn disarm(&mut self, a: usize) {
        if let Some(s) = self.armed.get_mut(a) {
            *s = None;
        }
    }

    pub(crate) fn hash(&self, h: &mut StateHasher) {
        for (a, s) in self.armed.iter().enumerate() {
            if let Some(ctx) = s {
                h.u32(a as u32);
                h.u32(u32::from(ctx.skill.0));
            }
        }
    }
}

/// After the behaviour of `ctx`: with `coefBreak`, the Barrier its caster holds now bursts when it
/// is broken, whatever is added to it later.
pub(crate) fn arm(w: &mut ZoneWorld, ctx: &CastCtx) {
    let a = usize::from(ctx.owner);
    if ctx.val(w.skills.keys.coef_break) > 0.0
        && w.avatars.life[a].barrier > 0.0
        && let Some(s) = w.skills.shells.armed.get_mut(a)
    {
        *s = Some(*ctx);
    }
}

/// Damage took the last of avatar `a`'s Barrier. The burst waits for the next look at what is
/// pending, so that nothing is struck in the middle of the blow that broke it.
pub(crate) fn broken(w: &mut ZoneWorld, a: usize) {
    if let Some(ctx) = w.skills.shells.armed.get_mut(a).and_then(Option::take) {
        behaviors::later(w, 0.0, &ctx, PendingKind::Burst);
    }
}

/// Avatar `a`'s Barrier ran out: it bursts only with `breakExpire`, and never after this.
pub(crate) fn expired(w: &mut ZoneWorld, a: usize) {
    let key = w.skills.keys.break_expire;
    if let Some(ctx) = w.skills.shells.armed.get_mut(a).and_then(Option::take)
        && ctx.val(key) > 0.0
    {
        behaviors::later(w, 0.0, &ctx, PendingKind::Burst);
    }
}

/// `coefBreak` within `breakRadius` of the caster, with the statuses of the skill. A burst that
/// finds `breakRefundAt` foes gives `breakRefund` of the cooldown back.
pub(crate) fn burst(w: &mut ZoneWorld, ctx: &CastCtx) {
    let k = w.skills.keys;
    let mv = w.avatars.mv[usize::from(ctx.owner)];
    let r = ctx.or(k.break_radius, ctx.or(k.radius, RADIUS));
    behaviors::blast_event(w, ctx.owner, mv.x, mv.z, r, ctx.element, 0);
    let at = Some((mv.x, mv.z));
    let need = ctx.val(k.break_refund_at).round() as usize;
    if need > 0 {
        let a = usize::from(ctx.owner);
        let monsters =
            (0..w.monsters.used.len()).filter(|&m| behaviors::near(w, ctx.owner, m, mv.x, mv.z, r));
        let players =
            (0..w.avatars.used.len()).filter(|&b| behaviors::avatar_near(w, a, b, mv.x, mv.z, r));
        if monsters.count() + players.count() >= need {
            skills::give_back(w, ctx, ctx.val(k.break_refund));
        }
    }
    behaviors::hit_around(w, ctx, mv.x, mv.z, r, k.coef_break, 1.0, at);
}
