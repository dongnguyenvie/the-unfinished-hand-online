//! Who may hurt whom, and how much of a blow lands.

use super::{Phase, hunt, is};
use crate::zone::systems::pvp;
use crate::zone::world::ZoneWorld;

/// A Scraper is one of the two: the fight is none of PK's business.
#[inline]
pub(crate) fn involved(w: &ZoneWorld, a: usize, b: usize) -> bool {
    is(w, a) || is(w, b)
}

/// Avatar `a` may hurt avatar `b`, one of them a wanderer (asked by `pvp::can_damage`, which
/// checked that both are here, alive and unprotected): a Scraper and the player it is engaged
/// with. During the warning only the player may.
pub(crate) fn may_hurt(w: &ZoneWorld, a: usize, b: usize) -> bool {
    let (s, p) = match (is(w, a), is(w, b)) {
        (true, false) => (a, b),
        (false, true) => (b, a),
        _ => return false,
    };
    let x = &w.scrapers.per[s];
    x.foe == p as u16
        && (x.phase == Phase::Fight || (x.phase == Phase::Warned && a == p))
        && !pvp::wanderer(w, p)
        && hunt::open(w, a)
        && hunt::open(w, b)
}

/// The share of a blow of avatar `a` that avatar `b`, or a companion of `b`, takes.
pub(crate) fn share(w: &ZoneWorld, a: usize, b: usize) -> f32 {
    if is(w, a) {
        w.db.scrapers.dealt
    } else if is(w, b) {
        w.db.scrapers.taken
    } else {
        1.0
    }
}

/// What a blow of `amount` of avatar `a` deals to avatar `b`: unchanged between two players.
///
/// A blow takes at most half of what is left of twice the cap, which comes back at the pace ([`limits`]). So the
/// first takes the cap at most, the next ones less, and whatever many blows of however many
/// Scrapers hit, a life lasts. The classes' blows differ tenfold at these levels, some in many
/// small hits: a scale or a cap on one blow alone gives no such promise.
pub(crate) fn blow(w: &mut ZoneWorld, a: usize, b: usize, amount: u32) -> u32 {
    if amount == 0 || !involved(w, a, b) {
        return amount;
    }
    let life = &w.avatars.life[b];
    let max = life.max_hp.max(1.0);
    let blow = (amount as f32 * share(w, a, b)).round().max(1.0);
    // A barrier takes its part whole: only life has a pace.
    let soaked = life.barrier.clamp(0.0, blow);
    let room = limits(w, b).0 - w.scrapers.per[b].lost * 0.5;
    let hurt = (blow - soaked).min((max * room).max(1.0));
    w.scrapers.per[b].lost += hurt / max;
    ((soaked + hurt) as u32).max(1)
}

/// The most one blow takes of the life of avatar `b`, and what blows take a second: a Scraper's goes
/// faster than a player's, and faster yet by the levels its foe is above it.
fn limits(w: &ZoneWorld, b: usize) -> (f32, f32) {
    let r = &w.db.scrapers;
    if !is(w, b) {
        return (r.blow_cap_player, r.pace_player);
    }
    let level = |a: usize| w.avatars.sheet.get(a).map_or(0, |s| s.level);
    let foe = usize::from(w.scrapers.per[b].foe);
    let edge = 1.0 + r.per_level * f32::from(level(foe).saturating_sub(level(b)));
    (r.blow_cap_scraper * edge, r.pace_scraper * edge)
}

/// A tick of [`blow`]'s pace for avatar `a`.
pub(super) fn recover(w: &mut ZoneWorld, a: usize) {
    if w.scrapers.per[a].lost > 0.0 {
        let back = limits(w, a).1 * w.dt;
        let x = &mut w.scrapers.per[a];
        x.lost = (x.lost - back).max(0.0);
    }
}

/// Avatar `a` did something to avatar `b` (a blow, a status). True when a Scraper is one of them:
/// then no flag, no PK clock and no point comes of it.
pub(crate) fn struck(w: &mut ZoneWorld, a: usize, b: usize) -> bool {
    if !involved(w, a, b) {
        return false;
    }
    let s = if is(w, a) { a } else { b };
    let at = &w.avatars.mv[a];
    let stood = (at.x, at.z);
    let x = &mut w.scrapers.per[s];
    x.quiet = 0.0;
    if s == b {
        x.hurt = true;
        x.stood = stood;
        if x.phase == Phase::Warned {
            hunt::fight(w, s);
        }
    }
    true
}
