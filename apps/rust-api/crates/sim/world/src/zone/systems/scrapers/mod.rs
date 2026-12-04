//! The Scrapers (`docs/specs/mmo.md` §11.9): the hostile faction, played by the wanderers service.
//!
//! A Scraper is an avatar with the `scraper` flag of its save. It is calm, or engaged with one
//! player, its foe: nobody else hurts it and it hurts nobody else. All of it is here; the other
//! systems call the functions re-exported below and never read [`ScraperState`]. The numbers are
//! content (`scraper_rules.json`).
//!
//! - [`hunt`]: hunts, provoking, the steps of a fight and its end.
//! - [`damage`]: who may hurt whom, and how much of a blow lands.
//! - [`aim`]: naming a Scraper (or, for one, its foe) as a monster is named, to walk to and strike.
//! - [`reward`]: what a slain one pays.
//!
//! The state is one entry per avatar slot, made with the world and cleared whenever a slot is
//! taken or left, so nobody inherits a fight. No allocation after [`ScraperState::new`].

use crate::zone::state::{MonsterRef, NONE};
use crate::zone::world::ZoneWorld;

mod aim;
mod damage;
mod hunt;
mod reward;

pub(crate) use aim::{aimed, apart, cast_at, chased, foe_ref, target, want_target};
pub(crate) use damage::{blow, involved, may_hurt, share, struck};
pub(crate) use hunt::{fell, run, want_hunt};

/// `ZoneEvent::value` of a `ZoneEventKind::Hunt`.
pub mod hunt_code {
    /// The Scraper is after the player: it may strike once the warning is over.
    pub const WARNED: u32 = 0;
    /// The warning is over, or the player struck first.
    pub const FIGHT: u32 = 1;
    /// The player got away, or the Scraper gave up.
    pub const ESCAPED: u32 = 2;
    /// The player killed the Scraper.
    pub const SLAIN: u32 = 3;
    /// The Scraper killed the player.
    pub const FELL: u32 = 4;
    /// The player attacked a calm Scraper.
    pub const PROVOKED: u32 = 5;
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Phase {
    #[default]
    Calm,
    /// The player knows; the Scraper does not strike yet.
    Warned,
    Fight,
}

/// What an avatar asked for since the last tick.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Wish {
    #[default]
    None,
    /// A Scraper: to hunt that avatar, or with [`NONE`] to give up.
    Hunt(u16),
    /// A player: to attack that Scraper.
    Provoke(u16),
}

/// One avatar slot.
#[derive(Clone, Copy, Debug)]
struct Slot {
    /// Bumped whenever the slot changes hands: an old [`foe_ref`] names nobody.
    generation: u16,
    wish: Wish,
    /// The avatar its last cast was aimed at by name, or [`NONE`].
    aimed: u16,
    /// The share of its life the blows of these fights took lately ([`damage::blow`]).
    lost: f32,
    // The rest is a Scraper's.
    /// The player it is engaged with, or [`NONE`] while calm.
    foe: u16,
    phase: Phase,
    /// Seconds left of the warning.
    warn: f32,
    /// Seconds the two have been too far apart, and since the last blow.
    far: f32,
    quiet: f32,
    /// Where the player stood as it began, or as they last hurt the Scraper.
    stood: (f32, f32),
    /// The player began it.
    provoked: bool,
    /// The player landed a blow on it: its fall pays.
    hurt: bool,
    /// Another Scraper already joined this fight.
    joined: bool,
}

impl Slot {
    const EMPTY: Self = Self {
        generation: 0,
        wish: Wish::None,
        aimed: NONE,
        lost: 0.0,
        foe: NONE,
        phase: Phase::Calm,
        warn: 0.0,
        far: 0.0,
        quiet: 0.0,
        stood: (0.0, 0.0),
        provoked: false,
        hurt: false,
        joined: false,
    };

    /// Back to calm, with what it aims at, asks for and lost kept.
    fn calm(&mut self) {
        *self = Self {
            generation: self.generation,
            wish: self.wish,
            aimed: self.aimed,
            lost: self.lost,
            ..Self::EMPTY
        };
    }
}

/// Nobody hunts the character `key` before tick `until`. Kept when it leaves, so a relog is no
/// way to be hunted again.
#[derive(Clone, Copy, Debug, Default)]
struct Rest {
    key: u64,
    until: u64,
}

#[derive(Clone, Debug)]
pub struct ScraperState {
    per: Vec<Slot>,
    rest: Vec<Rest>,
    /// Bodies of this tick's rewards ([`reward`]), gone when it ends.
    bodies: Vec<MonsterRef>,
}

impl ScraperState {
    pub(crate) fn new(avatars: usize) -> Self {
        Self {
            per: vec![Slot::EMPTY; avatars],
            rest: vec![Rest::default(); avatars],
            bodies: Vec::with_capacity(avatars),
        }
    }
}

/// Avatar `a` is a Scraper.
#[inline]
pub(crate) fn is(w: &ZoneWorld, a: usize) -> bool {
    w.pvp.per.get(a).is_some_and(|s| s.scraper)
}

/// The player Scraper `a` is after or fighting.
#[inline]
pub(crate) fn foe_of(w: &ZoneWorld, a: usize) -> Option<u16> {
    w.scrapers.per.get(a).map(|s| s.foe).filter(|&f| f != NONE)
}

/// Slot `a` changed hands (somebody joined or left): no fight, wish or name of it outlives that.
pub(crate) fn left(w: &mut ZoneWorld, a: usize) {
    let gone = a as u16;
    for s in &mut w.scrapers.per {
        if s.foe == gone {
            s.calm();
        }
        if s.aimed == gone {
            s.aimed = NONE;
        }
        if matches!(s.wish, Wish::Hunt(b) | Wish::Provoke(b) if b == gone) {
            s.wish = Wish::None;
        }
    }
    if let Some(s) = w.scrapers.per.get_mut(a) {
        *s = Slot {
            generation: s.generation.wrapping_add(1),
            ..Slot::EMPTY
        };
    }
    // A character without a key has nothing to be known by when it comes back.
    if let Some(r) = w.scrapers.rest.get_mut(a).filter(|r| r.key == 0) {
        r.until = 0;
    }
}

pub(crate) fn hash_state(h: &mut crate::StateHasher, w: &ZoneWorld) {
    for (a, s) in w.scrapers.per.iter().enumerate() {
        h.f32(s.lost);
        if w.avatars.used[a] && s.foe != NONE {
            h.u32(a as u32 | u32::from(s.foe) << 16);
            h.u32(s.phase as u32 | u32::from(s.provoked) << 8 | u32::from(s.hurt) << 9);
            h.f32(s.warn);
            h.f32(s.far);
            h.f32(s.quiet);
            h.f32(s.stood.0);
            h.f32(s.stood.1);
        }
    }
    for r in &w.scrapers.rest {
        h.u64(r.until);
    }
}

#[cfg(test)]
mod tests;
