//! The Scrapers (`docs/specs/mmo.md` §11.9): the hostile faction, played by the wanderers service.
//! Who may hurt whom, the hunts and their warnings.

use crate::zone::world::ZoneWorld;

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

/// Avatar `a` is a Scraper.
#[inline]
pub(crate) fn is(w: &ZoneWorld, a: usize) -> bool {
    w.pvp.per.get(a).is_some_and(|s| s.scraper)
}

/// Scraper `a` asks to hunt avatar `target`. Nothing yet: the hunt comes with the rules.
pub(crate) fn want_hunt(_w: &mut ZoneWorld, _a: usize, _target: u16) {}
