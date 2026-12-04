//! Player riders (issue #403, `docs/specs/mmo.md` §15.13): the statuses a skill with `players` in
//! its row puts on other players. Without it a hit on a player is damage only, as ever.
//!
//! Everything goes through [`pvp::can_damage`]: when a status is put on, every [`status::TICK`]
//! while it is held, and for each tick of damage. A status whose gate is shut ends, with all its
//! source put on that player. The source is kept, so a death by a status is its kill like one by
//! a blow (`pvp::land`). A player is never moved or taunted.
//!
//! No allocation: statuses sit in the avatar's eight slots, and never push one of its own out.

use rb_sim_content::combat::{SkillDef, StatusDef, StatusKind};
use rb_sim_content::common::Element;
use rb_sim_content::ids::StatusId;

use crate::rpg::build::CompiledParams;
use crate::rpg::rng_chance;
use crate::zone::systems::skills::CastCtx;
use crate::zone::systems::{behaviors, pets, progression, pvp, status};
use crate::zone::world::{Keys, ZoneWorld, event_flags};

/// The most a player's skill slows another player.
pub const SLOW_MAX: f32 = 0.3;
/// The longest a player's skill roots or stuns another player, in seconds.
pub const HOLD_MAX_S: f32 = 0.6;
/// Seconds after a hold in which no player's skill roots or stuns that player again.
pub const HOLD_IMMUNE_S: f32 = 8.0;
/// The most one blow, or one payout, of an opted-in skill takes of a player's full life: whatever the
/// gear, no such skill kills a fresh player by itself.
pub const BLOW_MAX: f32 = 0.4;

/// The skill of `ctx` opted in: its statuses land on players.
#[inline]
pub(crate) fn on(w: &ZoneWorld, ctx: &CastCtx) -> bool {
    w.db.skills
        .get(ctx.skill.index())
        .is_some_and(|d| d.players)
}

/// What one blow of skill `def` takes from avatar `b` at most: [`BLOW_MAX`] when it opted in.
pub(crate) fn blow_max(w: &ZoneWorld, b: usize, def: &SkillDef) -> u32 {
    if def.players {
        share_max(w, b)
    } else {
        u32::MAX
    }
}

fn share_max(w: &ZoneWorld, b: usize) -> u32 {
    (w.avatars.life[b].max_hp * BLOW_MAX).max(1.0) as u32
}

/// What one blow of a companion of avatar `a` takes from avatar `b` at most: [`BLOW_MAX`] when
/// the class of `a` has branches, whose blows on players are capped, a great beast's among them.
pub(crate) fn companion_max(w: &ZoneWorld, a: usize, b: usize) -> u32 {
    let class = w.avatars.sheet[a].class_id;
    if w.db.branches.rows().iter().any(|x| x.class == class) {
        share_max(w, b)
    } else {
        u32::MAX
    }
}

/// What a player may put on a player: a slow, a root, a stun, damage over time and marks (a
/// debuff that changes no stat). Not a freeze, a taunt, or a debuff with stats of its own, which
/// no cap here would hold.
fn allowed(k: &Keys, id: StatusId, def: &StatusDef) -> bool {
    id == k.s.slow
        || id == k.s.stun
        || id == k.s.rooted
        || (def.kind == StatusKind::Debuff
            && def.cc.is_none()
            && def.mods.is_empty()
            && def.effects.is_empty())
}

/// Avatar `a` puts a status on avatar `b`, through the gate and the caps. A Chill lands as a slow
/// of the same strength. For damage over time `potency` is the unscaled damage per second. Putting
/// one on is a PvP act, like a hit. False when nothing came of it.
pub(crate) fn afflict(
    w: &mut ZoneWorld,
    a: usize,
    b: usize,
    id: StatusId,
    dur: f32,
    potency: f32,
    stacks: u8,
) -> bool {
    let k = w.keys;
    let id = if id == k.s.chill { k.s.slow } else { id };
    let db = w.db;
    // Written so that NaN is refused.
    let lasts = dur > 0.0;
    if !lasts
        || !db
            .statuses
            .get(id.index())
            .is_some_and(|d| allowed(&k, id, d))
        || !pvp::can_damage(w, a, b)
        || w.avatars.life[b].invuln > 0.0
    {
        return false;
    }
    let hold = id == k.s.stun || id == k.s.rooted;
    let (mut dur, mut potency) = (dur, potency);
    if hold {
        if pvp::hold_immune(w, b) {
            return false;
        }
        dur = (dur * w.avatars.build[b].derived.cc_taken).min(HOLD_MAX_S);
    }
    if id == k.s.slow {
        potency = potency.min(SLOW_MAX);
        if potency <= 0.0 {
            return false;
        }
    }
    if !status::apply_from_player(w, b, id, dur, potency, stacks, a as u16) {
        return false;
    }
    if hold {
        pvp::held(w, b, dur + HOLD_IMMUNE_S);
    }
    pvp::acted(w, a, b);
    progression::mark_combat(w, a);
    progression::mark_combat(w, b);
    pets::note_foe(w, a, b as u16);
    pets::note_foe(w, b, a as u16);
    true
}

/// Damage over time of avatar `a` on avatar `b` from a blow of `hit`, as on a monster
/// ([`status::apply_dot_monster`]); the PvP scale comes in when it ticks.
fn dot(w: &mut ZoneWorld, a: usize, b: usize, id: StatusId, hit: f32, fraction: f32, dur: f32) {
    if fraction > 0.0 && dur > 0.0 && hit > 0.0 {
        let potency = status::dot_potency(w, a, id, hit, fraction, dur);
        afflict(w, a, b, id, dur, potency, 1);
    }
}

/// A blow of an opted-in cast landed on avatar `b` for `amount`: it cashes in what it consumes,
/// then leaves its statuses and those of the build's on-hit rules that name the skill.
pub(crate) fn struck(w: &mut ZoneWorld, ctx: &CastCtx, b: usize, amount: u32) {
    let a = usize::from(ctx.owner);
    consume(w, ctx, b);
    let hit = amount as f32;
    leave(w, a, b, &ctx.params, hit);
    let d = w.avatars.build[a].derived.status_duration;
    let k = w.keys.s;
    for i in 0..w.avatars.build[a].on_hit().len() {
        let r = w.avatars.build[a].on_hit()[i];
        if r.skill != Some(ctx.skill) || !rng_chance(&mut w.rng_combat, r.chance) {
            continue;
        }
        if r.status == k.burn || r.status == k.bleed || r.status == k.poison {
            dot(w, a, b, r.status, hit, r.potency, r.duration * d);
        } else {
            afflict(w, a, b, r.status, r.duration * d, r.potency, r.stacks);
        }
    }
}

/// The statuses of a skill's parameters (`combat::leave_statuses` for a player): no freeze, taunt
/// or mirage. A blow without damage (`hit` 0) leaves no damage over time.
pub(crate) fn leave(w: &mut ZoneWorld, a: usize, b: usize, params: &CompiledParams, hit: f32) {
    let k = w.keys;
    let d = w.avatars.build[a].derived.status_duration;
    let p = |key| params.get(key).unwrap_or(0.0);
    let stun = p(k.p.stun);
    if stun > 0.0 {
        let chance = params.get(k.p.stun_chance).unwrap_or(1.0);
        if rng_chance(&mut w.rng_combat, chance) {
            afflict(w, a, b, k.s.stun, stun * d, 0.0, 1);
        }
    }
    afflict(w, a, b, k.s.rooted, p(k.p.root) * d, 0.0, 1);
    afflict(w, a, b, k.s.vulnerable, p(k.p.vuln) * d, 0.0, 1);
    for (share, dur, id, dur0) in [
        (k.p.burn, k.p.burn_dur, k.s.burn, 3.0),
        (k.p.bleed, k.p.bleed_dur, k.s.bleed, 4.0),
        (k.p.poison, k.p.poison_dur, k.s.poison, 4.0),
    ] {
        let dur = params.get(dur).unwrap_or(dur0) * d;
        dot(w, a, b, id, hit, p(share), dur);
    }
    let chill = p(k.p.chill);
    if chill > 0.0 {
        afflict(w, a, b, k.s.chill, 3.0 * d, chill, 1);
    }
    let slow = p(k.p.slow);
    if slow > 0.0 {
        let dur = params.get(k.p.slow_dur).unwrap_or(2.0) * d;
        afflict(w, a, b, k.s.slow, dur, slow, 1);
    }
}

/// Avatar `b` holds status `id` of avatar `a`.
pub(crate) fn holds(w: &ZoneWorld, b: usize, id: StatusId, a: usize) -> bool {
    w.avatars.statuses[b]
        .as_slice()
        .iter()
        .any(|s| s.id == id && s.src == Some(a as u16))
}

/// `consumeDot` and `consumeMarkedPoison` on a player: what is left of the caster's own Bleed and
/// Poison lands at once as a payout. Another player's stays.
fn consume(w: &mut ZoneWorld, ctx: &CastCtx, b: usize) {
    let (a, k, sk) = (usize::from(ctx.owner), w.keys, w.skills.keys);
    let all = ctx.val(sk.consume_dot) > 0.0;
    let marked = w.skills.marked;
    let poison = ctx.val(sk.consume_marked_poison) > 0.0 && holds(w, b, marked, a);
    for (id, el, takes) in [
        (k.s.bleed, Element::Physical, all),
        (k.s.poison, Element::Poison, all || poison),
    ] {
        if !takes {
            continue;
        }
        let mut rest = 0.0;
        w.avatars.statuses[b].retain(|s| {
            let own = s.id == id && s.src == Some(ctx.owner);
            if own {
                rest += s.potency * s.left.max(0.0);
            }
            !own
        });
        payout(w, a, b, rest, el);
    }
}

/// A payout of avatar `a` on avatar `b`: `raw` damage, as a monster would take it before its
/// resistance, at the payout scale of `pvp.json`, up to [`BLOW_MAX`] and through the gate. It cannot crit, be dodged
/// or blocked, and counts as damage over time. False when nothing landed.
pub(crate) fn payout(w: &mut ZoneWorld, a: usize, b: usize, raw: f32, el: Element) -> bool {
    let landed = raw > 0.0 && pvp::can_damage(w, a, b);
    if landed {
        let scale = w.db.pvp.payout;
        let most = share_max(w, b);
        over_time(w, a, b, raw * scale, el, most);
    }
    landed
}

fn over_time(w: &mut ZoneWorld, a: usize, b: usize, amount: f32, el: Element, most: u32) {
    let vulnerable = w.avatars.statuses[b].has(w.keys.s.vulnerable);
    let resist = w.avatars.build[b].derived.resist.get(el);
    let share = pvp::tuning(w, a).dealt;
    let amount = amount * share * (1.0 - resist) * if vulnerable { 1.2 } else { 1.0 };
    let flags = event_flags::FROM_AVATAR | event_flags::DOT;
    pvp::land(w, a, b, status::dot_amount(amount).min(most), el, flags);
}

/// One [`status::TICK`] of a status avatar `a` put on avatar `b`; `dot` is its element and
/// unscaled damage. False when the gate is shut: all `a` put on `b` ends.
pub(crate) fn tick(w: &mut ZoneWorld, a: usize, b: usize, dot: Option<(Element, f32)>) -> bool {
    if !pvp::can_damage(w, a, b) {
        return false;
    }
    let Some((el, raw)) = dot else {
        return true;
    };
    let scale = w.db.pvp.dot;
    over_time(w, a, b, raw * scale, el, u32::MAX);
    // The tick may have ended a duel.
    pvp::can_damage(w, a, b)
}

/// All avatar `a` put on avatar `b` is gone.
pub(crate) fn lift(w: &mut ZoneWorld, a: usize, b: usize) {
    let src = Some(a as u16);
    let list = &mut w.avatars.statuses[b];
    let before = list.len();
    list.retain(|s| s.src != src);
    if list.len() != before {
        w.avatars.dirty[b] = true;
    }
}

/// The marks avatar `a` laid on players are gone (`quarry::lift`; a cast of an opted-in mark).
pub(crate) fn lift_marks(w: &mut ZoneWorld, a: usize) {
    let (id, src) = (w.skills.marked, Some(a as u16));
    for list in &mut w.avatars.statuses {
        list.retain(|s| s.id != id || s.src != src);
    }
}

/// The player nearest `(x, z)` within `r` whom avatar `a` may hurt, and its squared distance.
pub(crate) fn nearest(w: &ZoneWorld, a: usize, x: f32, z: f32, r: f32) -> Option<(usize, f32)> {
    let mut best: Option<(usize, f32)> = None;
    for b in 0..w.avatars.used.len() {
        if !behaviors::avatar_near(w, a, b, x, z, r) {
            continue;
        }
        let mv = &w.avatars.mv[b];
        let d2 = rb_sim_math::len2(mv.x - x, mv.z - z);
        if best.is_none_or(|(_, d)| d2 < d) {
            best = Some((b, d2));
        }
    }
    best
}

#[cfg(test)]
mod tests;
