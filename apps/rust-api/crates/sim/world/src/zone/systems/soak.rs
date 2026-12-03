//! Soak memory and the brace (`docs/specs/mmo.md` §15.14, issue #403): what a Barrier or a brace
//! kept off an avatar in the last seconds, which skills read (`soakMore`); the `brace` behaviour
//! (Keep the Door), which takes less from the front, stops monster missiles and ends in a shove; and
//! the Barrier that adds up (`barrierAdds`).
//!
//! No allocation: the memory is the ring of `rewind`, one per avatar.

use rb_sim_content::ids::ParamId;
use rb_sim_math::len2;

use crate::StateHasher;
use crate::rpg::build::CompiledParams;
use crate::rpg::stats::StatId;
use crate::zone::systems::skills::{CastCtx, dir_from_yaw, ticks};
use crate::zone::systems::{behaviors, combat, pvp, resource, status};
use crate::zone::world::{ZoneWorld, event_flags};

/// Seconds between two heals of `guardHeal`.
const GUARD_HEAL_ICD: f32 = 1.0;
/// Seconds the cover of the allies behind a brace lasts, given again while they stay.
const COVER_S: f32 = 0.5;
/// The reach of the shove when the skill names none.
const SHOVE_RADIUS: f32 = 3.0;

/// An avatar's brace.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Brace {
    until: u64,
    /// A heavy blow before this tick makes it free.
    free_until: u64,
    /// It costs nothing any more.
    free: bool,
    /// The resource it has taken.
    spent: f32,
    /// What it and a Barrier behind it kept off so far.
    soaked: f32,
    heal_at: u64,
    ctx: CastCtx,
}

impl Brace {
    pub(crate) fn hash(&self, h: &mut StateHasher) {
        h.u64(self.until);
        h.u32(u32::from(self.free));
        h.f32(self.spent);
        h.f32(self.soaked);
    }
}

// ---------------------------------------------------------------------------------------------
// The memory

/// A Barrier took `amount` of a hit on avatar `a`.
pub(crate) fn soaked(w: &mut ZoneWorld, a: usize, amount: f32, over_time: bool) {
    if amount <= 0.0 {
        return;
    }
    remember(w, a, amount);
    resource::soaked(w, a, amount, over_time);
}

fn remember(w: &mut ZoneWorld, a: usize, amount: f32) {
    let tick = w.tick;
    w.skills.soaked[a].record(tick, amount);
    if let Some(b) = &mut w.skills.avatars[a].brace {
        b.soaked += amount;
    }
}

/// `soakMore`: how much more a cast deals for each tenth of max life soaked in the last
/// `soakWindow` seconds, of which at most `soakMax` (a share of max life) counts.
pub(crate) fn more(w: &ZoneWorld, a: usize, params: &CompiledParams) -> f32 {
    let k = w.skills.keys;
    let p = |key: ParamId, or: f32| params.get(key).unwrap_or(or);
    let per_tenth = p(k.soak_more, 0.0);
    let max = w.avatars.life[a].max_hp;
    if per_tenth <= 0.0 || max <= 0.0 {
        return 0.0;
    }
    let window = ticks(w, p(k.soak_window, 3.0));
    let soaked = w.skills.soaked[a].sum(w.tick, window);
    per_tenth * (soaked / max).min(p(k.soak_max, 1.0)) * 10.0
}

// ---------------------------------------------------------------------------------------------
// The brace

#[inline]
pub(crate) fn bracing(w: &ZoneWorld, a: usize) -> bool {
    w.skills.avatars[a].brace.is_some()
}

/// `brace`: for `duration` seconds blows from the front (`arc`, as a cosine) deal `less`, and the
/// resource drains by `drain` a second. The skill's status holds while it does. A row with
/// `targeting: direction` turns the caster to the aim first.
pub(crate) fn start(w: &mut ZoneWorld, ctx: &CastCtx) {
    let k = w.skills.keys;
    let a = usize::from(ctx.owner);
    let seconds = ctx.or(k.duration, 2.5);
    w.skills.avatars[a].brace = Some(Brace {
        until: w.tick + ticks(w, seconds),
        free_until: w.tick + ticks(w, ctx.val(k.free)),
        free: false,
        spent: ctx.val(k.cost).max(0.0),
        soaked: 0.0,
        heal_at: 0,
        ctx: *ctx,
    });
    if let Some(id) = w.db.skills.get(ctx.skill.index()).and_then(|d| d.status) {
        status::apply_avatar(w, a, id, seconds, ctx.val(k.potency), 1);
    }
}

/// A second tap of the skill ends the brace, once its free time is over or used. True when avatar
/// `a` braces with `ctx`'s skill, so the tap is no cast.
pub(crate) fn tap(w: &mut ZoneWorld, a: usize, skill: rb_sim_content::ids::SkillId) -> bool {
    let Some(b) = w.skills.avatars[a].brace.filter(|b| b.ctx.skill == skill) else {
        return false;
    };
    if b.free || w.tick >= b.free_until {
        release(w, a);
    }
    true
}

/// `(x, z)` lies in front of avatar `a` as the brace of `ctx` counts it.
fn ahead(w: &ZoneWorld, a: usize, ctx: &CastCtx, x: f32, z: f32) -> bool {
    let mv = w.avatars.mv[a];
    let (dx, dz) = (x - mv.x, z - mv.z);
    let d = rb_sim_math::sqrt(len2(dx, dz));
    let (fx, fz) = dir_from_yaw(mv.yaw);
    d < 0.05 || (dx * fx + dz * fz) / d >= ctx.val(w.skills.keys.arc)
}

/// What is left of a blow of `amount` from `(x, z)` on avatar `a`. `heavy` is a monster's
/// telegraphed blow; one of `heavyAt` of max life or more is heavy too. A heavy one while the brace
/// is free gives back what it cost, and `freeGen`.
pub(crate) fn guard(
    w: &mut ZoneWorld,
    a: usize,
    (x, z): (f32, f32),
    amount: u32,
    heavy: bool,
) -> u32 {
    let Some(mut b) = w.skills.avatars[a].brace else {
        return amount;
    };
    let k = w.skills.keys;
    if amount == 0 || !ahead(w, a, &b.ctx, x, z) {
        return amount;
    }
    let less = b.ctx.val(k.less).clamp(0.0, 1.0);
    let cut = ((amount as f32 * less).round() as u32).min(amount - 1);
    let max = w.avatars.life[a].max_hp;
    let at = b.ctx.val(k.heavy_at);
    let heavy = heavy || (at > 0.0 && amount as f32 >= at * max);
    let mut gives = 0.0;
    if heavy && !b.free && w.tick < b.free_until {
        b.free = true;
        gives = b.spent + b.ctx.val(k.free_gen);
        b.spent = 0.0;
    }
    let heal = b.ctx.val(k.guard_heal);
    let heals = heal > 0.0 && w.tick >= b.heal_at;
    if heals {
        b.heal_at = w.tick + ticks(w, GUARD_HEAL_ICD);
    }
    w.skills.avatars[a].brace = Some(b);
    remember(w, a, cut as f32);
    if gives > 0.0 {
        combat::gain(w, a, gives, false);
    }
    if heals {
        combat::heal_avatar(w, a, max * heal, true);
    }
    amount - cut
}

/// A monster's missile flying along `(vx, vz)` stops on the brace of avatar `a`.
pub(crate) fn stops(w: &ZoneWorld, a: usize, vx: f32, vz: f32) -> bool {
    let mv = w.avatars.mv[a];
    w.skills.avatars[a]
        .brace
        .is_some_and(|b| ahead(w, a, &b.ctx, mv.x - vx, mv.z - vz))
}

/// The brace of avatar `a` is gone, without a shove.
pub(crate) fn drop_brace(w: &mut ZoneWorld, a: usize) -> Option<CastCtx> {
    let b = w.skills.avatars[a].brace.take()?;
    if let Some(id) = w.db.skills.get(b.ctx.skill.index()).and_then(|d| d.status)
        && w.avatars.statuses[a].remove(id)
    {
        w.avatars.dirty[a] = true;
    }
    Some(b.ctx)
}

/// The brace of avatar `a` ends in its shove: what stands in front within `radius` takes the skill's
/// blow, and a monster also `soakBack` of what was soaked, at most `soakMax` of max life. A player
/// takes the blow alone.
pub(crate) fn release(w: &mut ZoneWorld, a: usize) {
    let Some(b) = w.skills.avatars[a].brace else {
        return;
    };
    let Some(ctx) = drop_brace(w, a) else {
        return;
    };
    let k = w.skills.keys;
    let r = ctx.or(k.radius, SHOVE_RADIUS);
    let mv = w.avatars.mv[a];
    let back = (b.soaked * ctx.val(k.soak_back))
        .min(ctx.or(k.soak_max, 1.0) * w.avatars.life[a].max_hp)
        .round();
    behaviors::blast_event(w, ctx.owner, mv.x, mv.z, r, ctx.element, 0);
    for m in 0..w.monsters.used.len() {
        let p = w.monsters.pos[m];
        if !behaviors::near(w, ctx.owner, m, mv.x, mv.z, r) || !ahead(w, a, &ctx, p.x, p.z) {
            continue;
        }
        behaviors::hit(w, &ctx, m, k.coef, 1.0, None, false);
        if back >= 1.0 && !w.monsters.life[m].dead {
            combat::damage_monster(w, m, back as u32, Some(ctx.owner), ctx.element, 0);
        }
    }
    for o in 0..w.avatars.used.len() {
        let p = w.avatars.mv[o];
        if behaviors::avatar_near(w, a, o, mv.x, mv.z, r) && ahead(w, a, &ctx, p.x, p.z) {
            behaviors::hit_player(w, &ctx, o, k.coef, 1.0, false);
        }
    }
}

/// One tick of every brace: the drain, its end, and with `shelter` the cover of the allies behind
/// it within `allies`.
pub(crate) fn run(w: &mut ZoneWorld) {
    for a in 0..w.avatars.used.len() {
        let Some(mut b) = w.skills.avatars[a].brace else {
            continue;
        };
        let k = w.skills.keys;
        if status::stopped(&w.avatars.statuses[a], &w.keys) {
            drop_brace(w, a);
            continue;
        }
        let drain = if b.free {
            0.0
        } else {
            b.ctx.val(k.drain).max(0.0) * w.dt
        };
        let have = w.avatars.life[a].resource;
        if w.tick >= b.until || (drain > 0.0 && have < drain) {
            release(w, a);
            continue;
        }
        w.avatars.life[a].resource = have - drain;
        b.spent += drain;
        w.skills.avatars[a].brace = Some(b);
        if b.ctx.val(k.shelter) > 0.0 {
            cover(w, a, &b.ctx);
        }
    }
}

fn cover(w: &mut ZoneWorld, a: usize, ctx: &CastCtx) {
    let id = w.keys.s.sheltered;
    let reach = ctx.val(w.skills.keys.allies);
    let mv = w.avatars.mv[a];
    let (fx, fz) = dir_from_yaw(mv.yaw);
    for b in 0..w.avatars.used.len() {
        let p = w.avatars.mv[b];
        if b != a
            && behaviors::ally_near(w, a, b, reach)
            && (p.x - mv.x) * fx + (p.z - mv.z) * fz < 0.0
            && !w.avatars.statuses[b].has(id)
        {
            status::apply_avatar(w, b, id, COVER_S, 0.0, 1);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The Barrier that adds up

/// The most Barrier avatar `a` adds up to, as life; 0 when its Barriers do not add up.
pub(crate) fn barrier_cap(w: &ZoneWorld, a: usize) -> f32 {
    let totals = &w.avatars.build[a].totals;
    let mut share = totals.add_of(StatId::BarrierAdds);
    if share > 0.0 && pvp::engaged(w, a) {
        share = share.min(totals.add_of(StatId::BarrierPvp).max(0.0));
    }
    share.max(0.0) * w.avatars.life[a].max_hp
}

/// A player's blow is about to land on avatar `a`: a Barrier that added up past the cap of such a
/// fight is cut to it first.
pub(crate) fn before_player_blow(w: &mut ZoneWorld, a: usize, flags: u8) {
    let totals = &w.avatars.build[a].totals;
    if flags & event_flags::FROM_AVATAR != 0 && totals.add_of(StatId::BarrierAdds) > 0.0 {
        let cap = totals.add_of(StatId::BarrierPvp).max(0.0) * w.avatars.life[a].max_hp;
        let l = &mut w.avatars.life[a];
        l.barrier = l.barrier.min(cap);
    }
}

/// What `healLess` leaves of life regeneration, life on hit and tonics.
pub(crate) fn heal_left(w: &ZoneWorld, a: usize) -> f32 {
    1.0 - w.avatars.build[a]
        .totals
        .add_of(StatId::HealLess)
        .clamp(0.0, 1.0)
}
