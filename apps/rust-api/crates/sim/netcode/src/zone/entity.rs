//! The `ZEntity` record (`docs/specs/mmo.md` §9.2) and the per-tick frame the room quantizes
//! from a `ZoneWorld` once, before encoding for every client.
//!
//! Wire ids: avatars `0..128` (the avatar slot), monsters `128..896` (the pool slot), NPCs
//! `896..960`, drops `960..1984`, monster hazards (clouds, shots) `1984..2240` and companions
//! `2240..4032` (the pet pool slot: the Tamer's avatar slot · 3 + entry, then every avatar's
//! 11 sketch soldiers; a story companion takes its avatar's first Tamer id, which a class
//! with a companion never fills). Drops and hazards have
//! stable world ids; an [`IdMap`] gives each a wire slot while it lives, with a generation bump
//! on reuse.

use rb_sim_world::zone::systems::allies;
use rb_sim_world::zone::systems::movement::CAST_SLOW;
use rb_sim_world::zone::systems::pets::PetState;
use rb_sim_world::zone::systems::pets::{PET_SLOTS, POOL_PER_AVATAR, Pets};
use rb_sim_world::zone::systems::pvp::NameColour;
use rb_sim_world::zone::{AiState, HazardKind, MAX_AVATARS, MAX_MONSTERS, NONE, ZoneWorld};

use crate::interest::GridItem;
use crate::zone::appearance::{
    BARE, GearLook, GearUpgrades, UPGRADE_SHIFT, gear_digest, gear_look, gear_upgrades,
    weapon_upgrade,
};
use crate::zone::info::EntityInfo;

pub const AVATAR_BASE: u16 = 0;
pub(crate) const MAX_AVATARS_U16: u16 = MAX_AVATARS as u16;
pub const MONSTER_BASE: u16 = AVATAR_BASE + MAX_AVATARS as u16;
pub const NPC_BASE: u16 = MONSTER_BASE + MAX_MONSTERS as u16;
const NPC_IDS: u16 = 64;
pub const DROP_BASE: u16 = NPC_BASE + NPC_IDS;
const DROP_IDS: u16 = 1024;
pub const HAZARD_BASE: u16 = DROP_BASE + DROP_IDS;
const HAZARD_IDS: u16 = 256;
/// The companion ids: the Tamer's [`PET_SLOTS`] per avatar slot, then the sketch soldiers. A
/// story companion has no ids of its own (they would pass the 12-bit field): it takes its
/// avatar's first Tamer id, free because the Tamer alone keeps a roster and has no story
/// companion.
pub const PET_BASE: u16 = HAZARD_BASE + HAZARD_IDS;
pub const PET_IDS: u16 = MAX_AVATARS as u16 * POOL_PER_AVATAR as u16;
/// The companions one avatar may have out at the HUD's roster: its pets and its story
/// companion.
pub const FRAME_PETS: usize = PET_SLOTS + Pets::COMPANIONS_PER_AVATAR;
/// Every wire id is below this (fits the 12-bit id field).
pub const ZONE_MAX_IDS: u16 = PET_BASE + PET_IDS;
const _: () = assert!(ZONE_MAX_IDS <= 1 << 12);
/// An avatar name on the wire, in bytes (UTF-8).
pub const NAME_MAX: usize = 24;

const NO_INDEX: u16 = u16::MAX;

/// Wire id of avatar slot `slot`.
#[inline]
pub const fn avatar_wire(slot: u16) -> u16 {
    AVATAR_BASE + slot
}

/// Wire id of monster slot `slot`.
#[inline]
pub const fn monster_wire(slot: u16) -> u16 {
    MONSTER_BASE + slot
}

/// Wire id of companion pool slot `slot`.
#[inline]
pub const fn pet_wire(slot: u16) -> u16 {
    PET_BASE + slot
}

/// The wire id of pet pool slot `pool`, of a pool whose story companions start at
/// `companion_base`: avatar `a`'s story companion takes the id of `a`'s first Tamer slot.
#[inline]
pub const fn pool_wire(pool: u16, companion_base: u16) -> u16 {
    if pool < companion_base {
        pet_wire(pool)
    } else {
        pet_wire((pool - companion_base) * PET_SLOTS as u16)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ZKind {
    Avatar = 0,
    Monster = 1,
    Npc = 2,
    Drop = 3,
    /// A monster shot.
    Missile = 4,
    /// A monster cloud or fire patch.
    Area = 5,
    /// A tamer companion.
    Pet = 6,
}

impl ZKind {
    pub const fn from_u8(v: u8) -> Option<Self> {
        Some(match v {
            0 => Self::Avatar,
            1 => Self::Monster,
            2 => Self::Npc,
            3 => Self::Drop,
            4 => Self::Missile,
            5 => Self::Area,
            6 => Self::Pet,
            _ => return None,
        })
    }
}

/// `ZEntity.flags` (16 bits).
pub mod zflags {
    pub const DEAD: u16 = 1 << 0;
    pub const CASTING: u16 = 1 << 1;
    pub const INVULN: u16 = 1 << 2;
    pub const ELITE: u16 = 1 << 3;
    pub const BOSS: u16 = 1 << 4;
    /// A companion that is a great beast (mmo.md §15.17). [`ELITE`]'s bit: only a monster sets
    /// that, the kind tells them apart.
    pub const GREAT: u16 = ELITE;
    /// An avatar of the Scrapers, the hostile faction (§11.9). [`ELITE`]'s bit: the kind tells
    /// them apart. With [`HOSTILE`] it is fighting the receiver.
    pub const SCRAPER: u16 = ELITE;
    /// The PK name colour (mmo.md §15.3, P27): neither white, `AGGRESSOR` orange (flagged or in
    /// FreeKill), `RED_NAME` red (1..=4 points), both dark red (5 or more).
    pub const RED_NAME: u16 = 1 << 5;
    pub const AGGRESSOR: u16 = 1 << 6;
    /// The avatar stands in a safe area.
    pub const SAFE: u16 = 1 << 7;
    /// A monster behind a barrier (the Warded affix, a boss phase): blows take that first and its life
    /// stands still. [`SAFE`]'s bit: only an avatar sets that, the kind tells them apart.
    pub const WARDED: u16 = SAFE;
    /// In the receiving client's party (set per client by the encoder).
    pub const PARTY: u16 = 1 << 8;
    /// Hostile to the receiving client.
    pub const HOSTILE: u16 = 1 << 9;
    /// Only the receiving client sees it (a personal spawn); on a drop: it fell for the receiving
    /// client (its roll, its throw), whoever may take it (set per client by the encoder).
    pub const PERSONAL: u16 = 1 << 10;
    pub const DASHING: u16 = 1 << 11;
    /// A monster guarding (blocking).
    pub const GUARD: u16 = 1 << 12;
    /// An avatar riding its mount (mmo.md §13.3). The bit is [`GUARD`]'s, which only monsters
    /// set: the 16 bits are all taken, and the kind tells them apart.
    pub const MOUNTED: u16 = GUARD;
    /// A drop with a minute or less left before it despawns (its label blinks). [`GUARD`]'s bit
    /// again: only a monster sets that, the kind tells them apart.
    pub const EXPIRING: u16 = GUARD;
    /// Stunned or frozen: the stick does nothing.
    pub const HELD: u16 = 1 << 13;
    /// Walking slowed to [`CAST_SLOW`] (casting). A cast made running is in `OwnerState` instead.
    pub const SLOWED: u16 = 1 << 14;
    /// Facing is locked (casting).
    pub const LOCK_YAW: u16 = 1 << 15;
}

/// `ZEntity.action`: the animation, with `action_t` its phase (`0..=255` of its length).
/// Drops carry their payload kind (gold 0, item 1, material 2, potion 3) instead.
pub mod zaction {
    pub const NONE: u8 = 0;
    pub const ATTACK: u8 = 1;
    pub const CAST: u8 = 2;
    pub const SPECIAL: u8 = 3;
    pub const DASH: u8 = 4;
    pub const DEATH: u8 = 5;
    pub const LEAP: u8 = 6;
}

/// One replicated zone entity, quantized (§9.2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZEntity {
    pub id: u16,
    pub generation: u8,
    pub kind: u8,
    /// Zone-local, 1/64 unit (origin = the zone minimum corner).
    pub x: u32,
    /// Zone-local world z.
    pub y: u32,
    pub vx: i16,
    pub vy: i16,
    /// `0..1024` of a turn.
    pub yaw: u16,
    /// Hit points as a fraction × 255 (0 when dead).
    pub hp: u8,
    pub flags: u16,
    pub action: u8,
    pub action_t: u8,
    /// Bit `i`: status id `i` (`< 16`) is on.
    pub status: u16,
}

impl GridItem for ZEntity {
    #[inline]
    fn grid_pos(&self) -> [u32; 2] {
        [self.x, self.y]
    }

    #[inline]
    fn grid_id(&self) -> u16 {
        self.id
    }
}

/// Zone-local quantization: 1/64 unit positions (18 bits, 4 096 units), 1/16 u/s velocities
/// (12 bits), 10-bit yaw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZoneQuant {
    pub origin: [f32; 2],
}

pub(crate) const POS_SCALE: f32 = 64.0;
pub(crate) const POS_BITS: u32 = 18;
pub(crate) const VEL_SCALE: f32 = 16.0;
pub(crate) const VEL_BITS: u32 = 12;
pub(crate) const YAW_BITS: u32 = 10;
const TAU: f32 = core::f32::consts::TAU;

impl ZoneQuant {
    pub const fn new(origin: (i32, i32)) -> Self {
        Self {
            origin: [origin.0 as f32, origin.1 as f32],
        }
    }

    #[inline]
    pub fn pos(&self, p: f32, axis: usize) -> u32 {
        let max = (1u32 << POS_BITS) - 1;
        (((p - self.origin[axis]) * POS_SCALE).round() as u32).min(max)
    }

    #[inline]
    pub fn vel(&self, v: f32) -> i16 {
        let half = 1i32 << (VEL_BITS - 1);
        ((v * VEL_SCALE).round() as i32).clamp(-half, half - 1) as i16
    }

    #[inline]
    pub fn yaw(&self, yaw: f32) -> u16 {
        let steps = 1i32 << YAW_BITS;
        (((yaw / TAU * steps as f32).round() as i32) & (steps - 1)) as u16
    }

    /// Quantized position → world units.
    #[inline]
    pub fn world(&self, q: u32, axis: usize) -> f32 {
        q as f32 / POS_SCALE + self.origin[axis]
    }

    #[inline]
    pub fn world_vel(&self, v: i16) -> f32 {
        f32::from(v) / VEL_SCALE
    }

    /// Radians, `0..τ`.
    #[inline]
    pub fn world_yaw(&self, yaw: u16) -> f32 {
        f32::from(yaw) * (TAU / (1u32 << YAW_BITS) as f32)
    }
}

#[inline]
fn fraction(v: f32, max: f32) -> u8 {
    // NaN counts as empty.
    if v.is_nan() || max.is_nan() || v <= 0.0 || max <= 0.0 {
        return 0;
    }
    ((v / max * 255.0).round() as u32).clamp(1, 255) as u8
}

#[inline]
fn phase(t: f32, dur: f32) -> u8 {
    if dur.is_nan() || dur <= 0.0 {
        return 0;
    }
    ((t / dur).clamp(0.0, 1.0) * 255.0).round() as u8
}

fn status_bits(s: &rb_sim_world::zone::state::Statuses) -> u16 {
    let mut bits = 0u16;
    for st in s.as_slice() {
        if st.id.0 < 16 {
            bits |= 1 << st.id.0;
        }
    }
    bits
}

// ---------------------------------------------------------------------------------------------
// IdMap

/// Stable wire slots for world ids that come and go (drops, hazards). `begin`, `keep` every
/// live key, `end`; then `slot` looks keys up. Allocation-free after `new`.
#[derive(Clone, Debug)]
pub struct IdMap {
    /// `(key, slot)` of this frame, sorted by key after `end`.
    cur: Vec<(u32, u16)>,
    prev: Vec<(u32, u16)>,
    free: Vec<u16>,
    generation: Vec<u8>,
    mark: Vec<u32>,
    epoch: u32,
}

const UNASSIGNED: u16 = u16::MAX;

impl IdMap {
    pub fn new(cap: u16) -> Self {
        let n = cap as usize;
        Self {
            cur: Vec::with_capacity(n),
            prev: Vec::with_capacity(n),
            // Popped from the back: slot 0 first.
            free: (0..cap).rev().collect(),
            generation: vec![0; n],
            mark: vec![0; n],
            epoch: 0,
        }
    }

    pub fn begin(&mut self) {
        core::mem::swap(&mut self.cur, &mut self.prev);
        self.cur.clear();
        self.epoch = self.epoch.wrapping_add(1);
    }

    /// Marks `key` live this frame. Keys past the capacity are not replicated.
    pub fn keep(&mut self, key: u32) {
        if self.cur.len() == self.cur.capacity() {
            return;
        }
        let slot = match self.prev.binary_search_by_key(&key, |e| e.0) {
            Ok(i) => {
                let s = self.prev[i].1;
                self.mark[s as usize] = self.epoch;
                s
            }
            Err(_) => UNASSIGNED,
        };
        self.cur.push((key, slot));
    }

    /// Frees the slots of keys gone since the last frame and gives new keys a slot.
    pub fn end(&mut self) {
        for &(_, s) in &self.prev {
            if self.mark[s as usize] != self.epoch {
                self.free.push(s);
            }
        }
        for e in &mut self.cur {
            if e.1 != UNASSIGNED {
                continue;
            }
            if let Some(s) = self.free.pop() {
                self.generation[s as usize] = self.generation[s as usize].wrapping_add(1);
                self.mark[s as usize] = self.epoch;
                e.1 = s;
            }
        }
        self.cur.retain(|e| e.1 != UNASSIGNED);
        self.cur.sort_unstable_by_key(|e| e.0);
    }

    /// The wire slot and generation of `key` (after `end`).
    #[inline]
    pub fn slot(&self, key: u32) -> Option<(u16, u8)> {
        self.cur.binary_search_by_key(&key, |e| e.0).ok().map(|i| {
            let s = self.cur[i].1;
            (s, self.generation[s as usize])
        })
    }

    pub fn len(&self) -> usize {
        self.cur.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cur.is_empty()
    }
}

// ---------------------------------------------------------------------------------------------
// ZoneFrame

/// The quantized zone of one tick and the per-avatar lists the encoder needs (§10). Built once
/// per tick with [`ZoneFrame::fill`]; every buffer is sized in `new`.
pub struct ZoneFrame {
    pub tick: u32,
    pub quant: ZoneQuant,
    /// The live entities of this tick (avatars, monsters, NPCs, drops, hazards in that order).
    pub list: Vec<ZEntity>,
    /// Wire id → index in `list`.
    index: Vec<u16>,
    /// Wire id → index in its world pool (drop and hazard list index, NPC index, slot).
    src: Vec<u16>,
    /// Wire id → the only avatar slot that sees it, or `NONE`.
    owner: Vec<u16>,
    /// Wire id → the party that sees it with its owner (0: the owner alone, §12.4).
    owner_party: Vec<u16>,
    prev_pos: Vec<[f32; 2]>,
    prev_gen: Vec<u8>,
    prev_live: Vec<bool>,
    avatar_gen: Vec<u8>,
    avatar_used: Vec<bool>,
    npc_gen: Vec<u8>,
    /// Who held each NPC slot last: content id, role, site and owner.
    npc_who: Vec<[u16; 4]>,
    /// The pet pool slot of the first story companion (the room's avatar slots · 3).
    companion_base: u16,
    drops: IdMap,
    hazards: IdMap,
    /// Per avatar slot: the target's wire id or `NONE`.
    target: Vec<u16>,
    /// Per avatar slot: party id (0 = none).
    party: Vec<u16>,
    /// Per avatar slot: the player a Scraper is engaged with, or `NONE` (§11.9); and whether any is.
    foe: Vec<u16>,
    hunts: bool,
    /// Monsters with avatar `a` in their threat table: `threat_items[threat_start[a]..[a+1]]`.
    threat_start: Vec<u16>,
    threat_items: Vec<u16>,
    /// Drop slot → the avatar whose roll or throw it was, public or not, or `NONE`.
    drop_by: Vec<u16>,
    /// The drops of each avatar slot (`drop_by`).
    own_start: Vec<u16>,
    own_items: Vec<u16>,
    names: Vec<[u8; NAME_MAX]>,
    name_len: Vec<u8>,
    looks: Vec<u32>,
    /// What each avatar wears this tick.
    gear: Vec<GearLook>,
    /// The upgrade level of each avatar's main-hand weapon this tick.
    upgrade: Vec<u8>,
    /// The upgrade levels of each avatar's drawn pieces this tick.
    upgrades: Vec<GearUpgrades>,
}

impl Default for ZoneFrame {
    fn default() -> Self {
        Self::new()
    }
}

impl ZoneFrame {
    pub fn new() -> Self {
        let n = ZONE_MAX_IDS as usize;
        let a = MAX_AVATARS;
        Self {
            tick: 0,
            quant: ZoneQuant::new((0, 0)),
            list: Vec::with_capacity(n),
            index: vec![NO_INDEX; n],
            src: vec![0; n],
            owner: vec![NONE; n],
            owner_party: vec![0; n],
            prev_pos: vec![[0.0; 2]; n],
            prev_gen: vec![0; n],
            prev_live: vec![false; n],
            avatar_gen: vec![0; a],
            avatar_used: vec![false; a],
            npc_gen: vec![0; usize::from(NPC_IDS)],
            npc_who: vec![[NONE; 4]; usize::from(NPC_IDS)],
            drops: IdMap::new(DROP_IDS),
            hazards: IdMap::new(HAZARD_IDS),
            target: vec![NONE; a],
            party: vec![0; a],
            foe: vec![NONE; a],
            hunts: false,
            threat_start: vec![0; a + 1],
            threat_items: vec![0; MAX_MONSTERS * 4],
            companion_base: 0,
            drop_by: vec![NONE; DROP_IDS as usize],
            own_start: vec![0; a + 1],
            own_items: vec![0; DROP_IDS as usize],
            names: vec![[0; NAME_MAX]; a],
            name_len: vec![0; a],
            looks: vec![0; a],
            gear: vec![BARE; a],
            upgrade: vec![0; a],
            upgrades: vec![0; a],
        }
    }

    /// A new avatar took slot `slot` (a join): its generation moves on, so clients that held
    /// the previous one get a full record and a new `EntityInfo`.
    pub fn bump_avatar(&mut self, slot: u16) {
        if let Some(g) = self.avatar_gen.get_mut(slot as usize) {
            *g = g.wrapping_add(1);
        }
    }

    /// The digest of what avatar `slot` wears in this frame.
    #[inline]
    pub fn gear_digest_of(&self, slot: u16) -> u16 {
        let s = slot as usize;
        self.gear.get(s).map_or(0, |g| {
            gear_digest(g, self.upgrades.get(s).copied().unwrap_or(0))
        })
    }

    /// The name (UTF-8, cut at `NAME_MAX` bytes on a char boundary) and look word
    /// (`rb_sim_content::items::pack_look`) of avatar `slot`.
    pub fn set_avatar_ident(&mut self, slot: u16, name: &[u8], look: u32) {
        let s = slot as usize;
        if s >= self.names.len() {
            return;
        }
        let n = name.len().min(NAME_MAX);
        self.names[s][..n].copy_from_slice(&name[..n]);
        self.name_len[s] = n as u8;
        self.looks[s] = look;
    }

    /// The live entity of wire id `id`.
    #[inline]
    pub fn get(&self, id: u16) -> Option<&ZEntity> {
        let i = *self.index.get(id as usize)?;
        self.list.get(i as usize)
    }

    /// The only avatar slot that may see `id`, or `NONE`.
    #[inline]
    pub fn owner(&self, id: u16) -> u16 {
        self.owner.get(id as usize).copied().unwrap_or(NONE)
    }

    /// Avatar `slot` of party `party` may see `id`: nobody owns it, it owns it, or it is in the
    /// party the quest spawn was made for (§10 visibility filter, §12.4).
    #[inline]
    pub fn visible_to(&self, id: u16, slot: u16, party: u16) -> bool {
        let owner = self.owner(id);
        owner == NONE
            || owner == slot
            || (party != 0 && self.owner_party.get(id as usize).copied() == Some(party))
    }

    #[inline]
    pub fn target_of(&self, slot: u16) -> u16 {
        self.target.get(slot as usize).copied().unwrap_or(NONE)
    }

    /// A Scraper is engaged with a player somewhere in the zone.
    #[inline]
    pub fn hunts(&self) -> bool {
        self.hunts
    }

    /// The avatar with wire id `id` is engaged with avatar `slot` (§11.9), one of them a Scraper.
    #[inline]
    pub fn fighting(&self, id: u16, slot: u16) -> bool {
        let foe = |s: u16| self.foe.get(usize::from(s)).copied().unwrap_or(NONE);
        let other = id - AVATAR_BASE;
        self.hunts && (foe(other) == slot || foe(slot) == other)
    }

    /// Drop `id` fell for avatar `slot`: its roll, its throw or its claim.
    #[inline]
    pub fn drop_of(&self, id: u16, slot: u16) -> bool {
        self.drop_by.get(usize::from(id.wrapping_sub(DROP_BASE))) == Some(&slot)
    }

    /// The party of avatar `slot`.
    #[inline]
    pub fn party_of(&self, slot: u16) -> u16 {
        self.party.get(slot as usize).copied().unwrap_or(0)
    }

    /// Monster wire ids with avatar `slot` in their threat table.
    pub fn threat_on(&self, slot: u16) -> &[u16] {
        let s = slot as usize;
        if s + 1 >= self.threat_start.len() {
            return &[];
        }
        &self.threat_items[self.threat_start[s] as usize..self.threat_start[s + 1] as usize]
    }

    /// The wire id of pet pool slot `pool` ([`pool_wire`]), or `None` when it has none.
    pub fn pet_pool_wire(&self, pool: u16) -> Option<u16> {
        let in_range = if pool < self.companion_base {
            pool < PET_IDS
        } else {
            usize::from(pool - self.companion_base) < MAX_AVATARS
        };
        in_range.then(|| pool_wire(pool, self.companion_base))
    }

    /// Wire ids of avatar `slot`'s companions that are in this frame (`NONE` for an empty one).
    /// The last entry is its story companion.
    pub fn pets_of(&self, slot: u16) -> [u16; FRAME_PETS] {
        let mut out = [NONE; FRAME_PETS];
        for (i, o) in out.iter_mut().enumerate() {
            if usize::from(slot) >= MAX_AVATARS {
                break;
            }
            let pool = if i < PET_SLOTS {
                slot * PET_SLOTS as u16 + i as u16
            } else {
                self.companion_base + slot
            };
            // The source says which of the two that share an id is in the frame.
            let id = pool_wire(pool, self.companion_base);
            if self.get(id).is_some() && self.src[usize::from(id)] == pool {
                *o = id;
            }
        }
        out
    }

    /// Wire ids of the drops that fell for avatar `slot`, public or not.
    pub fn own_drops(&self, slot: u16) -> &[u16] {
        let s = slot as usize;
        if s + 1 >= self.own_start.len() {
            return &[];
        }
        &self.own_items[self.own_start[s] as usize..self.own_start[s + 1] as usize]
    }

    /// The wire id of drop `id` (a `ZoneEventKind::LootDropped` value).
    pub fn drop_wire(&self, id: u32) -> Option<u16> {
        self.drops.slot(id).map(|(s, _)| DROP_BASE + s)
    }

    fn push(
        &mut self,
        e: ZEntity,
        src: u16,
        owner: u16,
        pos: [f32; 2],
        dt: f32,
        vel: Option<[f32; 2]>,
    ) {
        let id = e.id as usize;
        let mut e = e;
        let v = vel.unwrap_or_else(|| {
            if self.prev_live[id] && self.prev_gen[id] == e.generation && dt > 0.0 {
                [
                    (pos[0] - self.prev_pos[id][0]) / dt,
                    (pos[1] - self.prev_pos[id][1]) / dt,
                ]
            } else {
                [0.0; 2]
            }
        });
        e.vx = self.quant.vel(v[0]);
        e.vy = self.quant.vel(v[1]);
        self.index[id] = self.list.len() as u16;
        self.src[id] = src;
        self.owner[id] = owner;
        self.prev_pos[id] = pos;
        self.list.push(e);
    }

    /// Quantizes `w` (after its tick). The world's origin sets the quantization.
    pub fn fill(&mut self, w: &ZoneWorld) {
        self.tick = w.tick_count() as u32;
        self.quant = ZoneQuant::new(w.terrain().origin());
        let dt = w.dt();
        for e in &self.list {
            self.index[e.id as usize] = NO_INDEX;
            self.owner[e.id as usize] = NONE;
            self.owner_party[e.id as usize] = 0;
        }
        // Liveness of the last frame, for velocities.
        self.prev_live.fill(false);
        for i in 0..self.list.len() {
            let e = self.list[i];
            self.prev_live[e.id as usize] = true;
            self.prev_gen[e.id as usize] = e.generation;
        }
        self.list.clear();
        let q = self.quant;

        // Avatars.
        self.hunts = false;
        let av = w.avatars();
        for s in 0..MAX_AVATARS.min(av.used.len()) {
            let used = av.used[s];
            if used && !self.avatar_used[s] {
                self.avatar_gen[s] = self.avatar_gen[s].wrapping_add(1);
            }
            self.avatar_used[s] = used;
            self.target[s] = NONE;
            self.party[s] = 0;
            self.foe[s] = w.scraper_foe(s as u16).filter(|_| used).unwrap_or(NONE);
            self.hunts |= self.foe[s] != NONE;
            if !used {
                continue;
            }
            let equipment = &av.sheet[s].inventory.equipment;
            self.gear[s] = gear_look(w.content(), equipment);
            self.upgrade[s] = weapon_upgrade(equipment);
            self.upgrades[s] = gear_upgrades(equipment);
            let mv = &av.mv[s];
            let life = &av.life[s];
            let act = &av.act[s];
            let motion = w.avatar_motion(s as u16);
            self.target[s] = act
                .target
                .filter(|t| w.monster_ref(t.slot) == Some(*t))
                .map(|t| monster_wire(t.slot))
                .or_else(|| w.targeted_avatar(s as u16).map(avatar_wire))
                .unwrap_or(NONE);
            self.party[s] = av.party[s];
            let mut flags = 0u16;
            if life.dead {
                flags |= zflags::DEAD;
            }
            if act.cast.is_some() || motion.winding {
                flags |= zflags::CASTING;
            }
            if life.invuln > 0.0 {
                flags |= zflags::INVULN;
            }
            if life.safe {
                flags |= zflags::SAFE;
            }
            flags |= match w.name_colour(s as u16) {
                NameColour::White => 0,
                NameColour::Orange => zflags::AGGRESSOR,
                NameColour::Red => zflags::RED_NAME,
                NameColour::DarkRed => zflags::RED_NAME | zflags::AGGRESSOR,
            };
            if w.scraper(s as u16) {
                flags |= zflags::SCRAPER;
            }
            if motion.dash.is_some() {
                flags |= zflags::DASHING;
            }
            if mv.held {
                flags |= zflags::HELD;
            }
            if mv.slow <= CAST_SLOW {
                flags |= zflags::SLOWED;
            }
            if mv.lock_yaw {
                flags |= zflags::LOCK_YAW;
            }
            if w.riding(s as u16) {
                flags |= zflags::MOUNTED;
            }
            let (action, action_t) = if life.dead {
                (zaction::DEATH, 0)
            } else if motion.dash.is_some() {
                (zaction::DASH, 0)
            } else if let Some(c) = act.cast {
                (zaction::CAST, phase(c.t, c.dur))
            } else {
                (zaction::NONE, 0)
            };
            let e = ZEntity {
                id: avatar_wire(s as u16),
                generation: self.avatar_gen[s],
                kind: ZKind::Avatar as u8,
                x: q.pos(mv.x, 0),
                y: q.pos(mv.z, 1),
                vx: 0,
                vy: 0,
                yaw: q.yaw(mv.yaw),
                hp: if life.dead {
                    0
                } else {
                    fraction(life.hp, life.max_hp)
                },
                flags,
                action,
                action_t,
                status: status_bits(&av.statuses[s]),
            };
            self.push(e, s as u16, NONE, [mv.x, mv.z], dt, None);
        }

        // Monsters.
        let m = w.monsters();
        for s in 0..MAX_MONSTERS.min(m.used.len()) {
            if !m.used[s] {
                continue;
            }
            let info = &m.info[s];
            let pos = &m.pos[s];
            let life = &m.life[s];
            let ai = &m.ai[s];
            let mut flags = 0u16;
            if life.dead {
                flags |= zflags::DEAD;
            }
            if info.elite() {
                flags |= zflags::ELITE;
            }
            if info.boss() {
                flags |= zflags::BOSS;
            }
            if !info.ambient {
                flags |= zflags::HOSTILE;
            }
            // A raised shield reads as a guard; a burrowed monster as untouchable (variety.md).
            if life.guard || life.shield {
                flags |= zflags::GUARD;
            }
            if life.under {
                flags |= zflags::INVULN;
            }
            if life.barrier > 0.0 {
                flags |= zflags::WARDED;
            }
            if info.personal_to != NONE {
                flags |= zflags::PERSONAL;
            }
            let (action, action_t) = if life.dead {
                (zaction::DEATH, 0)
            } else if pos.lift > 0.0 {
                (zaction::LEAP, 0)
            } else if ai.state == AiState::Special {
                (zaction::SPECIAL, phase(ai.action_t, ai.action_dur))
            } else if ai.action {
                (zaction::ATTACK, phase(ai.action_t, ai.action_dur))
            } else {
                (zaction::NONE, 0)
            };
            let e = ZEntity {
                id: monster_wire(s as u16),
                generation: m.generation[s] as u8,
                kind: ZKind::Monster as u8,
                x: q.pos(pos.x, 0),
                y: q.pos(pos.z, 1),
                vx: 0,
                vy: 0,
                yaw: q.yaw(pos.yaw),
                hp: if life.dead {
                    0
                } else {
                    fraction(life.hp, life.max_hp)
                },
                flags,
                action,
                action_t,
                status: status_bits(&m.statuses[s]),
            };
            self.push(e, s as u16, info.personal_to, [pos.x, pos.z], dt, None);
            self.owner_party[e.id as usize] = info.party_to;
        }

        // NPCs.
        // A quest NPC may take a freed slot between two frames: its generation moves on, so
        // clients get a full record and a new `EntityInfo` instead of keeping the old name.
        for (i, n) in w.npcs().list.iter().enumerate().take(NPC_IDS as usize) {
            let Some(def) = n.npc else {
                continue;
            };
            let who = [def.0, u16::from(n.role), n.site, n.owner];
            if self.npc_who[i] != who {
                self.npc_who[i] = who;
                self.npc_gen[i] = self.npc_gen[i].wrapping_add(1);
            }
            // An ally walks and strikes; the town folk stand.
            let ally = w
                .content()
                .npcs
                .get(def.index())
                .is_some_and(|d| d.ally.is_some());
            let (action, action_t) = match allies::swing(w, i) {
                Some(t) if ally => (zaction::ATTACK, phase(t, 1.0)),
                _ => (zaction::NONE, 0),
            };
            let e = ZEntity {
                id: NPC_BASE + i as u16,
                generation: self.npc_gen[i],
                kind: ZKind::Npc as u8,
                x: q.pos(n.x, 0),
                y: q.pos(n.z, 1),
                vx: 0,
                vy: 0,
                yaw: q.yaw(n.yaw),
                hp: 255,
                flags: if n.owner != NONE { zflags::PERSONAL } else { 0 },
                action,
                action_t,
                status: 0,
            };
            let still = (!ally).then_some([0.0; 2]);
            self.push(e, i as u16, n.owner, [n.x, n.z], dt, still);
            self.owner_party[e.id as usize] = n.party;
        }

        // Drops.
        let drops = w.drops();
        self.drops.begin();
        for d in drops {
            self.drops.keep(d.id);
        }
        self.drops.end();
        for (i, d) in drops.iter().enumerate() {
            let Some((slot, generation)) = self.drops.slot(d.id) else {
                continue;
            };
            let e = ZEntity {
                id: DROP_BASE + slot,
                generation,
                kind: ZKind::Drop as u8,
                x: q.pos(d.x, 0),
                y: q.pos(d.z, 1),
                vx: 0,
                vy: 0,
                yaw: 0,
                hp: 0,
                // `PERSONAL` is per client (`encoder::personal`): the avatar whose drop it is.
                flags: if d.expiring() { zflags::EXPIRING } else { 0 },
                action: d.payload.kind(),
                action_t: 0,
                status: 0,
            };
            self.drop_by[usize::from(slot)] = if d.by == NONE { d.owner } else { d.by };
            self.push(e, i as u16, d.owner, [d.x, d.z], dt, None);
        }

        // Monster hazards.
        let hz = &w.hazards().list;
        self.hazards.begin();
        for h in hz {
            self.hazards.keep(h.id);
        }
        self.hazards.end();
        for (i, h) in hz.iter().enumerate() {
            let Some((slot, generation)) = self.hazards.slot(h.id) else {
                continue;
            };
            let (kind, vel) = match h.kind {
                HazardKind::Shot => (ZKind::Missile, [h.vx, h.vz]),
                HazardKind::Cloud => (ZKind::Area, [0.0; 2]),
            };
            let e = ZEntity {
                id: HAZARD_BASE + slot,
                generation,
                kind: kind as u8,
                x: q.pos(h.x, 0),
                y: q.pos(h.z, 1),
                vx: 0,
                vy: 0,
                yaw: 0,
                hp: 0,
                flags: zflags::HOSTILE,
                action: zaction::NONE,
                action_t: 0,
                status: 0,
            };
            self.push(e, i as u16, NONE, [h.x, h.z], dt, Some(vel));
        }

        // Companions: tamer pets and story companions.
        self.companion_base = w.pets().companion_base() as u16;
        let pets = &w.pets().list;
        for (s, p) in pets.iter().enumerate() {
            if !p.used {
                continue;
            }
            let mut flags = 0u16;
            if p.dead {
                flags |= zflags::DEAD;
            }
            if w.pet_is_great(s) {
                flags |= zflags::GREAT;
            }
            if usize::from(p.owner) < av.used.len() && av.life[usize::from(p.owner)].safe {
                flags |= zflags::SAFE;
            }
            let (action, action_t) = if p.dead {
                (zaction::DEATH, 0)
            } else if p.action {
                (zaction::ATTACK, phase(p.action_t, 1.0))
            } else if matches!(p.state, PetState::Return | PetState::Charge) {
                (zaction::DASH, 0)
            } else {
                (zaction::NONE, 0)
            };
            let e = ZEntity {
                id: pool_wire(s as u16, self.companion_base),
                generation: p.generation as u8,
                kind: ZKind::Pet as u8,
                x: q.pos(p.x, 0),
                y: q.pos(p.z, 1),
                vx: 0,
                vy: 0,
                yaw: q.yaw(p.yaw),
                hp: if p.dead { 0 } else { fraction(p.hp, p.max_hp) },
                flags,
                action,
                action_t,
                status: 0,
            };
            self.push(e, s as u16, NONE, [p.x, p.z], dt, None);
        }

        self.build_threat(w);
        self.build_own_drops();
    }

    /// Counting sort of the threat entries by avatar slot.
    fn build_threat(&mut self, w: &ZoneWorld) {
        let m = w.monsters();
        self.threat_start.fill(0);
        let each = |f: &mut dyn FnMut(usize, u16)| {
            for s in 0..MAX_MONSTERS.min(m.used.len()) {
                if !m.used[s] || m.life[s].dead {
                    continue;
                }
                for &(a, amount) in &m.threat[s].entries {
                    if a != NONE && amount > 0.0 && (a as usize) < MAX_AVATARS {
                        f(a as usize, monster_wire(s as u16));
                    }
                }
            }
        };
        let cap = self.threat_items.len() as u16;
        let mut total = 0u16;
        let starts = &mut self.threat_start;
        each(&mut |a, _| {
            if total < cap {
                starts[a + 1] += 1;
                total += 1;
            }
        });
        for a in 0..MAX_AVATARS {
            starts[a + 1] += starts[a];
        }
        // Fill backwards from the ends, then the starts are where they began.
        let mut ends = [0u16; MAX_AVATARS];
        ends.copy_from_slice(&starts[1..]);
        let items = &mut self.threat_items;
        let mut placed = 0u16;
        each(&mut |a, id| {
            if placed < total {
                ends[a] -= 1;
                items[ends[a] as usize] = id;
                placed += 1;
            }
        });
    }

    fn build_own_drops(&mut self) {
        self.own_start.fill(0);
        for e in &self.list {
            if e.kind == ZKind::Drop as u8 {
                let o = self.drop_by[usize::from(e.id - DROP_BASE)];
                if (o as usize) < MAX_AVATARS {
                    self.own_start[o as usize + 1] += 1;
                }
            }
        }
        for a in 0..MAX_AVATARS {
            self.own_start[a + 1] += self.own_start[a];
        }
        let mut ends = [0u16; MAX_AVATARS];
        ends.copy_from_slice(&self.own_start[1..]);
        for e in self.list.iter().rev() {
            if e.kind == ZKind::Drop as u8 {
                let o = self.drop_by[usize::from(e.id - DROP_BASE)];
                if (o as usize) < MAX_AVATARS {
                    ends[o as usize] -= 1;
                    self.own_items[ends[o as usize] as usize] = e.id;
                }
            }
        }
    }

    /// The `EntityInfo` of live entity `id`, read from `w` (the world this frame was filled from).
    pub fn info(&self, w: &ZoneWorld, id: u16) -> Option<EntityInfo> {
        let e = self.get(id)?;
        let src = self.src[id as usize] as usize;
        let mut info = EntityInfo {
            id,
            generation: e.generation,
            kind: e.kind,
            ..EntityInfo::default()
        };
        match ZKind::from_u8(e.kind)? {
            ZKind::Avatar => {
                let av = w.avatars();
                let sheet = av.sheet.get(src)?;
                info.def = sheet.class_id.0;
                info.level = sheet.level;
                let gear = self.gear[src];
                let look = self.looks[src];
                let upgrade = self.upgrade[src];
                let upgrades = self.upgrades[src];
                info.look = (look & 0xFFFF) | (u32::from(gear_digest(&gear, upgrades)) << 16);
                info.rank = (look >> 16) as u8;
                info.affix_mask = (look >> 24) as u8;
                info.gear = Some(gear);
                info.upgrades = upgrades;
                info.value = u32::from(av.party[src]) | (u32::from(upgrade) << UPGRADE_SHIFT);
                info.radius_q = radius_q(av.mv[src].radius);
                let n = self.name_len[src] as usize;
                info.name[..n].copy_from_slice(&self.names[src][..n]);
                info.name_len = n as u8;
            }
            ZKind::Monster => {
                let mi = w.monsters().info.get(src)?;
                info.def = mi.def.0;
                info.level = mi.level;
                info.rank = mi.rank as u8;
                info.affix_mask = mi.affix_mask;
                info.value = u32::from(mi.personal_to);
                info.radius_q = radius_q(mi.radius);
            }
            ZKind::Npc => {
                let n = w.npcs().list.get(src)?;
                info.def = n.npc.map_or(0, |n| n.0);
                info.rank = n.role;
                info.value = u32::from(n.site);
            }
            ZKind::Drop => {
                use rb_sim_world::zone::systems::loot::DropPayload;
                let d = w.drops().get(src)?;
                info.value = d.id;
                match &d.payload {
                    DropPayload::Gold(g) => info.look = *g,
                    DropPayload::Item(it) => {
                        info.def = it.base.0;
                        info.level = it.ilvl.min(255) as u8;
                        info.rank = it.rarity as u8;
                        info.look = it.unique.map_or(0, |u| u32::from(u.0) + 1);
                    }
                    DropPayload::Material { id, count } => {
                        info.def = id.0;
                        info.look = u32::from(*count);
                    }
                    DropPayload::Potion(t) => info.def = u16::from(*t),
                }
                info.affix_mask = u8::from(d.satchel);
            }
            ZKind::Pet => {
                let p = w.pets().get(src)?;
                info.def = p.kind.0;
                info.level = w
                    .avatars()
                    .sheet
                    .get(usize::from(p.owner))
                    .map_or(1, |s| s.level);
                info.rank = p.bond;
                info.value = u32::from(avatar_wire(p.owner));
                info.radius_q = radius_q(p.radius);
            }
            ZKind::Missile | ZKind::Area => {
                let h = w.hazards().list.get(src)?;
                info.def = h.element as u16;
                info.level = h.level;
                info.rank = h.kind as u8;
                info.affix_mask = h.affix_mask;
                info.radius_q = radius_q(h.r);
            }
        }
        Some(info)
    }
}

#[inline]
fn radius_q(r: f32) -> u16 {
    ((r.max(0.0) * POS_SCALE).round() as u32).min(u32::from(u16::MAX)) as u16
}
