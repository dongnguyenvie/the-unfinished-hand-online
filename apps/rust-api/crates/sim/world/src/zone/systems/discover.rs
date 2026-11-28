// Ported from Brushwild (MIT) src/game/systems/discover.ts — see THIRD_PARTY_NOTICES.md
//! Discovery (`docs/specs/mmo.md` §8.3 step 9): sites, lands, caches, standing stones and their
//! boons, beacons and waystone attunement. What an avatar found lives in its [`Journey`].

use core::fmt;

use rb_sim_content::ids::{BoonId, MaterialId};
use rb_sim_math::{len2, sin, sqrt};

use rb_sim_content::common::Rarity;

use crate::rpg::items::{RollOptions, generate_item};
use crate::rpg::stats::level_at;
use crate::zone::state::NONE;
use crate::zone::systems::loot::DropPayload;
use crate::zone::systems::movement::ATTUNE_RANGE;
use crate::zone::systems::{combat, loot};
use crate::zone::terrain::biomes::{BIOMES, BiomeId, biome_weights};
use crate::zone::terrain::finds::FindKind;
use crate::zone::terrain::worldgen::WorldGen;
use crate::zone::world::{ZoneConfig, ZoneEvent, ZoneEventKind, ZoneKind, ZoneWorld};

/// Seconds between two scans of the ground around an avatar.
pub const SCAN_INTERVAL: f32 = 0.25;
/// Bits per discovery set (sites, finds): enough for one 1024 × 1024 zone.
pub const BITS: usize = 1024;
const WORDS: usize = BITS / 64;
const CACHE_RANGE: f32 = 2.3;
const STONES_RANGE: f32 = 3.4;
const BEACON_RANGE: f32 = 4.2;
/// A beacon reveals this many unfound places around it.
const LEADS: usize = 6;
/// Materials a cache holds (`MATS`).
const CACHE_MATS: [&str; 6] = [
    "sprout_leaf",
    "puff_spore",
    "hog_bristle",
    "wisp_ember",
    "crag_shard",
    "snap_claw",
];

/// `Found` kinds (`ZoneEvent::value`).
pub mod found {
    pub const SITE: u32 = 0;
    pub const LAND: u32 = 1;
    pub const CACHE: u32 = 2;
    pub const STONES: u32 = 3;
    pub const BEACON: u32 = 4;
}

/// Lands that are not hidden (`COUNTRIES`).
pub const COUNTRIES: u16 = {
    let mut n = 0;
    let mut i = 0;
    while i < BIOMES.len() {
        if !BIOMES[i].hidden {
            n += 1;
        }
        i += 1;
    }
    n
};

/// A new land at one of these counts gives a bonus skill point (`WALK_MARKS`).
#[inline]
pub const fn walk_mark(n: u16) -> bool {
    n == 4 || n == 8 || n == COUNTRIES
}

/// Fixed set of site or find indices.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Bitset {
    words: [u64; WORDS],
}

impl Bitset {
    #[inline]
    pub const fn new() -> Self {
        Self { words: [0; WORDS] }
    }

    #[inline]
    pub fn has(&self, i: usize) -> bool {
        self.words
            .get(i / 64)
            .is_some_and(|w| w & (1 << (i % 64)) != 0)
    }

    #[inline]
    pub fn set(&mut self, i: usize) {
        if let Some(w) = self.words.get_mut(i / 64) {
            *w |= 1 << (i % 64);
        }
    }

    pub fn count(&self) -> u16 {
        self.words.iter().map(|w| w.count_ones()).sum::<u32>() as u16
    }
}

/// The boon of a standing stone or an alchemist tonic, and the time left.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct BoonState {
    pub id: BoonId,
    pub left: f32,
}

/// What an avatar found: the reference `Journey`, without its quests and travel.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Journey {
    /// Sites the avatar walked into.
    pub sites: Bitset,
    /// Caches, standing stones and beacons found.
    pub finds: Bitset,
    /// Places a beacon revealed on the map.
    pub known_sites: Bitset,
    pub known_finds: Bitset,
    /// Bit `i`: land (biome) `i` entered.
    pub lands: u16,
    pub boon: Option<BoonState>,
    /// The site whose waystone the avatar attuned last, or [`NONE`].
    pub attuned: u16,
    /// The nearest site not found yet, or [`NONE`] (the map's lead).
    pub lead: u16,
    timer: f32,
}

impl Journey {
    pub const fn new() -> Self {
        Self {
            sites: Bitset::new(),
            finds: Bitset::new(),
            known_sites: Bitset::new(),
            known_finds: Bitset::new(),
            lands: 0,
            boon: None,
            attuned: NONE,
            lead: NONE,
            timer: 0.0,
        }
    }

    /// Sites and finds found together (`count`).
    pub fn found(&self) -> u16 {
        self.sites.count() + self.finds.count()
    }

    pub fn land_count(&self) -> u16 {
        self.lands.count_ones() as u16
    }
}

/// One journey per avatar, and the biome lookup.
#[derive(Clone)]
pub struct DiscoverState {
    pub list: Vec<Journey>,
    wgen: WorldGen,
}

impl fmt::Debug for DiscoverState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.list.iter()).finish()
    }
}

impl DiscoverState {
    pub(crate) fn new(cfg: &ZoneConfig, max_avatars: usize) -> Self {
        Self {
            list: vec![Journey::new(); max_avatars],
            wgen: WorldGen::new(cfg.world_seed),
        }
    }

    fn biome_at(&mut self, x: f32, z: f32) -> BiomeId {
        let elev = self.wgen.natural_height(x, z);
        let c = self.wgen.sample_climate(x, z, elev);
        let mut weights = [0.0; crate::zone::terrain::biomes::BIOME_COUNT];
        biome_weights(&c, &mut weights)
    }
}

/// What avatar `slot` found.
#[inline]
pub fn journey(w: &ZoneWorld, slot: u16) -> Option<&Journey> {
    let i = slot as usize;
    w.discover.list.get(i).filter(|_| w.avatars.used[i])
}

/// Whether avatar `a` has a boon (standing stones and tonics share the slot).
#[inline]
pub fn has_boon(w: &ZoneWorld, a: usize) -> bool {
    w.discover.list[a].boon.is_some()
}

/// Gives avatar `a` boon `id` for its content duration.
pub fn grant_boon(w: &mut ZoneWorld, a: usize, id: BoonId) {
    let Some(def) = w.db.boons.get(id.index()) else {
        return;
    };
    if let Some(j) = w.discover.list.get_mut(a) {
        j.boon = Some(BoonState {
            id,
            left: def.seconds as f32,
        });
    }
    w.avatars.sheet[a].boon = Some(id);
    w.avatars.dirty[a] = true;
    if def.key == "hale" {
        let l = &mut w.avatars.life[a];
        l.hp = l.max_hp.min(l.hp + l.max_hp * 0.2);
    }
    let v = w.avatars.mv[a];
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Boon, a as u16, NONE)
            .at(v.x, v.z)
            .value(u32::from(id.0)),
    );
}

/// A fresh journey for avatar `a` (it joined).
pub(crate) fn reset(w: &mut ZoneWorld, a: usize) {
    if let Some(j) = w.discover.list.get_mut(a) {
        *j = Journey::new();
    }
}

/// Restores the journey of avatar `slot` from a save (P8 handoff).
pub fn set_journey(w: &mut ZoneWorld, slot: u16, journey: &Journey) {
    if let Some(j) = w.discover.list.get_mut(slot as usize) {
        *j = *journey;
    }
}

/// `note`: xp for a find.
fn note(w: &mut ZoneWorld, a: usize, x: f32, z: f32) {
    combat::grant_xp(w, a, 6 + level_at(sqrt(len2(x, z))) * 4);
}

fn found_event(w: &mut ZoneWorld, a: usize, kind: u32, x: f32, z: f32) -> u16 {
    let count = w.discover.list[a].found();
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Found, a as u16, NONE)
            .at(x, z)
            .value(kind)
            .ab(f32::from(count), 0.0),
    );
    count
}

/// The discover step.
pub fn run(w: &mut ZoneWorld) {
    let dt = w.dt;
    let overworld = w.cfg.kind == ZoneKind::Overworld;
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] {
            continue;
        }
        let expired = match w.discover.list.get_mut(a).and_then(|j| j.boon.as_mut()) {
            Some(b) => {
                b.left -= dt;
                b.left <= 0.0
            }
            None => false,
        };
        if expired {
            w.discover.list[a].boon = None;
        }
        // The sheet carries the boon the build reads; the journey times it.
        let want = w.discover.list[a].boon.map(|b| b.id);
        if w.avatars.sheet[a].boon != want {
            w.avatars.sheet[a].boon = want;
            w.avatars.dirty[a] = true;
        }
        if !overworld || w.avatars.life[a].dead {
            continue;
        }
        w.discover.list[a].timer -= dt;
        if w.discover.list[a].timer > 0.0 {
            continue;
        }
        w.discover.list[a].timer = SCAN_INTERVAL;
        let v = w.avatars.mv[a];
        visit(w, a, v.x, v.z);
    }
}

fn visit(w: &mut ZoneWorld, a: usize, x: f32, z: f32) {
    let biome = w.discover.biome_at(x, z);
    let def = biome.def();
    if !def.hidden {
        let bit = 1u16 << (biome as u8 & 15);
        let first = w.discover.list[a].lands == 0;
        w.discover.list[a].lands |= bit;
        if !first {
            let n = w.discover.list[a].land_count();
            let mark = walk_mark(n);
            if mark {
                w.avatars.sheet[a].bonus_points = w.avatars.sheet[a].bonus_points.saturating_add(1);
            }
            combat::grant_xp(w, a, 10 + u32::from(n) * 6);
            w.events.push(
                ZoneEvent::new(ZoneEventKind::Found, a as u16, NONE)
                    .at(x, z)
                    .value(found::LAND)
                    .ab(f32::from(n), f32::from(u8::from(mark))),
            );
        }
    }

    let mut lead = NONE;
    let mut lead_d = f32::MAX;
    for i in 0..w.terrain.sites().len() {
        if i >= BITS || w.discover.list[a].sites.has(i) {
            continue;
        }
        let s = w.terrain.sites()[i];
        let d = sqrt(len2(s.x - x, s.z - z));
        if d < 6.0f32.max(s.plaza) + 3.0 {
            w.discover.list[a].sites.set(i);
            note(w, a, s.x, s.z);
            found_event(w, a, found::SITE, s.x, s.z);
        } else if d < lead_d {
            lead_d = d;
            lead = i as u16;
        }
    }
    w.discover.list[a].lead = lead;

    for i in 0..w.terrain.finds().len() {
        if i >= BITS || w.discover.list[a].finds.has(i) {
            continue;
        }
        let f = w.terrain.finds()[i];
        let d2 = len2(f.x - x, f.z - z);
        match f.kind {
            FindKind::Cache if d2 < CACHE_RANGE * CACHE_RANGE => open(w, a, i),
            FindKind::Stones if d2 < STONES_RANGE * STONES_RANGE => bless(w, a, i),
            FindKind::Beacon if d2 < BEACON_RANGE * BEACON_RANGE => survey(w, a, i),
            _ => {}
        }
    }

    for (i, s) in w.terrain.sites().iter().enumerate() {
        if !s.waystone || w.discover.list[a].attuned == i as u16 {
            continue;
        }
        if len2(s.x - x, s.z - z) < ATTUNE_RANGE * ATTUNE_RANGE {
            w.discover.list[a].attuned = i as u16;
            // A waystone refills the tonics up to half the charges, free (§13.5).
            let charges = w.avatars.build[a].derived.potion_charges.max(0) as u8;
            let half = (charges / 2).max(u8::from(charges > 0));
            if w.goods[a].potions < half {
                w.goods[a].potions = half;
            }
            w.events.push(
                ZoneEvent::new(ZoneEventKind::Attuned, a as u16, NONE)
                    .at(s.x, s.z)
                    .value(i as u32),
            );
        }
    }
}

/// `open`: a cache's loot for its finder.
fn open(w: &mut ZoneWorld, a: usize, i: usize) {
    let f = w.terrain.finds()[i];
    let lvl = level_at(sqrt(len2(f.x, f.z)));
    let roll = |k: u32| {
        let v = sin(f.i as f32 * 127.1 + f.j as f32 * 311.7 + k as f32 * 74.7) * 43758.5453;
        v - v.floor()
    };
    loot::scatter_one(
        w,
        DropPayload::Gold((14.0 + lvl as f32 * 7.0 + roll(1) * 12.0).round() as u32),
        a as u16,
        f.x,
        f.z,
    );
    loot::scatter_one(w, DropPayload::Potion(1), a as u16, f.x, f.z);
    if let Some(m) = CACHE_MATS.get((roll(3) * CACHE_MATS.len() as f32) as usize)
        && let Some(id) = w.db.materials.find(m)
    {
        loot::scatter_one(
            w,
            DropPayload::Material {
                id: MaterialId(id as u16),
                count: 2 + (roll(4) * 2.0) as u16,
            },
            a as u16,
            f.x,
            f.z,
        );
    }
    let r5 = roll(5);
    let rarity = if r5 < 0.08 {
        Rarity::Legendary
    } else if r5 < 0.4 {
        Rarity::Rare
    } else {
        Rarity::Magic
    };
    let uid = loot::take_uid(w);
    let item = generate_item(
        w.db,
        &mut w.rng_loot,
        uid,
        &RollOptions {
            ilvl: (lvl + 1) as u16,
            rarity: Some(rarity),
            class_id: Some(w.avatars.sheet[a].class_id),
            ..RollOptions::default()
        },
    );
    loot::scatter_one(w, DropPayload::Item(item), a as u16, f.x, f.z);
    w.discover.list[a].finds.set(i);
    note(w, a, f.x, f.z);
    found_event(w, a, found::CACHE, f.x, f.z);
}

/// `bless`: a standing stone grants a boon when the avatar has none.
fn bless(w: &mut ZoneWorld, a: usize, i: usize) {
    let f = w.terrain.finds()[i];
    if !w.discover.list[a].finds.has(i) {
        w.discover.list[a].finds.set(i);
        note(w, a, f.x, f.z);
        found_event(w, a, found::STONES, f.x, f.z);
    }
    if has_boon(w, a) {
        return;
    }
    let len = w.db.boons.len();
    if len == 0 {
        return;
    }
    let k = ((f.i as i64 * 3 + f.j as i64 * 5 + i64::from(w.discover.list[a].found()))
        .rem_euclid(len as i64)) as usize;
    grant_boon(w, a, BoonId(k as u16));
}

/// `survey`: a beacon marks the `LEADS` nearest unfound places on the map.
fn survey(w: &mut ZoneWorld, a: usize, i: usize) {
    let f = w.terrain.finds()[i];
    w.discover.list[a].finds.set(i);
    note(w, a, f.x, f.z);
    found_event(w, a, found::BEACON, f.x, f.z);
    let mut picked = [u32::MAX; LEADS];
    for pass in 0..LEADS {
        let j = &mut w.discover.list[a];
        let mut best = u32::MAX;
        let mut best_d2 = f32::MAX;
        for (k, s) in w.terrain.sites().iter().enumerate() {
            if k >= BITS || j.sites.has(k) || j.known_sites.has(k) || picked.contains(&(k as u32)) {
                continue;
            }
            let d2 = len2(s.x - f.x, s.z - f.z);
            if d2 < 520.0 * 520.0 && d2 < best_d2 {
                best_d2 = d2;
                best = k as u32;
            }
        }
        for (k, o) in w.terrain.finds().iter().enumerate() {
            if k == i
                || k >= BITS
                || j.finds.has(k)
                || j.known_finds.has(k)
                || picked.contains(&(0x8000_0000 | k as u32))
            {
                continue;
            }
            let d2 = len2(o.x - f.x, o.z - f.z);
            if d2 < 300.0 * 300.0 && d2 < best_d2 {
                best_d2 = d2;
                best = 0x8000_0000 | k as u32;
            }
        }
        if best == u32::MAX {
            break;
        }
        if best & 0x8000_0000 == 0 {
            w.discover.list[a].known_sites.set(best as usize);
        } else {
            w.discover.list[a]
                .known_finds
                .set((best & 0x7fff_ffff) as usize);
        }
        picked[pass] = best;
    }
}

/// Hashes what the avatars found.
pub(crate) fn hash_state(h: &mut crate::StateHasher, w: &ZoneWorld) {
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] {
            continue;
        }
        let j = &w.discover.list[a];
        h.u32(u32::from(j.lands));
        h.u32(u32::from(j.sites.count()));
        h.u32(u32::from(j.finds.count()));
        h.u32(u32::from(j.known_sites.count()));
        h.u32(u32::from(j.known_finds.count()));
        h.u32(u32::from(j.attuned));
        h.u32(j.boon.map_or(u32::MAX, |b| u32::from(b.id.0)));
        if let Some(b) = j.boon {
            h.f32(b.left);
        }
    }
}
