//! Naming a Scraper, or for a Scraper its foe, where a monster is named: `Target` and `Cast`.
//!
//! A name is a [`MonsterRef`] past the monster pool ([`AVATAR_REF`]). Whatever looks for a monster
//! finds none alive there, so only the places that ask this module act on one. No other avatar can
//! be named.

use rb_sim_content::combat::{SkillDef, Targeting};
use rb_sim_math::len2;

use super::{NONE, Wish, hunt, is};
use crate::zone::state::{AVATAR_REF, MonsterRef};
use crate::zone::systems::movement::AVATAR_RADIUS;
use crate::zone::systems::pvp;
use crate::zone::systems::skills::{self, CastRequest};
use crate::zone::world::ZoneWorld;

/// The name of avatar `b`, when it is a live Scraper or a Scraper's foe.
pub(crate) fn foe_ref(w: &ZoneWorld, b: usize) -> Option<MonsterRef> {
    if !w.avatars.used.get(b).copied().unwrap_or(false) || w.avatars.life[b].dead {
        return None;
    }
    let known = is(w, b) || w.scrapers.per.iter().any(|s| s.foe == b as u16);
    known.then(|| MonsterRef {
        slot: AVATAR_REF | b as u16,
        generation: w.scrapers.per[b].generation,
    })
}

/// The avatar `t` names, while avatar `a` may name it: a player any Scraper that is calm or after
/// them, a Scraper its foe.
fn named(w: &ZoneWorld, a: usize, t: MonsterRef) -> Option<usize> {
    if t.slot < AVATAR_REF {
        return None;
    }
    let b = usize::from(t.slot & !AVATAR_REF);
    if foe_ref(w, b) != Some(t) {
        return None;
    }
    let foe = |s: usize| w.scrapers.per[s].foe;
    let may = if is(w, a) {
        foe(a) == b as u16
    } else {
        !pvp::wanderer(w, a) && is(w, b) && (foe(b) == NONE || foe(b) == a as u16)
    };
    may.then_some(b)
}

/// The avatar `a` has targeted.
pub(crate) fn target(w: &ZoneWorld, a: usize) -> Option<usize> {
    named(w, a, w.avatars.act[a].target?)
}

/// A `Target` command that may name an avatar; false when it does not. With `pursue` on a Scraper
/// the player attacks it: the next tick decides.
pub(crate) fn want_target(w: &mut ZoneWorld, a: usize, t: MonsterRef, pursue: bool) -> bool {
    let Some(b) = named(w, a, t) else {
        return false;
    };
    if pursue && is(w, b) {
        w.scrapers.per[a].wish = Wish::Provoke(b as u16);
    }
    if w.avatars.act[a].target != Some(t) {
        skills::clear_queue(w, a);
    }
    let act = &mut w.avatars.act[a];
    act.target = Some(t);
    act.pursue = pursue;
    true
}

/// The avatar a cast is for, by its own name or the current target, when `a` may hurt it now. A
/// cast that names a Scraper provokes it, unless it is one on the caster itself.
pub(crate) fn cast_at(
    w: &mut ZoneWorld,
    a: usize,
    req: &CastRequest,
    def: &SkillDef,
) -> Option<usize> {
    w.scrapers.per[a].aimed = NONE;
    let t = req.target.or(w.avatars.act[a].target)?;
    let b = named(w, a, t)?;
    if req.target.is_some() && def.targeting != Targeting::Own {
        hunt::provoke(w, a, b);
    }
    if !pvp::can_damage(w, a, b) {
        return None;
    }
    let act = &mut w.avatars.act[a];
    if act.target != Some(t) {
        act.target = Some(t);
        act.pursue = false;
    }
    w.scrapers.per[a].aimed = b as u16;
    Some(b)
}

/// The avatar the last cast of `a` was for, while `a` may hurt it: a swing, a chain and a blow on
/// one foe take it before any monster.
pub(crate) fn aimed(w: &ZoneWorld, a: usize) -> Option<usize> {
    let b = usize::from(w.scrapers.per.get(a)?.aimed);
    (b != usize::from(NONE) && pvp::can_damage(w, a, b)).then_some(b)
}

/// The avatar `a` walks to, and the distance its walk stops at (`movement::pursuit`).
pub(crate) fn chased(w: &ZoneWorld, a: usize) -> Option<(u16, f32)> {
    if !w.avatars.act[a].pursue {
        return None;
    }
    let b = target(w, a)?;
    Some((b as u16, skills::engage_range(w, a) + AVATAR_RADIUS - 0.2))
}

/// Avatar `a` no longer targets avatar `b`.
pub(super) fn drop_name(w: &mut ZoneWorld, a: usize, b: usize) {
    if w.scrapers.per[a].aimed == b as u16 {
        w.scrapers.per[a].aimed = NONE;
    }
    let act = &mut w.avatars.act[a];
    if act.target.is_some_and(|t| t.slot == AVATAR_REF | b as u16) {
        act.target = None;
        act.pursue = false;
        skills::clear_queue(w, a);
    }
}

/// Paces between two avatars.
pub(crate) fn apart(w: &ZoneWorld, a: usize, b: usize) -> f32 {
    let (p, q) = (&w.avatars.mv[a], &w.avatars.mv[b]);
    rb_sim_math::sqrt(len2(p.x - q.x, p.z - q.z))
}
