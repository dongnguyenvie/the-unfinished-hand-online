//! Training spots (`docs/specs/mmo.md` §13.2): the fixed grinding grounds of
//! `content/spots.json`. While an avatar is near, a spot keeps `packs` monster packs of its level
//! range filled; a cleared pack comes back after `respawn_s`; more parties hunting there raise the
//! pack count, and `channel_cap` bounds all spots of the instance together. A new pack may be led
//! by an elite or be a champion pack. The tuning is `content/spot_rules.json`.
//!
//! The tables are fixed in size: [`Spots::new`] is the only allocation.

use rb_sim_content::ContentDb;
use rb_sim_content::common::MonsterRank;
use rb_sim_content::ids::{MonsterId, ZoneId};
use rb_sim_content::world::{MAX_SPOT_PACK_SIZE, MAX_SPOT_PACKS, MAX_ZONE_SPOTS, SpotDef};
use rb_sim_math::{TAU, cos, len2, sin, sqrt};

use crate::StateHasher;
use crate::zone::state::{AiState, MonsterRef, NONE};
use crate::zone::systems::monster_ref_live;
use crate::zone::systems::spawner::{self, INTERVAL};
use crate::zone::systems::{flood, stakes};
use crate::zone::world::{ZoneKind, ZoneWorld};

/// Places tried for a pack before it waits for the next pass.
const ANCHOR_TRIES: u32 = 8;
/// Parties told apart at one spot; more than any `party_max` can use.
const PARTIES: usize = 16;

const NO_REF: MonsterRef = MonsterRef {
    slot: NONE,
    generation: 0,
};

/// One pack slot of a spot: filled, cooling down after it was cleared, or free.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pack {
    members: [MonsterRef; MAX_SPOT_PACK_SIZE],
    /// Members it spawned with; 0 = no pack out.
    len: u8,
    /// Seconds until a cleared slot may be filled again.
    wait: f32,
}

impl Pack {
    const FREE: Self = Self {
        members: [NO_REF; MAX_SPOT_PACK_SIZE],
        len: 0,
        wait: 0.0,
    };

    /// The members it spawned with, dead ones included. Empty when no pack is out.
    #[inline]
    pub fn members(&self) -> &[MonsterRef] {
        &self.members[..usize::from(self.len)]
    }

    /// Seconds left before a cleared slot may be filled again.
    #[inline]
    pub fn wait(&self) -> f32 {
        self.wait
    }
}

/// One training spot of the zone.
#[derive(Clone, PartialEq, Debug)]
pub struct Spot {
    /// Row of `spots.json`.
    def: u16,
    x: f32,
    z: f32,
    r: f32,
    packs: [Pack; MAX_SPOT_PACKS],
}

impl Spot {
    /// Row of `spots.json`.
    #[inline]
    pub fn def(&self) -> usize {
        usize::from(self.def)
    }

    #[inline]
    pub fn packs(&self) -> &[Pack] {
        &self.packs
    }
}

/// The spots of one zone instance.
#[derive(Clone, Debug)]
pub struct Spots {
    list: Vec<Spot>,
    /// The spot served first next pass, so `channel_cap` is shared in turn.
    first: u8,
}

impl Spots {
    pub(crate) fn new() -> Self {
        Self {
            list: Vec::with_capacity(MAX_ZONE_SPOTS),
            first: 0,
        }
    }

    #[inline]
    pub(crate) fn list(&self) -> &[Spot] {
        &self.list
    }

    /// The level range of the ground at `(x, z)` outside the circles: that of the spot whose
    /// edge is nearest. Every spot's range is inside the zone band, and a zone's spots cover it.
    /// `None` without a content zone.
    pub(crate) fn levels_at(&self, db: &ContentDb, x: f32, z: f32) -> Option<[u8; 2]> {
        let edge = |s: &Spot| sqrt(len2(s.x - x, s.z - z)) - s.r;
        let near = self
            .list
            .iter()
            .min_by(|a, b| edge(a).total_cmp(&edge(b)))?;
        db.spots.get(near.def()).map(|d| d.level)
    }

    /// `(x, z)` is within `margin` of a spot circle.
    pub(crate) fn covers(&self, x: f32, z: f32, margin: f32) -> bool {
        self.list.iter().any(|s| {
            let r = s.r + margin;
            len2(s.x - x, s.z - z) < r * r
        })
    }
}

/// Takes the spots of content zone `zone`. Allocation-free.
pub(crate) fn set_zone(w: &mut ZoneWorld, zone: ZoneId) {
    w.spots.list.clear();
    w.spots.first = 0;
    if w.cfg.kind != ZoneKind::Overworld {
        return;
    }
    for (i, def) in w.db.spots.rows().iter().enumerate() {
        if def.zone != zone || w.spots.list.len() >= MAX_ZONE_SPOTS {
            continue;
        }
        w.spots.list.push(Spot {
            def: i as u16,
            x: def.at[0],
            z: def.at[1],
            r: def.r,
            packs: [Pack::FREE; MAX_SPOT_PACKS],
        });
    }
}

/// Live members of `pack`.
fn alive(w: &ZoneWorld, pack: &Pack) -> u16 {
    pack.members()
        .iter()
        .filter(|&&r| monster_ref_live(w, r))
        .count() as u16
}

/// Some live avatar is within `radius` of `(x, z)`.
fn avatar_within(w: &ZoneWorld, x: f32, z: f32, radius: f32) -> bool {
    let av = &w.avatars;
    (0..av.used.len()).any(|a| {
        av.used[a] && !av.life[a].dead && len2(av.mv[a].x - x, av.mv[a].z - z) <= radius * radius
    })
}

/// Parties among the live avatars within `radius` of `(x, z)`; an avatar without a party counts
/// as one.
fn parties_within(w: &ZoneWorld, x: f32, z: f32, radius: f32) -> u32 {
    let av = &w.avatars;
    let mut seen = [0_u16; PARTIES];
    let mut named = 0;
    let mut n = 0;
    for a in 0..av.used.len() {
        if !av.used[a] || av.life[a].dead || len2(av.mv[a].x - x, av.mv[a].z - z) > radius * radius
        {
            continue;
        }
        let party = av.party[a];
        if party != 0 {
            if seen[..named].contains(&party) {
                continue;
            }
            if named < PARTIES {
                seen[named] = party;
                named += 1;
            }
        }
        n += 1;
    }
    n
}

/// Packs a spot keeps with `parties` hunting it: `packs × (1 + party_step per extra party)`,
/// at most `packs × party_max`.
fn pack_target(w: &ZoneWorld, def: &SpotDef, parties: u32) -> usize {
    let rules = &w.db.spot_rules;
    let scale = (1.0 + rules.party_step * parties.saturating_sub(1) as f32).min(rules.party_max);
    let extra = flood::density(w).map_or(0, |f| usize::from(f.spot_extra_packs));
    ((f32::from(def.packs) * scale) as usize + extra).min(MAX_SPOT_PACKS)
}

/// One spawner pass over the spots: cools cleared packs, drops packs nobody is near and fills
/// at most one pack per active spot.
pub(crate) fn run(w: &mut ZoneWorld) {
    let n = w.spots.list.len();
    if n == 0 {
        return;
    }
    let rules = w.db.spot_rules;
    let mut live: u16 = 0;
    for s in 0..n {
        let (x, z, def) = {
            let spot = &w.spots.list[s];
            (spot.x, spot.z, spot.def())
        };
        let Some(def) = w.db.spots.get(def) else {
            continue;
        };
        let deserted = !avatar_within(w, x, z, rules.despawn_radius);
        for p in 0..MAX_SPOT_PACKS {
            let mut pack = w.spots.list[s].packs[p];
            if pack.len == 0 {
                pack.wait = (pack.wait - INTERVAL).max(0.0);
            } else {
                let left = alive(w, &pack);
                if left == 0 {
                    // Cleared: the respawn timer starts now.
                    pack = Pack {
                        wait: f32::from(def.respawn_s),
                        ..Pack::FREE
                    };
                } else if deserted && !fighting(w, &pack) {
                    // A pack that lost a member still owes its respawn time.
                    let wait = if left < u16::from(pack.len) {
                        f32::from(def.respawn_s)
                    } else {
                        0.0
                    };
                    despawn(w, &pack);
                    pack = Pack { wait, ..Pack::FREE };
                } else {
                    live += left;
                }
            }
            w.spots.list[s].packs[p] = pack;
        }
    }

    let first = usize::from(w.spots.first) % n;
    w.spots.first = ((first + 1) % n) as u8;
    let dark = stakes::night(w) > stakes::DARK;
    for k in 0..n {
        let s = (first + k) % n;
        let (x, z, r, def) = {
            let spot = &w.spots.list[s];
            (spot.x, spot.z, spot.r, spot.def())
        };
        let Some(def) = w.db.spots.get(def) else {
            continue;
        };
        if (def.night && !dark) || !avatar_within(w, x, z, rules.active_radius) {
            continue;
        }
        let parties = parties_within(w, x, z, r + rules.party_margin);
        let packs = &w.spots.list[s].packs;
        // Cooling slots count: a spare slot must not stand in for a pack that is respawning.
        let taken = packs.iter().filter(|p| p.len > 0 || p.wait > 0.0).count();
        if taken >= pack_target(w, def, parties) {
            continue;
        }
        let Some(p) = packs.iter().position(|p| p.len == 0 && p.wait <= 0.0) else {
            continue;
        };
        if let Some(pack) = fill(w, def, x, z, r, rules.channel_cap.saturating_sub(live)) {
            live += u16::from(pack.len);
            w.spots.list[s].packs[p] = pack;
        }
    }
}

/// A live member of `pack` is in a fight.
fn fighting(w: &ZoneWorld, pack: &Pack) -> bool {
    pack.members().iter().any(|&r| {
        monster_ref_live(w, r)
            && matches!(
                w.monsters.ai[usize::from(r.slot)].state,
                AiState::Chase | AiState::Attack | AiState::Special
            )
    })
}

/// Removes the live members of `pack`; corpses are the respawn system's.
fn despawn(w: &mut ZoneWorld, pack: &Pack) {
    for &r in pack.members() {
        if monster_ref_live(w, r) {
            spawner::free_monster(w, usize::from(r.slot));
        }
    }
}

/// A place for a pack inside the circle, away from avatars when there is room.
fn anchor(w: &mut ZoneWorld, x: f32, z: f32, r: f32) -> Option<(f32, f32)> {
    let rules = w.db.spot_rules;
    let reach = (r - rules.pack_spread).max(0.0);
    let mut crowded = None;
    for _ in 0..ANCHOR_TRIES {
        let ang = w.rng_spawn.next_f32() * TAU;
        let d = reach * sqrt(w.rng_spawn.next_f32());
        let (px, pz) = (x + cos(ang) * d, z + sin(ang) * d);
        if !spawner::clear(w, px, pz) {
            continue;
        }
        if !avatar_within(w, px, pz, rules.spawn_clearance) {
            return Some((px, pz));
        }
        crowded = Some((px, pz));
    }
    crowded
}

/// One member of the spot's pack table, by weight.
fn pick(w: &mut ZoneWorld, def: &SpotDef) -> Option<(MonsterId, MonsterRank)> {
    let total: u32 = def.pack.iter().map(|m| u32::from(m.weight)).sum();
    let mut roll = w.rng_spawn.below(total.max(1));
    for m in &def.pack {
        if roll < u32::from(m.weight) {
            return Some((m.monster, m.rank));
        }
        roll -= u32::from(m.weight);
    }
    None
}

/// Spawns one pack, or nothing when `room` (the channel cap) or the monster pool has no place
/// for all of it.
fn fill(w: &mut ZoneWorld, def: &SpotDef, x: f32, z: f32, r: f32, room: u16) -> Option<Pack> {
    let rules = w.db.spot_rules;
    let [lo, hi] = def.pack_size;
    let flood = flood::density(w);
    let size = u32::from(lo)
        + w.rng_spawn.below(u32::from(hi.saturating_sub(lo)) + 1)
        + flood.map_or(0, |f| u32::from(f.spot_pack_add));
    let size = (size as usize).min(MAX_SPOT_PACK_SIZE);
    if size > usize::from(room) || size > w.monsters.free.len() {
        return None;
    }
    let (ax, az) = anchor(w, x, z, r)?;
    let [min, max] = def.level;
    let level = min + w.rng_spawn.below(u32::from(max.saturating_sub(min)) + 1) as u8;
    // One roll decides the pack's kind.
    let roll = w.rng_spawn.next_f32();
    let promote = level >= rules.elite_min_level;
    let champion = promote && roll < rules.champion_chance;
    let led = promote
        && !champion
        && in_band(
            roll,
            rules.champion_chance,
            rules.elite_chance
                + rules.elite_night_bonus * stakes::night(w)
                + spawner::tier_elite_chance(w)
                + flood.map_or(0.0, |f| f.elite_chance),
        );
    let elites = if champion {
        usize::from(rules.champion_size).min(size)
    } else {
        usize::from(led)
    };

    let mut pack = Pack::FREE;
    let mut leader: Option<(MonsterId, spawner::Affixes)> = None;
    for i in 0..size {
        let Some((mut monster, mut rank)) = pick(w, def) else {
            break;
        };
        let mut shared = None;
        if i < elites {
            rank = MonsterRank::Elite;
            // Champions are one kind with the same affixes.
            if champion && let Some((kind, affixes)) = leader {
                monster = kind;
                shared = Some(affixes);
            }
        }
        let ox = w.rng_spawn.range_f32(-rules.pack_spread, rules.pack_spread);
        let oz = w.rng_spawn.range_f32(-rules.pack_spread, rules.pack_spread);
        let (mx, mz) = if spawner::clear(w, ax + ox, az + oz) {
            (ax + ox, az + oz)
        } else {
            (ax, az)
        };
        let Some(m) = spawner::spawn(w, monster, rank, level, mx, mz, 0, shared) else {
            break;
        };
        if champion && i == 0 {
            let info = &w.monsters.info[usize::from(m.slot)];
            leader = Some((monster, (info.affixes, info.affix_len)));
        }
        pack.members[usize::from(pack.len)] = m;
        pack.len += 1;
    }
    // The top of the same roll brings a treasure creature along (`treasure_chance`, §13.2).
    if !champion
        && !led
        && treasure(roll, rules.treasure_chance)
        && let Some(thief) = rules.treasure
        && pack.len > 0
        && usize::from(pack.len) < MAX_SPOT_PACK_SIZE
        && usize::from(pack.len) < usize::from(room)
        && !w.monsters.free.is_empty()
        && let Some(m) = spawner::spawn(w, thief, MonsterRank::Normal, level, ax, az, 0, None)
    {
        pack.members[usize::from(pack.len)] = m;
        pack.len += 1;
    }
    (pack.len > 0).then_some(pack)
}

/// `roll` falls in the top `chance` of `0..1`, the treasure creature's band.
#[inline]
fn treasure(roll: f32, chance: f32) -> bool {
    chance > 0.0 && roll >= 1.0 - chance
}

/// `roll` (uniform in `0..1`) falls in the `chance` wide band that starts at `from`.
#[inline]
fn in_band(roll: f32, from: f32, chance: f32) -> bool {
    roll >= from && roll < from + chance
}

pub(crate) fn hash_state(h: &mut StateHasher, w: &ZoneWorld) {
    h.u32(u32::from(w.spots.first));
    for spot in &w.spots.list {
        h.u32(u32::from(spot.def));
        for pack in &spot.packs {
            h.u32(u32::from(pack.len));
            h.f32(pack.wait);
            for r in pack.members() {
                h.u32(u32::from(r.slot));
                h.u32(u32::from(r.generation));
            }
        }
    }
}

#[cfg(test)]
mod tests;
