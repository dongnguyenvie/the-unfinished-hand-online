// Ported from Brushwild (MIT) src/game/game.ts — see THIRD_PARTY_NOTICES.md
//! `ZoneWorld` (`docs/specs/mmo.md` §8): config, pools, `apply`, `tick`, the read side and
//! `state_hash`. Only [`ZoneWorld::new`] allocates; `apply` and `tick` are heap-free.

use crate::zone::systems::economy::GoldFlows;
use core::fmt;

use rb_sim_content::ContentDb;
use rb_sim_content::common::{Difficulty, Element, MonsterRank};
use rb_sim_content::ids::{ClassId, MonsterId, NpcId, ParamId, StatusId};
use rb_sim_rng::{Pcg32, stream};

use crate::StateHasher;
use crate::rpg::build::{Build, CharacterSheet, compile_build_with_tree};
use crate::rpg::tree::{Tree, build_tree};
use crate::zone::state::{
    AFFIX_SLOTS, AvatarAct, AvatarLife, AvatarProgress, Avatars, Hazard, HazardKind, Hazards,
    MonsterAi, MonsterInfo, MonsterLife, MonsterPos, MonsterRef, Monsters, NONE, Npcs,
    SpecialState, Statuses, Threat,
};
use crate::zone::systems::crafting::{CraftLedgerEntry, CraftOp, CraftProgress, CraftState};
use crate::zone::systems::endgame::{self, EndgameOp};
use crate::zone::systems::loot::LootTakes;
pub use crate::zone::systems::mail::{MailClaim, MailDelivery, MailOp, Mailbox};
pub use crate::zone::systems::market::{MarketEntry, MarketKind, MarketOp};
use crate::zone::systems::movement::{AvatarMove, InputFrame};
use crate::zone::systems::progression::{ProgressOp, ProgressState};
use crate::zone::systems::quests::{self, QuestEvent, QuestLog, QuestOp, QuestRequest};
use crate::zone::systems::skills::{self, CastRequest, Skills, Tonic};
use crate::zone::systems::spawner::SpawnerState;
use crate::zone::systems::spots::Spots;
pub use crate::zone::systems::trade::{TradeCommit, TradeOp, TradeResult, TradeSlot};
pub use crate::zone::systems::vendors::{InvOp, OpResult, Outcome, VendorOp};
use crate::zone::systems::zones::{TransferOut, Transit};
use crate::zone::systems::{
    ai, allies, arena, book, combat, companion, crafting, discover, flood, golden_hour, loot,
    mail, market, mounts, movement, nemesis, news, pets, progression, pvp, register, respawn, rift,
    scrapers, spawner, specials, spots, stakes, status, trade, typing, vendors, zones,
};

use crate::zone::terrain::ZoneTerrain;

/// Avatar pool size (§0, §8.2).
pub const MAX_AVATARS: usize = 128;
/// Monster pool size (§0, §8.2).
pub const MAX_MONSTERS: usize = 768;
/// NPC pool size.
pub const MAX_NPCS: usize = 64;
/// Monster clouds and shots.
pub const MAX_HAZARDS: usize = 256;
/// Events kept per tick; more are counted in [`ZoneWorld::events_dropped`].
pub const MAX_EVENTS: usize = 2048;

/// Overworld zone or dungeon instance.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ZoneKind {
    Overworld,
    Dungeon,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ZoneConfig {
    pub seed: u64,
    pub tick_hz: u16,
    pub kind: ZoneKind,
    pub difficulty: Difficulty,
    /// Ambient packs, dens and despawn (`spawner.ts`). Site NPCs spawn either way.
    pub spawning: bool,
    /// The terrain seed, for the biome map the spawner reads.
    pub world_seed: i32,
    pub max_avatars: u16,
    pub max_monsters: u16,
    /// Ambient monsters kept around each avatar (`MAX_MONSTERS = 26` in `spawner.ts`).
    pub ambient_cap: u16,
    /// The vendor tier of a zone without a content zone (`vendors.json`); a content zone's own
    /// `vendor_tier` wins.
    pub vendor_tier: u8,
    /// AFK meditation xp (§13.2, `MMO_AFK_XP`); off unless the node turns it on.
    pub afk_xp: bool,
    /// The jail (P27, `zones.json` `jail`): no PvP, points decay faster, the exit asks for a
    /// spent sentence.
    pub jail: bool,
    /// An arena match (P28, §15.8): two sides, one life each, nothing saved.
    pub arena: bool,
    /// The instance's world tier, 1..=4 (§14.1).
    pub world_tier: u8,
    /// The affixes of the key this dungeon was opened with (bit: `keys.json` row), 0 without.
    pub key_affixes: u16,
    /// The `bosses.json` row of a boss lair instance, or [`NONE`].
    pub lair: u16,
    /// A rift instance (§14.3): the keystone level, 0 for a normal rift.
    pub rift: Option<u8>,
    /// The week (`quests::week_of`) of a weekly rift instance (#198), 0 for any other.
    pub rift_week: u16,
    /// A dungeon behind a site door (`dg:` keys, keyed or not): it fills with the trash packs
    /// and the boss of its theme (§14.2). Rifts, the jail, arenas, lairs and event instances
    /// leave it false.
    pub delve: bool,
    /// The `[min, max]` monster level of the content zone the door stands in (`zones.json`
    /// `band`), `[0, 0]` without one: the fill then takes its players' level.
    pub delve_band: [u8; 2],
}

impl ZoneConfig {
    pub const fn overworld(seed: u64) -> Self {
        Self {
            seed,
            tick_hz: 20,
            kind: ZoneKind::Overworld,
            difficulty: Difficulty::Normal,
            spawning: true,
            world_seed: crate::zone::terrain::DEFAULT_WORLD_SEED,
            max_avatars: MAX_AVATARS as u16,
            max_monsters: MAX_MONSTERS as u16,
            vendor_tier: 1,
            ambient_cap: 26,
            afk_xp: false,
            jail: false,
            arena: false,
            world_tier: 1,
            key_affixes: 0,
            lair: NONE,
            rift: None,
            rift_week: 0,
            delve: false,
            delve_band: [0, 0],
        }
    }

    pub const fn dungeon(seed: u64) -> Self {
        Self {
            kind: ZoneKind::Dungeon,
            spawning: false,
            ..Self::overworld(seed)
        }
    }

    /// An arena match of `players` in all (§15.8): a dungeon's rooms, no monsters.
    pub const fn arena(seed: u64, players: u16) -> Self {
        Self {
            arena: true,
            max_avatars: players,
            ..Self::dungeon(seed)
        }
    }

    /// Leash distance from home (§8.4).
    #[inline]
    pub const fn leash(&self) -> f32 {
        match self.kind {
            ZoneKind::Overworld => 24.0,
            ZoneKind::Dungeon => 60.0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ZoneError {
    Config(&'static str),
    /// A status, class or table the rules need is missing from the content.
    Content(&'static str),
}

impl fmt::Display for ZoneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(m) => write!(f, "bad zone config: {m}"),
            Self::Content(m) => write!(f, "content is missing {m}"),
        }
    }
}

impl std::error::Error for ZoneError {}

// ---------------------------------------------------------------------------------------------
// Events

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum ZoneEventKind {
    /// A monster wind-up: `x, z` centre, `a` radius (lane: length), `b` seconds, `value` shape
    /// ([`telegraph_shape`]), `other` the avatar slot aimed at (`NONE` for none), and `flags`
    /// what the shape needs beside its size.
    Telegraph = 0,
    /// `actor` hit `other` for `value`; `a` is the element index, `b` what a barrier soaked of
    /// the hit: a `value` of 0 with `b` above 0 is a hit the barrier took whole. See
    /// [`event_flags`].
    Damage = 1,
    /// A miss on `other`; `value` is a [`miss`] reason.
    Miss = 2,
    /// Monster `actor` died; `other` is the avatar that landed the blow (or `NONE`).
    MonsterDied = 3,
    /// Avatar `actor` shares the kill of monster `other`, by credit or party (`value` = def id).
    Kill = 4,
    /// Avatar `actor` gained `value` xp.
    Xp = 5,
    /// Avatar `actor` reached level `value`.
    LevelUp = 6,
    /// Avatar `actor` fell; `other` is the monster (or `NONE` for a DoT and a guard), or the
    /// avatar when `flags` has [`event_flags::FROM_AVATAR`].
    AvatarDied = 7,
    AvatarRespawned = 8,
    /// Monster `actor` spawned (`value` def id, `other` rank).
    MonsterSpawned = 9,
    /// Monster `actor` noticed avatar `other`.
    Alert = 10,
    /// Monster `actor` started special `value` (`SpecialKind` index).
    Special = 11,
    /// Avatar `actor` struck at monster `other` (basic attack fired).
    Strike = 12,
    /// Monster `actor` entered phase 2.
    Enraged = 13,
    /// Avatar `actor` attuned the waystone at `x, z`.
    Attuned = 14,
    /// Hazard pool full: a cloud or shot was dropped.
    HazardDropped = 15,
    /// A drop landed: `actor` its owner, `value` its id, `flags` its kind, `a` its count, `b`
    /// the rarity (items) or material id.
    LootDropped = 16,
    /// Avatar `actor` took drop `value` (same shape as [`ZoneEventKind::LootDropped`]).
    Pickup = 17,
    /// Avatar `actor` cannot take item drop `value`: the bag is full (once per drop).
    BagFull = 18,
    /// An inventory or vendor operation ran: `actor`, `value` the op code, `a` the gold
    /// spent or gained, `flags` the [`OpResult`].
    OpResult = 19,
    /// Avatar `actor` found something: `value` a `discover::found` kind, `a` how many it found.
    Found = 20,
    /// Avatar `actor` gained boon `value` (a `boons.json` row).
    Boon = 21,
    /// The night began (dark past half). `actor` is [`NONE`].
    Nightfall = 22,
    /// The day came back.
    Daybreak = 23,
    /// Avatar `actor` fell and lost `value` gold, dropped where it fell.
    Fallen = 24,
    /// Avatar `actor` picked its satchel back up: `value` gold.
    Recovered = 25,
    /// Avatar `actor` reached mastery level `value`.
    MasteryUp = 26,
    /// Avatar `actor` sat down to meditate (`value` 1) or got up (0).
    Meditation = 27,
    /// A direct trade step of `actor` with `other`: `value` a `trade::trade_event`, `flags` a
    /// [`trade::TradeResult`], `a` the op code of a refused operation.
    Trade = 28,
    /// A quest step of avatar `actor` (or the zone, [`NONE`]): `value` a `quests::quest_code`,
    /// `other` the quest (or event) id, `a` the stage, `b` a detail, `flags` a refusal reason.
    Quest = 29,
    /// A gate, door or waystone turned avatar `actor` back: `flags` a `zones::refused` reason,
    /// `value` the level or chapter it needs.
    TransferRefused = 30,
    /// Avatar `actor` leaves the zone (§7.1): `value` the target kind (0 overworld, 1 dungeon,
    /// 2 raid, 4 jail). The room takes it out and hands it over.
    TransferOut = 31,
    // 32 and up: skills (16..32 are left for the systems before them).
    /// Avatar `actor` began skill `value` toward `a, b`; `other` is the target monster or `NONE`.
    /// `flags` is not [`event_flags`] here: bits 0–1 the skill's fork (0 none, 1 the first, 2 the
    /// second), bits 2–7 the seconds until the hit point, in 10 ms steps up to 630 ms (0 for a
    /// behaviour that fires at once). It only drives the client's drawing.
    SkillCast = 32,
    /// Avatar `actor` evaded toward `a, b`.
    Evade = 33,
    /// Avatar `actor` drank tonic `value` ([`Tonic`] index).
    Tonic = 34,
    /// A blow of avatar `actor` over radius `a` at `x, z`; `value` is the element index and
    /// `flags` the [`blast_flags`] bits.
    Blast = 35,
    /// Avatar `actor` arced from `x, z` to `a, b`; `other` is the monster or `NONE`.
    Chain = 36,
    // 37 and up: PvP (P27, `pvp`).
    /// PK mode of avatar `actor`: `value` the `PkMode`, `flags` 0 switched, 1 channel started,
    /// 2 channel cancelled.
    PkMode = 37,
    /// A PvP operation of avatar `actor` was refused: `flags` a `pvp::refused` reason.
    PvpRefused = 38,
    /// Avatar `actor` killed avatar `other`: `value` the PK points it gained, `flags` a
    /// `pvp::kill_reason`.
    PkKill = 39,
    /// A duel step of `actor` and `other`: `value` a `pvp::duel_code`, `x, z` the ring.
    Duel = 40,
    /// A vendetta of `actor` on `other`: `value` a `pvp::vendetta_code`, `a` when it ends (unix
    /// seconds).
    Vendetta = 41,
    // 42 and up: tamer companions (`pets`). `other` is a companion's pool slot.
    /// Avatar `actor` sketched companion `other` at `x, z`; `value` the `pets.json` row.
    PetSummoned = 42,
    /// Companion `other` took `value` damage from `actor`: a monster with
    /// [`event_flags::FROM_MONSTER`], an avatar with [`event_flags::FROM_AVATAR`]; `a` the element,
    /// `b` what its barrier soaked.
    PetHurt = 43,
    /// Companion `other` of avatar `actor` fell at `x, z`; `value` the `pets.json` row.
    PetFell = 44,
    /// Companion `actor` mended someone at `x, z` for `value`.
    PetMend = 45,
    /// Avatar `actor` gave its companions order `value` (`pets::PetOrder`).
    PetOrder = 46,
    /// Avatar `actor` started (`value` 1, repeated every few seconds) or stopped (0) typing a chat line
    /// (`typing`).
    Typing = 47,
    /// A paid waystone jump of avatar `actor` (`zones`): `flags` a `zones::recall` step,
    /// `value` the fare in gold (0 for a cancelled one).
    Recall = 48,
    /// Avatar `actor` stands still in a dungeon door (`zones`): `flags` a `zones::door_wait` step,
    /// `value` the milliseconds left before it goes in (0 when cancelled).
    DoorWait = 49,
    /// A mark of avatar `actor` lies on the ground (`placed`): from `x, z` to `a, b` (the same point
    /// twice for a point), `other` the skill, `value` the ticks it has left (bits 0–15), which of the
    /// owner's marks it is (16–17), its element (18–20) and half its width in decimetres (21–28).
    /// One with the number of another takes its place, and one with no time left is gone.
    Placed = 50,
    /// A line of avatar `actor` (at `x, z`) to `other` (`tether`): `value` the ticks it has left (bits
    /// 0–15; `tether::NO_END` without an end, 0: it is gone), its number (16–18), its rule
    /// (`tether::rule`, 19–20) and what `other` is (`tether::end_kind`, 21–22: a monster slot, an
    /// avatar or a companion's pool slot); `a` the stretch at which it breaks, `b` the skill. One with
    /// the number of another takes its place.
    Tether = 51,
    /// A returning missile of avatar `actor` (§15.16) turned at `x, z` and flies to `a, b`, where
    /// its caster was then: `other` the skill, `flags` its element, `value` the flight in ms.
    TurnedBack = 52,
    /// Something of avatar `actor`'s companions that its drawing needs (`pack_sign`, `value` bits
    /// 0–7): `other` a monster slot (`POINT`, `TANDEM`, `TURN`), a companion's pool slot
    /// (`INSTEAD`) or [`NONE`] (`STANCE`); `x, z` where; `a` seconds (`POINT`, `TURN`). The rest of
    /// `value` is `TURN`'s quarry (a monster slot, [`NONE`] for none) or `STANCE`'s stance.
    PackSign = 53,
    /// A step of a Scraper's hunt (`scrapers`, §11.9): `actor` the player, `other` the Scraper's
    /// avatar, `value` a `scrapers::hunt_code`. Both are told.
    Hunt = 54,
}

/// The kinds of a [`ZoneEventKind::PackSign`].
pub mod pack_sign {
    /// `other` is `actor`'s Pointed foe for `a` seconds; its last one is not any more.
    pub const POINT: u32 = 0;
    /// A Tandem blow of `actor` and a companion lands on `other`.
    pub const TANDEM: u32 = 1;
    /// A line of `actor` turned monster `other` on its neighbours for `a` seconds.
    pub const TURN: u32 = 2;
    /// Companion `other` falls in `actor`'s place.
    pub const INSTEAD: u32 = 3;
    /// `actor`'s pack went out (`Stance::Fan`), closed in (`Stance::Close`) or is free again.
    pub const STANCE: u32 = 4;
}

pub mod event_flags {
    /// The source (`actor`) is a monster.
    pub const FROM_MONSTER: u8 = 1 << 0;
    /// The target (`other`) is a monster.
    pub const TO_MONSTER: u8 = 1 << 1;
    pub const CRIT: u8 = 1 << 2;
    pub const DOT: u8 = 1 << 3;
    pub const BLOCKED: u8 = 1 << 4;
    /// No floating number (cloud ticks).
    pub const QUIET: u8 = 1 << 5;
    /// The source (`actor`) is an avatar: a PvP hit or kill (P27). The wire leaves it out: a
    /// source without [`FROM_MONSTER`] already decodes as an avatar.
    pub const FROM_AVATAR: u8 = 1 << 6;
    /// The source is a town guard (`actor` is `NONE`).
    pub const FROM_GUARD: u8 = 1 << 7;
    /// With [`TO_MONSTER`] on a Damage event: the blow is `actor`'s story companion's, not the
    /// avatar's own. It is the bit of [`FROM_AVATAR`], which no hit on a monster carries.
    pub const BY_COMPANION: u8 = FROM_AVATAR;
}

pub mod miss {
    pub const DODGED: u32 = 0;
    pub const UNTOUCHED: u32 = 1;
    pub const WINDED: u32 = 2;
    pub const FROZEN: u32 = 3;
    pub const SNAPPED: u32 = 4;
}

/// The `value` of a Telegraph event.
pub mod telegraph_shape {
    /// All round its point. `flags` is 0.
    pub const CIRCLE: u32 = 0;
    /// From its point toward the target. `flags` is its half-width in decimetres.
    pub const LANE: u32 = 1;
    /// The part of a circle toward the target. `flags` is the degrees it opens to each side.
    pub const SECTOR: u32 = 2;
}

/// The `flags` of a Blast event.
pub mod blast_flags {
    /// A written Word went off (a reading, or a step on it), not another blast of the caster's.
    pub const WORD: u8 = 1 << 0;
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ZoneEvent {
    pub kind: ZoneEventKind,
    pub actor: u16,
    pub other: u16,
    pub x: f32,
    pub z: f32,
    pub a: f32,
    pub b: f32,
    pub value: u32,
    pub flags: u8,
}

impl ZoneEvent {
    pub const fn new(kind: ZoneEventKind, actor: u16, other: u16) -> Self {
        Self {
            kind,
            actor,
            other,
            x: 0.0,
            z: 0.0,
            a: 0.0,
            b: 0.0,
            value: 0,
            flags: 0,
        }
    }

    #[inline]
    pub const fn at(mut self, x: f32, z: f32) -> Self {
        self.x = x;
        self.z = z;
        self
    }

    #[inline]
    pub const fn value(mut self, v: u32) -> Self {
        self.value = v;
        self
    }

    #[inline]
    pub const fn ab(mut self, a: f32, b: f32) -> Self {
        self.a = a;
        self.b = b;
        self
    }

    #[inline]
    pub const fn flags(mut self, f: u8) -> Self {
        self.flags = f;
        self
    }
}

/// Fixed event buffer, cleared at the start of each tick.
#[derive(Clone, Debug)]
pub struct ZoneEvents {
    list: Vec<ZoneEvent>,
    dropped: u32,
}

impl ZoneEvents {
    fn new() -> Self {
        Self {
            list: Vec::with_capacity(MAX_EVENTS),
            dropped: 0,
        }
    }

    #[inline]
    pub(crate) fn push(&mut self, e: ZoneEvent) {
        if self.list.len() < MAX_EVENTS {
            self.list.push(e);
        } else {
            self.dropped = self.dropped.saturating_add(1);
        }
    }

    #[inline]
    pub fn as_slice(&self) -> &[ZoneEvent] {
        &self.list
    }

    fn clear(&mut self) {
        self.list.clear();
        self.dropped = 0;
    }

    /// Forgets the first `n` events and keeps the rest for this tick.
    fn forget(&mut self, n: usize) {
        self.list.drain(..n.min(self.list.len()));
        self.dropped = 0;
    }
}

// ---------------------------------------------------------------------------------------------
// Commands

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ZoneCommandKind {
    /// Latch the stick: it stays until the next `Input`.
    Input(InputFrame),
    /// Pick a target (click a monster). `pursue` walks to it and attacks until it dies.
    Target {
        target: Option<MonsterRef>,
        pursue: bool,
    },
    /// Drop the target and the stick.
    Stop,
    /// Ask for a drop (items are taken only on request); invalid ids are ignored.
    PickUp { drop: u32 },
    /// A bag or equipment operation, run by the vendor step of the next tick.
    Inventory(InvOp),
    /// A progression operation (points, respec, loadouts, mastery, meditation), run by the
    /// vendor step of the next tick.
    Progress(ProgressOp),
    /// A vendor operation at NPC `npc`, run by the vendor step of the next tick.
    Vendor { npc: u16, op: VendorOp },
    /// Cast a bar slot; an enemy skill out of reach walks to its target first.
    Cast(CastRequest),
    /// Dash toward `dir_x, dir_z`; both 0 evades the way the avatar faces.
    Evade { dir_x: f32, dir_z: f32 },
    /// Drink a tonic.
    Tonic(Tonic),
    /// A direct trade operation, run by the trade step of the next tick.
    Trade(TradeOp),
    /// A crafting operation (`OP_CRAFTING`), run by the vendor step of the next tick.
    Craft(CraftOp),
    /// A market operation at a clerk (`OP_MARKET`), run by the vendor step of the next tick.
    Market(MarketOp),
    /// Take a mail at a mailbox (`mail::OP_MAIL_TAKE`), run by the vendor step of the next tick.
    Mail(MailOp),
    /// Talk, choose, use, accept, abandon or turn in: run by the quest step.
    Quest(QuestOp),
    /// Jump to the attuned waystone of overworld zone `(zx, zz)`: free from a waystone in reach,
    /// else for a gold fare after a channel (`zones`).
    Travel { zx: i8, zz: i8 },
    /// A PK mode switch, a duel step or a vendetta (P27).
    Pvp(pvp::PvpOp),
    /// The tier statue, a dungeon key or a lair summon (P24), run by the zone step.
    Endgame(EndgameOp),
    /// An order to the avatar's companions (the HUD's pet buttons), run by the pet step.
    Pet(pets::PetOrder),
    /// The player is typing a chat line (`on`), or stopped: run by the typing step.
    Typing { on: bool },
    /// A Scraper asks to hunt avatar `target` (`scrapers`, §11.9). Refused for anyone else.
    Hunt { target: u16 },
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ZoneCommand {
    pub avatar: u16,
    pub kind: ZoneCommandKind,
}

// ---------------------------------------------------------------------------------------------
// Content keys resolved once

/// `ParamId` that no param has: `Params::get` returns `None`.
pub(crate) const NO_PARAM: ParamId = ParamId(u16::MAX);

#[derive(Clone, Copy, Debug)]
pub(crate) struct StatusKeys {
    pub burn: StatusId,
    pub bleed: StatusId,
    pub poison: StatusId,
    pub chill: StatusId,
    pub freeze: StatusId,
    pub stun: StatusId,
    pub slow: StatusId,
    pub vulnerable: StatusId,
    pub unstoppable: StatusId,
    pub thorns: StatusId,
    pub brand: StatusId,
    pub mending: StatusId,
    pub warded: StatusId,
    pub taunted: StatusId,
    pub sheltered: StatusId,
    pub rooted: StatusId,
    pub pointed: StatusId,
    pub blinded: StatusId,
    pub boldstrokes: StatusId,
    pub miraged: StatusId,
    pub liquidcooled: StatusId,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ParamKeys {
    pub reach: ParamId,
    pub knock: ParamId,
    pub pull: ParamId,
    pub gen_per_hit: ParamId,
    pub held_more: ParamId,
    pub stun: ParamId,
    pub stun_chance: ParamId,
    pub freeze: ParamId,
    pub freeze_chilled: ParamId,
    pub vuln: ParamId,
    pub burn: ParamId,
    pub burn_dur: ParamId,
    pub bleed: ParamId,
    pub bleed_dur: ParamId,
    pub poison: ParamId,
    pub poison_dur: ParamId,
    pub chill: ParamId,
    pub slow: ParamId,
    pub slow_dur: ParamId,
    pub more_vs_cc: ParamId,
    pub more_vs_chilled: ParamId,
    pub more_vs_vulnerable: ParamId,
    pub more: ParamId,
    pub crit: ParamId,
    pub air: ParamId,
    pub r: ParamId,
    pub speed: ParamId,
    pub dist: ParamId,
    pub winded: ParamId,
    pub life: ParamId,
    pub tick: ParamId,
    pub recover: ParamId,
    pub below: ParamId,
    pub hold: ParamId,
    pub count: ParamId,
    pub spread: ParamId,
    pub cap: ParamId,
    pub block: ParamId,
    pub haste: ParamId,
    pub taunt: ParamId,
    pub root: ParamId,
    pub mirage: ParamId,
    pub arc: ParamId,
    pub burst: ParamId,
}

/// Elite affix bits in [`MonsterInfo::affix_mask`] (0 when the content lacks the affix).
#[derive(Clone, Copy, Debug)]
pub(crate) struct AffixKeys {
    pub stonehide: u8,
    pub blazing: u8,
    pub frostbound: u8,
    pub vampiric: u8,
    pub warded: u8,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Keys {
    pub s: StatusKeys,
    pub p: ParamKeys,
    pub a: AffixKeys,
}

fn status_key(db: &ContentDb, key: &'static str) -> Result<StatusId, ZoneError> {
    db.statuses
        .find(key)
        .map(|i| StatusId(i as u16))
        .ok_or(ZoneError::Content(key))
}

fn param_key(db: &ContentDb, key: &str) -> ParamId {
    db.params.find(key).map_or(NO_PARAM, |i| ParamId(i as u16))
}

fn affix_bit(db: &ContentDb, key: &str) -> u8 {
    match db.elite_affixes.find(key) {
        Some(i) if i < 8 => 1 << i,
        _ => 0,
    }
}

impl Keys {
    fn resolve(db: &ContentDb) -> Result<Self, ZoneError> {
        let s = StatusKeys {
            burn: status_key(db, "burn")?,
            bleed: status_key(db, "bleed")?,
            poison: status_key(db, "poison")?,
            chill: status_key(db, "chill")?,
            freeze: status_key(db, "freeze")?,
            stun: status_key(db, "stun")?,
            slow: status_key(db, "slow")?,
            vulnerable: status_key(db, "vulnerable")?,
            unstoppable: status_key(db, "unstoppable")?,
            thorns: status_key(db, "thorns")?,
            brand: status_key(db, "brand")?,
            mending: status_key(db, "mending")?,
            warded: status_key(db, "warded")?,
            taunted: status_key(db, "taunted")?,
            sheltered: status_key(db, "sheltered")?,
            rooted: status_key(db, "rooted")?,
            pointed: status_key(db, "pointed")?,
            blinded: status_key(db, "blinded")?,
            boldstrokes: status_key(db, "boldstrokes")?,
            miraged: status_key(db, "miraged")?,
            liquidcooled: status_key(db, "liquidcooled")?,
        };
        let p = ParamKeys {
            reach: param_key(db, "reach"),
            knock: param_key(db, "knock"),
            pull: param_key(db, "pull"),
            gen_per_hit: param_key(db, "genPerHit"),
            held_more: param_key(db, "heldMore"),
            stun: param_key(db, "stun"),
            stun_chance: param_key(db, "stunChance"),
            freeze: param_key(db, "freeze"),
            freeze_chilled: param_key(db, "freezeChilled"),
            vuln: param_key(db, "vuln"),
            burn: param_key(db, "burn"),
            burn_dur: param_key(db, "burnDur"),
            bleed: param_key(db, "bleed"),
            bleed_dur: param_key(db, "bleedDur"),
            poison: param_key(db, "poison"),
            poison_dur: param_key(db, "poisonDur"),
            chill: param_key(db, "chill"),
            slow: param_key(db, "slow"),
            slow_dur: param_key(db, "slowDur"),
            more_vs_cc: param_key(db, "moreVsCC"),
            more_vs_chilled: param_key(db, "moreVsChilled"),
            more_vs_vulnerable: param_key(db, "moreVsVulnerable"),
            more: param_key(db, "more"),
            crit: param_key(db, "crit"),
            air: param_key(db, "air"),
            r: param_key(db, "r"),
            speed: param_key(db, "speed"),
            dist: param_key(db, "dist"),
            winded: param_key(db, "winded"),
            life: param_key(db, "life"),
            tick: param_key(db, "tick"),
            recover: param_key(db, "recover"),
            below: param_key(db, "below"),
            hold: param_key(db, "hold"),
            count: param_key(db, "count"),
            spread: param_key(db, "spread"),
            cap: param_key(db, "cap"),
            block: param_key(db, "block"),
            haste: param_key(db, "haste"),
            taunt: param_key(db, "taunt"),
            root: param_key(db, "root"),
            mirage: param_key(db, "mirage"),
            arc: param_key(db, "arc"),
            burst: param_key(db, "burst"),
        };
        let a = AffixKeys {
            stonehide: affix_bit(db, "stonehide"),
            blazing: affix_bit(db, "blazing"),
            frostbound: affix_bit(db, "frostbound"),
            vampiric: affix_bit(db, "vampiric"),
            warded: affix_bit(db, "warded"),
        };
        Ok(Self { s, p, a })
    }
}

/// Monster rank and difficulty multipliers (`content/monster_rules.json`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Scales {
    /// `[normal, elite, boss]` × `(hp, atk, xp, size)`.
    pub rank: [[f32; 4]; 3],
    pub diff_hp: f32,
    pub diff_atk: f32,
    pub diff_xp: f32,
    pub telegraph: f32,
    pub hp_per_level: f32,
    pub atk_per_level: f32,
    pub xp_per_level: f32,
}

impl Scales {
    fn resolve(db: &ContentDb, difficulty: Difficulty) -> Self {
        let r = &db.monster_rules;
        let mut rank = [[1.0; 4]; 3];
        for s in &r.ranks {
            let i = rank_index(s.rank);
            rank[i] = [s.hp, s.atk, s.xp, s.size];
        }
        let (mut diff_hp, mut diff_atk, mut diff_xp, mut telegraph) = (1.0, 1.0, 1.0, 1.0);
        for d in &r.difficulties {
            if d.difficulty == difficulty {
                diff_hp = d.hp;
                diff_atk = d.atk;
                diff_xp = d.xp;
                telegraph = d.telegraph;
            }
        }
        Self {
            rank,
            diff_hp,
            diff_atk,
            diff_xp,
            telegraph,
            hp_per_level: r.hp_per_level,
            atk_per_level: r.atk_per_level,
            xp_per_level: r.xp_per_level,
        }
    }
}

#[inline]
pub(crate) const fn rank_index(rank: MonsterRank) -> usize {
    match rank {
        MonsterRank::Normal => 0,
        MonsterRank::Elite => 1,
        MonsterRank::Boss => 2,
    }
}

// ---------------------------------------------------------------------------------------------
// World

pub(crate) const EMPTY_INFO: MonsterInfo = MonsterInfo {
    def: MonsterId(0),
    rank: MonsterRank::Normal,
    level: 1,
    affixes: [0; AFFIX_SLOTS],
    affix_len: 0,
    affix_mask: 0,
    atk: 0.0,
    xp: 0,
    armor: 0.0,
    dr: 0.0,
    radius: 0.5,
    speed_mul: 1.0,
    cd_mul: 1.0,
    personal_to: NONE,
    party_to: 0,
    group: NONE,
    resident: false,
    ambient: false,
};

const EMPTY_HAZARD: Hazard = Hazard {
    id: 0,
    kind: HazardKind::Cloud,
    src: MonsterRef {
        slot: NONE,
        generation: 0,
    },
    atk: 0.0,
    level: 1,
    affix_mask: 0,
    x: 0.0,
    y: 0.0,
    z: 0.0,
    vx: 0.0,
    vz: 0.0,
    r: 0.0,
    left: 0.0,
    mult: 0.0,
    tick: 0.0,
    next: 0.0,
    element: Element::Physical,
};

/// One zone or dungeon instance.
#[derive(Clone, Debug)]
pub struct ZoneWorld {
    pub(crate) db: &'static ContentDb,
    pub(crate) cfg: ZoneConfig,
    pub(crate) dt: f32,
    pub(crate) tick: u64,
    /// 0 = day, 1 = full night (`stakes.ts` `night`).
    pub(crate) night: f32,
    pub(crate) scales: Scales,
    pub(crate) terrain: ZoneTerrain,
    pub(crate) avatars: Avatars,
    pub(crate) monsters: Monsters,
    pub(crate) npcs: Npcs,
    pub(crate) hazards: Hazards,
    pub(crate) events: ZoneEvents,
    /// Where the events raised since the last tick begin (`keep_for_next_tick`).
    keep_from: Option<u32>,
    pub(crate) keys: Keys,
    /// Skill tree per class id.
    pub(crate) trees: Vec<Tree>,
    pub(crate) rng_ai: Pcg32,
    pub(crate) rng_combat: Pcg32,
    pub(crate) rng_spawn: Pcg32,
    pub(crate) spawner: SpawnerState,
    /// The training spots of the content zone.
    pub(crate) spots: Spots,
    pub(crate) drops: loot::Drops,
    /// Purse, tonics, durability and buy-back per avatar (`vendors`).
    pub(crate) goods: Vec<vendors::Goods>,
    /// Latched inventory and vendor operations, and the results of the last tick's.
    pub(crate) ops: vendors::Ops,
    pub(crate) discover: discover::DiscoverState,
    pub(crate) stakes: stakes::Stakes,
    pub(crate) progress: progression::Progress,
    pub(crate) rng_loot: Pcg32,
    /// Item uid counter of the zone.
    pub(crate) next_uid: u64,
    /// The shared world clock (M15); set by [`ZoneWorld::set_clock`].
    pub(crate) unix_ms: u64,
    /// God mode bits of the debug kit.
    #[cfg(feature = "debug-tools")]
    pub(crate) debug: crate::zone::systems::debug::DebugState,
    pub(crate) skills: Skills,
    /// Direct trade tables (P20).
    pub(crate) trade: trade::TradeState,
    /// Crafting unlocks, aspect codex and ledger (P19).
    pub(crate) crafting: CraftState,
    /// Gold by reason since the last save, per avatar (P22).
    pub(crate) gold_flows: Vec<GoldFlows>,
    /// The quest engine (P15).
    pub(crate) quests: quests::Quests,
    /// Gates, doors and waystone jumps (P12).
    pub(crate) zones: zones::ZonesState,
    /// Open listing counts and pending market operations (P21).
    pub(crate) market: market::MarketState,
    /// Mailboxes and pending claims (P21).
    pub(crate) mail: mail::MailState,
    /// PK modes, points, duels, vendettas and guards (P27).
    pub(crate) pvp: pvp::PvpState,
    pub(crate) news: news::NewsBuf,
    /// Per-character achievements and collection book (§12.9).
    pub(crate) book: book::BookState,
    /// The match of an arena world (P28).
    pub(crate) arena: arena::ArenaState,
    /// World tier, keys, world bosses and lairs (P24).
    pub(crate) endgame: endgame::EndgameState,
    /// The run of a rift instance (P25).
    pub(crate) rift: rift::RiftState,
    /// Nemeses hunting their owners (§14.10).
    pub(crate) nemesis: nemesis::NemesisState,
    pub(crate) flood: flood::FloodState,
    pub(crate) golden_hour: golden_hour::GoldenHourState,
    /// Tamer companions (`docs/content/variety.md`).
    pub(crate) pets: pets::Pets,
    /// Quest companions, by NPC slot.
    pub(crate) allies: allies::Allies,
    /// The chat typing flags (`typing`).
    pub(crate) typing: typing::Typing,
    pub(crate) scrapers: scrapers::ScraperState,
    /// The Register: daily attendance active-play tracking.
    pub(crate) register: register::RegisterState,
}

impl ZoneWorld {
    /// Builds a zone over `terrain`. The only call that allocates.
    pub fn new(
        cfg: ZoneConfig,
        db: &'static ContentDb,
        terrain: ZoneTerrain,
    ) -> Result<Self, ZoneError> {
        if cfg.tick_hz == 0 {
            return Err(ZoneError::Config("tick_hz is 0"));
        }
        let na = cfg.max_avatars as usize;
        let nm = cfg.max_monsters as usize;
        if na == 0 || na > MAX_AVATARS {
            return Err(ZoneError::Config("max_avatars must be 1..=128"));
        }
        if nm == 0 || nm > MAX_MONSTERS {
            return Err(ZoneError::Config("max_monsters must be 1..=768"));
        }
        if db.classes.is_empty() {
            return Err(ZoneError::Content("classes"));
        }
        if db.monsters.is_empty() {
            return Err(ZoneError::Content("monsters"));
        }
        let keys = Keys::resolve(db)?;
        let trees: Vec<Tree> = (0..db.classes.len())
            .map(|c| build_tree(db, ClassId(c as u16)))
            .collect();

        // A placeholder sheet and build fill the free avatar slots.
        let mut rng0 = Pcg32::new(cfg.seed, stream::WORLD_INIT);
        let mut uid = 0;
        let sheet0 = CharacterSheet::new_starter(db, ClassId(0), &mut rng0, &mut uid);
        let build0: Build = compile_build_with_tree(db, &trees[0], &sheet0.build_input());

        let avatars = Avatars {
            used: vec![false; na],
            mv: vec![AvatarMove::default(); na],
            life: vec![AvatarLife::default(); na],
            act: vec![AvatarAct::default(); na],
            statuses: vec![Statuses::new(); na],
            sheet: vec![sheet0; na],
            build: vec![build0; na],
            dirty: vec![false; na],
            progress: vec![AvatarProgress::default(); na],
            party: vec![0; na],
            home: vec![(0.0, 0.0); na],
            count: 0,
        };
        let mut free: Vec<u16> = Vec::with_capacity(nm);
        for i in (0..nm).rev() {
            free.push(i as u16);
        }
        let monsters = Monsters {
            used: vec![false; nm],
            generation: vec![0; nm],
            info: vec![EMPTY_INFO; nm],
            pos: vec![MonsterPos::default(); nm],
            life: vec![MonsterLife::default(); nm],
            ai: vec![MonsterAi::default(); nm],
            sp: vec![SpecialState::default(); nm],
            statuses: vec![Statuses::new(); nm],
            threat: vec![Threat::default(); nm],
            free,
            cell_head: vec![NONE; crate::zone::systems::ai::CELL_BUCKETS],
            cell_next: vec![NONE; nm],
            cell_of: vec![0; nm],
        };
        let mut hazards = Hazards {
            list: Vec::with_capacity(MAX_HAZARDS),
            dropped: 0,
            next_id: 0,
        };
        hazards.list.push(EMPTY_HAZARD);
        hazards.list.clear();

        let spawner = SpawnerState::new(db, &cfg, &terrain);
        let skills = Skills::new(db, na)?;
        let scales = Scales::resolve(db, cfg.difficulty);
        let mut w = Self {
            db,
            cfg,
            dt: 1.0 / f32::from(cfg.tick_hz),
            tick: 0,
            night: 0.0,
            scales,
            terrain,
            avatars,
            monsters,
            npcs: Npcs {
                list: Vec::with_capacity(MAX_NPCS),
            },
            hazards,
            events: ZoneEvents::new(),
            keep_from: None,
            keys,
            trees,
            rng_ai: Pcg32::new(cfg.seed, stream::AI),
            rng_combat: Pcg32::new(cfg.seed, stream::COMBAT),
            rng_spawn: Pcg32::new(cfg.seed, stream::SPAWN),
            spawner,
            spots: Spots::new(),
            drops: loot::Drops::new(),
            goods: vec![vendors::Goods::new(); na],
            ops: vendors::Ops::new(),
            discover: discover::DiscoverState::new(&cfg, na),
            stakes: stakes::Stakes::new(na),
            progress: progression::Progress::new(na),
            rng_loot: Pcg32::new(cfg.seed, stream::LOOT),
            next_uid: 1,
            unix_ms: 0,
            #[cfg(feature = "debug-tools")]
            debug: crate::zone::systems::debug::DebugState::new(na),
            skills,
            trade: trade::TradeState::new(na),
            crafting: CraftState::new(na),
            gold_flows: vec![GoldFlows::default(); na],
            quests: quests::Quests::new(db, &cfg, na),
            zones: zones::ZonesState::new(na),
            market: market::MarketState::new(na),
            mail: mail::MailState::new(na),
            pvp: pvp::PvpState::new(na),
            news: news::NewsBuf::default(),
            book: book::BookState::new(db, na),
            arena: arena::ArenaState::new(db.progression.arena, na),
            endgame: endgame::EndgameState::new(db, cfg.world_tier, cfg.key_affixes, na),
            rift: rift::RiftState::new(db, cfg.rift),
            nemesis: nemesis::NemesisState::new(na),
            flood: flood::FloodState::default(),
            golden_hour: golden_hour::GoldenHourState::default(),
            pets: pets::Pets::new(db, na),
            allies: allies::Allies::default(),
            typing: typing::Typing::new(na),
            scrapers: scrapers::ScraperState::new(na),
            register: register::RegisterState::new(db, na),
        };
        spawner::spawn_site_npcs(&mut w);
        w.events.clear();
        Ok(w)
    }

    // -- control --------------------------------------------------------------------------

    /// Places a character in the zone at `(x, z)`, its respawn point. `None` when full.
    pub fn join_avatar(&mut self, sheet: &CharacterSheet, x: f32, z: f32) -> Option<u16> {
        self.db.classes.get(sheet.class_id.index())?;
        let slot = self.avatars.used.iter().position(|u| !*u)?;
        let a = &mut self.avatars;
        a.used[slot] = true;
        a.sheet[slot] = *sheet;
        a.mv[slot] = AvatarMove {
            x,
            z,
            ..AvatarMove::default()
        };
        a.act[slot] = AvatarAct::default();
        a.statuses[slot].clear();
        a.progress[slot] = AvatarProgress::default();
        a.party[slot] = 0;
        a.home[slot] = (x, z);
        a.dirty[slot] = true;
        a.life[slot] = AvatarLife::default();
        a.count += 1;
        progression::reset(self, slot);
        vendors::reset(self, slot);
        self.crafting.reset(slot);
        self.gold_flows[slot] = GoldFlows::default();
        self.market.reset(slot);
        self.mail.reset(slot);
        combat::recompile(self, slot, true);
        respawn::fill_up(self, slot);
        discover::reset(self, slot);
        stakes::reset(self, slot);
        skills::join(self, slot);
        quests::reset(self, slot);
        register::reset(self, slot);
        zones::reset(self, slot);
        pvp::reset(self, slot);
        scrapers::left(self, slot);
        arena::forget(self, slot);
        endgame::reset(self, slot);
        pets::reset(self, slot);
        nemesis::forget(self, slot);
        let s = slot as u16;
        for m in 0..self.monsters.used.len() {
            self.monsters.threat[m].forget(s);
            let t = &mut self.monsters.threat[m];
            if s < (crate::zone::state::CREDIT_WORDS * 64) as u16 {
                t.credit[s as usize / 64] &= !(1 << (s % 64));
            }
        }
        Some(s)
    }

    /// Restores what a save kept of a joined avatar (mmo.md §4.3): xp into the current level,
    /// hp and resource. A value that is not finite or not above 0 keeps the full value
    /// `join_avatar` gave; hp and resource are capped at their maximum.
    pub fn restore_avatar(&mut self, slot: u16, xp: u32, hp: f32, resource: f32) {
        let i = slot as usize;
        if !self.avatars.used.get(i).copied().unwrap_or(false) {
            return;
        }
        if self.avatars.sheet[i].level < crate::rpg::stats::LEVEL_CAP {
            self.avatars.progress[i].xp = xp
                .min(crate::rpg::stats::xp_to_next(self.avatars.sheet[i].level).saturating_sub(1));
        }
        let max_res = self.avatars.build[i].derived.max_resource as f32;
        let l = &mut self.avatars.life[i];
        if hp.is_finite() && hp > 0.0 {
            l.hp = hp.min(l.max_hp);
        }
        if resource.is_finite() && resource >= 0.0 {
            l.resource = resource.min(max_res);
        }
    }

    /// Restores the progression state of a joined avatar (§4.3): mastery xp, the rested pool,
    /// loadouts and the meditation counters.
    pub fn set_progression(&mut self, slot: u16, state: &ProgressState) {
        progression::restore(self, slot, state);
    }

    /// The progression state of avatar `slot`.
    #[inline]
    pub fn progression(&self, slot: u16) -> Option<&ProgressState> {
        progression::state(self, slot)
    }

    /// Restores the crafting unlocks and codex of a joined avatar (§4.3, P19).
    pub fn set_craft_progress(&mut self, slot: u16, p: &CraftProgress) {
        crafting::set_progress(self, slot, p);
    }

    /// The crafting unlocks and codex of avatar `slot`.
    #[inline]
    pub fn craft_progress(&self, slot: u16) -> Option<&CraftProgress> {
        crafting::progress(self, slot)
    }

    /// Drains buffered crafting ledger entries for avatar `slot` into `out`.
    pub fn drain_craft_ledger(&mut self, slot: u16, out: &mut [CraftLedgerEntry]) -> usize {
        self.crafting.drain_ledger(slot, out)
    }

    /// Takes the gold avatar `slot` gained and lost by reason since the last take (P22).
    pub fn take_gold_flows(&mut self, slot: u16) -> GoldFlows {
        self.gold_flows
            .get_mut(usize::from(slot))
            .map(core::mem::take)
            .unwrap_or_default()
    }

    /// Moves the items of other characters avatar `slot` took since the last call into `out` (a
    /// save, M9, §16.3).
    pub fn drain_loot_takes(&mut self, slot: u16, out: &mut LootTakes) {
        if let Some(t) = self.drops.takes.get_mut(usize::from(slot)) {
            out.absorb(t);
        }
    }

    /// Avatar `slot` took an item of another character that no save has told yet.
    pub fn owes_loot_takes(&self, slot: u16) -> bool {
        self.drops
            .takes
            .get(usize::from(slot))
            .is_some_and(|t| !t.is_empty())
    }

    /// Sets the open market listings of a joined avatar (its record, §13.7).
    pub fn set_market_open(&mut self, slot: u16, open: u16) {
        self.market.set_open(usize::from(slot), open);
    }

    /// Open market listings of avatar `slot`, as the sim counts them.
    pub fn market_open(&self, slot: u16) -> u16 {
        self.market.open(usize::from(slot))
    }

    /// Drains the pending market operations of avatar `slot` into `out` (a save, P21).
    pub fn drain_market(&mut self, slot: u16, out: &mut [MarketEntry]) -> usize {
        self.market.drain(slot, out)
    }

    /// Drains the pending mail claims of avatar `slot` into `out` (a save, P21).
    pub fn drain_mail_claims(&mut self, slot: u16, out: &mut [MailClaim]) -> usize {
        self.mail.drain(slot, out)
    }

    /// Fills the mailbox of a joined avatar from its record (the unclaimed mail at entry).
    pub fn set_mailbox(&mut self, slot: u16, mailbox: &Mailbox) {
        let a = usize::from(slot);
        for h in mailbox.heads.iter().filter(|h| h.used) {
            let mut m = MailDelivery {
                id: h.id,
                kind: h.kind,
                gold: h.gold,
                ..MailDelivery::EMPTY
            };
            for (k, &p) in h.items.iter().enumerate() {
                m.items[k] = mailbox.pool.get(usize::from(p)).copied().flatten();
            }
            mail::deliver(self, a, &m);
        }
    }

    /// Puts a mail the node received (`mmo:mail:<id>`) into avatar `slot`'s mailbox;
    /// false when it is there already, was taken in this room or does not fit.
    pub fn deliver_mail(&mut self, slot: u16, m: &MailDelivery) -> bool {
        self.keep_for_next_tick();
        mail::deliver(self, usize::from(slot), m)
    }

    /// The player of avatar `slot` is gone (its link was lost): the avatar stops, and a dungeon door
    /// does not take it in while it only stands there (§7.1).
    pub fn unattended(&mut self, slot: u16) {
        self.apply(&[ZoneCommand {
            avatar: slot,
            kind: ZoneCommandKind::Stop,
        }]);
        zones::unattended(self, usize::from(slot));
    }

    /// Moves avatar `slot` for a GM (P31): it stops what it does and appears at the walkable
    /// point nearest `(x, z)`. False when it cannot be moved.
    pub fn gm_teleport(&mut self, slot: u16, x: f32, z: f32) -> bool {
        if !zones::relocate(self, usize::from(slot), x, z) {
            return false;
        }
        self.apply(&[ZoneCommand {
            avatar: slot,
            kind: ZoneCommandKind::Stop,
        }]);
        true
    }

    /// The mailbox of avatar `slot`.
    pub fn mailbox(&self, slot: u16) -> Option<&Mailbox> {
        let a = usize::from(slot);
        self.avatars
            .used
            .get(a)
            .copied()
            .unwrap_or(false)
            .then(|| self.mail.mailbox(a))
            .flatten()
    }

    /// Spawns a content NPC at `(x, z)`, returning its `npcs.list` index (`None` when full).
    pub fn spawn_npc(&mut self, npc: NpcId, x: f32, z: f32) -> Option<u16> {
        if self.npcs.list.len() >= MAX_NPCS {
            return None;
        }
        let idx = self.npcs.list.len() as u16;
        self.npcs.list.push(crate::zone::state::NpcSlot {
            npc: Some(npc),
            role: 0xFF,
            site: NONE,
            x,
            z,
            yaw: 0.0,
            owner: NONE,
            party: 0,
            group: NONE,
        });
        Some(idx)
    }

    /// Removes avatar `slot` (left the zone or disconnected).
    pub fn leave(&mut self, slot: u16) {
        let i = slot as usize;
        if !self.avatars.used.get(i).copied().unwrap_or(false) {
            return;
        }
        self.avatars.used[i] = false;
        self.avatars.count -= 1;
        loot::forget(self, slot);
        book::clear(self, slot as usize);
        vendors::forget(self, slot);
        trade::forget(self, slot);
        stakes::reset(self, i);
        skills::leave(self, slot);
        quests::forget(self, i);
        register::reset(self, i);
        scrapers::left(self, i);
        pvp::forget(self, i);
        arena::forget(self, i);
        pets::leave(self, i);
        nemesis::forget(self, i);
        typing::leave(self, i);
        for m in 0..self.monsters.used.len() {
            if !self.monsters.used[m] {
                continue;
            }
            self.monsters.threat[m].forget(slot);
            if self.monsters.ai[m].target == slot {
                self.monsters.ai[m].target = NONE;
            }
        }
    }

    /// Sets the party id of an avatar (0 = none). Parties share xp (§8.4).
    pub fn set_party(&mut self, slot: u16, party: u16) {
        if let Some(p) = self.avatars.party.get_mut(slot as usize) {
            *p = party;
        }
    }

    /// Sets the night factor (0 = day, 1 = night).
    pub fn set_night(&mut self, night: f32) {
        self.night = night.clamp(0.0, 1.0);
    }

    /// Sets the shared world clock before a tick (M15): world hour, world day and the night
    /// factor from `stakes::night_factor`. `set_night` overrides the factor.
    pub fn set_clock(&mut self, unix_ms: u64) {
        stakes::set_clock(self, unix_ms);
    }

    /// Replaces what avatar `slot` owns beyond its sheet (a save was applied).
    pub fn set_goods(&mut self, slot: u16, goods: &vendors::Goods) {
        vendors::set_goods(self, slot, goods);
    }

    /// Puts the satchel of a loaded save back on the ground.
    pub fn restore_satchel(&mut self, slot: u16, x: f32, z: f32, n: u32) -> bool {
        stakes::restore_satchel(self, slot, x, z, n)
    }

    /// Starts the item uid counter of this zone at `uid = block << 40` (§8.6). The room calls it
    /// once, with its own block, before the first tick.
    pub fn set_uid_block(&mut self, block: u32) {
        self.next_uid = (u64::from(block) << 40) | 1;
    }

    /// Trades committed by the last tick (both sides moved; the room saves them as a pair).
    pub fn trade_commits(&self) -> &[TradeCommit] {
        &self.trade.commits
    }

    /// Trades of this world commit only after a save of what is given (§16.2). Off by default.
    pub fn set_trade_after_save(&mut self, on: bool) {
        self.trade.after_save = on;
    }

    /// No trade commits while `hold`: saves queued before it are not written yet.
    pub fn hold_trades(&mut self, hold: bool) {
        self.trade.hold = hold;
    }

    /// A confirmed trade waits for a save of avatar `slot`.
    pub fn trade_needs_save(&self, slot: u16) -> bool {
        trade::needs_save(self, slot)
    }

    /// Avatar `slot` was just saved as it is. True when its open trade offers items: the save of
    /// the trade must wait for this one.
    pub fn note_trade_save(&mut self, slot: u16) -> bool {
        trade::note_save(self, slot)
    }

    /// The trade table of avatar `slot`.
    pub fn trade_table(&self, slot: u16) -> Option<&TradeSlot> {
        trade::table(self, slot)
    }

    /// Sets what the save knows for waystone jumps (§7): `ways` the attuned zones
    /// (`zones::zone_bit`). Chapter gates read the quest log's story flags.
    pub fn set_transit(&mut self, slot: u16, ways: u64) {
        zones::set_transit(self, slot as usize, ways);
    }

    /// The transfer state of avatar `slot`.
    #[inline]
    pub fn transit(&self, slot: u16) -> Option<&Transit> {
        zones::transit(self, slot)
    }

    /// Avatars that left the zone in the last tick (§7.1); each stays frozen until the room
    /// calls [`ZoneWorld::leave`].
    #[inline]
    pub fn transfers(&self) -> &[TransferOut] {
        zones::transfers(self)
    }

    // -- pvp (P27) -----------------------------------------------------------------------

    /// Restores the PK state of avatar `slot` from its save (after [`ZoneWorld::set_quests`],
    /// which holds the points).
    pub fn set_pvp(&mut self, slot: u16, restore: &pvp::PvpRestore) {
        pvp::restore(self, slot, restore);
    }

    /// The PK state of avatar `slot` (saves: mode, decay, vendettas).
    #[inline]
    pub fn pvp(&self, slot: u16) -> Option<&pvp::PvpSlot> {
        pvp::slot(self, slot)
    }

    /// The PK points of avatar `slot`.
    #[inline]
    pub fn pk_points(&self, slot: u16) -> i16 {
        pvp::points(self, slot as usize)
    }

    /// The saved `pk_decay_s` of avatar `slot`.
    #[inline]
    pub fn pk_decay_s(&self, slot: u16) -> u32 {
        pvp::decay_s(self, slot as usize)
    }

    /// The server news of the last tick (mmo.md §11.1): bosses, rare finds, duels won.
    #[inline]
    pub fn news(&self) -> &[news::NewsEvent] {
        self.news.as_slice()
    }

    /// The achievements and collection book of avatar `slot` (mmo.md §12.9).
    #[inline]
    pub fn book(&self, slot: u16) -> book::BookLog {
        self.book
            .logs
            .get(usize::from(slot))
            .copied()
            .unwrap_or_default()
    }

    /// Restores the saved collection book of avatar `slot` and syncs derived achievements.
    pub fn set_book(&mut self, slot: u16, log: &book::BookLog) {
        book::restore(self, usize::from(slot), log);
    }

    /// `true` when avatar `slot` reached a book milestone this tick and should trigger a priority save.
    #[inline]
    pub fn book_priority(&self, slot: u16) -> bool {
        self.book
            .priority
            .get(usize::from(slot))
            .copied()
            .unwrap_or(false)
    }

    /// The player kills of the last tick (`pk_kills` rows).
    #[inline]
    pub fn pk_kills(&self) -> &[pvp::PkKill] {
        pvp::kills(self)
    }

    /// The name colour of avatar `slot` (§15.3).
    #[inline]
    pub fn name_colour(&self, slot: u16) -> pvp::NameColour {
        pvp::name_colour(self, slot)
    }

    /// Whether avatar `slot` rides its mount this tick (§13.3).
    #[inline]
    pub fn riding(&self, slot: u16) -> bool {
        mounts::riding(self, slot)
    }

    /// Avatar `a` is a Scraper (§11.9).
    #[inline]
    pub fn scraper(&self, a: u16) -> bool {
        scrapers::is(self, usize::from(a))
    }

    /// The player Scraper `a` is after or fighting (§11.9).
    #[inline]
    pub fn scraper_foe(&self, a: u16) -> Option<u16> {
        scrapers::foe_of(self, usize::from(a))
    }

    /// The name of avatar `b` for a `Target` or a `Cast`, when it is a live Scraper or the foe of
    /// one (§11.9): no other avatar can be named.
    pub fn avatar_ref(&self, b: u16) -> Option<MonsterRef> {
        scrapers::foe_ref(self, usize::from(b))
    }

    /// The avatar that avatar `a` has targeted by such a name.
    pub fn targeted_avatar(&self, a: u16) -> Option<u16> {
        scrapers::target(self, usize::from(a)).map(|b| b as u16)
    }

    /// Avatar `a` may hurt avatar `b` now (§15.1).
    #[inline]
    pub fn can_damage(&self, a: u16, b: u16) -> bool {
        pvp::can_damage(self, a as usize, b as usize)
    }

    /// Replaces what avatar `slot` found (a save was applied).
    pub fn set_journey(&mut self, slot: u16, journey: &discover::Journey) {
        discover::set_journey(self, slot, journey);
    }

    /// Replaces an avatar's character sheet (gear, tree or points changed) and recompiles.
    pub fn set_sheet(&mut self, slot: u16, sheet: &CharacterSheet) {
        let i = slot as usize;
        if self.avatars.used.get(i).copied().unwrap_or(false) {
            self.avatars.sheet[i] = *sheet;
            self.avatars.dirty[i] = true;
            combat::recompile(self, i, true);
        }
    }

    // -- house wars and arena (P28) ------------------------------------------------------

    /// The house holding this territory (§15.7), as the API decided it; `None` unheld.
    pub fn set_territory_owner(&mut self, owner: Option<u8>) {
        quests::set_territory_owner(self, owner);
    }

    /// The house holding this territory.
    pub fn territory_owner(&self) -> Option<u8> {
        quests::territory_owner(self)
    }

    /// This channel's score of the war running or last run here.
    pub fn war_report(&self) -> Option<quests::WarReport> {
        quests::war_report(self)
    }

    /// The capture points of this territory.
    pub fn war_points(&self) -> &[quests::Hook] {
        quests::war_points(self)
    }

    /// The house cup points avatar `slot` earned since the last call (§11.4): the room adds
    /// them to the next save.
    pub fn take_cup_points(&mut self, slot: u16) -> u32 {
        quests::take_cup_points(self, slot)
    }

    /// Puts avatar `slot` on side `team` of an arena match (§15.8), after its state was
    /// restored.
    pub fn set_arena_team(&mut self, slot: u16, team: u8) {
        arena::enlist(self, slot as usize, team);
    }

    /// The phase of an arena world's match.
    pub fn arena_phase(&self) -> Option<arena::ArenaPhase> {
        arena::phase(self)
    }

    /// How the arena match ended, once it has.
    pub fn arena_result(&self) -> Option<arena::ArenaResult> {
        arena::result(self)
    }

    // -- quests (P15) --------------------------------------------------------------------

    /// Places this world in content zone `zone`: its areas, content NPCs, world events and
    /// training spots. The room calls it once, before the first tick.
    pub fn set_zone(&mut self, zone: rb_sim_content::ids::ZoneId) {
        quests::set_zone(self, zone);
        spots::set_zone(self, zone);
    }

    /// Configures this world as a dedicated event instance (`ev:<zx>:<zz>:…`, P23): `event`
    /// runs once, from minute `opens_min` (unix ms / 60 000) of the clock.
    pub fn set_event_instance(&mut self, event: rb_sim_content::ids::EventId, opens_min: u32) {
        quests::set_event_instance(self, event, opens_min);
    }

    /// Replaces the quest log of avatar `slot` (a save was loaded).
    pub fn set_quests(&mut self, slot: u16, log: &QuestLog) {
        quests::set_log(self, slot, log);
    }

    /// The quest log of avatar `slot` (saves, `OwnerState`).
    #[inline]
    pub fn quests(&self, slot: u16) -> Option<&QuestLog> {
        quests::log(self, slot)
    }

    /// The done and open quest sets of avatar `slot`'s journal (`quests::journal`).
    pub fn quest_journal(
        &self,
        slot: u16,
        done: &mut quests::QuestBits,
        open: &mut quests::QuestBits,
    ) -> bool {
        quests::journal(self, slot, done, open)
    }

    /// The highest world tier avatar `slot` may pick (§14.1), for its save.
    pub fn tier_allowed(&self, slot: u16) -> u8 {
        if self.quests(slot).is_none() {
            return 1;
        }
        endgame::allowed_tier(self, usize::from(slot))
    }

    /// The dialogue avatar `slot` has open.
    #[inline]
    pub fn dialogue(&self, slot: u16) -> Option<&quests::DialogueView> {
        quests::dialogue(self, slot)
    }

    /// The bounty board's offers for avatar `slot`.
    pub fn quest_board(&self, slot: u16) -> [Option<quests::Offer>; quests::BOARD_SLOTS] {
        quests::board(self, slot)
    }

    /// The world events of this zone.
    #[inline]
    pub fn quest_runs(&self) -> &[quests::EventRun] {
        quests::runs(self)
    }

    /// Zone changes the last tick's quests asked for (P12 runs them).
    #[inline]
    pub fn quest_requests(&self) -> &[QuestRequest] {
        &self.quests.requests
    }

    /// A quest event from outside the sim's own systems (a dungeon or rift cleared, a craft, a
    /// PvP kill); it counts in the next tick.
    pub fn push_quest_event(&mut self, e: QuestEvent) {
        quests::external(self, e);
    }

    /// Starts world event `e` now (a GM, a test).
    pub fn start_event(&mut self, e: rb_sim_content::ids::EventId) -> bool {
        quests::start_event(self, e)
    }

    /// A world flag of this zone (set by events).
    #[inline]
    pub fn world_flag(&self, flag: u16) -> bool {
        quests::world_flag(self, flag)
    }

    /// Version counter bumped whenever `world_flags` or `world_counters` changes.
    #[inline]
    pub fn world_state_version(&self) -> u32 {
        self.quests.world_version
    }

    /// The world flags and counters of this zone, as they are saved (§5.4).
    pub fn world_state(&self) -> quests::WorldState {
        quests::world_state(self)
    }

    /// Restores the saved world state of this zone (`mmo:zone:<realm>:<zone_key>:state`, P23).
    pub fn set_world_state(&mut self, state: &quests::WorldState) {
        quests::set_world_state(self, state);
    }

    /// Spawns one monster (dungeon rooms, quest spawns, tests).
    pub fn spawn_monster(
        &mut self,
        def: MonsterId,
        rank: MonsterRank,
        level: u8,
        x: f32,
        z: f32,
    ) -> Option<MonsterRef> {
        spawner::spawn_monster(self, def, rank, level, x, z, 0)
    }

    /// Spawns a content spawn group (`spawn_groups.json`) around `(x, z)`; monsters without a
    /// fixed level get `level`. Returns how many monsters spawned.
    pub fn spawn_group(&mut self, group: usize, x: f32, z: f32, level: u8) -> u16 {
        spawner::spawn_group(self, group, x, z, level)
    }

    /// Debug kit: runs `op` on avatar `slot` (`docs/debug-kit.md`). Called between ticks: what the
    /// op reports (a level up, a spawn) is kept for the next tick's events.
    #[cfg(feature = "debug-tools")]
    pub fn debug_apply(
        &mut self,
        slot: u16,
        op: &crate::zone::systems::debug::DebugOp,
    ) -> crate::zone::systems::debug::DebugOutcome {
        self.keep_for_next_tick();
        crate::zone::systems::debug::apply(self, usize::from(slot), op)
    }

    /// Latches commands. Invalid ones (free slot, dead or leaving avatar, stale target) are
    /// ignored.
    pub fn apply(&mut self, cmds: &[ZoneCommand]) {
        vendors::latch(self, cmds);
        trade::latch(self, cmds);
        for c in cmds {
            let i = c.avatar as usize;
            if !self.avatars.used.get(i).copied().unwrap_or(false)
                || self.avatars.life[i].dead
                || zones::leaving(self, i)
            {
                continue;
            }
            if register::is_active_command(&c.kind) {
                register::mark_active(self, i);
            }
            match c.kind {
                ZoneCommandKind::Input(mut f) => {
                    if !f.move_x.is_finite() || !f.move_z.is_finite() {
                        f = InputFrame::default();
                    }
                    self.avatars.act[i].input = f;
                }
                ZoneCommandKind::Target { target, pursue } => match target {
                    Some(t) if crate::zone::systems::monster_ref_live(self, t) => {
                        let act = &mut self.avatars.act[i];
                        // A click on the foe already targeted (same slot and generation) keeps a skill queued or
                        // buffered during a wind-up; only a new target drops it.
                        let same = act.target == Some(t);
                        act.target = Some(t);
                        act.pursue = pursue;
                        if !same {
                            skills::clear_queue(self, i);
                        }
                    }
                    // A Scraper, or a Scraper's foe; a stale or wrong name does nothing.
                    Some(t) => {
                        scrapers::want_target(self, i, t, pursue);
                    }
                    None => {
                        let act = &mut self.avatars.act[i];
                        act.target = None;
                        act.pursue = false;
                        skills::clear_queue(self, i);
                    }
                },
                ZoneCommandKind::Stop => {
                    progression::want_stand(self, i);
                    let act = &mut self.avatars.act[i];
                    act.input = InputFrame::default();
                    act.target = None;
                    act.pursue = false;
                    skills::clear_queue(self, i);
                }
                // Latched by `vendors::latch`.
                ZoneCommandKind::PickUp { .. }
                | ZoneCommandKind::Inventory(_)
                | ZoneCommandKind::Progress(_)
                | ZoneCommandKind::Vendor { .. }
                | ZoneCommandKind::Trade(_)
                | ZoneCommandKind::Craft(_)
                | ZoneCommandKind::Market(_)
                | ZoneCommandKind::Mail(_) => {}
                ZoneCommandKind::Cast(req) => {
                    progression::want_stand(self, i);
                    skills::want_cast(self, i, req);
                }
                ZoneCommandKind::Evade { dir_x, dir_z } => {
                    progression::want_stand(self, i);
                    skills::want_evade(self, i, dir_x, dir_z);
                }
                ZoneCommandKind::Tonic(tonic) => skills::want_tonic(self, i, tonic),
                ZoneCommandKind::Quest(op) => quests::latch(self, c.avatar, op),
                ZoneCommandKind::Travel { zx, zz } => zones::want_travel(self, i, zx, zz),
                ZoneCommandKind::Pvp(op) => pvp::latch(self, i, op),
                ZoneCommandKind::Endgame(op) => endgame::latch(self, i, op),
                ZoneCommandKind::Pet(o) => pets::want_order(self, i, o),
                ZoneCommandKind::Typing { on } => typing::want(self, i, on),
                ZoneCommandKind::Hunt { target } => scrapers::want_hunt(self, i, target),
            }
        }
    }

    /// Call before anything outside the tick that reports to the client: the events raised from
    /// here on stay for the next tick, which would otherwise clear them unpublished.
    fn keep_for_next_tick(&mut self) {
        // At most `MAX_EVENTS`.
        let published = self.events.as_slice().len() as u32;
        self.keep_from.get_or_insert(published);
    }

    /// Runs one tick (§8.3).
    pub fn tick(&mut self) {
        match self.keep_from.take() {
            Some(n) => self.events.forget(n as usize),
            None => self.events.clear(),
        }
        #[cfg(feature = "debug-tools")]
        crate::zone::systems::debug::tick_god(self);
        pvp::begin(self);
        skills::run_actions(self);
        movement::run(self);
        zones::run(self);
        ai::run(self);
        specials::run_hazards(self);
        skills::run(self);
        pets::run(self);
        companion::run(self);
        allies::run(self);
        combat::run(self);
        status::run(self);
        pvp::run(self);
        arena::run(self);
        loot::run(self);
        vendors::run(self);
        trade::run(self);
        discover::run(self);
        stakes::run(self);
        progression::run(self);
        spawner::run(self);
        endgame::run(self);
        rift::run(self);
        quests::run(self);
        register::run(self);
        respawn::run(self);
        typing::run(self);
        scrapers::run(self);
        self.tick += 1;
    }

    // -- read side ------------------------------------------------------------------------

    /// The content the world runs on.
    #[inline]
    pub fn content(&self) -> &'static ContentDb {
        self.db
    }

    /// The training spots of the content zone and the packs they hold.
    #[inline]
    pub fn training_spots(&self) -> &[spots::Spot] {
        self.spots.list()
    }

    #[inline]
    pub fn tick_count(&self) -> u64 {
        self.tick
    }

    #[inline]
    pub fn dt(&self) -> f32 {
        self.dt
    }

    #[inline]
    pub fn config(&self) -> &ZoneConfig {
        &self.cfg
    }

    #[inline]
    pub fn night(&self) -> f32 {
        self.night
    }

    #[inline]
    pub fn terrain(&self) -> &ZoneTerrain {
        &self.terrain
    }

    /// Effective maximum resource of avatar `slot` after subtracting any active reserve.
    #[inline]
    pub fn effective_max_resource(&self, slot: u16) -> f32 {
        crate::zone::systems::switches::max_resource(self, usize::from(slot))
    }

    /// The Register state of avatar `slot` (`Journal`).
    #[inline]
    pub fn register_view(&self, slot: u16) -> register::RegisterView {
        register::view(self, slot)
    }

    #[inline]
    pub fn avatars(&self) -> &Avatars {
        &self.avatars
    }

    #[inline]
    pub fn monsters(&self) -> &Monsters {
        &self.monsters
    }

    #[inline]
    pub fn npcs(&self) -> &Npcs {
        &self.npcs
    }

    #[inline]
    pub fn hazards(&self) -> &Hazards {
        &self.hazards
    }

    /// The drops on the ground.
    #[inline]
    pub fn drops(&self) -> &[loot::Drop] {
        &self.drops.list
    }

    /// The purse and buy-back list of avatar `slot`.
    #[inline]
    pub fn goods(&self, slot: u16) -> Option<&vendors::Goods> {
        vendors::goods(self, slot)
    }

    /// What avatar `slot` found.
    #[inline]
    pub fn journey(&self, slot: u16) -> Option<&discover::Journey> {
        discover::journey(self, slot)
    }

    /// The gold avatar `slot` dropped on its last death.
    #[inline]
    pub fn satchel(&self, slot: u16) -> Option<&stakes::Satchel> {
        stakes::satchel(self, slot)
    }

    /// Results of the inventory and vendor operations the last tick ran.
    #[inline]
    pub fn outcomes(&self) -> &[Outcome] {
        &self.ops.results
    }

    /// Events of the last tick.
    #[inline]
    pub fn events(&self) -> &[ZoneEvent] {
        self.events.as_slice()
    }

    #[inline]
    pub fn events_dropped(&self) -> u32 {
        self.events.dropped
    }

    /// The live handle of monster `slot`.
    pub fn monster_ref(&self, slot: u16) -> Option<MonsterRef> {
        let i = slot as usize;
        (self.monsters.used.get(i).copied().unwrap_or(false) && !self.monsters.life[i].dead).then(
            || MonsterRef {
                slot,
                generation: self.monsters.generation[i],
            },
        )
    }

    /// Live monsters.
    pub fn monster_count(&self) -> usize {
        self.monsters.used.len() - self.monsters.free.len()
    }

    /// Hash of the simulation state, for tests and replays (§8.5).
    pub fn state_hash(&self) -> u64 {
        let mut h = StateHasher::new();
        h.u64(self.tick);
        h.f32(self.night);
        for s in self.rng_ai.state().iter().chain(
            self.rng_combat
                .state()
                .iter()
                .chain(self.rng_loot.state().iter()),
        ) {
            h.u32(*s);
        }
        for s in self.rng_spawn.state() {
            h.u32(s);
        }
        let a = &self.avatars;
        for i in 0..a.used.len() {
            if !a.used[i] {
                continue;
            }
            h.u32(i as u32);
            let mv = &a.mv[i];
            h.f32(mv.x);
            h.f32(mv.z);
            h.f32(mv.yaw);
            let l = &a.life[i];
            h.u32(u32::from(l.dead));
            h.f32(l.hp);
            h.f32(l.max_hp);
            h.f32(l.resource);
            h.f32(l.overflow);
            h.f32(l.no_burn);
            h.f32(l.barrier);
            h.f32(l.respawn);
            h.u32(a.progress[i].xp);
            h.u32(a.progress[i].kills);
            h.u32(a.progress[i].deaths);
            h.u32(u32::from(a.sheet[i].level));
            hash_statuses(&mut h, &a.statuses[i]);
        }
        let m = &self.monsters;
        for i in 0..m.used.len() {
            if !m.used[i] {
                continue;
            }
            h.u32(i as u32);
            h.u32(u32::from(m.generation[i]));
            h.u32(u32::from(m.info[i].def.0));
            h.u32(u32::from(m.info[i].level));
            let p = &m.pos[i];
            h.f32(p.x);
            h.f32(p.z);
            h.f32(p.yaw);
            let l = &m.life[i];
            h.u32(u32::from(l.dead));
            h.f32(l.hp);
            h.f32(l.barrier);
            h.u32(u32::from(l.shield) | u32::from(l.under) << 1);
            h.f32(l.frenzy);
            let ai = &m.ai[i];
            h.f32(ai.burst_t);
            h.u32(ai.state as u32);
            h.u32(u32::from(ai.target));
            h.f32(ai.cd);
            h.f32(ai.scd);
            h.u32(u32::from(ai.near));
            h.u32(u32::from(ai.phase));
            h.f32(ai.flee_t);
            h.u32(u32::from(ai.drips));
            for (t, v) in m.threat[i].entries {
                h.u32(u32::from(t));
                h.f32(v);
            }
            hash_statuses(&mut h, &m.statuses[i]);
        }
        for z in &self.hazards.list {
            h.u32(z.kind as u32);
            h.f32(z.x);
            h.f32(z.z);
            h.f32(z.left);
        }
        self.skills.hash(&mut h, &self.avatars.used);
        h.u32(self.npcs.list.len() as u32);
        allies::hash_state(&mut h, self);
        loot::hash_state(&mut h, self);
        vendors::hash_state(&mut h, self);
        discover::hash_state(&mut h, self);
        stakes::hash_state(&mut h, self);
        progression::hash_state(&mut h, self);
        crafting::hash_state(&mut h, self);
        market::hash_state(&mut h, self);
        mail::hash_state(&mut h, self);
        quests::hash_state(&mut h, self);
        zones::hash_state(&mut h, self);
        spots::hash_state(&mut h, self);
        pvp::hash_state(&mut h, self);
        arena::hash_state(&mut h, self);
        endgame::hash_state(&mut h, self);
        pets::hash(&mut h, self);
        companion::hash(&mut h, self);
        rift::hash_state(&mut h, self);
        nemesis::hash_state(&mut h, self);
        flood::hash_state(&mut h, self);
        golden_hour::hash_state(&mut h, self);
        scrapers::hash_state(&mut h, self);
        register::hash_state(&mut h, self);
        h.u64(self.unix_ms);
        h.finish()
    }
}

fn hash_statuses(h: &mut StateHasher, s: &Statuses) {
    h.u32(s.len() as u32);
    for st in s.as_slice() {
        h.u32(u32::from(st.id.0));
        h.f32(st.left);
        h.f32(st.potency);
        h.u32(u32::from(st.stacks));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_leash() {
        assert_eq!(ZoneConfig::overworld(1).leash(), 24.0);
        assert_eq!(ZoneConfig::dungeon(1).leash(), 60.0);
        assert!(!ZoneConfig::dungeon(1).spawning);
    }

    #[test]
    fn events_cap() {
        let mut e = ZoneEvents::new();
        for _ in 0..MAX_EVENTS + 3 {
            e.push(ZoneEvent::new(ZoneEventKind::Alert, 0, 0));
        }
        assert_eq!(e.as_slice().len(), MAX_EVENTS);
        assert_eq!(e.dropped, 3);
    }
}
