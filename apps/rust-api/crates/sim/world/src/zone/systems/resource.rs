//! Class resource rules (`docs/content/classes.md` §2.1, issue #205): the closed
//! [`ResourceRule`] list of each class's `ResourceDef`, and the spend parameters a cast reads
//! (`fill`, `vent`, `consume`, `perUnit`, `minUnit`). A pool spends `cost`; a fill starts at 0,
//! casts add to it and some skills empty it. The class skill rules on top (#204, §4 and §5):
//! what a cast reads before it pays (`point_crit`, `steady`), what vented Heat buys
//! (`barrierPerUnit`, `freezePerUnit`, a heal's `perUnit`, `bank`) and what bends Overheat
//! (`noBurn`, `overheat`, `overEcho`), and the channel that drains it (`drain`, [`channel`]).
//!
//! No allocation: the rules are a slice of the static content, read in place.

use rb_sim_content::combat::{Behavior, Idle, ResourceDef, ResourceRule, SkillDef};
use rb_sim_content::common::{Element, SkillCategory};
use rb_sim_content::ids::StatusId;

use crate::rpg::build::CompiledParams;
use crate::rpg::stats::StatId;
use crate::zone::state::NONE;
use crate::zone::systems::{combat, status};
use crate::zone::world::{ZoneWorld, event_flags};

use super::skills::SkillKeys;

/// The resource of avatar `a`'s class.
#[inline]
fn def(w: &ZoneWorld, a: usize) -> Option<&'static ResourceDef> {
    let db = w.db;
    db.classes
        .get(w.avatars.sheet[a].class_id.index())
        .map(|c| &c.resource)
}

/// One tick of the time rules: `regen` (with `unhurt`), `decay` and the `overflow` timer.
/// `calm` is the regen multiplier of the quiet out of combat (1.6, or 1).
pub(crate) fn tick(w: &mut ZoneWorld, a: usize, calm: f32) {
    let dt = w.dt;
    let Some(res) = def(w, a) else { return };
    let d = w.avatars.build[a].derived;
    let max = d.max_resource as f32;
    // Unbroken: nothing decays while the avatar holds what turns `holdDecay` on.
    let held = w.avatars.build[a].totals.add_of(StatId::HoldDecay) > 0.0;
    let l = &mut w.avatars.life[a];
    l.hurt_t += dt;
    l.cast_t += dt;
    l.pet_icd = (l.pet_icd - dt).max(0.0);
    l.no_burn = (l.no_burn - dt).max(0.0);
    if l.overflow > 0.0 {
        // Overflowing: nothing regenerates or decays until it ends, then the fill empties.
        l.overflow -= dt;
        if l.overflow <= 0.0 {
            l.overflow = 0.0;
            l.resource = 0.0;
        }
        return;
    }
    for rule in &res.rules {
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
                if quiet > after && !held {
                    l.resource = (l.resource - per_s * dt).max(0.0);
                }
            }
            _ => {}
        }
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
    let Some(res) = def(w, a) else { return };
    for rule in &res.rules {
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

/// After a gain: a fill with an `overflow` rule that reached its max starts to overflow.
pub(crate) fn after_gain(w: &mut ZoneWorld, a: usize) {
    let Some(res) = def(w, a) else { return };
    let Some((id, seconds)) = res.rule(|r| match *r {
        ResourceRule::Overflow {
            status, seconds, ..
        } => Some((status, seconds)),
        _ => None,
    }) else {
        return;
    };
    let max = w.avatars.build[a].derived.max_resource as f32;
    let l = &mut w.avatars.life[a];
    if l.overflow > 0.0 || l.resource < max - 1.0e-3 || seconds <= 0.0 {
        return;
    }
    l.resource = max;
    l.overflow = seconds;
    status::apply_avatar(w, a, id, seconds, 0.0, 1);
}

/// Whether a gain is refused now (overflowing: no resource is gained).
#[inline]
pub(crate) fn sealed(w: &ZoneWorld, a: usize) -> bool {
    w.avatars.life[a].overflow > 0.0
}

/// A companion of avatar `a` hit a foe: `on_pet_hit`. The sketch soldiers of #189 call this too.
pub(crate) fn pet_hit(w: &mut ZoneWorld, a: usize) {
    let Some(res) = def(w, a) else { return };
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
    combat::gain(w, a, amount, true);
}

/// Whether avatar `a` can pay for a cast with these parameters: its `cost` and `minUnit`.
pub(crate) fn affordable(w: &ZoneWorld, a: usize, params: &CompiledParams, k: &SkillKeys) -> bool {
    let have = w.avatars.life[a].resource + 1.0e-3;
    let cost = params.get(k.cost).unwrap_or(0.0).max(0.0);
    let min_unit = params.get(k.min_unit).unwrap_or(0.0);
    cost <= have && min_unit <= have
}

/// How much longer a cast takes now: the `throttle` rule (1 when it does not apply).
pub(crate) fn cast_slow(w: &ZoneWorld, a: usize) -> f32 {
    let Some(res) = def(w, a) else { return 1.0 };
    let Some((below, slow)) = res.rule(|r| match *r {
        ResourceRule::Throttle { below, slow } => Some((below, slow)),
        _ => None,
    }) else {
        return 1.0;
    };
    let max = w.avatars.build[a].derived.max_resource as f32;
    if w.avatars.life[a].resource < max * below {
        1.0 + slow.max(0.0)
    } else {
        1.0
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
}

/// Reads the `point_crit` and `steady` rules for a cast of `skill`, before [`pay`].
pub(crate) fn before(w: &ZoneWorld, a: usize, skill: &SkillDef) -> Before {
    let l = &w.avatars.life[a];
    let mut out = Before {
        hot: l.overflow > 0.0,
        ..Before::default()
    };
    let Some(res) = def(w, a) else { return out };
    let max = w.avatars.build[a].derived.max_resource as f32;
    for rule in &res.rules {
        match *rule {
            ResourceRule::PointCrit { element, per_point } if element == skill.element => {
                out.crit += per_point * l.resource;
            }
            ResourceRule::Steady {
                above,
                crit,
                pierce,
                status,
            } if l.resource >= max * above - 1.0e-3 || w.avatars.statuses[a].has(status) => {
                out.crit += crit;
                if skill.behavior == Behavior::Projectile && skill.category == SkillCategory::Core {
                    out.pierce = pierce;
                }
            }
            _ => {}
        }
    }
    out
}

/// The status of the class's `steady` rule.
fn steady_status(w: &ZoneWorld, a: usize) -> Option<StatusId> {
    def(w, a)?.rule(|r| match *r {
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

/// What a cast buys with the `units` it vented or consumed, and what Overheat adds to it,
/// written into the cast's own parameters: `barrierPerUnit` (barrier a point), `freezePerUnit`
/// (seconds of freeze a point), a heal's `perUnit` (life a point) and `overEcho` (a blast cast
/// while `hot` falls again).
pub(crate) fn scale(
    w: &ZoneWorld,
    params: &mut CompiledParams,
    behavior: Behavior,
    units: f32,
    hot: bool,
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
    if hot && again > params.get(k.echo).unwrap_or(0.0) {
        params.set(k.echo, again);
    }
}

/// Pays for a cast: `cost`, then `vent` (down to `bank` at the least) and `consume` (each up to
/// what there is), then `fill` and `generate`. Runs `on_spend` on what was spent, the `overflow`
/// burn of a cast made while overflowing (none while a `noBurn` or `overheat` cast covers it),
/// and ends the overflow when the cast took resource out. An `overheat` cast then overflows for
/// its `duration`. Returns the cast's `more` from `perUnit` and the points vented or consumed.
pub(crate) fn pay(
    w: &mut ZoneWorld,
    a: usize,
    params: &CompiledParams,
    k: &SkillKeys,
) -> (f32, f32) {
    let get = |key| params.get(key).unwrap_or(0.0);
    let cost = get(k.cost).max(0.0);
    let (vent, consume) = (get(k.vent).max(0.0), get(k.consume).max(0.0));
    let was_over = w.avatars.life[a].overflow > 0.0;
    let overheat = if get(k.overheat) > 0.0 {
        get(k.duration)
    } else {
        0.0
    };
    let no_burn = get(k.no_burn).max(overheat);
    let bank = get(k.bank).max(0.0);
    let (mut units, mut spent) = (0.0, cost);
    {
        let l = &mut w.avatars.life[a];
        l.resource = (l.resource - cost).max(0.0);
        let vented = vent.min((l.resource - bank).max(0.0));
        l.resource -= vented;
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
    let res = def(w, a);
    if was_over {
        let burn = res
            .and_then(|r| {
                r.rule(|x| match *x {
                    ResourceRule::Overflow { burn, .. } => Some(burn),
                    _ => None,
                })
            })
            .unwrap_or(0.0);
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
        if units > 0.0 {
            end_overflow(w, a);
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
    if let Some((barrier, duration)) = def(w, a).and_then(|r| {
        r.rule(|x| match *x {
            ResourceRule::OnSpend { barrier, duration } => Some((barrier, duration)),
            _ => None,
        })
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
    on_spend(w, a, before + took);
    took
}

/// Fills the resource and overflows for `seconds` at the least (an `overheat` cast: Firestorm).
fn force_overflow(w: &mut ZoneWorld, a: usize, seconds: f32) {
    let Some(res) = def(w, a) else { return };
    let Some(id) = res.rule(|r| match *r {
        ResourceRule::Overflow { status, .. } => Some(status),
        _ => None,
    }) else {
        return;
    };
    let max = w.avatars.build[a].derived.max_resource as f32;
    let l = &mut w.avatars.life[a];
    if l.dead {
        return;
    }
    l.resource = max;
    l.overflow = l.overflow.max(seconds);
    let left = l.overflow;
    status::apply_avatar(w, a, id, left, 0.0, 1);
}

/// Ends an overflow early (a vent or consume during it): the status goes, the timer stops.
fn end_overflow(w: &mut ZoneWorld, a: usize) {
    let Some(res) = def(w, a) else { return };
    w.avatars.life[a].overflow = 0.0;
    if let Some(id) = res.rule(|r| match *r {
        ResourceRule::Overflow { status, .. } => Some(status),
        _ => None,
    }) && w.avatars.statuses[a].remove(id)
    {
        w.avatars.dirty[a] = true;
    }
}
