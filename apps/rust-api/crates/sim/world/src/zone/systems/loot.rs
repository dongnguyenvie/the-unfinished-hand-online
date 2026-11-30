// Ported from Brushwild (MIT) src/game/systems/loot.ts — see THIRD_PARTY_NOTICES.md
//! Loot (`docs/specs/mmo.md` §8.3 step 7, M9, §13.4): personal drop rolls for every avatar that
//! earns a kill, the drop pool, magnets, pickups and despawn. A drop is visible to its owner
//! only (`owner`, or [`NONE`] for a public drop).

use crate::zone::systems::economy::{self, GoldReason};
use rb_sim_content::common::Rarity;
use rb_sim_content::ids::MaterialId;
use rb_sim_math::{len2, sin_cos};

use crate::rpg::inventory::add_material;
use crate::rpg::items::{DropRank, ItemInstance, RollOptions, WorldTier, generate_item};
use crate::rpg::loot::{DropContext, DropList, LootPayload, NIGHT_GOLD_BONUS, roll_drops};
use crate::rpg::{rng_chance, rng_int_u32};

use crate::zone::state::NONE;
use crate::zone::systems::movement::AVATAR_RADIUS;
use crate::zone::systems::{combat, endgame, rift, stakes, vendors};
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

/// World tier of this instance's drops (M14: each channel has one tier).
#[inline]
pub(crate) fn world_tier(w: &ZoneWorld) -> WorldTier {
    endgame::tier_of(w.cfg.world_tier)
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

/// `dropFrom` for every eligible avatar: one `rollDrops` each (M9), scattered around the kill.
/// `combat::slay` calls it, while the monster's slot still holds its rank, level and threat
/// table.
pub fn drop_from(w: &mut ZoneWorld, m: usize) {
    let info = w.monsters.info[m];
    let p = w.monsters.pos[m];
    let threat = w.monsters.threat[m];
    let (x, z) = (p.x, p.z);
    let tier = world_tier(w);
    let night = stakes::night(w);
    let key_loot = endgame::keys::loot_mul(w);
    // A world boss pays by damage dealt, once a day, not by the kill credit.
    let world_boss = endgame::bosses::is_world_boss(w, m);
    for b in 0..w.avatars.used.len() {
        let earns = if world_boss {
            endgame::bosses::claim_loot(w, m, b)
        } else {
            combat::earns_kill(w, &threat, (x, z), b)
        };
        if !earns {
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
                magic_find: d.derived.magic_find * key_loot,
                gold_find: d.derived.gold_find,
                difficulty: w.cfg.difficulty,
                tier,
                night,
                monster: Some(info.def),
                zone: w.quests.zone,
            },
        );
        let spread = if list.len() > 3 { 1.6 } else { 1.0 };
        for loot in list.as_slice() {
            scatter_one_spread(w, (*loot).into(), b as u16, x, z, spread);
        }
        endgame::keys::tier_drops(w, b, info.rank, x, z);
        rift::key_drop(w, b, info.rank, x, z);
        endgame::bosses::lair_unique(w, m, b, x, z);
        signature_unique(w, m, b, x, z);
        spill_kill(w, m, b, x, z);
    }
}

/// A treasure creature's drip (`MonsterDef.spill`): a hit from avatar `a` may spill one drop
/// for that avatar alone, gold or one of the row's materials, up to `drips` while it lives.
pub(crate) fn spill_drip(w: &mut ZoneWorld, m: usize, a: u16) {
    let db = w.db;
    let info = w.monsters.info[m];
    let Some(def) = db.monsters.get(info.def.index()) else {
        return;
    };
    let Some(spill) = def.spill else {
        return;
    };
    let ai = usize::from(a);
    if !w.avatars.used.get(ai).copied().unwrap_or(false) || w.monsters.ai[m].drips >= spill.drips {
        return;
    }
    if !rng_chance(&mut w.rng_loot, spill.chance) {
        return;
    }
    w.monsters.ai[m].drips += 1;
    let payload = if !def.mats.is_empty() && rng_chance(&mut w.rng_loot, spill.mat) {
        let mat = &def.mats[w.rng_loot.below(def.mats.len() as u32) as usize];
        DropPayload::Material {
            id: mat.material,
            count: u16::from(mat.count[0].max(1)),
        }
    } else {
        let night = stakes::night(w);
        let gold = rng_int_u32(&mut w.rng_loot, spill.gold[0], spill.gold[1]) as f32
            * (1.0 + f32::from(info.level.saturating_sub(1)) * 0.3)
            * w.avatars.build[ai].derived.gold_find
            * (1.0 + NIGHT_GOLD_BONUS * night);
        DropPayload::Gold((gold.round() as u32).max(1))
    };
    let p = w.monsters.pos[m];
    scatter_one(w, payload, a, p.x, p.z);
}

/// A treasure creature's kill roll for avatar `a`, on top of its normal drops: `chests` chest
/// rolls at its level, and first-grade gems straight into the gem pouch (gems have no drop).
fn spill_kill(w: &mut ZoneWorld, m: usize, a: usize, x: f32, z: f32) {
    let info = w.monsters.info[m];
    let Some(spill) = w.db.monsters.get(info.def.index()).and_then(|d| d.spill) else {
        return;
    };
    for _ in 0..spill.chests {
        chest(w, a as u16, x, z, u16::from(info.level), DropRank::Chest);
    }
    let gems = rng_int_u32(
        &mut w.rng_loot,
        u32::from(spill.gems[0]),
        u32::from(spill.gems[1]),
    );
    for _ in 0..gems {
        rift::first_grade_gem(w, a);
    }
}

/// The boss's signature unique (`MonsterDef.drop_unique`), rolled once for each avatar that
/// earns the kill.
fn signature_unique(w: &mut ZoneWorld, m: usize, a: usize, x: f32, z: f32) {
    let Some(sig) =
        w.db.monsters
            .get(w.monsters.info[m].def.index())
            .and_then(|d| d.drop_unique)
    else {
        return;
    };
    if !rng_chance(&mut w.rng_loot, sig.chance) {
        return;
    }
    let uid = take_uid(w);
    let tier = world_tier(w);
    let item = generate_item(
        w.db,
        &mut w.rng_loot,
        uid,
        &RollOptions {
            ilvl: u16::from(w.monsters.info[m].level),
            rarity: Some(Rarity::Unique),
            class_id: Some(w.avatars.sheet[a].class_id),
            unique: Some(sig.unique),
            tier,
            ..RollOptions::default()
        },
    );
    scatter_one(w, DropPayload::Item(item), a as u16, x, z);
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
    let key_loot = endgame::keys::loot_mul(w);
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
            magic_find: d.derived.magic_find * key_loot,
            gold_find: d.derived.gold_find,
            difficulty: w.cfg.difficulty,
            tier,
            night: 0.0,
            monster: None,
            zone: w.quests.zone,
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
        DropPayload::Item(it) => (1.0, it.rarity as u8 as f32, it.base.0),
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

/// The loot step: moves, takes and expires drops (`Loot.update`).
pub fn run(w: &mut ZoneWorld) {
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
                // Public: the nearest live avatar within the magnet range draws it; an item,
                // the nearest one that asked for it.
                let (mut best, mut best_d2) = (NONE, MAGNET * MAGNET);
                for a in 0..w.avatars.used.len() {
                    if !w.avatars.used[a]
                        || w.avatars.life[a].dead
                        || (item && w.drops.wanted[a] != d.id)
                    {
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
                    gone = attract(w, &mut d, best as usize, item);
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
            let before = g.gold;
            g.gold = g.gold.saturating_add(n);
            let got = i64::from(g.gold - before);
            let reason = if d.satchel {
                GoldReason::Satchel
            } else {
                GoldReason::Loot
            };
            economy::note(w, a, reason, got);
            if d.satchel {
                stakes::recovered(w, a);
            }
        }
        DropPayload::Potion(_) => {
            if !w.add_potion(a as u16) {
                return Take::No;
            }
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
