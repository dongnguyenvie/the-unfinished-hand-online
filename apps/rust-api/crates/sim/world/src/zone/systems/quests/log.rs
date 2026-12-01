//! Per-avatar quest state (`docs/specs/mmo.md` §12.3): the quest slots, the done bitset, repeat
//! timers, story flags, titles, counters and the social facts conditions read. Fixed size and
//! `Copy`: it lives in the avatar's record and the world's per-avatar table without a heap.

use rb_sim_content::endgame::MAX_WORLD_BOSSES;
use rb_sim_content::quests::{MAX_COUNTERS, MAX_FLAGS, MAX_QUESTS, MAX_TITLES};
use rb_sim_content::world::{CounterReset, MAX_NOTEBOOKS, NOTEBOOK_PAGES_MAX};

use crate::zone::state::NONE;

/// Active quests per avatar (§8.2).
pub const QUEST_SLOTS: usize = 25;
/// Repeatable quests waiting for their reset.
pub const REPEAT_SLOTS: usize = 32;
/// Objectives per stage (`rb_sim_content::quests::MAX_OBJECTIVES`).
pub const OBJECTIVES: usize = 4;
/// Quests an NPC's `offer_quest` holds out to an avatar at once.
pub const OFFERED_SLOTS: usize = 4;

const DAY_MS: u64 = 86_400_000;

/// The UTC day of `unix_ms`.
#[inline]
pub const fn day_of(unix_ms: u64) -> u32 {
    (unix_ms / DAY_MS) as u32
}

/// The week of `unix_ms`, starting Monday 00:00 UTC (1970-01-01 was a Thursday).
#[inline]
pub const fn week_of(unix_ms: u64) -> u32 {
    ((unix_ms / DAY_MS + 3) / 7) as u32
}

/// The next 00:00 UTC after `unix_ms`.
#[inline]
pub const fn next_day_ms(unix_ms: u64) -> u64 {
    (unix_ms / DAY_MS + 1) * DAY_MS
}

/// The next Monday 00:00 UTC after `unix_ms`.
#[inline]
pub const fn next_week_ms(unix_ms: u64) -> u64 {
    ((week_of(unix_ms) as u64 + 1) * 7 - 3) * DAY_MS
}

/// The period a counter with `reset` is in at `unix_ms` (a change of period zeroes it).
#[inline]
pub const fn period_of(reset: CounterReset, unix_ms: u64) -> u32 {
    match reset {
        CounterReset::Daily => day_of(unix_ms),
        CounterReset::Weekly => week_of(unix_ms),
        // The worker resets seasonal counters at the season's end (§14.5).
        CounterReset::Never | CounterReset::Season => 0,
    }
}

/// Fixed bitsets (`$words` × 64 bits). One concrete type per size: sim state has no `usize`
/// (check-structure), so the size is not a const generic.
macro_rules! bitset {
    ($(#[$m:meta])* $name:ident, $words:expr) => {
        $(#[$m])*
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub struct $name {
            pub words: [u64; $words],
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl $name {
            pub const BITS: usize = $words * 64;

            #[inline]
            pub const fn new() -> Self {
                Self { words: [0; $words] }
            }

            #[inline]
            pub fn has(&self, i: usize) -> bool {
                i < Self::BITS && self.words[i / 64] & (1 << (i % 64)) != 0
            }

            #[inline]
            pub fn set(&mut self, i: usize) {
                if i < Self::BITS {
                    self.words[i / 64] |= 1 << (i % 64);
                }
            }

            #[inline]
            pub fn clear(&mut self, i: usize) {
                if i < Self::BITS {
                    self.words[i / 64] &= !(1 << (i % 64));
                }
            }

            #[inline]
            pub fn put(&mut self, i: usize, on: bool) {
                if on { self.set(i) } else { self.clear(i) }
            }

            pub fn count(&self) -> u32 {
                self.words.iter().map(|w| w.count_ones()).sum()
            }

            pub fn is_empty(&self) -> bool {
                self.words.iter().all(|w| *w == 0)
            }
        }
    };
}
pub(crate) use bitset;

bitset!(
    /// One bit per quest.
    QuestBits,
    MAX_QUESTS / 64
);
bitset!(
    /// One bit per story flag.
    FlagBits,
    MAX_FLAGS / 64
);
bitset!(
    /// One bit per title.
    TitleBits,
    MAX_TITLES / 64
);
bitset!(
    /// One bit per torn page: bit `notebook * NOTEBOOK_PAGES_MAX + page` (`content/notebooks.json`).
    PageBits,
    MAX_NOTEBOOKS * NOTEBOOK_PAGES_MAX / 64
);
bitset!(
    /// One bit per avatar slot of a zone (event members).
    AvatarBits,
    2
);

/// Where a quest slot is.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u8)]
pub enum SlotState {
    /// Working on the stage.
    #[default]
    Active = 0,
    /// Every stage is done; it waits for its `turn_in` NPC.
    Ready = 1,
}

/// What a bounty template filled in at offer time (§12.6): the target (a monster, a material
/// or a terrain site index), how many, and the pay.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Fill {
    pub target: u16,
    /// For site targets: the site's terrain index; else [`NONE`].
    pub site: u16,
    pub need: u16,
    pub xp: u32,
    pub gold: u32,
}

impl Fill {
    pub const NONE: Fill = Fill {
        target: NONE,
        site: NONE,
        need: 0,
        xp: 0,
        gold: 0,
    };
}

impl Default for Fill {
    fn default() -> Self {
        Self::NONE
    }
}

/// One active quest (§12.3).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct QuestSlot {
    /// The quest id, or [`NONE`] for a free slot.
    pub quest: u16,
    pub stage: u8,
    pub state: SlotState,
    /// Progress per objective of the stage.
    pub counters: [u16; OBJECTIVES],
    /// Bit `i`: objective `i` is done.
    pub done: u8,
    /// The branch a `choose` action picked for a `by_choice` stage, or `0xFF`.
    pub branch: u8,
    /// When it was accepted (world clock, ms).
    pub started_ms: u64,
    /// It fails at this time (0: no timer).
    pub timer_until_ms: u64,
    /// The escort, puzzle or defend instance of the stage, or [`NONE`].
    pub instance: u16,
    pub fill: Fill,
}

impl QuestSlot {
    pub const EMPTY: QuestSlot = QuestSlot {
        quest: NONE,
        stage: 0,
        state: SlotState::Active,
        counters: [0; OBJECTIVES],
        done: 0,
        branch: 0xFF,
        started_ms: 0,
        timer_until_ms: 0,
        instance: NONE,
        fill: Fill::NONE,
    };

    #[inline]
    pub const fn is_free(&self) -> bool {
        self.quest == NONE
    }
}

impl Default for QuestSlot {
    fn default() -> Self {
        Self::EMPTY
    }
}

/// A repeatable quest that was done: when it may be taken again, and how often it was done.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RepeatTimer {
    pub quest: u16,
    pub available_ms: u64,
    pub completions: u32,
}

impl RepeatTimer {
    pub const EMPTY: RepeatTimer = RepeatTimer {
        quest: NONE,
        available_ms: 0,
        completions: 0,
    };
}

/// Dungeon keys one character holds (§14.2); a full ring loses further drops.
pub const KEY_SLOTS: usize = 24;
/// Keys of one kind that stack in a slot.
pub const KEY_STACK: u8 = 99;

/// One stack of equal keys: the dungeon theme it opens and its affixes (bit `n` is row `n` of
/// `keys.json`). `count` 0 is an empty slot.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct KeySlot {
    pub theme: u8,
    pub affixes: u16,
    pub count: u8,
}

/// The account-bound keys of a character.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct KeyRing {
    pub slots: [KeySlot; KEY_SLOTS],
}

impl KeyRing {
    pub const EMPTY: Self = Self {
        slots: [KeySlot {
            theme: 0,
            affixes: 0,
            count: 0,
        }; KEY_SLOTS],
    };

    /// Adds one key; the slot it went to, or `None` when the ring is full.
    pub fn add(&mut self, theme: u8, affixes: u16) -> Option<usize> {
        let same = |s: &KeySlot| {
            s.count > 0 && s.count < KEY_STACK && s.theme == theme && s.affixes == affixes
        };
        let i = self
            .slots
            .iter()
            .position(same)
            .or_else(|| self.slots.iter().position(|s| s.count == 0))?;
        let s = &mut self.slots[i];
        s.theme = theme;
        s.affixes = affixes;
        s.count += 1;
        Some(i)
    }

    /// The key stack in slot `i`, if it holds any.
    #[inline]
    pub fn get(&self, i: usize) -> Option<KeySlot> {
        self.slots.get(i).copied().filter(|s| s.count > 0)
    }

    /// Spends one key of slot `i`.
    pub fn spend(&mut self, i: usize) -> Option<KeySlot> {
        let key = self.get(i)?;
        self.slots[i].count -= 1;
        Some(key)
    }
}

/// World bosses a character remembers having looted.
pub const BOSS_CLAIMS: usize = MAX_WORLD_BOSSES;

/// The day (UTC, [`day_of`]) a world boss last paid out to a character (§14.4: once a day).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BossClaim {
    /// A `bosses.json` row, or [`NONE`].
    pub boss: u16,
    pub day: u32,
}

impl BossClaim {
    pub const EMPTY: Self = Self { boss: NONE, day: 0 };
}

/// Nemeses a character can have at once (`nemesis.json` `max_active` is at most this).
pub const NEMESES: usize = rb_sim_content::endgame::NEMESIS_MAX;

/// An elite that killed the character and now hunts it (mmo.md §14.10). Saved with the log.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Nemesis {
    /// A `monsters.json` row, or [`NONE`] for an empty slot.
    pub monster: u16,
    pub level: u8,
    /// `elite_affixes.json` rows, the first `affix_len` used.
    pub affixes: [u8; crate::zone::state::AFFIX_SLOTS],
    pub affix_len: u8,
    /// Name parts: `nemesis.first.<first>` and `nemesis.second.<second>`.
    pub first: u8,
    pub second: u8,
    /// The `zones.json` row it hunts in (where it made the kill).
    pub zone: u16,
    /// It gives up at this time (unix ms).
    pub until_ms: u64,
    /// How many times it killed the character.
    pub kills: u8,
}

impl Nemesis {
    pub const EMPTY: Self = Self {
        monster: NONE,
        level: 0,
        affixes: [0; crate::zone::state::AFFIX_SLOTS],
        affix_len: 0,
        first: 0,
        second: 0,
        zone: NONE,
        until_ms: 0,
        kills: 0,
    };

    pub const fn used(&self) -> bool {
        self.monster != NONE
    }
}

/// The ink drops a hero holds in an ink flood and the chests it opened (mmo.md §14.11).
/// Saved with the log, so a zone change or a relog during the flood keeps them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct InkPurse {
    /// The start minute of the flood they belong to, 0 none. Another flood's purse counts for
    /// nothing.
    pub run: u32,
    pub ink: u16,
    /// Bit `i`: chest `i` is opened.
    pub opened: u8,
}

impl InkPurse {
    pub const EMPTY: Self = Self {
        run: 0,
        ink: 0,
        opened: 0,
    };
}

/// Everything the quest engine keeps per character. The side runtime loads and saves it
/// (`ZoneWorld::set_quests`, `ZoneWorld::quests`); the sim never allocates for it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct QuestLog {
    pub slots: [QuestSlot; QUEST_SLOTS],
    pub done: QuestBits,
    /// Quests that failed (cleared when taken again).
    pub failed: QuestBits,
    pub repeats: [RepeatTimer; REPEAT_SLOTS],
    /// Character and account flags (world flags live in the zone).
    pub flags: FlagBits,
    pub titles: TitleBits,
    /// Torn pages found ([`PageBits`]).
    pub pages: PageBits,
    /// Character and account counters, and the period each was last written in.
    pub counters: [u16; MAX_COUNTERS],
    pub counter_period: [u32; MAX_COUNTERS],
    /// The avatar's academy house (a `HouseId`), or [`NONE`].
    pub house: u16,
    /// House reputation points; a level is [`REP_PER_LEVEL`] points.
    pub rep: i32,
    pub pk_points: i16,
    pub guild_rank: u8,
    pub realm: u16,
    pub world_tier: u8,
    /// The highest world tier the character ever unlocked (0: only tier I so far).
    pub tier_unlocked: u8,
    /// The level of the character's keystone (§14.3); 0 until it cleared a rift.
    pub keystone: u8,
    pub keys: KeyRing,
    pub boss_claims: [BossClaim; BOSS_CLAIMS],
    /// Bounties turned in (the board's rotation, §12.6).
    pub bounties_done: u32,
    /// Elites that killed the character and hunt it (§14.10).
    pub nemeses: [Nemesis; NEMESES],
    /// The ink of the flood it last fought in (§14.11).
    pub ink: InkPurse,
    /// A stable number per character (seeded puzzles, daily picks): the side runtime sets it.
    pub seed: u64,
    /// Bumped on every change the client or a save should see.
    pub version: u32,
}

/// Reputation points per house level (`rep_ge`, the `reputation` objective).
pub const REP_PER_LEVEL: i32 = 100;

impl Default for QuestLog {
    fn default() -> Self {
        Self::new()
    }
}

impl QuestLog {
    pub const fn new() -> Self {
        Self {
            slots: [QuestSlot::EMPTY; QUEST_SLOTS],
            done: QuestBits::new(),
            failed: QuestBits::new(),
            repeats: [RepeatTimer::EMPTY; REPEAT_SLOTS],
            flags: FlagBits::new(),
            titles: TitleBits::new(),
            pages: PageBits::new(),
            counters: [0; MAX_COUNTERS],
            counter_period: [0; MAX_COUNTERS],
            house: NONE,
            rep: 0,
            pk_points: 0,
            guild_rank: 0,
            realm: 0,
            world_tier: 0,
            tier_unlocked: 0,
            keystone: 0,
            keys: KeyRing::EMPTY,
            boss_claims: [BossClaim::EMPTY; BOSS_CLAIMS],
            bounties_done: 0,
            nemeses: [Nemesis::EMPTY; NEMESES],
            ink: InkPurse::EMPTY,
            seed: 0,
            version: 0,
        }
    }

    /// Whether `boss` already paid out on `day`.
    pub fn boss_claimed(&self, boss: u16, day: u32) -> bool {
        self.boss_claims
            .iter()
            .any(|c| c.boss == boss && c.day == day)
    }

    /// Records the payout of `boss` on `day`. A full table gives up its oldest entry.
    pub fn claim_boss(&mut self, boss: u16, day: u32) {
        let at = self
            .boss_claims
            .iter()
            .position(|c| c.boss == boss)
            .or_else(|| self.boss_claims.iter().position(|c| c.boss == NONE))
            .or_else(|| (0..BOSS_CLAIMS).min_by_key(|&i| self.boss_claims[i].day));
        if let Some(i) = at {
            self.boss_claims[i] = BossClaim { boss, day };
        }
    }

    /// The slot holding `quest`.
    #[inline]
    pub fn slot_of(&self, quest: u16) -> Option<usize> {
        self.slots.iter().position(|s| s.quest == quest)
    }

    #[inline]
    pub fn free_slot(&self) -> Option<usize> {
        self.slots.iter().position(QuestSlot::is_free)
    }

    /// The repeat timer of `quest`.
    #[inline]
    pub fn repeat(&self, quest: u16) -> Option<&RepeatTimer> {
        self.repeats.iter().find(|r| r.quest == quest)
    }

    /// Records a repeatable's turn-in: may be taken again at `available_ms`. A full table gives
    /// the entry that frees soonest.
    pub fn set_repeat(&mut self, quest: u16, available_ms: u64) {
        if let Some(r) = self.repeats.iter_mut().find(|r| r.quest == quest) {
            r.available_ms = available_ms;
            r.completions = r.completions.saturating_add(1);
            return;
        }
        let mut pick = 0;
        for (i, r) in self.repeats.iter().enumerate() {
            if r.quest == NONE {
                pick = i;
                break;
            }
            if r.available_ms < self.repeats[pick].available_ms {
                pick = i;
            }
        }
        self.repeats[pick] = RepeatTimer {
            quest,
            available_ms,
            completions: 1,
        };
    }

    /// The value of a character counter in the period of `now`.
    #[inline]
    pub fn counter(&self, i: usize, reset: CounterReset, now: u64) -> u16 {
        if i >= MAX_COUNTERS || self.counter_period[i] != period_of(reset, now) {
            0
        } else {
            self.counters[i]
        }
    }

    /// Adds `n` to a character counter, clamped to `0..=max`.
    pub fn counter_add(&mut self, i: usize, n: i16, reset: CounterReset, max: u16, now: u64) {
        if i >= MAX_COUNTERS {
            return;
        }
        let v = i32::from(self.counter(i, reset, now)) + i32::from(n);
        self.counters[i] = v.clamp(0, i32::from(max)) as u16;
        self.counter_period[i] = period_of(reset, now);
    }

    /// The house level (`rep_ge`).
    #[inline]
    pub fn rep_level(&self) -> u8 {
        (self.rep.max(0) / REP_PER_LEVEL).min(255) as u8
    }
}
