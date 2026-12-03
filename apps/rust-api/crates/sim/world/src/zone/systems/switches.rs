//! Resource switches (`docs/specs/mmo.md` §15.14, issue #403, P9):
//! - **Reserve**: laid traps, cords and `laid` zones (`ReserveTrap`) and standing sketch soldiers
//!   (`ReserveSoldier`) lower the avatar's effective maximum resource; springing a trap or
//!   spending a cord gives resource back.
//! - **Overheat hold**: Overheat (`OverheatHold`) stays active until a skill opens it or life
//!   falls to `end_at_hp`, burning a growing share per cast, halving healing meanwhile, and
//!   counting casts made while overheated for skills to spend (`perHotCast`, `hotCastMax`).
//! - **Never overheat**: a branch (`NeverOverheat`) or key passive (`StatId::NeverOverheat`)
//!   prevents entering Overheat.
//! - **Alternating element & vent boost**: `VentBoost` boosts the next cast of another element
//!   by what was just vented; alternating-element stats (`alternateWindow`, `alternateTarget`,
//!   `alternateFreeze`, `alternateIcd`) count element changes within the window and grant Freeze
//!   on reaching the target (`noBeat` skips a skill).
//!
//! No allocation: fixed per-avatar state in [`Skills`].

use rb_sim_content::combat::ResourceRule;
use rb_sim_content::common::{Element, SkillCategory};

use crate::StateHasher;
use crate::rpg::build::CompiledParams;
use crate::rpg::stats::StatId;
use crate::zone::systems::skills::{self, SkillKeys};
use crate::zone::systems::{combat, formations, placed, resource};
use crate::zone::world::ZoneWorld;

/// Long status duration used while Overheat holds until opened or life drops.
pub(crate) const HOLD_STATUS_S: f32 = 3600.0;

/// Per-avatar P9 state.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(crate) struct SwitchState {
    /// Casts made while Overheated since Overheat started.
    pub overheat_casts: u8,
    /// Element of the last cast that vented resource (`VentBoost`).
    pub vent_element: Option<Element>,
    /// Resource points just vented by that cast.
    pub vent_amount: f32,
    /// Last element that counted as a beat (`alternate*`).
    pub alt_element: Option<Element>,
    /// Element changes counted in the current window.
    pub alt_count: u8,
    /// Seconds left in the alternating-element window.
    pub alt_left: f32,
    /// Seconds left before the alternating-element payoff can fire again.
    pub alt_icd: f32,
    /// Tick from which an eaten Freeze readies the fire core skills again (`thawReady`).
    pub thaw_ready: u64,
}

impl SwitchState {
    pub(crate) fn hash(&self, h: &mut StateHasher) {
        h.u32(u32::from(self.overheat_casts));
        h.u32(self.vent_element.map_or(255, |e| e as u32));
        h.f32(self.vent_amount);
        h.u32(self.alt_element.map_or(255, |e| e as u32));
        h.u32(u32::from(self.alt_count));
        h.f32(self.alt_left);
        h.f32(self.alt_icd);
        h.u64(self.thaw_ready);
    }
}

/// What the own client reads of its switches (§15.14): sent in `OwnerState`, drawn on the HUD.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct SwitchView {
    /// Casts made while an Overheat that holds has burned.
    pub hot_casts: u8,
    /// The element changes it takes to Freeze (`alternateTarget`); 0 without the count.
    pub target: u8,
    /// The changes counted so far.
    pub count: u8,
    /// The element of the last cast that counted.
    pub element: Option<Element>,
    /// Ticks until the count is lost.
    pub window: u8,
    /// Ticks until the Freeze may fall again.
    pub icd: u8,
    /// Resource points vented that wait for a cast of another element (`VentBoost`).
    pub vent: u8,
    /// The element that vented them.
    pub vent_element: Option<Element>,
}

impl ZoneWorld {
    /// The switches of avatar `slot` after the last tick.
    pub fn switch_view(&self, slot: u16) -> SwitchView {
        let a = usize::from(slot);
        let Some(s) = self.skills.switches.get(a) else {
            return SwitchView::default();
        };
        let mut out = SwitchView::default();
        if self.avatars.life[a].overflow > 0.0 && overheat_hold(self, a).is_some() {
            // At least 1, so that a held Overheat is told before its first cast.
            out.hot_casts = s.overheat_casts.saturating_add(1);
        }
        // Timers lose `dt` a tick: rounded, the tick they end on stays the same.
        let ticks = |seconds: f32| (seconds / self.dt).round().clamp(0.0, 255.0) as u8;
        let totals = &self.avatars.build[a].totals;
        if totals.add_of(StatId::AlternateWindow) > 0.0 {
            out.target = totals
                .add_of(StatId::AlternateTarget)
                .round()
                .clamp(0.0, 15.0) as u8;
        }
        if out.target > 0 {
            out.count = s.alt_count.min(15);
            out.element = s.alt_element;
            out.window = ticks(s.alt_left);
            out.icd = ticks(s.alt_icd);
        }
        if s.vent_element.is_some() {
            out.vent = s.vent_amount.round().clamp(0.0, 255.0) as u8;
            out.vent_element = s.vent_element;
        }
        out
    }
}

#[inline]
fn rules(w: &ZoneWorld, a: usize) -> &'static [ResourceRule] {
    let sheet = &w.avatars.sheet[a];
    w.db.resource_rules(sheet.class_id, sheet.branches.main)
}

/// Ticks per-avatar alternating-element timers.
pub(crate) fn run(w: &mut ZoneWorld) {
    let dt = w.dt;
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] {
            continue;
        }
        let s = &mut w.skills.switches[a];
        s.alt_icd = (s.alt_icd - dt).max(0.0);
        if s.alt_left > 0.0 {
            s.alt_left -= dt;
            if s.alt_left <= 0.0 {
                s.alt_left = 0.0;
                s.alt_count = 0;
                s.alt_element = None;
            }
        }
    }
}

/// Total resource currently reserved by laid traps and standing sketch soldiers of avatar `a`.
pub(crate) fn reserved(w: &ZoneWorld, a: usize) -> f32 {
    let mut total = 0.0;
    for rule in rules(w, a) {
        match *rule {
            ResourceRule::ReserveTrap { reserve, .. } if reserve > 0.0 => {
                total += count_laid(w, a, true) as f32 * reserve;
            }
            ResourceRule::ReserveSoldier { reserve, .. } if reserve > 0.0 => {
                total += formations::standing_soldiers(w, a) as f32 * reserve;
            }
            _ => {}
        }
    }
    total
}

/// Effective maximum resource of avatar `a` after subtracting any active reserve.
#[inline]
pub(crate) fn max_resource(w: &ZoneWorld, a: usize) -> f32 {
    let base = w.avatars.build[a].derived.max_resource as f32;
    (base - reserved(w, a)).max(0.0)
}

/// Clamps avatar `a`'s current resource to its effective maximum.
#[inline]
pub(crate) fn clamp_resource(w: &mut ZoneWorld, a: usize) {
    let max = max_resource(w, a);
    let l = &mut w.avatars.life[a];
    l.resource = l.resource.min(max);
}

/// Whether standing sketch soldiers hold resource decay for avatar `a`.
pub(crate) fn hold_decay(w: &ZoneWorld, a: usize) -> bool {
    rules(w, a).iter().any(|r| {
        matches!(
            *r,
            ResourceRule::ReserveSoldier {
                hold_decay: true,
                ..
            }
        )
    }) && formations::standing_soldiers(w, a) > 0
}

/// What avatar `a` has down: traps, `laid` zones and cords; with `holding` not the cords that
/// gave back already.
fn count_laid(w: &ZoneWorld, a: usize, holding: bool) -> usize {
    let owner = a as u16;
    let laid = w.skills.keys.laid;
    let traps = w
        .skills
        .traps
        .iter()
        .filter(|t| t.ctx.owner == owner)
        .count();
    let zones = w
        .skills
        .areas
        .iter()
        .filter(|z| z.ctx.owner == owner && !z.trail && z.ctx.val(laid) > 0.0)
        .count();
    traps + zones + placed::cords(w, a, holding)
}

/// Enforces `ReserveTrap::max` before laying a new trap or `laid` zone: removes the oldest.
pub(crate) fn before_lay_trap(w: &mut ZoneWorld, a: usize) {
    let Some(max) = rules(w, a).iter().find_map(|r| match *r {
        ResourceRule::ReserveTrap { max, .. } if max > 0 => Some(usize::from(max)),
        _ => None,
    }) else {
        return;
    };
    let owner = a as u16;
    let laid = w.skills.keys.laid;
    while count_laid(w, a, false) >= max {
        if let Some(idx) = w.skills.traps.iter().position(|t| t.ctx.owner == owner) {
            w.skills.traps.remove(idx);
        } else if let Some(idx) = w
            .skills
            .areas
            .iter()
            .position(|z| z.ctx.owner == owner && !z.trail && z.ctx.val(laid) > 0.0)
        {
            w.skills.areas.remove(idx);
        } else if placed::cords(w, a, false) > 0 {
            let cord = w.skills.keys.cord;
            placed::take_where(w, a, |m| m.ctx.val(cord) > 0.0);
        } else {
            break;
        }
    }
}

/// Something of avatar `a` that held resource back sprang: with `held` (a blast with `springHeld`
/// sprang it) it gives back only that, else what a sprung trap gives.
pub(crate) fn on_sprung(w: &mut ZoneWorld, a: usize, held: bool) {
    if !held {
        on_trap_sprung(w, a);
        return;
    }
    let amount = rules(w, a)
        .iter()
        .find_map(|r| match *r {
            ResourceRule::ReserveTrap { reserve, .. } if reserve > 0.0 => Some(reserve),
            _ => None,
        })
        .unwrap_or(0.0);
    if amount > 0.0 {
        combat::gain(w, a, amount, true);
    }
}

/// Called after a trap of avatar `a` has sprung and been removed from `w.skills.traps`.
pub(crate) fn on_trap_sprung(w: &mut ZoneWorld, a: usize) {
    let amount = rules(w, a)
        .iter()
        .find_map(|r| match *r {
            ResourceRule::ReserveTrap { spring_gen, .. } if spring_gen > 0.0 => Some(spring_gen),
            _ => None,
        })
        .unwrap_or(0.0);
    if amount > 0.0 {
        combat::gain(w, a, amount, true);
    }
}

/// `OverheatHold` rule of avatar `a`: `(end_at_hp, burn_step, heal_less)`.
pub(crate) fn overheat_hold(w: &ZoneWorld, a: usize) -> Option<(f32, f32, f32)> {
    rules(w, a).iter().find_map(|r| match *r {
        ResourceRule::OverheatHold {
            end_at_hp,
            burn_step,
            heal_less,
        } => Some((end_at_hp, burn_step, heal_less)),
        _ => None,
    })
}

/// Whether avatar `a` is forbidden from entering Overheat (branch rule or key passive stat).
pub(crate) fn never_overheat(w: &ZoneWorld, a: usize) -> bool {
    w.avatars.build[a].totals.add_of(StatId::NeverOverheat) > 0.0
        || rules(w, a)
            .iter()
            .any(|r| matches!(*r, ResourceRule::NeverOverheat))
}

/// Healing multiplier from `OverheatHold` while Overheated (`1.0` otherwise).
pub(crate) fn heal_mul(w: &ZoneWorld, a: usize) -> f32 {
    if w.avatars.life[a].overflow > 0.0
        && let Some((_, _, heal_less)) = overheat_hold(w, a)
    {
        return (1.0 - heal_less).clamp(0.0, 1.0);
    }
    1.0
}

/// Ends holding Overheat with nothing gained when life falls to `end_at_hp` (or on death).
pub(crate) fn check_overheat_hp(w: &mut ZoneWorld, a: usize) {
    if w.avatars.life[a].overflow <= 0.0 {
        return;
    }
    let Some((end_at_hp, _, _)) = overheat_hold(w, a) else {
        return;
    };
    let l = &w.avatars.life[a];
    if l.dead || (l.max_hp > 0.0 && l.hp <= l.max_hp * end_at_hp) {
        resource::end_overflow(w, a);
        w.avatars.life[a].resource = 0.0;
    }
}

/// Resets the overheated-cast counter when Overheat ends.
#[inline]
pub(crate) fn on_overheat_end(w: &mut ZoneWorld, a: usize) {
    w.skills.switches[a].overheat_casts = 0;
}

/// Records `vented` points of `element` for `VentBoost` if the branch has the rule.
pub(crate) fn on_vent(w: &mut ZoneWorld, a: usize, element: Element, vented: f32) {
    if vented <= 1.0e-3 {
        return;
    }
    let has_rule = rules(w, a)
        .iter()
        .any(|r| matches!(*r, ResourceRule::VentBoost { .. }));
    if has_rule {
        let s = &mut w.skills.switches[a];
        s.vent_element = Some(element);
        s.vent_amount = vented;
    }
}

/// Consumes any pending `VentBoost` when casting `element`, returning its damage multiplier bonus.
pub(crate) fn vent_boost(w: &mut ZoneWorld, a: usize, element: Element) -> f32 {
    let Some((per_point, max)) = rules(w, a).iter().find_map(|r| match *r {
        ResourceRule::VentBoost { per_point, max } => Some((per_point, max)),
        _ => None,
    }) else {
        return 0.0;
    };
    let s = &mut w.skills.switches[a];
    if s.vent_element.is_some_and(|prev| prev != element) && s.vent_amount > 0.0 {
        let bonus = (s.vent_amount * per_point).min(max.max(0.0)).max(0.0);
        s.vent_element = None;
        s.vent_amount = 0.0;
        bonus
    } else {
        0.0
    }
}

/// Damage multiplier bonus from spending `hot_casts` (`perHotCast`, `hotCastMax`,
/// `hotCastMin`) on a cast made while Overheated.
pub(crate) fn hot_cast_more(
    params: &CompiledParams,
    hot: bool,
    hot_casts: u8,
    k: &SkillKeys,
) -> f32 {
    let min = params.get(k.hot_cast_min).unwrap_or(0.0).max(0.0).round() as u8;
    if !hot || hot_casts == 0 || hot_casts < min {
        return 0.0;
    }
    let rate = params.get(k.per_hot_cast).unwrap_or(0.0).max(0.0);
    if rate <= 0.0 {
        return 0.0;
    }
    let cap = params.get(k.hot_cast_max).unwrap_or(f32::INFINITY).max(0.0);
    (f32::from(hot_casts) * rate).min(cap)
}

/// Damage share lost (`sameElementLess`) when casting the same element as the last counted beat.
pub(crate) fn same_element_less(
    w: &ZoneWorld,
    a: usize,
    element: Element,
    params: &CompiledParams,
    k: &SkillKeys,
) -> f32 {
    if params.get(k.no_beat).unwrap_or(0.0) > 0.0 {
        return 0.0;
    }
    let less = params.get(k.same_element_less).unwrap_or(0.0).max(0.0);
    if less > 0.0 && w.skills.switches[a].alt_element == Some(element) {
        less
    } else {
        0.0
    }
}

/// Updates alternating-element state for a cast of `element`, reduces cooldowns of the previous
/// element's non-ultimate bar skills by `altCd` on an element change, and grants Freeze on
/// reaching the target count. Skills with `noBeat > 0` never count.
pub(crate) fn on_cast_element(
    w: &mut ZoneWorld,
    a: usize,
    element: Element,
    params: &mut CompiledParams,
    k: &SkillKeys,
) {
    if params.get(k.no_beat).unwrap_or(0.0) > 0.0 {
        return;
    }
    let totals = &w.avatars.build[a].totals;
    let window = totals.add_of(StatId::AlternateWindow);
    let target = totals.add_of(StatId::AlternateTarget).round().max(0.0) as u8;
    let freeze = totals.add_of(StatId::AlternateFreeze);
    let icd = totals.add_of(StatId::AlternateIcd).max(0.0);
    let alt_cd = params.get(k.alt_cd).unwrap_or(0.0).max(0.0);
    let temper_on = window > 0.0 && target > 0;
    let prev = w.skills.switches[a].alt_element;
    match prev {
        None => {
            let s = &mut w.skills.switches[a];
            s.alt_element = Some(element);
            s.alt_count = 0;
            s.alt_left = window.max(0.0);
        }
        Some(p) if p == element => {
            // Same element again: adds nothing and does not clear the count.
        }
        Some(p) => {
            if alt_cd > 0.0 {
                reduce_element_cooldowns(w, a, p, alt_cd);
            }
            let s = &mut w.skills.switches[a];
            s.alt_element = Some(element);
            s.alt_left = window.max(0.0);
            if temper_on {
                s.alt_count = s.alt_count.saturating_add(1);
                if s.alt_count >= target {
                    s.alt_count = 0;
                    if s.alt_icd <= 0.0 && freeze > 0.0 {
                        s.alt_icd = icd;
                        let cur = params.get(w.keys.p.freeze).unwrap_or(0.0);
                        if freeze > cur {
                            params.set(w.keys.p.freeze, freeze);
                        }
                    }
                }
            }
        }
    }
}

/// A beat that strikes nobody (a dash with fire across an own Frost Rule): the element changes
/// and counts, but the count stops one short, so that the Freeze falls on a cast.
pub(crate) fn crossing_beat(w: &mut ZoneWorld, a: usize, element: Element) {
    let totals = &w.avatars.build[a].totals;
    let window = totals.add_of(StatId::AlternateWindow);
    let target = totals.add_of(StatId::AlternateTarget).round().max(0.0) as u8;
    if window <= 0.0 || target == 0 {
        return;
    }
    let s = &mut w.skills.switches[a];
    match s.alt_element {
        Some(last) if last == element => return,
        Some(_) => s.alt_count = s.alt_count.saturating_add(1).min(target - 1),
        None => s.alt_count = 0,
    }
    s.alt_element = Some(element);
    s.alt_left = window;
}

fn reduce_element_cooldowns(w: &mut ZoneWorld, a: usize, element: Element, seconds: f32) {
    let sub = skills::short_ticks(w, seconds);
    if sub == 0 {
        return;
    }
    for skill in w.avatars.sheet[a].bar {
        let Some(id) = skill else {
            continue;
        };
        let Some(def) = w.db.skills.get(id.index()) else {
            continue;
        };
        if def.category == SkillCategory::Ultimate {
            continue;
        }
        let el = w.avatars.build[a]
            .skill(id)
            .map_or(def.element, |s| s.element);
        if el != element {
            continue;
        }
        let ord = usize::from(w.skills.ordinal[id.index()]);
        let c = &mut w.skills.avatars[a].cooldowns[ord];
        *c = c.saturating_sub(sub);
    }
}
