// Ported from Brushwild (MIT) src/game/types.ts — see THIRD_PARTY_NOTICES.md
//! `ZoneWorld` state (`docs/specs/mmo.md` §8.2). Each pool is a set of parallel arrays of small
//! component structs (struct-of-arrays by component), sized once in `ZoneWorld::new`.

use rb_sim_content::common::{Element, MonsterRank};
use rb_sim_content::ids::{MonsterId, NpcId, StatusId};

use crate::rpg::build::{Build, CharacterSheet};
use crate::rpg::damage::StatusInstance;
use crate::zone::systems::movement::{AvatarMove, InputFrame};

/// No avatar, monster or npc.
pub const NONE: u16 = u16::MAX;
/// The first [`MonsterRef`] slot past every monster: `AVATAR_REF | slot` names an avatar
/// (`systems::scrapers`). No monster lives there, so what looks for one finds none.
pub const AVATAR_REF: u16 = 1 << 15;
/// Statuses per actor (§8.1); a 9th replaces the one with the least time left.
pub const STATUS_SLOTS: usize = 8;
/// Monster threat table entries (§8.4).
pub const THREAT_SLOTS: usize = 4;
/// Elite affixes per monster.
pub const AFFIX_SLOTS: usize = 4;
/// Avatar slots covered by the kill-credit bitset.
pub const CREDIT_WORDS: usize = 2;

/// A monster slot and the generation it had when the handle was taken: a reused slot does not
/// match an old handle.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MonsterRef {
    pub slot: u16,
    pub generation: u16,
}

// ---------------------------------------------------------------------------------------------
// Statuses

/// Fixed list of active statuses.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Statuses {
    list: [StatusInstance; STATUS_SLOTS],
    len: u8,
}

const EMPTY_STATUS: StatusInstance = StatusInstance::new(StatusId(0), 0.0, 0.0, 0);

impl Default for Statuses {
    fn default() -> Self {
        Self::new()
    }
}

impl Statuses {
    pub const fn new() -> Self {
        Self {
            list: [EMPTY_STATUS; STATUS_SLOTS],
            len: 0,
        }
    }

    #[inline]
    pub fn as_slice(&self) -> &[StatusInstance] {
        &self.list[..self.len as usize]
    }

    #[inline]
    pub fn as_mut_slice(&mut self) -> &mut [StatusInstance] {
        &mut self.list[..self.len as usize]
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.len as usize
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[inline]
    pub fn has(&self, id: StatusId) -> bool {
        self.as_slice().iter().any(|s| s.id == id)
    }

    #[inline]
    pub fn find_mut(&mut self, id: StatusId) -> Option<&mut StatusInstance> {
        self.as_mut_slice().iter_mut().find(|s| s.id == id)
    }

    #[inline]
    pub fn get(&self, id: StatusId) -> Option<&StatusInstance> {
        self.as_slice().iter().find(|s| s.id == id)
    }

    /// Adds `s`; when full, the status with the least time left gives way.
    pub fn push(&mut self, s: StatusInstance) {
        let n = self.len as usize;
        if n < STATUS_SLOTS {
            self.list[n] = s;
            self.len += 1;
            return;
        }
        let mut lo = 0;
        for i in 1..STATUS_SLOTS {
            if self.list[i].left < self.list[lo].left {
                lo = i;
            }
        }
        self.list[lo] = s;
    }

    /// Removes `id`; true when it was present.
    pub fn remove(&mut self, id: StatusId) -> bool {
        let before = self.len;
        self.retain(|s| s.id != id);
        self.len != before
    }

    /// Keeps the order of the kept entries (the reference's `filter`).
    pub fn retain(&mut self, mut keep: impl FnMut(&StatusInstance) -> bool) {
        let mut w = 0;
        for r in 0..self.len as usize {
            if keep(&self.list[r]) {
                self.list[w] = self.list[r];
                w += 1;
            }
        }
        self.len = w as u8;
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }
}

// ---------------------------------------------------------------------------------------------
// Avatars

/// Hit points and other numbers that change in a fight.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct AvatarLife {
    pub dead: bool,
    pub hp: f32,
    pub max_hp: f32,
    pub resource: f32,
    pub barrier: f32,
    pub invuln: f32,
    /// Seconds since the avatar last took damage (`calm` in `player.ts`).
    pub calm: f32,
    /// Seconds since a hit last took life (no cast caps it, unlike `calm`): the `unhurt` rule.
    pub hurt_t: f32,
    /// Seconds since the last cast: a `decay` rule with `idle: cast`.
    pub cast_t: f32,
    /// Seconds of the `overflow` rule left (Overheat); at 0 the resource empties.
    pub overflow: f32,
    /// Seconds until a companion hit gives resource again (`on_pet_hit`).
    pub pet_icd: f32,
    /// Seconds in which a cast made while overflowing does not burn (`noBurn`, `overheat`).
    pub no_burn: f32,
    /// Seconds left until the respawn (`respawn` in `combat.ts`).
    pub respawn: f32,
    /// Inside a safe area: monsters ignore the avatar.
    pub safe: bool,
}

/// What the avatar is doing: the latched input, the target and the basic attack in progress.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct AvatarAct {
    pub input: InputFrame,
    pub target: Option<MonsterRef>,
    /// Walk to the target and keep attacking it.
    pub pursue: bool,
    pub cast: Option<Cast>,
}

/// A basic attack in progress (`p.cast` in `skills.ts`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cast {
    pub t: f32,
    pub dur: f32,
    pub hit_at: f32,
    pub struck: bool,
    pub target: MonsterRef,
}

/// Xp and tallies.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct AvatarProgress {
    pub xp: u32,
    pub kills: u32,
    pub deaths: u32,
}

/// Avatar pool (`avatars (128)` of §8.2).
#[derive(Clone, Debug)]
pub struct Avatars {
    pub used: Vec<bool>,
    pub mv: Vec<AvatarMove>,
    pub life: Vec<AvatarLife>,
    pub act: Vec<AvatarAct>,
    pub statuses: Vec<Statuses>,
    pub sheet: Vec<CharacterSheet>,
    pub build: Vec<Build>,
    /// The build must be compiled again (gear, tree, level or a status with stat mods changed).
    pub dirty: Vec<bool>,
    pub progress: Vec<AvatarProgress>,
    /// Party id; 0 is no party.
    pub party: Vec<u16>,
    /// Where the avatar respawns (its attuned waystone).
    pub home: Vec<(f32, f32)>,
    pub count: u16,
}

// ---------------------------------------------------------------------------------------------
// Monsters

/// Fixed numbers of a spawned monster.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct MonsterInfo {
    pub def: MonsterId,
    pub rank: MonsterRank,
    pub level: u8,
    pub affixes: [u8; AFFIX_SLOTS],
    pub affix_len: u8,
    /// Bit `i` set: elite affix row `i` is present.
    pub affix_mask: u8,
    pub atk: f32,
    pub xp: u32,
    pub armor: f32,
    /// Damage reduction (`dr`): `taken = 1 - dr`.
    pub dr: f32,
    pub radius: f32,
    /// Affix products (`Combat.affixNumbers`).
    pub speed_mul: f32,
    pub cd_mul: f32,
    /// Only this avatar may fight it (quest spawns, §12.4).
    pub personal_to: u16,
    /// With `personal_to`: every avatar of this party may fight it too (0 = the owner alone).
    pub party_to: u16,
    /// The spawn group a quest action spawned it from (`despawn`, defend waves), or [`NONE`].
    pub group: u16,
    pub resident: bool,
    /// Spawned by the ambient spawner: despawns far from every avatar.
    pub ambient: bool,
}

impl MonsterInfo {
    #[inline]
    pub fn elite(&self) -> bool {
        self.rank != MonsterRank::Normal
    }

    #[inline]
    pub fn boss(&self) -> bool {
        self.rank == MonsterRank::Boss
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct MonsterPos {
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    /// Height above the ground while leaping.
    pub lift: f32,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct MonsterLife {
    pub dead: bool,
    pub death_t: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub barrier: f32,
    pub guard: bool,
    /// A shield held up (bulwark): blows from the front are mostly blocked (variety.md).
    pub shield: bool,
    /// Underground (burrow): nothing can hurt it (variety.md).
    pub under: bool,
    /// Seconds of frenzy left: faster and quicker to strike again (variety.md).
    pub frenzy: f32,
    /// Seconds since it was last damaged (`calmT`).
    pub calm_t: f32,
}

impl MonsterLife {
    /// Drops every stance a special holds (a stun, a new phase, a reset).
    #[inline]
    pub fn drop_stances(&mut self) {
        self.guard = false;
        self.shield = false;
        self.under = false;
    }
}

/// The reference `AIState` states.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u8)]
pub enum AiState {
    #[default]
    Idle = 0,
    Chase = 1,
    Attack = 2,
    Special = 3,
    Home = 4,
}

/// The reference `m.ai`.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct MonsterAi {
    pub state: AiState,
    pub hx: f32,
    pub hz: f32,
    pub gx: f32,
    pub gz: f32,
    pub going: bool,
    pub timer: f32,
    pub cd: f32,
    pub scd: f32,
    /// Its current or last special is the row's `near_special`.
    pub near: bool,
    pub stun: f32,
    pub provoked: bool,
    pub struck: bool,
    pub phase: u8,
    pub phase_t: f32,
    pub push_x: f32,
    pub push_z: f32,
    pub affix_t: f32,
    /// The current target avatar, or [`NONE`].
    pub target: u16,
    /// The basic attack: `action_t` runs 0 → 1 over `action_dur`.
    pub action: bool,
    pub action_t: f32,
    pub action_dur: f32,
    /// The world tier's own boss phase began (§14.1).
    pub tier_phase: bool,
    /// The grudge key affix already raised this elite (§14.2).
    pub grudge: bool,
    /// Seconds to the next arena burst of the active boss phase (variety.md).
    pub burst_t: f32,
    /// The tamer companion it fights (`pets`): pool slot + 1, 0 for none, with that slot's
    /// generation and the threat the companion drew.
    pub pet: u16,
    pub pet_gen: u16,
    pub pet_threat: f32,
    /// Its current attack is on the companion, not on `target`.
    pub on_pet: bool,
    /// A fleeing treasure creature (`SpecialKind::Flee`): seconds since it took fright, to its
    /// vanishing at the special's `life`, and the drops it has spilled so far.
    pub flee_t: f32,
    pub drips: u8,
}

/// One state for every special (`LeapState`, `ChargeState`, `TimedState`, `GuardState`).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct SpecialState {
    pub phase: u8,
    pub t: f32,
    pub wind: f32,
    pub r: f32,
    pub vx: f32,
    pub vz: f32,
    pub left: f32,
    pub lx: f32,
    pub lz: f32,
    pub stuck: f32,
    pub done: bool,
    pub warned: bool,
}

/// Threat table (§8.4): `(avatar, threat)` with `NONE` for an empty entry.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Threat {
    pub entries: [(u16, f32); THREAT_SLOTS],
    /// Avatars that damaged the monster (kill credit).
    pub credit: [u64; CREDIT_WORDS],
}

impl Default for Threat {
    fn default() -> Self {
        Self {
            entries: [(NONE, 0.0); THREAT_SLOTS],
            credit: [0; CREDIT_WORDS],
        }
    }
}

impl Threat {
    /// Adds `amount` of threat for `avatar`; a full table replaces its lowest entry when the new
    /// value is higher.
    pub fn add(&mut self, avatar: u16, amount: f32) {
        if amount <= 0.0 {
            return;
        }
        let mut free = None;
        let mut low = 0;
        for i in 0..THREAT_SLOTS {
            let (a, t) = self.entries[i];
            if a == avatar {
                self.entries[i].1 = t + amount;
                return;
            }
            if a == NONE {
                if free.is_none() {
                    free = Some(i);
                }
            } else if t < self.entries[low].1 || self.entries[low].0 == NONE {
                low = i;
            }
        }
        if let Some(i) = free {
            self.entries[i] = (avatar, amount);
        } else if amount > self.entries[low].1 {
            self.entries[low] = (avatar, amount);
        }
    }

    #[inline]
    pub fn get(&self, avatar: u16) -> f32 {
        self.entries
            .iter()
            .find(|e| e.0 == avatar)
            .map_or(0.0, |e| e.1)
    }

    #[inline]
    pub fn credit(&mut self, avatar: u16) {
        let a = avatar as usize;
        if a < CREDIT_WORDS * 64 {
            self.credit[a / 64] |= 1 << (a % 64);
        }
    }

    #[inline]
    pub fn has_credit(&self, avatar: u16) -> bool {
        let a = avatar as usize;
        a < CREDIT_WORDS * 64 && self.credit[a / 64] & (1 << (a % 64)) != 0
    }

    /// Forgets `avatar` (it left the zone or died).
    pub fn forget(&mut self, avatar: u16) {
        for e in &mut self.entries {
            if e.0 == avatar {
                *e = (NONE, 0.0);
            }
        }
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.entries.iter().all(|e| e.0 == NONE)
    }
}

/// Monster pool (`monsters (768)` of §8.2).
#[derive(Clone, Debug)]
pub struct Monsters {
    pub used: Vec<bool>,
    pub generation: Vec<u16>,
    pub info: Vec<MonsterInfo>,
    pub pos: Vec<MonsterPos>,
    pub life: Vec<MonsterLife>,
    pub ai: Vec<MonsterAi>,
    pub sp: Vec<SpecialState>,
    pub statuses: Vec<Statuses>,
    pub threat: Vec<Threat>,
    /// Free slots, popped from the end. Capacity is the pool size, so it never grows.
    pub free: Vec<u16>,
    /// Spatial hash for separation: the first monster in a cell and the next in the same cell.
    pub cell_head: Vec<u16>,
    pub cell_next: Vec<u16>,
    pub cell_of: Vec<u32>,
}

// ---------------------------------------------------------------------------------------------
// NPCs, hazards

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct NpcSlot {
    pub npc: Option<NpcId>,
    /// The site role index (`SiteNpcRole`) for site NPCs, 0xFF otherwise.
    pub role: u8,
    /// Index of the site it belongs to in `ZoneTerrain::sites`, or [`NONE`].
    pub site: u16,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    /// A quest spawn seen only by this avatar (and `party`), or [`NONE`] (§12.4).
    pub owner: u16,
    pub party: u16,
    /// The spawn group it came from, or [`NONE`].
    pub group: u16,
}

impl NpcSlot {
    /// A slot nobody stands in (a despawned quest NPC); `spawn_group` reuses it.
    #[inline]
    pub const fn is_free(&self) -> bool {
        self.npc.is_none() && self.role == 0xFF && self.site == NONE
    }

    pub const FREE: NpcSlot = NpcSlot {
        npc: None,
        role: 0xFF,
        site: NONE,
        x: 0.0,
        z: 0.0,
        yaw: 0.0,
        owner: NONE,
        party: 0,
        group: NONE,
    };
}

#[derive(Clone, Debug)]
pub struct Npcs {
    pub list: Vec<NpcSlot>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum HazardKind {
    Cloud = 0,
    Shot = 1,
}

/// A monster cloud, fire patch or shot (`hazards.ts`; the missiles + areas pool of §8.2).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Hazard {
    /// Stable while the hazard lives (set by [`Hazards::push`]); the wire maps it to an entity id.
    pub id: u32,
    pub kind: HazardKind,
    pub src: MonsterRef,
    /// The source's attack, level and affixes when it was made (the source may die first).
    pub atk: f32,
    pub level: u8,
    pub affix_mask: u8,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vz: f32,
    pub r: f32,
    pub left: f32,
    pub mult: f32,
    pub tick: f32,
    pub next: f32,
    pub element: Element,
}

#[derive(Clone, Debug)]
pub struct Hazards {
    pub list: Vec<Hazard>,
    pub dropped: u32,
    pub(crate) next_id: u32,
}

impl Hazards {
    /// Appends `h` with the next id (the caller checked the capacity).
    pub(crate) fn push(&mut self, mut h: Hazard) {
        self.next_id = self.next_id.wrapping_add(1);
        h.id = self.next_id;
        self.list.push(h);
    }
}
