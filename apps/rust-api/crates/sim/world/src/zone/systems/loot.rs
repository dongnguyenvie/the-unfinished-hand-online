// Ported from Brushwild (MIT) src/game/systems/loot.ts — see THIRD_PARTY_NOTICES.md
//! Loot (`docs/specs/mmo.md` §8.3 step 7, M9, §13.4): personal drop rolls for every avatar that
//! earns a kill, the drop pool, magnets, pickups and despawn. A drop is visible to its owner
//! only (`owner`, or [`NONE`] for a public drop).

use rb_sim_content::ids::MaterialId;
use rb_sim_math::{len2, sin_cos};

use crate::rpg::inventory::add_material;
use crate::rpg::items::{DropRank, ItemInstance, WorldTier};
use crate::rpg::loot::{DropContext, DropList, LootPayload, roll_drops};

use crate::zone::state::{NONE, Threat};
use crate::zone::systems::movement::AVATAR_RADIUS;
use crate::zone::systems::{stakes, vendors};
use crate::zone::world::{MAX_AVATARS, ZoneEvent, ZoneEventKind, ZoneWorld};

/// Drop pool size (§0: drops 1024).
pub const MAX_DROPS: usize = 1024;
/// Drops this close fly to their owner (`MAGNET`).
pub const MAGNET: f32 = 2.6;
/// A drop this close is taken (`REACH`).
pub const REACH: f32 = 0.85;
/// An item drop is taken when its owner asks for it this close (`dist < 2` for items).
pub const ITEM_RANGE: f32 = 2.0;
/// Items stay this long; everything else half of it (600 s and 120 s in `loot.ts`).
pub const ITEM_LIFE: f32 = 600.0;
pub const LIFE: f32 = 120.0;
/// Party members this close to a kill share its loot, as its xp (§8.4).
const PARTY_RANGE: f32 = 50.0;

/// What a drop holds (`LootPayload` of `rules/loot.ts`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DropPayload {
    Gold(u32),
    Item(ItemInstance),
    Material { id: MaterialId, count: u16 },
    Potion(u8),
}

impl DropPayload {
    /// Wire kind: gold 0, item 1, material 2, potion 3 (the `flags` of the loot events).
    #[inline]
    pub const fn kind(&self) -> u8 {
        match self {
            Self::Gold(_) => 0,
            Self::Item(_) => 1,
            Self::Material { .. } => 2,
            Self::Potion(_) => 3,
        }
    }

    #[inline]
    pub const fn is_item(&self) -> bool {
        matches!(self, Self::Item(_))
    }
}

impl From<LootPayload> for DropPayload {
    #[inline]
    fn from(loot: LootPayload) -> Self {
        match loot {
            LootPayload::Gold(n) => Self::Gold(n),
            LootPayload::Item(item) => Self::Item(item),
            LootPayload::Material { id, count } => Self::Material { id, count },
            LootPayload::Potion(n) => Self::Potion(n),
        }
    }
}

/// One drop on the ground. `id` is stable until it is taken or despawns.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Drop {
    pub id: u32,
    pub payload: DropPayload,
    /// The only avatar that may take it, or [`NONE`] for a public drop.
    pub owner: u16,
    pub x: f32,
    pub z: f32,
    /// Where it glides to.
    tx: f32,
    tz: f32,
    pub age: f32,
    /// Never despawns (a discarded item, a lost satchel).
    pub keep: bool,
    /// Gold its owner lost on a death (`satchel` in `stakes.ts`).
    pub satchel: bool,
    warned: bool,
}

/// The drop pool and, per avatar, the item it asked to pick up.
#[derive(Clone, Debug)]
pub struct Drops {
    pub list: Vec<Drop>,
    /// Drops that did not fit.
    pub dropped: u32,
    next_id: u32,
    wanted: [u32; MAX_AVATARS],
}

impl Drops {
    pub(crate) fn new() -> Self {
        Self {
            list: Vec::with_capacity(MAX_DROPS),
            dropped: 0,
            next_id: 1,
            wanted: [0; MAX_AVATARS],
        }
    }

    /// The drop with `id`.
    pub fn find(&self, id: u32) -> Option<&Drop> {
        self.list.iter().find(|d| d.id == id)
    }
}

/// World tier of this instance's drops. P24 (M14) gives each channel a tier; until then every
/// instance is tier I.
#[inline]
pub(crate) fn world_tier(_w: &ZoneWorld) -> WorldTier {
    WorldTier::I
}

/// Draws the next item uid from the world counter.
#[inline]
pub(crate) fn take_uid(w: &mut ZoneWorld) -> u64 {
    let uid = w.next_uid;
    w.next_uid = w.next_uid.wrapping_add(1);
    uid
}

// ---------------------------------------------------------------------------------------------
// Rolling and spawning

/// Whether `b` earns a share of monster `m`'s loot: the kill-credit rule of `combat.rs`
/// (`grant_kill`): credited, or in a party with a credited member, and alive.
fn eligible(w: &ZoneWorld, threat: &Threat, pos: (f32, f32), b: usize) -> bool {
    if !w.avatars.used[b] || w.avatars.life[b].dead {
        return false;
    }
    let s = b as u16;
    if threat.has_credit(s) {
        return true;
    }
    let party = w.avatars.party[b];
    if party == 0 {
        return false;
    }
    let mv = &w.avatars.mv[b];
    if len2(mv.x - pos.0, mv.z - pos.1) > PARTY_RANGE * PARTY_RANGE {
        return false;
    }
    (0..w.avatars.used.len())
        .any(|c| w.avatars.used[c] && w.avatars.party[c] == party && threat.has_credit(c as u16))
}

/// `dropFrom` for every eligible avatar: one `rollDrops` each (M9), scattered around the kill.
/// Runs while the monster's slot still holds its rank, level and threat table.
pub fn drop_from(w: &mut ZoneWorld, m: usize) {
    let info = w.monsters.info[m];
    let p = w.monsters.pos[m];
    let threat = w.monsters.threat[m];
    let (x, z) = (p.x, p.z);
    let tier = world_tier(w);
    let night = stakes::night(w);
    for b in 0..w.avatars.used.len() {
        if !eligible(w, &threat, (x, z), b) {
            continue;
        }
        let d = &w.avatars.build[b];
        let list: DropList = roll_drops(
            w.db,
            &mut w.rng_loot,
            &mut w.next_uid,
            &DropContext {
                rank: DropRank::from(info.rank),
                level: u16::from(info.level),
                class_id: w.avatars.sheet[b].class_id,
                magic_find: d.derived.magic_find,
                gold_find: d.derived.gold_find,
                difficulty: w.cfg.difficulty,
                tier,
                night,
                monster: Some(info.def),
            },
        );
        let spread = if list.len() > 3 { 1.6 } else { 1.0 };
        for loot in list.as_slice() {
            scatter_one_spread(w, (*loot).into(), b as u16, x, z, spread);
        }
    }
}

/// `scatter`: one payload around `(x, z)`, up to 1.6 units (a big drop) or 1 unit from it.
pub fn scatter_one(w: &mut ZoneWorld, payload: DropPayload, owner: u16, x: f32, z: f32) {
    scatter_one_spread(w, payload, owner, x, z, 1.0);
}

fn scatter_one_spread(
    w: &mut ZoneWorld,
    payload: DropPayload,
    owner: u16,
    x: f32,
    z: f32,
    spread: f32,
) {
    let ang = w.rng_loot.next_f32() * core::f32::consts::TAU;
    let r = 0.5 + w.rng_loot.next_f32() * spread;
    let (s, c) = sin_cos(ang);
    spawn(w, payload, owner, x, z, x + c * r, z + s * r, false);
}

/// `spawn`: places one drop. `keep` drops never despawn. Its id, or `None` when the pool is full.
#[allow(clippy::too_many_arguments)]
pub fn spawn(
    w: &mut ZoneWorld,
    payload: DropPayload,
    owner: u16,
    x: f32,
    z: f32,
    tx: f32,
    tz: f32,
    keep: bool,
) -> Option<u32> {
    if w.drops.list.len() >= MAX_DROPS {
        w.drops.dropped = w.drops.dropped.saturating_add(1);
        return None;
    }
    let id = w.drops.next_id;
    w.drops.next_id = w.drops.next_id.wrapping_add(1).max(1);
    w.drops.list.push(Drop {
        id,
        payload,
        owner,
        x,
        z,
        tx,
        tz,
        age: if keep { 1.0 } else { 0.0 },
        keep,
        satchel: false,
        warned: false,
    });
    w.events
        .push(loot_event(ZoneEventKind::LootDropped, owner, id, &payload).at(x, z));
    Some(id)
}

/// `Loot.chest`: scatters `rank` loot of `level` around `(x, z)` for `owner`, without the
/// night bonus. Returns how many drops were made.
pub fn chest(w: &mut ZoneWorld, owner: u16, x: f32, z: f32, level: u16, rank: DropRank) -> usize {
    let a = owner as usize;
    if !w.avatars.used.get(a).copied().unwrap_or(false) {
        return 0;
    }
    let d = &w.avatars.build[a];
    let tier = world_tier(w);
    let list: DropList = roll_drops(
        w.db,
        &mut w.rng_loot,
        &mut w.next_uid,
        &DropContext {
            rank,
            level,
            class_id: w.avatars.sheet[a].class_id,
            magic_find: d.derived.magic_find,
            gold_find: d.derived.gold_find,
            difficulty: w.cfg.difficulty,
            tier,
            night: 0.0,
            monster: None,
        },
    );
    let before = w.drops.list.len();
    for loot in list.as_slice() {
        scatter_one(w, (*loot).into(), owner, x, z);
    }
    w.drops.list.len() - before
}

fn loot_event(kind: ZoneEventKind, owner: u16, id: u32, payload: &DropPayload) -> ZoneEvent {
    let (n, extra, other) = match payload {
        DropPayload::Gold(n) => (*n as f32, 0.0, NONE),
        DropPayload::Item(it) => (1.0, it.rarity as u8 as f32, u16::from(it.base.0)),
        DropPayload::Material { id, count } => (f32::from(*count), f32::from(id.0), NONE),
        DropPayload::Potion(n) => (f32::from(*n), 0.0, NONE),
    };
    ZoneEvent::new(kind, owner, other)
        .ab(n, extra)
        .value(id)
        .flags(payload.kind())
}

// ---------------------------------------------------------------------------------------------
// The step

/// The loot step: rolls drops for the monsters that died this tick, then moves, takes and
/// expires drops (`Loot.update`).
pub fn run(w: &mut ZoneWorld) {
    let n = w.events.as_slice().len();
    for i in 0..n {
        let e = w.events.as_slice()[i];
        if e.kind == ZoneEventKind::MonsterDied {
            drop_from(w, e.actor as usize);
        }
    }

    let dt = w.dt;
    let glide = (dt * 8.0).min(1.0);
    let mut write = 0;
    let mut i = 0;
    while i < w.drops.list.len() {
        let mut d = w.drops.list[i];
        i += 1;
        d.age += dt;
        d.x += (d.tx - d.x) * glide;
        d.z += (d.tz - d.z) * glide;
        let item = d.payload.is_item();
        let mut gone = false;
        if d.age > 0.45 {
            if d.owner != NONE {
                let owner = d.owner;
                gone = attract(w, &mut d, owner as usize, item);
            } else {
                // Public: the nearest live avatar within the magnet range draws it.
                let (mut best, mut best_d2) = (NONE, MAGNET * MAGNET);
                for a in 0..w.avatars.used.len() {
                    if !w.avatars.used[a] || w.avatars.life[a].dead {
                        continue;
                    }
                    let v = &w.avatars.mv[a];
                    let d2 = len2(v.x - d.x, v.z - d.z);
                    if d2 < best_d2 {
                        best_d2 = d2;
                        best = a as u16;
                    }
                }
                if best != NONE {
                    gone = attract(w, &mut d, best as usize, false);
                }
            }
        }
        if !gone && !d.keep && d.age > if item { ITEM_LIFE } else { LIFE } {
            gone = true;
        }
        if gone {
            continue;
        }
        w.drops.list[write] = d;
        write += 1;
    }
    w.drops.list.truncate(write);
}

/// Draws `d` to avatar `a` when it is in range and takes it in reach. Items need `a` to have
/// asked for this drop. `true` when the drop is gone.
fn attract(w: &mut ZoneWorld, d: &mut Drop, a: usize, item: bool) -> bool {
    if !w.avatars.used[a] || w.avatars.life[a].dead {
        return false;
    }
    let v = &w.avatars.mv[a];
    let d2 = len2(v.x - d.x, v.z - d.z);
    let range = if item { ITEM_RANGE } else { MAGNET };
    if d2 >= range * range || (item && w.drops.wanted[a] != d.id) {
        return false;
    }
    d.tx = v.x;
    d.tz = v.z;
    let reach = REACH + if item { 0.5 } else { 0.0 } + AVATAR_RADIUS;
    if d2 >= reach * reach {
        return false;
    }
    match take(w, d, a) {
        Take::Yes => true,
        Take::Full => {
            if !d.warned {
                d.warned = true;
                w.events.push(
                    ZoneEvent::new(ZoneEventKind::BagFull, a as u16, NONE)
                        .value(d.id)
                        .at(d.x, d.z),
                );
            }
            false
        }
        Take::No => false,
    }
}

enum Take {
    Yes,
    /// The bag is full: warn once.
    Full,
    No,
}

/// `take`: puts the payload in avatar `a`'s purse, tonic belt, materials or bag.
fn take(w: &mut ZoneWorld, d: &Drop, a: usize) -> Take {
    match d.payload {
        DropPayload::Gold(n) => {
            let g = vendors::goods_mut(w, a);
            g.gold = g.gold.saturating_add(n);
            if d.satchel {
                stakes::recovered(w, a);
            }
        }
        DropPayload::Potion(_) => {
            let full = w.avatars.build[a].derived.potion_charges.max(0) as u8;
            let g = vendors::goods_mut(w, a);
            if g.potions >= full {
                return Take::No;
            }
            g.potions += 1;
        }
        DropPayload::Material { id, count } => {
            add_material(
                &mut w.avatars.sheet[a].inventory.materials,
                id,
                u32::from(count),
            );
        }
        DropPayload::Item(item) => {
            let bag = &mut w.avatars.sheet[a].inventory.bag;
            let Some(idx) = crate::rpg::inventory::first_free(bag) else {
                return Take::Full;
            };
            bag[idx as usize] = Some(item);
        }
    }
    w.events
        .push(loot_event(ZoneEventKind::Pickup, a as u16, d.id, &d.payload).at(d.x, d.z));
    Take::Yes
}

/// `PickUp { drop }`: avatar `a` asks for its drop `id` (items are taken only on request).
pub fn want(w: &mut ZoneWorld, a: usize, id: u32) {
    if !w.avatars.used[a] || w.avatars.life[a].dead {
        return;
    }
    let s = a as u16;
    if w.drops
        .list
        .iter()
        .any(|d| d.id == id && (d.owner == s || d.owner == NONE))
    {
        w.drops.wanted[a] = id;
    }
}

/// Removes every trace of avatar `s` (it left): its drops and its pickup request.
pub(crate) fn forget(w: &mut ZoneWorld, s: u16) {
    w.drops.list.retain(|d| d.owner != s);
    let i = s as usize;
    if i < MAX_AVATARS {
        w.drops.wanted[i] = 0;
    }
}

/// Hashes the drop pool.
pub(crate) fn hash_state(h: &mut crate::StateHasher, w: &ZoneWorld) {
    for d in &w.drops.list {
        h.u32(d.id);
        h.u32(u32::from(d.owner));
        h.f32(d.x);
        h.f32(d.z);
        h.f32(d.age);
        h.u32(u32::from(d.payload.kind()));
        match d.payload {
            DropPayload::Gold(n) => h.u32(n),
            DropPayload::Item(it) => {
                h.u64(it.uid);
                h.u32(u32::from(it.base.0));
                h.u32(it.rarity as u32);
            }
            DropPayload::Material { id, count } => {
                h.u32(u32::from(id.0));
                h.u32(u32::from(count));
            }
            DropPayload::Potion(n) => h.u32(u32::from(n)),
        }
    }
    h.u32(w.drops.dropped);
    h.u64(w.next_uid);
    for s in w.rng_loot.state() {
        h.u32(s);
    }
}
