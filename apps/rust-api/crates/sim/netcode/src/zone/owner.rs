//! `OwnerState` (S→C, `docs/specs/mmo.md` §9.1): the private state of the client's own avatar,
//! in sections, each sent only when it changed. `tag · tick u32 · sections u8 · sections…`.
//!
//! Cooldowns and statuses are sent as the tick they end on, so they change only when something
//! happens, not every tick. The quest log (P15) sends only the slots that changed. `PVP` (P30)
//! is the avatar's PK state (§15), with its timers as end ticks too. `ENDGAME` (P25) is the world
//! tier, the keystone, the rift of the instance, the avatar's nemeses and the ink flood here with
//! its chests and the avatar's ink (§14, §14.10, §14.11). `PETS` is the tamer's companions
//! (`docs/content/variety.md`). `PURSUIT` is the walk toward the target (move to attack): the
//! target's wire id and the distance the walk stops at, which the own-avatar prediction replays
//! (§9.3). It also carries the tally (§15.14): what the avatar wrote on its foes, and what others wrote
//! on it; and the running cast, the share and the last tick of which the prediction replays; and the
//! resource switches ([`switches`]). Inventory comes with its phase.

use rb_sim_content::events::INK_CHESTS_MAX;
use rb_sim_world::zone::ZoneWorld;
use rb_sim_world::zone::systems::endgame;
use rb_sim_world::zone::systems::flood;
use rb_sim_world::zone::systems::golden_hour;
use rb_sim_world::zone::systems::movement;
use rb_sim_world::zone::systems::nemesis;
use rb_sim_world::zone::systems::pets::PET_SLOTS;
use rb_sim_world::zone::systems::pvp::{DuelPhase, PEACE_IDLE_S, PkMode};
use rb_sim_world::zone::systems::quests::{NEMESES, QUEST_SLOTS};
use rb_sim_world::zone::systems::rift::{self, RiftPhase};
use rb_sim_world::zone::systems::run_cast::RunCast;
use rb_sim_world::zone::systems::skills::whole_ticks;
use rb_sim_world::zone::systems::tally::{Debtor, Entry, FADING_S, TALLY_SLOTS};

use crate::error::{DecodeError, EncodeError};
use crate::msg::MsgTag;
use crate::zone::entity::{monster_wire, pet_wire};
use crate::zone::{OWNER_STATE_MAX, avatar_wire};

mod openings;
mod switches;
pub use openings::OwnerOpenings;
pub use switches::OwnerSwitches;

pub mod owner_sections {
    pub const VITALS: u8 = 1 << 0;
    pub const BAR: u8 = 1 << 1;
    pub const STATUSES: u8 = 1 << 2;
    /// Quest slots (only those in `OwnerState::quest_send`).
    pub const QUESTS: u8 = 1 << 3;
    /// PK mode, points, switch timers and the duel.
    pub const PVP: u8 = 1 << 4;
    /// World tiers, the keystone and the rift of the instance.
    pub const ENDGAME: u8 = 1 << 5;
    /// Tamer companions: the order, the slots and each roster entry.
    pub const PETS: u8 = 1 << 6;
    /// The pursuit walk: its target and stop distance; then the tally and the running cast.
    pub const PURSUIT: u8 = 1 << 7;
    /// Every bit: a ninth section needs a wider mask.
    pub const ALL: u8 = VITALS | BAR | STATUSES | QUESTS | PVP | ENDGAME | PETS | PURSUIT;
}

pub const BAR_SLOTS: usize = 6;
pub const OWNER_STATUSES: usize = 8;
const HEADER: usize = 6;
const VITALS_BYTES: usize = 50;
const BAR_BYTES: usize = BAR_SLOTS * 6;
const STATUS_BYTES: usize = 7;
/// `slot u8 · quest u16 · stage u8 · state u8 · done u8 · counters 4 × u16`.
const QUEST_BYTES: usize = 14;
/// `OwnerQuest.quest` of a free slot.
pub const NO_QUEST: u16 = 0xFFFF;
/// `OwnerBar.skill` of an empty bar slot.
pub const NO_SKILL: u16 = 0xFFFF;
/// `mode u8 · pending u8 · points i16 · channel, cooldown, quiet u32 · duel u16 · phase u8 ·
/// duel end u32`.
const PVP_BYTES: usize = 23;
/// `OwnerPvp.pending` when no switch is on its channel.
pub const NO_MODE: u8 = 0xFF;
/// `OwnerPvp.duel_with` outside a duel.
pub const NO_DUEL: u16 = 0xFFFF;
/// `world_tier u8 · tier_open u8 · keystone u8 · rift level, state, percent u8 · rift end u32 ·
/// 3 × nemesis (monster u16 · level u8 · first u8 · second u8 · wire id u16)`, then the flood:
/// `end u32 · ink u16 · opened u8 · chests u8 · 6 × (x i16 · z i16)`.
const ENDGAME_BYTES: usize = 10 + NEMESES * 7 + 8 + INK_CHESTS_MAX * 4;
/// `OwnerNemesis.monster` of an empty entry.
pub const NO_NEMESIS: u16 = 0xFFFF;
/// `OwnerNemesis.id` while the nemesis is not in the world.
pub const NEMESIS_AWAY: u16 = 0xFFFF;
/// `OwnerEndgame.rift_level` outside a rift.
pub const NO_RIFT: u8 = 0xFF;
/// `order u8 · slots u8 · formation u8 · 3 × (wire id u16 · pet u16 · hp u8 · bond u8 · ready tick
/// u32)`, then the story companion: `flags, role, picks, free, hp, weapon %, relic % (u8 each) ·
/// ready u32`.
const PETS_BYTES: usize = 3 + PET_SLOTS * 10 + 11;
/// `OwnerCompanion.flags`.
pub mod companion_flags {
    /// The avatar has a story companion.
    pub const UNLOCKED: u8 = 1 << 0;
    /// It keeps out of it: a party, a duel or an arena.
    pub const STEPPED_BACK: u8 = 1 << 1;
}
/// `OwnerPet.id` of a companion not in the world, `OwnerPet.pet` of an empty entry.
pub const NO_PET: u16 = 0xFFFF;
/// `target u16 · stop f32`, then the tally: `counts u8` (bits 0–2 the avatar's own entries, 3 that
/// the openings follow, 4–7 the entries on it) and that many entries.
const PURSUIT_BYTES: usize = 7;
/// `wire id | kinds << 13 (u16) · count | fading << 7 (u8)`.
const TALLY_BYTES: usize = 3;
/// The running cast after the tally: `percent u8`, and unless that is 0 `ticks left u8`. Bit 7 of
/// the first says the switches block follows ([`switches`]).
const fn run_bytes(r: RunCast, tick: u32) -> usize {
    if run_left(r, tick) == 0 { 1 } else { 2 }
}
/// The ticks after `tick` the cast still slows.
const fn run_left(r: RunCast, tick: u32) -> u32 {
    if r.percent == 0 {
        0
    } else {
        r.end.saturating_sub(tick)
    }
}
/// Entries of other avatars on the own one, the highest of them.
pub const TALLIES_ON: usize = 4;
const _: () = assert!(
    crate::zone::ZONE_MAX_IDS as u32 <= 1 << 13,
    "a wire id no longer leaves room for the kinds"
);
/// `OwnerPursuit.target` when the avatar does not walk to a target.
pub const NO_PURSUIT: u16 = 0xFFFF;

/// The pursuit walk (move to attack): the server walks the avatar toward `target` until it is
/// within `stop`, with [`movement::pursuit_input`]. The prediction runs the same walk.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OwnerPursuit {
    /// The target monster's wire id, or [`NO_PURSUIT`].
    pub target: u16,
    /// The distance the walk stops at (exact, it decides the tick the walk ends on).
    pub stop: f32,
}

/// One entry of the tally (§15.14).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OwnerTally {
    /// The foe's wire id, or the writer's of an entry on the own avatar.
    pub id: u16,
    /// The kind bits.
    pub kinds: u8,
    pub count: u8,
    /// It lapses within `FADING_S` unless it is kept.
    pub fading: bool,
}

impl OwnerTally {
    fn of(id: u16, e: &Entry, tick: u64, fading: u64) -> Self {
        Self {
            id,
            kinds: e.kinds,
            count: e.count,
            fading: e.until.saturating_sub(tick) <= fading,
        }
    }
}

/// The tally as the own client sees it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OwnerTallies {
    pub mine: [OwnerTally; TALLY_SLOTS],
    pub mine_len: u8,
    pub on_me: [OwnerTally; TALLIES_ON],
    pub on_me_len: u8,
}

impl OwnerTallies {
    fn fill(w: &ZoneWorld, slot: u16) -> Self {
        let tick = w.tick_count();
        let fading = u64::from(whole_ticks(FADING_S, w.dt()));
        let mut s = Self::default();
        for (o, e) in s.mine.iter_mut().zip(w.tally(slot)) {
            let id = match e.who {
                Debtor::Monster(m) => monster_wire(m.slot),
                Debtor::Avatar(b) => avatar_wire(b),
            };
            *o = OwnerTally::of(id, e, tick, fading);
            s.mine_len += 1;
        }
        for (a, e) in w.tally_on(slot) {
            let new = OwnerTally::of(avatar_wire(a), e, tick, fading);
            let n = usize::from(s.on_me_len);
            if n < TALLIES_ON {
                s.on_me[n] = new;
                s.on_me_len += 1;
            } else if let Some(least) = s.on_me.iter_mut().min_by_key(|o| o.count)
                && least.count < new.count
            {
                *least = new;
            }
        }
        s
    }

    pub fn mine(&self) -> &[OwnerTally] {
        &self.mine[..usize::from(self.mine_len)]
    }

    pub fn on_me(&self) -> &[OwnerTally] {
        &self.on_me[..usize::from(self.on_me_len)]
    }

    fn len(&self) -> usize {
        usize::from(self.mine_len) + usize::from(self.on_me_len)
    }

    /// `more`: [`openings::FOLLOWS`] or nothing.
    fn write(&self, c: &mut Cursor<'_>, more: u8) {
        c.u8(self.mine_len | more | self.on_me_len << 4);
        for e in self.mine().iter().chain(self.on_me()) {
            c.u16(e.id | u16::from(e.kinds) << 13);
            c.u8(e.count | u8::from(e.fading) << 7);
        }
    }

    /// The tally, and whether the openings follow it.
    fn read(r: &mut Reader<'_>) -> Result<(Self, bool), DecodeError> {
        let counts = r.u8()?;
        let mut s = Self {
            mine_len: counts & 7,
            on_me_len: counts >> 4,
            ..Self::default()
        };
        if usize::from(s.mine_len) > TALLY_SLOTS || usize::from(s.on_me_len) > TALLIES_ON {
            return Err(DecodeError::BadValue);
        }
        let (mine, on_me) = (usize::from(s.mine_len), usize::from(s.on_me_len));
        for e in s.mine[..mine].iter_mut().chain(&mut s.on_me[..on_me]) {
            let (id, count) = (r.u16()?, r.u8()?);
            *e = OwnerTally {
                id: id & 0x1FFF,
                kinds: (id >> 13) as u8,
                count: count & 0x7F,
                fading: count & 0x80 != 0,
            };
        }
        Ok((s, counts & openings::FOLLOWS != 0))
    }
}

impl Default for OwnerPursuit {
    fn default() -> Self {
        Self {
            target: NO_PURSUIT,
            stop: 0.0,
        }
    }
}

impl OwnerPursuit {
    fn fill(w: &ZoneWorld, slot: u16) -> Self {
        match movement::pursuit(w, usize::from(slot)) {
            Some((m, stop)) => Self {
                target: monster_wire(m),
                stop,
            },
            None => movement::pursuit_avatar(w, usize::from(slot)).map_or_else(
                Self::default,
                |(b, stop)| Self {
                    target: avatar_wire(b),
                    stop,
                },
            ),
        }
    }

    /// The target's wire id and the stop distance, while the avatar pursues.
    pub fn active(&self) -> Option<(u16, f32)> {
        (self.target != NO_PURSUIT).then_some((self.target, self.stop))
    }
}

/// The tick a cooldown with `left` ticks to go ends on; 0 when it is ready. A ready skill sent as
/// "ready on this tick" would change every tick and resend the bar and the vitals every tick
/// (T2: 92 B a client a tick); 0 is in the past for every client (`ready > now` is the test).
const fn ready_tick(tick: u32, left: u32) -> u32 {
    if left == 0 {
        0
    } else {
        tick.wrapping_add(left)
    }
}

/// One roster entry of the own companions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnerPet {
    /// Its wire id while it is out, or [`NO_PET`].
    pub id: u16,
    /// The `pets.json` row, or [`NO_PET`] for an empty entry.
    pub pet: u16,
    /// Life × 255 (0: fallen).
    pub hp: u8,
    pub bond: u8,
    /// The tick a fallen companion comes back on, 0 while it is out.
    pub ready: u32,
}

impl Default for OwnerPet {
    fn default() -> Self {
        Self {
            id: NO_PET,
            pet: NO_PET,
            hp: 0,
            bond: 0,
            ready: 0,
        }
    }
}

/// The own story companion (mmo.md §13.10); all zero without one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OwnerCompanion {
    /// [`companion_flags`].
    pub flags: u8,
    pub role: u8,
    /// The role's taken tree nodes, and the points left to spend.
    pub picks: u8,
    pub free: u8,
    /// Life × 255 (0: down).
    pub hp: u8,
    /// The weapon's and the relic's bonus in percent.
    pub weapon: u8,
    pub relic: u8,
    /// The tick a fallen one gets up on, 0 while it is not down.
    pub ready: u32,
}

impl OwnerCompanion {
    fn fill(w: &ZoneWorld, slot: u16, tick: u32) -> Self {
        let Some(v) = w.companion_view(slot) else {
            return Self::default();
        };
        let percent = |x: f32| (x * 100.0).round().clamp(0.0, 255.0) as u8;
        let mut flags = companion_flags::UNLOCKED;
        if v.stepped_back {
            flags |= companion_flags::STEPPED_BACK;
        }
        Self {
            flags,
            role: v.role,
            picks: v.picks,
            free: v.free,
            hp: if v.hp > 0.0 {
                (v.hp.min(1.0) * 255.0).round().max(1.0) as u8
            } else {
                0
            },
            weapon: percent(v.bonus[0]),
            relic: percent(v.bonus[1]),
            ready: ready_tick(tick, v.down),
        }
    }
}

/// What `OwnerPets.order` says above the order.
pub mod pet_bits {
    use rb_sim_world::zone::ZoneWorld;

    /// The roster shares one life bar.
    pub const SHARED: u8 = 1 << 4;
    /// The roster is one great beast.
    pub const GREAT: u8 = 1 << 5;
    /// Nothing may be drawn: the pack is down, or the beast fell in its owner's place. The
    /// entries' `ready` say for how long.
    pub const GONE: u8 = 1 << 6;

    /// The stance in bits 2-3 and the bits above.
    pub(super) fn of(w: &ZoneWorld, slot: u16) -> u8 {
        let (stance, gone) = w
            .pet_squad(slot)
            .map_or((0, false), |s| (s.stance as u8, s.gone > 0));
        let mut bits = stance << 2;
        for (on, bit) in [
            (w.pet_shares_life(slot), SHARED),
            (w.pet_keeps_beast(slot), GREAT),
            (gone, GONE),
        ] {
            if on {
                bits |= bit;
            }
        }
        bits
    }
}

/// The own companions (`pets`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OwnerPets {
    /// `PetOrder` as a number in bits 0-1, the pack's `Stance` in bits 2-3, then
    /// [`pet_bits`].
    pub order: u8,
    /// Entries the build opens (0 for a class without companions).
    pub slots: u8,
    /// Active soldier formation (`Formation` as a number: 0 none, 1 wall, 2 volley).
    pub formation: u8,
    pub entries: [OwnerPet; PET_SLOTS],
    pub companion: OwnerCompanion,
}

impl OwnerPets {
    fn fill(w: &ZoneWorld, slot: u16, tick: u32) -> Self {
        let Some(o) = w.pet_owner(slot) else {
            return Self::default();
        };
        let mut s = Self {
            order: o.order as u8 | pet_bits::of(w, slot),
            slots: w.pet_slots(slot) as u8,
            formation: o.formation as u8,
            companion: OwnerCompanion::fill(w, slot, tick),
            ..Self::default()
        };
        for (i, (out, e)) in s.entries.iter_mut().zip(o.roster.iter()).enumerate() {
            let Some(kind) = e.kind else {
                continue;
            };
            let p = usize::from(slot) * PET_SLOTS + i;
            let bond = o.bonds.get(kind.index()).map_or(1, |b| b.level);
            *out = match w.pets().get(p).filter(|x| x.live()) {
                Some(x) => OwnerPet {
                    id: pet_wire(p as u16),
                    pet: kind.0,
                    hp: ((x.hp / x.max_hp.max(1.0)).clamp(0.0, 1.0) * 255.0)
                        .round()
                        .max(1.0) as u8,
                    bond,
                    ready: 0,
                },
                None if e.town > 0 => OwnerPet {
                    id: NO_PET,
                    pet: kind.0,
                    hp: (e.restore_hp.clamp(0.01, 1.0) * 255.0).round().max(1.0) as u8,
                    bond,
                    ready: tick + e.town,
                },
                None => OwnerPet {
                    id: NO_PET,
                    pet: kind.0,
                    hp: 0,
                    bond,
                    ready: tick + e.respawn,
                },
            };
        }
        s
    }
}

/// `OwnerEndgame.rift_state`.
pub mod rift_state {
    /// Not a rift instance.
    pub const NONE: u8 = 0;
    /// The halls are not full yet.
    pub const WAITING: u8 = 1;
    /// The clock runs and kills fill the bar.
    pub const RUNNING: u8 = 2;
    /// The guardian is in.
    pub const GUARDIAN: u8 = 3;
    /// Cleared within the time limit.
    pub const CLEARED: u8 = 4;
    /// Cleared after the time limit.
    pub const LATE: u8 = 5;
    /// Or'd onto the state: the instance is the weekly rift (#198), whose `rift_level` is the
    /// week's fixed level, not a keystone.
    pub const WEEKLY: u8 = 0x40;
}

/// The avatar's endgame state (§14).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnerEndgame {
    /// The instance's world tier, 1..=4.
    pub world_tier: u8,
    /// The highest world tier the avatar may pick.
    pub tier_open: u8,
    /// The level of its keystone, 0 without one.
    pub keystone: u8,
    /// The keystone level of this rift instance (0 a normal rift), or [`NO_RIFT`].
    pub rift_level: u8,
    /// A [`rift_state`], with [`rift_state::WEEKLY`] in a weekly rift.
    pub rift_state: u8,
    /// The rift's progress bar, 0..=100.
    pub rift_percent: u8,
    /// The tick the time limit ends; once cleared, the tick the rift closes; 0 while it waits.
    pub rift_end: u32,
    /// The avatar's nemeses (§14.10), only ever sent to their owner.
    pub nemeses: [OwnerNemesis; NEMESES],
    /// The ink flood of this zone as the avatar sees it (§14.11).
    pub flood: OwnerFlood,
    /// The tick golden hour ends, 0 outside golden hour (§14.12).
    pub golden_hour_end: u32,
}

/// The ink flood here, with the avatar's own ink.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OwnerFlood {
    /// The tick the flood ends, 0 without one.
    pub end: u32,
    pub ink: u16,
    /// Bit `i`: the avatar opened chest `i`.
    pub opened: u8,
    /// How many of `at` are chests.
    pub chests: u8,
    /// Where the chests stand, in half metres.
    pub at: [(i16, i16); INK_CHESTS_MAX],
}

impl OwnerFlood {
    fn fill(w: &ZoneWorld, slot: u16) -> Self {
        let Some((state, run)) = flood::status(w).and_then(|s| Some((s, s.run()?))) else {
            return Self::default();
        };
        let (ink, opened) = flood::purse(w, usize::from(slot));
        let mut f = Self {
            end: u32::try_from(run.end_tick).unwrap_or(u32::MAX).max(1),
            ink,
            opened,
            chests: state.chests().len() as u8,
            ..Self::default()
        };
        for (out, &(x, z)) in f.at.iter_mut().zip(state.chests()) {
            *out = ((x * 2.0) as i16, (z * 2.0) as i16);
        }
        f
    }
}

/// One of the avatar's nemeses (§14.10).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnerNemesis {
    /// The monster row, or [`NO_NEMESIS`] for an empty entry.
    pub monster: u16,
    pub level: u8,
    /// The name parts: `nemesis.first.<first>` and `nemesis.second.<second>`.
    pub first: u8,
    pub second: u8,
    /// Its wire id while it hunts the avatar, or [`NEMESIS_AWAY`].
    pub id: u16,
}

impl Default for OwnerNemesis {
    fn default() -> Self {
        Self {
            monster: NO_NEMESIS,
            level: 0,
            first: 0,
            second: 0,
            id: NEMESIS_AWAY,
        }
    }
}

impl Default for OwnerEndgame {
    fn default() -> Self {
        Self {
            world_tier: 1,
            tier_open: 1,
            keystone: 0,
            rift_level: NO_RIFT,
            rift_state: rift_state::NONE,
            rift_percent: 0,
            rift_end: 0,
            nemeses: [OwnerNemesis::default(); NEMESES],
            flood: OwnerFlood::default(),
            golden_hour_end: 0,
        }
    }
}

impl OwnerEndgame {
    fn fill(w: &ZoneWorld, slot: u16) -> Self {
        let mut e = Self {
            world_tier: w.config().world_tier,
            tier_open: endgame::tier_open(w, slot),
            flood: OwnerFlood::fill(w, slot),
            golden_hour_end: golden_hour::status(w)
                .map_or(0, |r| u32::try_from(r.end_tick).unwrap_or(u32::MAX).max(1)),
            keystone: w.quests(slot).map_or(0, |log| log.keystone),
            ..Self::default()
        };
        if let Some(log) = w.quests(slot) {
            for (i, (out, n)) in e.nemeses.iter_mut().zip(&log.nemeses).enumerate() {
                if n.used() {
                    *out = OwnerNemesis {
                        monster: n.monster,
                        level: n.level,
                        first: n.first,
                        second: n.second,
                        id: nemesis::hunter(w, usize::from(slot), i)
                            .map_or(NEMESIS_AWAY, |r| monster_wire(r.slot)),
                    };
                }
            }
        }
        if let Some(r) = rift::status(w) {
            e.rift_level = r.level;
            e.rift_state = match r.phase {
                RiftPhase::Waiting => rift_state::WAITING,
                RiftPhase::Running => rift_state::RUNNING,
                RiftPhase::Guardian => rift_state::GUARDIAN,
                RiftPhase::Cleared if r.in_time => rift_state::CLEARED,
                RiftPhase::Cleared => rift_state::LATE,
            };
            if r.week != 0 {
                e.rift_state |= rift_state::WEEKLY;
            }
            e.rift_percent = r.percent;
            e.rift_end = u32::try_from(r.end_tick).unwrap_or(u32::MAX);
        }
        e
    }
}

/// The avatar's own PK state (§15). Every `*_end` is the tick a timer ends on, 0 when it is
/// not running.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnerPvp {
    /// `PkMode` as a number.
    pub mode: u8,
    /// The mode the Peace channel leads to, or [`NO_MODE`].
    pub pending: u8,
    pub points: i16,
    pub channel_end: u32,
    /// The cooldown between combat modes.
    pub cooldown_end: u32,
    /// Until then Peace is refused (aggressor flag, or a recent PvP action).
    pub quiet_end: u32,
    /// The wire id of the other duellist (or the invited avatar), or [`NO_DUEL`].
    pub duel_with: u16,
    /// 0 none, 1 invited them, 2 countdown, 3 fight.
    pub duel_phase: u8,
    /// End of the invite or the countdown.
    pub duel_end: u32,
}

impl Default for OwnerPvp {
    fn default() -> Self {
        Self {
            mode: 0,
            pending: NO_MODE,
            points: 0,
            channel_end: 0,
            cooldown_end: 0,
            quiet_end: 0,
            duel_with: NO_DUEL,
            duel_phase: 0,
            duel_end: 0,
        }
    }
}

impl OwnerPvp {
    fn fill(w: &ZoneWorld, slot: u16, tick: u32, dt: f32) -> Self {
        let Some(s) = w.pvp(slot) else {
            return Self::default();
        };
        // A timer loses exactly `dt` a tick, so the nearest whole tick is stable (rounding up
        // would flicker on the float error and resend the section).
        let end = |left: f32| {
            let ticks = if dt > 0.0 {
                (left.max(0.0) / dt + 0.5) as u32
            } else {
                0
            };
            if ticks == 0 { 0 } else { tick + ticks }
        };
        let quiet = if s.mode == PkMode::Peace {
            0.0
        } else {
            s.aggressor.max(PEACE_IDLE_S - s.idle)
        };
        let duel_phase = match s.duel.phase {
            DuelPhase::None => 0,
            DuelPhase::Invited => 1,
            DuelPhase::Countdown => 2,
            DuelPhase::Fight => 3,
        };
        Self {
            mode: s.mode as u8,
            pending: s.pending.map_or(NO_MODE, |m| m as u8),
            points: w.pk_points(slot),
            channel_end: if s.pending.is_some() {
                end(s.channel)
            } else {
                0
            },
            cooldown_end: end(s.cooldown),
            quiet_end: end(quiet),
            duel_with: if duel_phase == 0 {
                NO_DUEL
            } else {
                avatar_wire(s.duel.with)
            },
            duel_phase,
            duel_end: if duel_phase == 1 || duel_phase == 2 {
                end(s.duel.t)
            } else {
                0
            },
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OwnerStatus {
    pub status: u16,
    pub end_tick: u32,
    pub stacks: u8,
}

/// One quest slot of the journal (§12.3): the server's progress, never the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnerQuest {
    /// The quest id, or [`NO_QUEST`].
    pub quest: u16,
    pub stage: u8,
    /// 0 active, 1 ready to hand in.
    pub state: u8,
    /// Bit `i`: objective `i` is done.
    pub done: u8,
    pub counters: [u16; 4],
}

impl Default for OwnerQuest {
    fn default() -> Self {
        Self {
            quest: NO_QUEST,
            stage: 0,
            state: 0,
            done: 0,
            counters: [0; 4],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OwnerState {
    pub tick: u32,
    pub hp: f32,
    pub max_hp: f32,
    pub resource: f32,
    pub max_resource: f32,
    pub barrier: f32,
    pub gold: u32,
    pub xp: u32,
    pub level: u8,
    pub potions: u16,
    pub potion_tier: u8,
    pub evade_ready_tick: u32,
    pub tonic_ready_tick: u32,
    pub stat_points: u16,
    /// Walk speed (world units per second, before slows): the prediction's `AvatarMove.speed`.
    pub move_speed: f32,
    pub radius: f32,
    /// `(skill id or NO_SKILL, ready tick)` per bar slot.
    pub bar: [(u16, u32); BAR_SLOTS],
    pub statuses: [OwnerStatus; OWNER_STATUSES],
    pub status_len: u8,
    pub quests: [OwnerQuest; QUEST_SLOTS],
    /// Bit `i`: the `QUESTS` section carries slot `i`. `fill` sets every used slot (a full
    /// send); [`OwnerState::diff_quests`] narrows it to the slots that changed.
    pub quest_send: u32,
    pub pvp: OwnerPvp,
    pub endgame: OwnerEndgame,
    pub pets: OwnerPets,
    pub pursuit: OwnerPursuit,
    pub tallies: OwnerTallies,
    pub run: RunCast,
    pub openings: OwnerOpenings,
    pub switches: OwnerSwitches,
}

impl Default for OwnerState {
    fn default() -> Self {
        Self {
            tick: 0,
            hp: 0.0,
            max_hp: 0.0,
            resource: 0.0,
            max_resource: 0.0,
            barrier: 0.0,
            gold: 0,
            xp: 0,
            level: 0,
            potions: 0,
            potion_tier: 0,
            evade_ready_tick: 0,
            tonic_ready_tick: 0,
            stat_points: 0,
            move_speed: 0.0,
            radius: 0.0,
            bar: [(NO_SKILL, 0); BAR_SLOTS],
            statuses: [OwnerStatus::default(); OWNER_STATUSES],
            status_len: 0,
            quests: [OwnerQuest::default(); QUEST_SLOTS],
            quest_send: 0,
            pvp: OwnerPvp::default(),
            endgame: OwnerEndgame::default(),
            pets: OwnerPets::default(),
            pursuit: OwnerPursuit::default(),
            tallies: OwnerTallies::default(),
            run: RunCast::default(),
            openings: OwnerOpenings::default(),
            switches: OwnerSwitches::default(),
        }
    }
}

impl OwnerState {
    /// The state of avatar `slot` after the world's tick. False when the slot is empty.
    pub fn fill(&mut self, w: &ZoneWorld, slot: u16) -> bool {
        let s = slot as usize;
        let av = w.avatars();
        if !av.used.get(s).copied().unwrap_or(false) {
            return false;
        }
        let tick = w.tick_count() as u32;
        let dt = w.dt();
        let life = &av.life[s];
        let sheet = &av.sheet[s];
        let motion = w.avatar_motion(slot);
        self.tick = tick;
        self.hp = life.hp;
        self.max_hp = life.max_hp;
        self.resource = life.resource;
        self.max_resource = w.effective_max_resource(slot);
        self.barrier = life.barrier;
        self.gold = w.goods(slot).map_or(0, |g| g.gold);
        self.xp = av.progress[s].xp;
        self.level = sheet.level;
        self.potions = w.potions(slot);
        self.potion_tier = w.potion_tier(slot);
        self.evade_ready_tick = ready_tick(tick, u32::from(motion.evade_cd));
        self.tonic_ready_tick = ready_tick(tick, u32::from(motion.tonic_cd));
        self.stat_points = sheet.stat_points;
        self.move_speed = av.mv[s].speed;
        self.radius = av.mv[s].radius;
        for (b, skill) in self.bar.iter_mut().zip(sheet.bar.iter()) {
            *b = match skill {
                Some(id) => (
                    id.0,
                    ready_tick(tick, u32::from(w.cooldown_ticks(slot, *id))),
                ),
                None => (NO_SKILL, 0),
            };
        }
        let list = av.statuses[s].as_slice();
        let n = list.len().min(OWNER_STATUSES);
        for (o, st) in self.statuses.iter_mut().zip(list.iter().take(n)) {
            let left = if dt > 0.0 {
                (st.left / dt).ceil().max(0.0) as u32
            } else {
                0
            };
            *o = OwnerStatus {
                status: st.id.0,
                end_tick: tick + left,
                stacks: st.stacks,
            };
        }
        for o in self.statuses.iter_mut().skip(n) {
            *o = OwnerStatus::default();
        }
        self.status_len = n as u8;
        self.pvp = OwnerPvp::fill(w, slot, tick, dt);
        self.endgame = OwnerEndgame::fill(w, slot);
        self.pets = OwnerPets::fill(w, slot, tick);
        self.pursuit = OwnerPursuit::fill(w, slot);
        self.tallies = OwnerTallies::fill(w, slot);
        self.run = w.run_cast(slot);
        self.openings = OwnerOpenings::fill(w, slot);
        self.switches = OwnerSwitches::fill(w, slot, tick);
        self.quest_send = 0;
        if let Some(log) = w.quests(slot) {
            for (i, (q, sl)) in self.quests.iter_mut().zip(log.slots.iter()).enumerate() {
                *q = if sl.is_free() {
                    OwnerQuest::default()
                } else {
                    OwnerQuest {
                        quest: sl.quest,
                        stage: sl.stage,
                        state: sl.state as u8,
                        done: sl.done,
                        counters: sl.counters,
                    }
                };
                if !sl.is_free() {
                    self.quest_send |= 1 << i;
                }
            }
        }
        true
    }

    /// Sends only the quest slots that differ from `old` (a free slot is sent to clear it).
    pub fn diff_quests(&mut self, old: &OwnerState) {
        let mut m = 0u32;
        for (i, (a, b)) in self.quests.iter().zip(old.quests.iter()).enumerate() {
            if a != b {
                m |= 1 << i;
            }
        }
        self.quest_send = m;
    }

    /// The sections of `self` that differ from `old`.
    pub fn changed(&self, old: &OwnerState) -> u8 {
        let mut m = 0;
        let vitals = |s: &OwnerState| {
            (
                s.hp.to_bits(),
                s.max_hp.to_bits(),
                s.resource.to_bits(),
                s.max_resource.to_bits(),
                s.barrier.to_bits(),
                s.gold,
                s.xp,
                s.level,
                s.potions,
                s.potion_tier,
                (s.evade_ready_tick, s.tonic_ready_tick, s.stat_points),
                (s.move_speed.to_bits(), s.radius.to_bits()),
            )
        };
        if vitals(self) != vitals(old) {
            m |= owner_sections::VITALS;
        }
        if self.bar != old.bar {
            m |= owner_sections::BAR;
        }
        if self.status_len != old.status_len || self.statuses != old.statuses {
            m |= owner_sections::STATUSES;
        }
        if self.quests != old.quests {
            m |= owner_sections::QUESTS;
        }
        if self.pvp != old.pvp {
            m |= owner_sections::PVP;
        }
        if self.endgame != old.endgame {
            m |= owner_sections::ENDGAME;
        }
        if self.pets != old.pets {
            m |= owner_sections::PETS;
        }
        if (self.pursuit.target, self.pursuit.stop.to_bits())
            != (old.pursuit.target, old.pursuit.stop.to_bits())
            || self.tallies != old.tallies
            || self.openings != old.openings
            || self.run != old.run
            || self.switches != old.switches
        {
            m |= owner_sections::PURSUIT;
        }
        m
    }

    pub fn encode(&self, sections: u8, out: &mut [u8]) -> Result<usize, EncodeError> {
        let sections = sections & owner_sections::ALL;
        let mut need = HEADER;
        if sections & owner_sections::VITALS != 0 {
            need += VITALS_BYTES;
        }
        if sections & owner_sections::BAR != 0 {
            need += BAR_BYTES;
        }
        if sections & owner_sections::STATUSES != 0 {
            need += 1 + self.status_len as usize * STATUS_BYTES;
        }
        let quests = self.quest_send & ((1u32 << QUEST_SLOTS) - 1);
        if sections & owner_sections::QUESTS != 0 {
            need += 1 + quests.count_ones() as usize * QUEST_BYTES;
        }
        if sections & owner_sections::PVP != 0 {
            need += PVP_BYTES;
        }
        if sections & owner_sections::ENDGAME != 0 {
            need += ENDGAME_BYTES;
        }
        if sections & owner_sections::PETS != 0 {
            need += PETS_BYTES;
        }
        if sections & owner_sections::PURSUIT != 0 {
            need += PURSUIT_BYTES + self.tallies.len() * TALLY_BYTES + self.openings.bytes();
            need += run_bytes(self.run, self.tick) + self.switches.bytes();
        }
        if need > out.len() || need > OWNER_STATE_MAX {
            return Err(EncodeError::Overflow);
        }
        let mut c = Cursor { out, at: 0 };
        c.u8(MsgTag::OwnerState as u8);
        c.u32(self.tick);
        c.u8(sections);
        if sections & owner_sections::VITALS != 0 {
            for v in [
                self.hp,
                self.max_hp,
                self.resource,
                self.max_resource,
                self.barrier,
            ] {
                c.u32(v.to_bits());
            }
            c.u32(self.gold);
            c.u32(self.xp);
            c.u8(self.level);
            c.u16(self.potions);
            c.u8(self.potion_tier);
            c.u32(self.evade_ready_tick);
            c.u32(self.tonic_ready_tick);
            c.u16(self.stat_points);
            c.u32(self.move_speed.to_bits());
            c.u32(self.radius.to_bits());
        }
        if sections & owner_sections::BAR != 0 {
            for (skill, ready) in self.bar {
                c.u16(skill);
                c.u32(ready);
            }
        }
        if sections & owner_sections::STATUSES != 0 {
            c.u8(self.status_len);
            for s in &self.statuses[..self.status_len as usize] {
                c.u16(s.status);
                c.u32(s.end_tick);
                c.u8(s.stacks);
            }
        }
        if sections & owner_sections::QUESTS != 0 {
            c.u8(quests.count_ones() as u8);
            for (i, q) in self.quests.iter().enumerate() {
                if quests & (1 << i) == 0 {
                    continue;
                }
                c.u8(i as u8);
                c.u16(q.quest);
                c.u8(q.stage);
                c.u8(q.state);
                c.u8(q.done);
                for v in q.counters {
                    c.u16(v);
                }
            }
        }
        if sections & owner_sections::PVP != 0 {
            let p = &self.pvp;
            c.u8(p.mode);
            c.u8(p.pending);
            c.u16(p.points as u16);
            c.u32(p.channel_end);
            c.u32(p.cooldown_end);
            c.u32(p.quiet_end);
            c.u16(p.duel_with);
            c.u8(p.duel_phase);
            c.u32(p.duel_end);
        }
        if sections & owner_sections::ENDGAME != 0 {
            let e = &self.endgame;
            for v in [
                e.world_tier,
                e.tier_open,
                e.keystone,
                e.rift_level,
                e.rift_state,
                e.rift_percent,
            ] {
                c.u8(v);
            }
            c.u32(e.rift_end);
            for n in &e.nemeses {
                c.u16(n.monster);
                c.u8(n.level);
                c.u8(n.first);
                c.u8(n.second);
                c.u16(n.id);
            }
            let f = &e.flood;
            c.u32(f.end);
            c.u16(f.ink);
            c.u8(f.opened);
            c.u8(f.chests);
            for (x, z) in f.at {
                c.u16(x as u16);
                c.u16(z as u16);
            }
            c.u32(e.golden_hour_end);
        }
        if sections & owner_sections::PETS != 0 {
            let p = &self.pets;
            c.u8(p.order);
            c.u8(p.slots);
            c.u8(p.formation);
            for e in &p.entries {
                c.u16(e.id);
                c.u16(e.pet);
                c.u8(e.hp);
                c.u8(e.bond);
                c.u32(e.ready);
            }
            let x = &p.companion;
            for v in [x.flags, x.role, x.picks, x.free, x.hp, x.weapon, x.relic] {
                c.u8(v);
            }
            c.u32(x.ready);
        }
        if sections & owner_sections::PURSUIT != 0 {
            c.u16(self.pursuit.target);
            c.u32(self.pursuit.stop.to_bits());
            let more = if self.openings.any() {
                openings::FOLLOWS
            } else {
                0
            };
            self.tallies.write(&mut c, more);
            let left = run_left(self.run, self.tick).min(255) as u8;
            let share = if left == 0 { 0 } else { self.run.percent };
            c.u8(share
                | if self.switches.any() {
                    switches::FOLLOWS
                } else {
                    0
                });
            if left > 0 {
                c.u8(left);
            }
            self.switches.write(&mut c, self.tick);
            self.openings.write(&mut c);
        }
        Ok(c.at)
    }

    /// Applies the sections of `msg` to `self`. Returns the section mask.
    pub fn apply(&mut self, msg: &[u8]) -> Result<u8, DecodeError> {
        if msg.len() > OWNER_STATE_MAX {
            return Err(DecodeError::BadLength);
        }
        let mut r = Reader { msg, at: 0 };
        if r.u8()? != MsgTag::OwnerState as u8 {
            return Err(DecodeError::BadTag);
        }
        let tick = r.u32()?;
        // Every bit of the mask is a section (`owner_sections::ALL` is `0xFF`): a ninth section
        // needs a wider mask and a new `ZONE_PROTO_VERSION`.
        let sections = r.u8()?;
        // Decode into a copy: a bad message leaves `self` as it was.
        let mut s = *self;
        s.tick = tick;
        if sections & owner_sections::VITALS != 0 {
            s.hp = r.f32()?;
            s.max_hp = r.f32()?;
            s.resource = r.f32()?;
            s.max_resource = r.f32()?;
            s.barrier = r.f32()?;
            s.gold = r.u32()?;
            s.xp = r.u32()?;
            s.level = r.u8()?;
            s.potions = r.u16()?;
            s.potion_tier = r.u8()?;
            s.evade_ready_tick = r.u32()?;
            s.tonic_ready_tick = r.u32()?;
            s.stat_points = r.u16()?;
            s.move_speed = r.f32()?;
            s.radius = r.f32()?;
        }
        if sections & owner_sections::BAR != 0 {
            for b in &mut s.bar {
                *b = (r.u16()?, r.u32()?);
            }
        }
        if sections & owner_sections::STATUSES != 0 {
            let n = r.u8()? as usize;
            if n > OWNER_STATUSES {
                return Err(DecodeError::BadValue);
            }
            for i in 0..OWNER_STATUSES {
                s.statuses[i] = if i < n {
                    OwnerStatus {
                        status: r.u16()?,
                        end_tick: r.u32()?,
                        stacks: r.u8()?,
                    }
                } else {
                    OwnerStatus::default()
                };
            }
            s.status_len = n as u8;
        }
        if sections & owner_sections::QUESTS != 0 {
            let n = r.u8()? as usize;
            if n > QUEST_SLOTS {
                return Err(DecodeError::BadValue);
            }
            for _ in 0..n {
                let i = r.u8()? as usize;
                if i >= QUEST_SLOTS {
                    return Err(DecodeError::BadValue);
                }
                let mut q = OwnerQuest {
                    quest: r.u16()?,
                    stage: r.u8()?,
                    state: r.u8()?,
                    done: r.u8()?,
                    counters: [0; 4],
                };
                for v in &mut q.counters {
                    *v = r.u16()?;
                }
                s.quests[i] = q;
            }
        }
        if sections & owner_sections::PVP != 0 {
            s.pvp = OwnerPvp {
                mode: r.u8()?,
                pending: r.u8()?,
                points: r.u16()? as i16,
                channel_end: r.u32()?,
                cooldown_end: r.u32()?,
                quiet_end: r.u32()?,
                duel_with: r.u16()?,
                duel_phase: r.u8()?,
                duel_end: r.u32()?,
            };
        }
        if sections & owner_sections::ENDGAME != 0 {
            s.endgame = OwnerEndgame {
                world_tier: r.u8()?,
                tier_open: r.u8()?,
                keystone: r.u8()?,
                rift_level: r.u8()?,
                rift_state: r.u8()?,
                rift_percent: r.u8()?,
                rift_end: r.u32()?,
                nemeses: [OwnerNemesis::default(); NEMESES],
                flood: OwnerFlood::default(),
                golden_hour_end: 0,
            };
            for n in &mut s.endgame.nemeses {
                *n = OwnerNemesis {
                    monster: r.u16()?,
                    level: r.u8()?,
                    first: r.u8()?,
                    second: r.u8()?,
                    id: r.u16()?,
                };
            }
            let mut f = OwnerFlood {
                end: r.u32()?,
                ink: r.u16()?,
                opened: r.u8()?,
                chests: r.u8()?,
                ..OwnerFlood::default()
            };
            if usize::from(f.chests) > INK_CHESTS_MAX {
                return Err(DecodeError::BadValue);
            }
            for at in &mut f.at {
                *at = (r.u16()? as i16, r.u16()? as i16);
            }
            s.endgame.flood = f;
            s.endgame.golden_hour_end = r.u32()?;
        }
        if sections & owner_sections::PETS != 0 {
            let mut p = OwnerPets {
                order: r.u8()?,
                slots: r.u8()?,
                formation: r.u8()?,
                ..OwnerPets::default()
            };
            if usize::from(p.slots) > PET_SLOTS {
                return Err(DecodeError::BadValue);
            }
            for e in &mut p.entries {
                *e = OwnerPet {
                    id: r.u16()?,
                    pet: r.u16()?,
                    hp: r.u8()?,
                    bond: r.u8()?,
                    ready: r.u32()?,
                };
            }
            p.companion = OwnerCompanion {
                flags: r.u8()?,
                role: r.u8()?,
                picks: r.u8()?,
                free: r.u8()?,
                hp: r.u8()?,
                weapon: r.u8()?,
                relic: r.u8()?,
                ready: r.u32()?,
            };
            s.pets = p;
        }
        if sections & owner_sections::PURSUIT != 0 {
            s.pursuit = OwnerPursuit {
                target: r.u16()?,
                stop: r.f32()?,
            };
            let (tallies, more) = OwnerTallies::read(&mut r)?;
            s.tallies = tallies;
            let share = r.u8()?;
            s.run = match share & !switches::FOLLOWS {
                0 => RunCast::default(),
                percent @ 1..=100 => RunCast {
                    percent,
                    end: tick.saturating_add(u32::from(r.u8()?)),
                },
                _ => return Err(DecodeError::BadValue),
            };
            s.switches = if share & switches::FOLLOWS != 0 {
                OwnerSwitches::read(&mut r, tick)?
            } else {
                OwnerSwitches::default()
            };
            s.openings = if more {
                OwnerOpenings::read(&mut r)?
            } else {
                OwnerOpenings::default()
            };
        }
        if r.at != msg.len() {
            return Err(DecodeError::BadLength);
        }
        *self = s;
        Ok(sections)
    }
}

struct Cursor<'a> {
    out: &'a mut [u8],
    at: usize,
}

impl Cursor<'_> {
    fn bytes(&mut self, b: &[u8]) {
        self.out[self.at..self.at + b.len()].copy_from_slice(b);
        self.at += b.len();
    }
    fn u8(&mut self, v: u8) {
        self.bytes(&[v]);
    }
    fn u16(&mut self, v: u16) {
        self.bytes(&v.to_le_bytes());
    }
    fn u32(&mut self, v: u32) {
        self.bytes(&v.to_le_bytes());
    }
}

struct Reader<'a> {
    msg: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Result<[u8; N], DecodeError> {
        let end = self.at + N;
        let s = self.msg.get(self.at..end).ok_or(DecodeError::Truncated)?;
        let mut b = [0u8; N];
        b.copy_from_slice(s);
        self.at = end;
        Ok(b)
    }
    fn u8(&mut self) -> Result<u8, DecodeError> {
        Ok(self.take::<1>()?[0])
    }
    fn u16(&mut self) -> Result<u16, DecodeError> {
        Ok(u16::from_le_bytes(self.take()?))
    }
    fn u32(&mut self) -> Result<u32, DecodeError> {
        Ok(u32::from_le_bytes(self.take()?))
    }
    fn f32(&mut self) -> Result<f32, DecodeError> {
        Ok(f32::from_le_bytes(self.take()?))
    }
}
