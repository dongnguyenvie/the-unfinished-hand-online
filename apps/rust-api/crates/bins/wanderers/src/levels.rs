//! A wanderer's level is believable: one name keeps one level that never goes down and rises
//! slowly, a slot that cannot fit the player it is sent to is retired (a new name, class and
//! look) instead of bending its level, and a retired name rests before it is used again. The
//! rules are pure functions and a small in-memory [`Roster`] (a restart starts it empty, which is
//! fine: the character list of the account is the truth for levels).

use std::collections::BTreeMap;

use crate::rng::Rng;

/// A character more than this many levels above the wanted level is retired.
pub const BAND_ABOVE: u16 = 5;
/// A character more than this many levels below the wanted level is retired.
pub const BAND_BELOW: u16 = 4;
/// A character gains at most one level per this long (µs; 2 hours), whatever the sessions.
pub const GROWTH_GAP_US: u64 = 2 * 3_600_000_000;
/// A retired name is not given to a new character for this long (µs; 24 hours).
pub const NAME_REST_US: u64 = 24 * 3_600_000_000;
/// When every name rests, this many of the longest-retired are offered.
const OLDEST_TRIED: usize = 8;
/// The cost of a slot whose level is unknown (after a restart, or another realm): worse than any
/// character inside the band, but usable.
pub const UNKNOWN_COST: u16 = BAND_ABOVE + 1;

/// The per-slot lean on a player's level: −3..+2.
pub fn lean(slot: u16) -> i32 {
    i32::from(slot % 6) - 3
}

/// The level slot `slot` wants when sent to a player of level `player`.
pub fn wanted(player: u16, slot: u16) -> u16 {
    (i32::from(player) + lean(slot)).clamp(1, 99) as u16
}

/// How a cast chooses and keeps its levels around the player a slot is sent to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LevelRule {
    /// Near the player's level ([`wanted`], [`plan`]): the wanderers.
    Near,
    /// From [`WINDOW_BELOW`] under to [`WINDOW_ABOVE`] over the player's, never outside `band`:
    /// the Scrapers. A slot that leans below stays under the player.
    Window { band: (u16, u16) },
}

/// The window of [`LevelRule::Window`] around a player's level.
pub const WINDOW_BELOW: u16 = 3;
pub const WINDOW_ABOVE: u16 = 2;

/// Slot `slot` leans under the level of the player it is sent to.
pub fn leans_below(slot: u16) -> bool {
    lean(slot) < 0
}

impl LevelRule {
    /// The level slot `slot` wants when sent to a player of level `player`.
    pub fn wanted(self, player: u16, slot: u16) -> u16 {
        match self {
            Self::Near => wanted(player, slot),
            Self::Window { band } => wanted(player, slot).clamp(band.0, band.1),
        }
    }

    /// The levels slot `slot` may enter at beside a player of level `player`.
    fn window(player: u16, slot: u16, band: (u16, u16)) -> (u16, u16) {
        let lo = player.saturating_sub(WINDOW_BELOW).clamp(band.0, band.1);
        let hi = if leans_below(slot) {
            player.saturating_sub(1)
        } else {
            player.saturating_add(WINDOW_ABOVE)
        };
        (lo, hi.clamp(band.0, band.1))
    }

    /// [`plan`] by this rule.
    pub fn plan(
        self,
        own: u16,
        player: u16,
        slot: u16,
        last_up_us: Option<u64>,
        now_us: u64,
    ) -> Plan {
        let want = self.wanted(player, slot);
        match self {
            Self::Near => plan(own, want, last_up_us, now_us),
            Self::Window { band } => {
                let (lo, hi) = Self::window(player, slot, band);
                if own < lo || own > hi {
                    Plan::Retire
                } else {
                    Plan::Enter(grown(own, want, last_up_us, now_us))
                }
            }
        }
    }

    /// How badly slot `slot` fits a player of level `player` in `realm` ([`Roster::cost`]). A
    /// character a window would retire fits worse than an unknown one.
    pub fn cost(self, roster: &Roster, slot: u16, realm: u16, player: u16) -> u16 {
        let cost = roster.cost(slot, realm, self.wanted(player, slot));
        match (self, roster.level(slot, realm)) {
            (Self::Window { band }, Some(own)) => {
                let (lo, hi) = Self::window(player, slot, band);
                if own < lo || own > hi {
                    UNKNOWN_COST + 1
                } else {
                    cost
                }
            }
            _ => cost,
        }
    }

    /// Slot `slot` may come next to a zone that has `here` of the cast, `below` of them leaning
    /// under their player: a window keeps at least half of a zone below.
    pub fn fits_zone(self, slot: u16, below: u32, here: u32) -> bool {
        match self {
            Self::Near => true,
            Self::Window { .. } => leans_below(slot) || below >= (here + 1).div_ceil(2),
        }
    }

    /// A character that played its way past the band logs off.
    pub fn outgrown(self, level: u16) -> bool {
        match self {
            Self::Near => false,
            Self::Window { band } => level > band.1,
        }
    }
}

/// `own`, or one more when it is under `want` and its last level is long enough ago.
fn grown(own: u16, want: u16, last_up_us: Option<u64>, now_us: u64) -> u16 {
    let rested = last_up_us.is_none_or(|t| now_us.saturating_sub(t) >= GROWTH_GAP_US);
    if own < want && rested { own + 1 } else { own }
}

/// What a slot does with its existing character.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    /// Enter at this level (never below the character's own; at most one above).
    Enter(u16),
    /// The character is too far from the wanted level: delete it and make another.
    Retire,
}

/// `own` is the character's level, `want` the level the slot wants, `last_up_us` when it last
/// gained a level (service clock; `None`: not known, so the growth cap does not hold it back).
pub fn plan(own: u16, want: u16, last_up_us: Option<u64>, now_us: u64) -> Plan {
    let own = own.max(1);
    if own > want.saturating_add(BAND_ABOVE) || own.saturating_add(BAND_BELOW) < want {
        return Plan::Retire;
    }
    Plan::Enter(grown(own, want, last_up_us, now_us))
}

/// What the service knows of the character a slot played last.
#[derive(Clone, Debug)]
pub struct Held {
    pub realm: u16,
    pub level: u16,
    pub name: String,
    /// When it last gained a level (service clock, µs); `None` when not known.
    pub last_up_us: Option<u64>,
}

#[derive(Default)]
pub struct Roster {
    held: BTreeMap<u16, Held>,
    /// Lower-case name → when it was retired (µs).
    retired: BTreeMap<String, u64>,
}

impl Roster {
    pub fn record(&mut self, slot: u16, held: Held) {
        self.held.insert(slot, held);
    }

    /// The slot's character `name` of `level` was found on its account: when it last gained a
    /// level, as far as the service knows. A level above the recorded one was gained by playing
    /// (now); a character the service did not know is unknown.
    pub fn seen(
        &mut self,
        slot: u16,
        realm: u16,
        name: &str,
        level: u16,
        now_us: u64,
    ) -> Option<u64> {
        match self.held.get_mut(&slot) {
            Some(h) if h.realm == realm && h.name == name => {
                if level > h.level {
                    h.level = level;
                    h.last_up_us = Some(now_us);
                }
                h.last_up_us
            }
            _ => {
                self.held.insert(
                    slot,
                    Held {
                        realm,
                        level,
                        name: name.to_owned(),
                        last_up_us: None,
                    },
                );
                None
            }
        }
    }

    /// The slot's character played on to `level`: the record follows (never down).
    pub fn observe(&mut self, slot: u16, level: u16, now_us: u64) {
        if let Some(h) = self.held.get_mut(&slot)
            && level > h.level
        {
            h.level = level;
            h.last_up_us = Some(now_us);
        }
    }

    /// The slot's character `name` is gone for good: its name rests.
    pub fn retire(&mut self, slot: u16, name: &str, now_us: u64) {
        if self.held.get(&slot).is_some_and(|h| h.name == name) {
            self.held.remove(&slot);
        }
        self.retired
            .retain(|_, at| now_us.saturating_sub(*at) < NAME_REST_US);
        self.retired.insert(name.to_lowercase(), now_us);
    }

    /// `name` may be given to a new character: no slot holds it and it was not retired lately.
    pub fn name_free(&self, name: &str, now_us: u64) -> bool {
        let lower = name.to_lowercase();
        if self.held.values().any(|h| h.name.to_lowercase() == lower) {
            return false;
        }
        self.retired
            .get(&lower)
            .is_none_or(|at| now_us.saturating_sub(*at) >= NAME_REST_US)
    }

    /// The names of `pool` a new character may take: free ones; when none is (24 slots and a
    /// day of retirements can use up a small pool), the few retired longest ago that no slot
    /// holds, rather than none.
    pub fn candidates<'a>(&self, pool: &'a [String], now_us: u64) -> Vec<&'a String> {
        let free: Vec<&String> = pool.iter().filter(|n| self.name_free(n, now_us)).collect();
        if !free.is_empty() {
            return free;
        }
        let mut old: Vec<(&String, u64)> = pool
            .iter()
            .filter(|n| !self.held.values().any(|h| h.name.eq_ignore_ascii_case(n)))
            .filter_map(|n| self.retired.get(&n.to_lowercase()).map(|at| (n, *at)))
            .collect();
        old.sort_by_key(|(_, at)| *at);
        old.into_iter().take(OLDEST_TRIED).map(|(n, _)| n).collect()
    }

    /// How badly slot `slot` fits a player who wants level `want` in `realm`: the distance of
    /// its known character's level, or [`UNKNOWN_COST`].
    pub fn cost(&self, slot: u16, realm: u16, want: u16) -> u16 {
        self.level(slot, realm)
            .map_or(UNKNOWN_COST, |l| l.abs_diff(want))
    }

    /// The level of the character slot `slot` is known to have in `realm`.
    fn level(&self, slot: u16, realm: u16) -> Option<u16> {
        self.held
            .get(&slot)
            .filter(|h| h.realm == realm)
            .map(|h| h.level)
    }
}

/// Of the free `slots`, one whose character is closest to the level a player of level `player`
/// asks for (`rule`), chosen at random among equals.
pub fn pick_slot(
    slots: &[u16],
    rule: LevelRule,
    roster: &Roster,
    realm: u16,
    player: u16,
    rng: &mut Rng,
) -> Option<u16> {
    let cost = |s: u16| rule.cost(roster, s, realm, player);
    let best = slots.iter().map(|&s| cost(s)).min()?;
    let mut n = 0u64;
    let mut pick = None;
    // Reservoir of one over the best: every equal fit is as likely.
    for &s in slots.iter().filter(|&&s| cost(s) == best) {
        n += 1;
        if rng.below(n) == 0 {
            pick = Some(s);
        }
    }
    pick
}

#[cfg(test)]
mod tests {
    use super::*;

    const H: u64 = 3_600_000_000;
    const NEAR: LevelRule = LevelRule::Near;
    const WINDOW: LevelRule = LevelRule::Window { band: (8, 19) };

    #[test]
    fn a_window_stays_around_the_player_inside_its_band() {
        for slot in 500..512 {
            for player in 1..=60 {
                let want = WINDOW.wanted(player, slot);
                assert!((8..=19).contains(&want));
                // A new character at the wanted level fits.
                assert_eq!(
                    WINDOW.plan(want, player, slot, Some(0), 0),
                    Plan::Enter(want)
                );
                for own in 1..=60 {
                    if let Plan::Enter(l) = WINDOW.plan(own, player, slot, None, 10 * H) {
                        assert!((8..=19).contains(&l) && l >= own);
                        if (11..=17).contains(&player) {
                            assert!(l + 3 >= player && l <= player + 2, "{player} {l}");
                            assert!(!leans_below(slot) || l < player, "{slot} {player} {l}");
                        }
                    }
                }
            }
        }
        assert_eq!(WINDOW.plan(12, 14, 500, None, 0), Plan::Enter(13));
        assert_eq!(WINDOW.plan(10, 14, 500, None, 0), Plan::Retire);
        assert!(WINDOW.outgrown(20) && !WINDOW.outgrown(19) && !NEAR.outgrown(60));
    }

    #[test]
    fn half_of_a_zone_leans_below_the_player() {
        // Twelve slots from 500: half lean below.
        assert_eq!((500..512).filter(|s| leans_below(*s)).count(), 6);
        let (low, high) = (500, 502);
        assert!(leans_below(low) && !leans_below(high));
        // The first of a zone comes from below, and a half is never lost by the next.
        assert!(!WINDOW.fits_zone(high, 0, 0));
        assert!(WINDOW.fits_zone(low, 0, 0));
        assert!(WINDOW.fits_zone(high, 1, 1));
        assert!(!WINDOW.fits_zone(high, 1, 2));
        assert!(WINDOW.fits_zone(high, 2, 3));
        assert!(NEAR.fits_zone(high, 0, 5));
    }

    #[test]
    fn a_window_prefers_a_new_slot_to_a_character_it_would_retire() {
        let mut roster = Roster::default();
        roster.record(
            500,
            Held {
                realm: 0,
                level: 16,
                name: "Muc".to_owned(),
                last_up_us: None,
            },
        );
        let mut rng = Rng::new(4);
        for _ in 0..20 {
            // 16 is not below a player of 14: the unknown slot 504 is taken.
            let got = pick_slot(&[500, 504], WINDOW, &roster, 0, 14, &mut rng);
            assert_eq!(got, Some(504));
            // Beside a player of 18 it fits.
            let got = pick_slot(&[500, 504], WINDOW, &roster, 0, 18, &mut rng);
            assert_eq!(got, Some(500));
        }
    }

    #[test]
    fn a_level_never_goes_down() {
        for own in 1..=60 {
            for want in 1..=60 {
                for last in [None, Some(0), Some(10 * H)] {
                    if let Plan::Enter(l) = plan(own, want, last, 10 * H) {
                        assert!(l >= own, "own {own} want {want} -> {l}");
                    }
                }
            }
        }
        // Far above is retired, not pulled down.
        assert_eq!(plan(60, 10, None, 0), Plan::Retire);
    }

    #[test]
    fn a_level_rises_one_per_session_and_one_per_two_hours() {
        for own in 1..=60 {
            for want in 1..=60 {
                if let Plan::Enter(l) = plan(own, want, None, 10 * H) {
                    assert!(l <= own + 1);
                    assert!(l <= own.max(want));
                }
            }
        }
        assert_eq!(plan(20, 22, None, 0), Plan::Enter(21));
        // Gained a level 1 h ago: waits.
        assert_eq!(plan(20, 22, Some(H), 2 * H), Plan::Enter(20));
        assert_eq!(plan(20, 22, Some(H), 3 * H), Plan::Enter(21));
        // At or above the wanted level: stays.
        assert_eq!(plan(22, 22, None, 0), Plan::Enter(22));
        assert_eq!(plan(25, 22, None, 0), Plan::Enter(25));
    }

    #[test]
    fn a_far_off_level_retires() {
        assert_eq!(plan(27, 22, None, 0), Plan::Enter(27));
        assert_eq!(plan(28, 22, None, 0), Plan::Retire);
        assert_eq!(plan(18, 22, None, 0), Plan::Enter(19));
        assert_eq!(plan(17, 22, None, 0), Plan::Retire);
        assert_eq!(plan(1, 30, None, 0), Plan::Retire);
        assert_eq!(plan(1, 1, None, 0), Plan::Enter(1));
    }

    #[test]
    fn the_director_picks_the_closest_level() {
        let mut roster = Roster::default();
        let mut put = |slot, realm, level| {
            roster.record(
                slot,
                Held {
                    realm,
                    level,
                    name: format!("N{slot}"),
                    last_up_us: None,
                },
            );
        };
        // Slot lean is −3..+2 (slot % 6), so wanted = 20 + lean.
        put(0, 0, 5);
        put(1, 0, 18); // wanted 18: exact
        put(2, 0, 40);
        put(3, 1, 17); // wanted 20, but another realm: unknown
        // slot 4 is unknown
        let mut rng = Rng::new(3);
        for _ in 0..30 {
            assert_eq!(
                pick_slot(&[0, 1, 2, 3, 4], NEAR, &roster, 0, 20, &mut rng),
                Some(1)
            );
        }
        // Unknown is usable when nothing else is free, and beaten by a fit.
        assert_eq!(pick_slot(&[4], NEAR, &roster, 0, 20, &mut rng), Some(4));
        assert_eq!(
            pick_slot(&[3, 4, 0], NEAR, &roster, 0, 20, &mut rng).map(|s| s != 0),
            Some(true)
        );
        assert_eq!(pick_slot(&[], NEAR, &roster, 0, 20, &mut rng), None);
        // Equal fits are all picked now and then.
        let mut seen = [false; 2];
        for _ in 0..100 {
            if let Some(s) = pick_slot(&[3, 4], NEAR, &roster, 0, 20, &mut rng) {
                seen[usize::from(s == 4)] = true;
            }
        }
        assert_eq!(seen, [true, true]);
    }

    #[test]
    fn a_retired_name_rests_for_a_day() {
        let mut roster = Roster::default();
        roster.record(
            2,
            Held {
                realm: 0,
                level: 9,
                name: "Bao Ngoc".to_owned(),
                last_up_us: None,
            },
        );
        // Held by a slot now: not free.
        assert!(!roster.name_free("bao ngoc", 0));
        roster.retire(2, "Bao Ngoc", 5 * H);
        assert!(!roster.name_free("Bao Ngoc", 5 * H));
        assert!(!roster.name_free("Bao Ngoc", 28 * H));
        assert!(roster.name_free("Bao Ngoc", 29 * H));
        assert!(roster.name_free("Khanh", 6 * H));
    }

    #[test]
    fn a_small_pool_falls_back_to_the_oldest_retired_name() {
        let pool: Vec<String> = ["A", "B", "C", "D"].map(String::from).to_vec();
        let mut roster = Roster::default();
        roster.record(
            0,
            Held {
                realm: 0,
                level: 5,
                name: "D".to_owned(),
                last_up_us: None,
            },
        );
        assert_eq!(roster.candidates(&pool, 0).len(), 3);
        roster.retire(9, "B", 2 * H);
        roster.retire(9, "A", 3 * H);
        roster.retire(9, "C", H);
        // Only the held D and the retired are left: the oldest retired first, never the held one.
        let got = roster.candidates(&pool, 4 * H);
        assert_eq!(got, vec!["C", "B", "A"]);
        // A day on, the first is free again, and it alone is offered.
        let got = roster.candidates(&pool, 25 * H + 1);
        assert_eq!(got, vec!["C"]);
    }

    #[test]
    fn levels_gained_by_playing_are_remembered() {
        let mut roster = Roster::default();
        assert_eq!(roster.seen(1, 0, "A", 10, H), None);
        roster.observe(1, 12, 3 * H);
        assert_eq!(roster.seen(1, 0, "A", 12, 4 * H), Some(3 * H));
        // The list shows more than the record: gained since.
        assert_eq!(roster.seen(1, 0, "A", 13, 5 * H), Some(5 * H));
        // Never down.
        roster.observe(1, 5, 6 * H);
        assert_eq!(roster.cost(1, 0, 13), 0);
    }
}
