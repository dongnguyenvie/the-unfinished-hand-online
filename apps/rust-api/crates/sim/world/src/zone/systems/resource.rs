//! Class resource rules (`docs/content/classes.md` §2.1, issue #205): the closed
//! [`ResourceRule`] list of each class's `ResourceDef`, and the spend parameters a cast reads
//! (`fill`, `vent`, `consume`, `perUnit`, `minUnit`). A pool spends `cost`; a fill starts at 0,
//! casts add to it and some skills empty it. The class skill rules on top (#204, §4 and §5):
//! what a cast reads before it pays (`point_crit`, `steady`), what vented Heat buys
//! (`barrierPerUnit`, `freezePerUnit`, a heal's `perUnit`, `bank`) and what bends Overheat
//! (`noBurn`, `overheat`, `overEcho`), and the channel that drains it (`drain`, [`channel`]).
//! The Emberwright kit (#261) adds the stats its key passives and Kiln-Heart read around the
//! overflow (`overflowSeconds`, `overflowBurnLess`, `overflowNova`, `ventAtFull`) and a vent
//! outside a cast ([`vent`]). The Cyborg kit (#265) adds the other half of its `throttle` rule, a
//! mastery skill cast at full Compute ([`full_free`]), and Liquid Cooling, which lifts the slow.
//!
//! No allocation: the rules are a slice of the static content, read in place.

use rb_sim_content::combat::{Behavior, Idle, ResourceRule, SkillDef};
use rb_sim_content::common::{Element, SkillCategory};
use rb_sim_content::ids::{ParamId, StatusId};

use crate::rpg::build::CompiledParams;
use crate::rpg::stats::StatId;
use crate::zone::state::NONE;
use crate::zone::systems::{
    ally_effects, behaviors, combat, footwork, rods, soak, status, switches,
};
use crate::zone::world::{ZoneWorld, event_flags};

use super::skills::SkillKeys;

/// The reach of the fire nova of an overflow that starts (`overflowNova`) or that the full
/// fill vents instead (`ventAtFull`).
const OVERFLOW_NOVA_RADIUS: f32 = 4.0;
/// The most `steadyLess` lowers the Steady line: two of its aspect do not stack past one.
const MAX_STEADY_LESS: f32 = 0.2;

/// The resource rules of one avatar.
#[derive(Clone, Copy)]
struct Rules {
    rules: &'static [ResourceRule],
}

impl Rules {
    /// The first rule `f` picks.
    fn rule<T>(&self, f: impl Fn(&ResourceRule) -> Option<T>) -> Option<T> {
        self.rules.iter().find_map(f)
    }
}

/// The resource rules of avatar `a`: its main branch's, else its class's.
#[inline]
fn def(w: &ZoneWorld, a: usize) -> Rules {
    let db = w.db;
    let sheet = &w.avatars.sheet[a];
    Rules {
        rules: db.resource_rules(sheet.class_id, sheet.branches.main),
    }
}

/// Effective maximum resource of avatar `a` after subtracting any active reserve.
#[inline]
pub(crate) fn max_resource(w: &ZoneWorld, a: usize) -> f32 {
    switches::max_resource(w, a)
}

/// One tick of the time rules: `regen` (with `unhurt`), `decay` and the `overflow` timer.
/// `calm` is the regen multiplier of the quiet out of combat (1.6, or 1).
pub(crate) fn tick(w: &mut ZoneWorld, a: usize, calm: f32) {
    let dt = w.dt;
    let res = def(w, a);
    let d = w.avatars.build[a].derived;
    let max = max_resource(w, a);
    // Unbroken: nothing decays while the avatar holds what turns `holdDecay` on.
    let held =
        w.avatars.build[a].totals.add_of(StatId::HoldDecay) > 0.0 || switches::hold_decay(w, a);
    let hold_over = switches::overheat_hold(w, a).is_some();
    let wait = w.avatars.build[a].totals.add_of(StatId::DecayWait);
    let l = &mut w.avatars.life[a];
    l.hurt_t += dt;
    l.cast_t += dt;
    l.pet_icd = (l.pet_icd - dt).max(0.0);
    l.no_burn = (l.no_burn - dt).max(0.0);
    if l.overflow > 0.0 {
        if hold_over {
            switches::check_overheat_hp(w, a);
            return;
        }
        // Overflowing: nothing regenerates or decays until it ends, then the fill empties.
        l.overflow -= dt;
        if l.overflow <= 0.0 {
            end_overflow(w, a);
            w.avatars.life[a].resource = 0.0;
        }
        return;
    }
    let rules = res.rules;
    let mut dried = 0.0;
    for rule in rules {
        match *rule {
            ResourceRule::Regen { .. } => {
                let mut rate = d.resource_regen * calm;
                if let Some((after, mul)) = res.rule(|r| match *r {
                    ResourceRule::Unhurt { after, mul } => Some((after, mul)),
                    _ => None,
                }) && l.hurt_t > after
                {
                    rate *= mul;
                }
                l.resource = max.min(l.resource + rate * dt);
            }
            ResourceRule::Decay { after, per_s, idle } => {
                let quiet = match idle {
                    Idle::Calm => l.calm,
                    Idle::Cast => l.cast_t,
                };
                // `decayWait`: it waits that much longer.
                let after = after + wait;
                if quiet > after && !held {
                    let before = l.resource;
                    l.resource = (before - per_s * dt).max(0.0);
                    dried += (before - l.resource).max(0.0);
                }
            }
            _ => {}
        }
    }
    if dried > 0.0 {
        ally_effects::soak_dried_ink(w, a, dried, rules);
    }
}

/// A hit took `lost` life of `max_hp`: `on_hurt` and `hurt_loss` (not for damage over time).
pub(crate) fn hurt(w: &mut ZoneWorld, a: usize, lost: f32, max_hp: f32, dot: bool) {
    if lost <= 0.0 {
        return;
    }
    w.avatars.life[a].hurt_t = 0.0;
    if dot || max_hp <= 0.0 {
        return;
    }
    let res = def(w, a);
    for rule in res.rules {
        match *rule {
            ResourceRule::OnHurt { per_pct } => {
                combat::gain(w, a, lost / max_hp * 100.0 * per_pct, false);
            }
            ResourceRule::HurtLoss { amount } => {
                let l = &mut w.avatars.life[a];
                l.resource = (l.resource - amount).max(0.0);
            }
            _ => {}
        }
    }
}

/// `on_tether_hit` of avatar `a`: what a basic blow on a foe it holds gives, and the seconds before
/// it gives again.
pub(crate) fn on_tether_hit(w: &ZoneWorld, a: usize) -> Option<(f32, f32)> {
    def(w, a).rule(|r| match *r {
        ResourceRule::OnTetherHit { amount, icd } => Some((amount, icd)),
        _ => None,
    })
}

/// A Barrier of avatar `a` soaked `amount` of a hit: `on_soak` (not for damage over time).
pub(crate) fn soaked(w: &mut ZoneWorld, a: usize, amount: f32, dot: bool) {
    let max = w.avatars.life[a].max_hp;
    let per_pct = def(w, a).rule(|r| match *r {
        ResourceRule::OnSoak { per_pct } => Some(per_pct),
        _ => None,
    });
    if let Some(per_pct) = per_pct.filter(|_| !dot && max > 0.0) {
        combat::gain(w, a, amount / max * 100.0 * per_pct, false);
    }
}

/// After a gain: a fill with an `overflow` rule that reached its max starts to overflow, for
/// `overflowSeconds` longer. With `ventAtFull` it never does: that much is vented as a nova.
pub(crate) fn after_gain(w: &mut ZoneWorld, a: usize) {
    let res = def(w, a);
    let Some((id, seconds)) = res.rule(|r| match *r {
        ResourceRule::Overflow {
            status, seconds, ..
        } => Some((status, seconds)),
        _ => None,
    }) else {
        return;
    };
    let max = max_resource(w, a);
    let never = switches::never_overheat(w, a);
    let hold_over = switches::overheat_hold(w, a).is_some();
    let build = &w.avatars.build[a];
    let stat = |s| build.totals.add_of(s);
    let vented = stat(StatId::VentAtFull);
    let vent_nova = stat(StatId::VentNova);
    let seconds = seconds + stat(StatId::OverflowSeconds);
    let opening = stat(StatId::OverflowNova);
    let l = &mut w.avatars.life[a];
    if l.overflow > 0.0 || l.resource < max - 1.0e-3 || seconds <= 0.0 || never {
        return;
    }
    // Living Storm: lightning along the triangle of two rods (`rods`).
    rods::full(w, a);
    let l = &mut w.avatars.life[a];
    // The state moves before the nova, whose kills may give resource back.
    if vented > 0.0 {
        l.resource = (max - vented).max(0.0);
        nova(w, a, vent_nova);
        return;
    }
    let dur = if hold_over {
        switches::HOLD_STATUS_S
    } else {
        seconds
    };
    l.resource = max;
    l.overflow = dur;
    status::apply_avatar(w, a, id, dur, 0.0, 1);
    nova(w, a, opening);
}

/// A fire nova of `coef` weapon damage around avatar `a`; it fires no triggers.
fn nova(w: &mut ZoneWorld, a: usize, coef: f32) {
    if coef > 0.0 && !w.avatars.life[a].dead {
        behaviors::explode(w, a, None, OVERFLOW_NOVA_RADIUS, coef, Element::Fire);
    }
}

/// Takes up to `amount` out of avatar `a`'s resource as a vent, which ends an overflow.
/// Returns what it took.
pub(crate) fn vent(w: &mut ZoneWorld, a: usize, amount: f32) -> f32 {
    let l = &mut w.avatars.life[a];
    let took = amount.min(l.resource).max(0.0);
    if took <= 1.0e-3 {
        return 0.0;
    }
    l.resource -= took;
    if l.overflow > 0.0 {
        end_overflow(w, a);
    }
    took
}

/// What a vent of the cast's `vent` would take from avatar `a` now (down to `bank`).
pub(crate) fn ventable(w: &ZoneWorld, a: usize, params: &CompiledParams, k: &SkillKeys) -> f32 {
    let vent = params.get(k.vent).unwrap_or(0.0).max(0.0);
    let bank = params.get(k.bank).unwrap_or(0.0).max(0.0);
    vent.min((w.avatars.life[a].resource - bank).max(0.0))
}

/// Whether a gain is refused now (overflowing: no resource is gained).
#[inline]
pub(crate) fn sealed(w: &ZoneWorld, a: usize) -> bool {
    w.avatars.life[a].overflow > 0.0
}

/// A companion of avatar `a` hit a foe: `on_pet_hit`, with `extra` more on a Pointed foe. The
/// sketch soldiers of #189 call this too.
pub(crate) fn pet_hit(w: &mut ZoneWorld, a: usize, extra: f32) {
    let res = def(w, a);
    let Some((amount, icd)) = res.rule(|r| match *r {
        ResourceRule::OnPetHit { amount, icd } => Some((amount, icd)),
        _ => None,
    }) else {
        return;
    };
    if w.avatars.life[a].pet_icd > 0.0 {
        return;
    }
    w.avatars.life[a].pet_icd = icd;
    combat::gain(w, a, amount + extra, true);
}

/// Whether avatar `a` can pay for a cast with these parameters: its `cost` and `minUnit`.
pub(crate) fn affordable(w: &ZoneWorld, a: usize, params: &CompiledParams, k: &SkillKeys) -> bool {
    let have = w.avatars.life[a].resource + 1.0e-3;
    let cost = params.get(k.cost).unwrap_or(0.0).max(0.0);
    let min_unit = params.get(k.min_unit).unwrap_or(0.0);
    cost <= have && min_unit <= have
}

/// The `throttle` rule of avatar `a`'s class: `(below, slow)`.
fn throttle(w: &ZoneWorld, a: usize) -> Option<(f32, f32)> {
    def(w, a).rule(|r| match *r {
        ResourceRule::Throttle { below, slow } => Some((below, slow)),
        _ => None,
    })
}

/// How much longer a cast takes now: the `throttle` rule (1 when it does not apply). While the
/// avatar is Liquid Cooled (Overclock's fork) nothing is throttled.
pub(crate) fn cast_slow(w: &ZoneWorld, a: usize) -> f32 {
    let Some((below, slow)) = throttle(w, a) else {
        return 1.0;
    };
    if w.avatars.statuses[a].has(w.keys.s.liquidcooled) {
        return 1.0;
    }
    let max = max_resource(w, a);
    if w.avatars.life[a].resource < max * below {
        1.0 + slow.max(0.0)
    } else {
        1.0
    }
}

/// The `throttle` rule's other half: a mastery skill cast while the pool is full
/// (`When::ResourceFull`) costs nothing. Read before the cast pays, as [`cast_slow`] is; a class
/// without the rule pays, and so does any skill that is not a mastery skill.
pub(crate) fn full_free(
    w: &ZoneWorld,
    a: usize,
    def: &SkillDef,
    params: &mut CompiledParams,
    k: &SkillKeys,
) {
    if def.category != SkillCategory::Mastery || throttle(w, a).is_none() {
        return;
    }
    let max = max_resource(w, a);
    let full = max > 0.0 && w.avatars.life[a].resource >= max - 1.0e-3;
    if full
        && let Some(cost) = params.get(k.cost)
        && cost > 0.0
    {
        params.set(k.cost, 0.0);
    }
}

/// What the resource says about a cast before it pays.
#[derive(Clone, Copy, Default)]
pub(crate) struct Before {
    /// Crit chance from `point_crit` and `steady`.
    pub crit: f32,
    /// Foes more a missile of this cast goes through (`steady`).
    pub pierce: u8,
    /// The fill was overflowing (Overheated).
    pub hot: bool,
    /// Casts made while Overheated before this cast.
    pub hot_casts: u8,
    /// The resource held.
    pub held: f32,
    /// The `steady` rule applies.
    pub steady: bool,
}

/// Reads the `point_crit` (with the `pointCrit` stat on top) and `steady` rules for a cast of
/// `skill` that deals `element`, before [`pay`].
pub(crate) fn before(w: &ZoneWorld, a: usize, skill: &SkillDef, element: Element) -> Before {
    let l = &w.avatars.life[a];
    let mut out = Before {
        hot: l.overflow > 0.0,
        hot_casts: w.skills.switches[a].overheat_casts,
        held: l.resource,
        ..Before::default()
    };
    let more_crit = w.avatars.build[a].totals.add_of(StatId::PointCrit);
    let res = def(w, a);
    let max = max_resource(w, a);
    for rule in res.rules {
        match *rule {
            ResourceRule::PointCrit {
                element: of,
                per_point,
            } if of == element => {
                out.crit += (per_point + more_crit) * l.resource;
            }
            // An avatar that loads its shots by running (`loadRun`) has no Steady from the line.
            ResourceRule::Steady {
                above,
                crit,
                pierce,
                status,
            } if l.resource >= max * steady_line(w, a, above) - 1.0e-3
                && footwork::load_run(w, a) <= 0.0
                || w.avatars.statuses[a].has(status) =>
            {
                steadied(&mut out, skill, crit, pierce);
            }
            _ => {}
        }
    }
    // `rodCrit`: crit beside a rod of one's own.
    out.crit += rods::crit(w, a);
    out
}

/// `heatMore`: damage more for a cast made holding `heatAt` of the resource or more.
pub(crate) fn heat_more(params: &CompiledParams, held: f32, k: &SkillKeys) -> f32 {
    let at = params.get(k.heat_at).unwrap_or(0.0);
    if at > 0.0 && held >= at {
        params.get(k.heat_more).unwrap_or(0.0)
    } else {
        0.0
    }
}

/// What Steady gives a cast of `skill`.
fn steadied(out: &mut Before, skill: &SkillDef, crit: f32, pierce: u8) {
    out.steady = true;
    out.crit += crit;
    if skill.behavior == Behavior::Projectile && skill.category == SkillCategory::Core {
        out.pierce = pierce;
    }
}

/// The cast of `skill` is Steady whatever the resource says: it fires a loaded shot.
pub(crate) fn steady_anyway(w: &ZoneWorld, a: usize, skill: &SkillDef, before: &mut Before) {
    if before.steady {
        return;
    }
    before.steady = true;
    if let Some((crit, pierce)) = def(w, a).rule(|r| match *r {
        ResourceRule::Steady { crit, pierce, .. } => Some((crit, pierce)),
        _ => None,
    }) {
        steadied(before, skill, crit, pierce);
    }
}

/// The `run` rule of avatar `a`: `(per_m, max_per_s)`.
pub(crate) fn run_rule(w: &ZoneWorld, a: usize) -> Option<(f32, f32)> {
    def(w, a).rule(|r| match *r {
        ResourceRule::Run { per_m, max_per_s } => Some((per_m, max_per_s)),
        _ => None,
    })
}

/// The share of the `basic_run` rule of avatar `a`.
pub(crate) fn basic_run(w: &ZoneWorld, a: usize) -> Option<f32> {
    def(w, a).rule(|r| match *r {
        ResourceRule::BasicRun { share } => Some(share),
        _ => None,
    })
}

/// What the `on_opening` rule of avatar `a` gives for an opening it takes, 0 without one.
pub(crate) fn opening_rule(w: &ZoneWorld, a: usize) -> f32 {
    def(w, a)
        .rule(|r| match *r {
            ResourceRule::OnOpening { amount } => Some(amount),
            _ => None,
        })
        .unwrap_or(0.0)
}

/// The share of the max from which a cast is Steady: the rule's `above`, lowered by
/// `steadyLess` (Fletcher's Patience, [`MAX_STEADY_LESS`] at most) or by `steadyAt`
/// (Precision), whichever is lower.
fn steady_line(w: &ZoneWorld, a: usize, above: f32) -> f32 {
    let totals = &w.avatars.build[a].totals;
    let line = above
        - totals
            .add_of(StatId::SteadyLess)
            .clamp(0.0, MAX_STEADY_LESS);
    let at = totals.add_of(StatId::SteadyAt);
    if at > 0.0 { line.min(at) } else { line }
}

/// `steadyCrit`: a cast made Steady is a sure crit (Longdraw).
pub(crate) fn sure_crit(params: &CompiledParams, before: Before, k: &SkillKeys) -> f32 {
    if before.steady && params.get(k.steady_crit).unwrap_or(0.0) > 0.0 {
        1.0
    } else {
        0.0
    }
}

/// How much harder the crits of a cast of avatar `a` hit when it is made Steady
/// (`steadyCritMore`, Precision).
pub(crate) fn crit_more(w: &ZoneWorld, a: usize, before: Before) -> f32 {
    if before.steady {
        w.avatars.build[a].totals.add_of(StatId::SteadyCritMore)
    } else {
        0.0
    }
}

/// The status of the class's `steady` rule.
fn steady_status(w: &ZoneWorld, a: usize) -> Option<StatusId> {
    def(w, a).rule(|r| match *r {
        ResourceRule::Steady { status, .. } => Some(status),
        _ => None,
    })
}

/// Holds the class Steady for `seconds`, whatever the resource says (Tumble).
pub(crate) fn make_steady(w: &mut ZoneWorld, a: usize, seconds: f32) {
    if let Some(id) = steady_status(w, a) {
        status::apply_avatar(w, a, id, seconds, 0.0, 1);
    }
}

/// What a cast of `behavior` and `element` by avatar `a` buys with the `units` it vented or
/// consumed (a beam that vents over its ticks: what it will take), what it read before it paid
/// and what Overheat adds to it, written into the cast's own parameters: `barrierPerUnit`
/// (barrier a point), `freezePerUnit` (seconds of freeze a point), a heal's `perUnit` (life a
/// point), `overEcho` (a blast cast while overflowing falls again), `freezeAt` (from that much
/// a frost cast Freezes for `freezeFor`), the stats `ventFreeze` and `ventFreezeAt` (any such
/// cast does), `splitAt` (from that much, `split` missiles or beam heads) and `unitsPerCount`
/// (one more `count` for each that much held).
#[allow(clippy::too_many_arguments)]
pub(crate) fn scale(
    w: &ZoneWorld,
    a: usize,
    params: &mut CompiledParams,
    behavior: Behavior,
    element: Element,
    units: f32,
    before: Before,
    k: &SkillKeys,
) {
    let heals = behavior == Behavior::Heal;
    for (per, into) in [
        (k.barrier_per_unit, k.barrier_pct),
        (k.freeze_per_unit, w.keys.p.freeze),
        (k.per_unit, k.pct),
    ] {
        let rate = params.get(per).unwrap_or(0.0);
        if rate != 0.0 && (per != k.per_unit || heals) {
            let base = params.get(into).unwrap_or(0.0);
            params.set(into, base + rate * units);
        }
    }
    let again = params.get(k.over_echo).unwrap_or(0.0);
    if before.hot && again > params.get(k.echo).unwrap_or(0.0) {
        params.set(k.echo, again);
    }
    let reached = |at: f32| at > 0.0 && units >= at - 1.0e-3;
    let freeze_at = params.get(k.freeze_at).unwrap_or(0.0);
    if element == Element::Frost && reached(freeze_at) {
        let seconds = params.get(k.freeze_for).unwrap_or(0.0);
        raise(params, w.keys.p.freeze, seconds);
    }
    let totals = &w.avatars.build[a].totals;
    if reached(totals.add_of(StatId::VentFreezeAt)) {
        raise(params, w.keys.p.freeze, totals.add_of(StatId::VentFreeze));
    }
    if reached(params.get(k.split_at).unwrap_or(0.0)) {
        let split = params.get(k.split).unwrap_or(0.0);
        raise(params, k.count, split);
        raise(params, k.heads, split);
    }
    let each = params.get(k.units_per_count).unwrap_or(0.0);
    if each > 0.0 {
        let more = ((before.held + 1.0e-3) / each).floor().max(0.0);
        let count = params.get(k.count).unwrap_or(1.0);
        params.set(k.count, count + more);
    }
}

/// Sets `key` to `value` when that is more than it holds.
fn raise(params: &mut CompiledParams, key: ParamId, value: f32) {
    if value > params.get(key).unwrap_or(0.0) {
        params.set(key, value);
    }
}

/// Pays for a cast: `cost`, then `vent` (down to `bank` at the least) and `consume` (each up to
/// what there is), then `fill` and `generate`. Runs `on_spend` on what was spent, the `overflow`
/// burn of a cast made while overflowing (none while a `noBurn` or `overheat` cast covers it),
/// and ends the overflow when the cast took resource out. An `overheat` cast then overflows for
/// its `duration`. A `rime` beam vents over its ticks, not here. Returns the cast's `more`
/// from `perUnit` and the points vented or consumed.
#[cfg(test)]
pub(crate) fn pay(
    w: &mut ZoneWorld,
    a: usize,
    params: &CompiledParams,
    k: &SkillKeys,
) -> (f32, f32) {
    pay_cast(w, a, params, Element::Physical, k)
}

pub(crate) fn pay_cast(
    w: &mut ZoneWorld,
    a: usize,
    params: &CompiledParams,
    element: Element,
    k: &SkillKeys,
) -> (f32, f32) {
    let get = |key| params.get(key).unwrap_or(0.0);
    let cost = get(k.cost).max(0.0);
    let vent = if get(k.rime) > 0.0 {
        0.0
    } else {
        get(k.vent).max(0.0)
    };
    let consume = get(k.consume).max(0.0);
    let opens_hot = get(k.open_hot) > 0.0;
    let was_over = w.avatars.life[a].overflow > 0.0;
    let overheat = if get(k.overheat) > 0.0 {
        get(k.duration)
    } else {
        0.0
    };
    let no_burn = get(k.no_burn).max(overheat);
    let bank = get(k.bank).max(0.0);
    let (mut units, mut spent) = (0.0, cost);
    let vented_pts;
    {
        let l = &mut w.avatars.life[a];
        l.resource = (l.resource - cost).max(0.0);
        let vented = vent.min((l.resource - bank).max(0.0));
        l.resource -= vented;
        vented_pts = vented;
        let consumed = consume.min(l.resource);
        l.resource -= consumed;
        units += vented + consumed;
        // A pool skill that also consumes counts every point it spent (Hearth's Wrath).
        if consume > 0.0 {
            units += cost;
        }
        spent += consumed;
        l.calm = l.calm.min(2.0);
        l.cast_t = 0.0;
        l.no_burn = l.no_burn.max(no_burn);
    }
    switches::on_vent(w, a, element, vented_pts);
    let res = def(w, a);
    if was_over {
        if units > 0.0 || opens_hot {
            end_overflow(w, a);
            let open_left = get(k.open_left).max(0.0);
            if open_left > 0.0 {
                let max = max_resource(w, a);
                let l = &mut w.avatars.life[a];
                l.resource = l.resource.max(open_left).min(max);
            }
        } else {
            let burn = res
                .rule(|x| match *x {
                    ResourceRule::Overflow { burn, .. } => Some(burn),
                    _ => None,
                })
                .unwrap_or(0.0);
            let hold = switches::overheat_hold(w, a);
            let step = hold.map_or(0.0, |(_, s, _)| s);
            let hot_casts = w.skills.switches[a].overheat_casts;
            let burn = burn + step * f32::from(hot_casts);
            let less = w.avatars.build[a].totals.add_of(StatId::OverflowBurnLess);
            let burn = burn * (1.0 - less.clamp(0.0, 1.0));
            if burn > 0.0 && w.avatars.life[a].no_burn <= 0.0 {
                let hp = w.avatars.life[a].max_hp * burn;
                combat::damage_avatar(
                    w,
                    a,
                    hp.round() as u32,
                    NONE,
                    Element::Fire,
                    event_flags::DOT,
                );
            }
            if w.avatars.life[a].overflow > 0.0 {
                w.skills.switches[a].overheat_casts = hot_casts.saturating_add(1);
            }
        }
    }
    on_spend(w, a, spent);
    if let Some(f) = params.get(k.fill) {
        combat::gain(w, a, f, true);
    }
    if let Some(g) = params.get(k.generate) {
        combat::gain(w, a, g, true);
    }
    if overheat > 0.0 {
        force_overflow(w, a, overheat);
    }
    (get(k.per_unit) * units, units)
}

/// The `on_spend` rule for `spent` points: a Barrier worth that share of max life.
fn on_spend(w: &mut ZoneWorld, a: usize, spent: f32) {
    if spent <= 0.0 {
        return;
    }
    if let Some((barrier, duration)) = def(w, a).rule(|x| match *x {
        ResourceRule::OnSpend { barrier, duration } => Some((barrier, duration)),
        _ => None,
    }) {
        combat::barrier_avatar(w, a, barrier * spent, duration);
    }
}

/// One tick of a channel (`drain`): takes up to `amount`, returns what it took (0: nothing is
/// left and the channel ends). The points are spent: `on_spend` reads `total`, all the channel
/// has taken with this tick, so its Barrier grows as one cast of that size would.
pub(crate) fn channel(w: &mut ZoneWorld, a: usize, amount: f32, before: f32) -> f32 {
    let l = &mut w.avatars.life[a];
    let took = amount.min(l.resource).max(0.0);
    if took <= 1.0e-3 {
        return 0.0;
    }
    l.resource -= took;
    // A Barrier that adds up counts each tick's own points once.
    let before = if soak::barrier_cap(w, a) > 0.0 {
        0.0
    } else {
        before
    };
    on_spend(w, a, before + took);
    took
}

/// Fills the resource and overflows for `seconds` at the least (an `overheat` cast:
/// Firestorm).
fn force_overflow(w: &mut ZoneWorld, a: usize, seconds: f32) {
    let res = def(w, a);
    let Some(id) = res.rule(|r| match *r {
        ResourceRule::Overflow { status, .. } => Some(status),
        _ => None,
    }) else {
        return;
    };
    let max = max_resource(w, a);
    let build = &w.avatars.build[a];
    let opening = build.totals.add_of(StatId::OverflowNova);
    // `ventAtFull` or `NeverOverheat`: an avatar that never overflows is not made to.
    let never = build.totals.add_of(StatId::VentAtFull) > 0.0 || switches::never_overheat(w, a);
    let hold_over = switches::overheat_hold(w, a).is_some();
    let l = &mut w.avatars.life[a];
    if l.dead || never {
        return;
    }
    let dur = if hold_over {
        switches::HOLD_STATUS_S
    } else {
        seconds
    };
    let opens = l.overflow <= 0.0;
    l.resource = max;
    l.overflow = l.overflow.max(dur);
    let left = l.overflow;
    status::apply_avatar(w, a, id, left, 0.0, 1);
    if opens {
        nova(w, a, opening);
    }
}

/// Ends an overflow early (a vent or consume during it): the status goes, the timer stops.
pub(crate) fn end_overflow(w: &mut ZoneWorld, a: usize) {
    let res = def(w, a);
    w.avatars.life[a].overflow = 0.0;
    switches::on_overheat_end(w, a);
    if let Some(id) = res.rule(|r| match *r {
        ResourceRule::Overflow { status, .. } => Some(status),
        _ => None,
    }) && w.avatars.statuses[a].remove(id)
    {
        w.avatars.dirty[a] = true;
    }
}
