// Ported from Brushwild (MIT) src/game/systems/spawner.ts — see THIRD_PARTY_NOTICES.md
//! The spawner (`docs/specs/mmo.md` §8.3 step 8): training spots ([`spots`]), ambient packs
//! around avatars by biome, den elites, despawn, content spawn groups, boss summons and site
//! NPCs.
//!
//! Levels: in a content zone, ambient and den monsters take the range of the nearest training spot,
//! so they stay inside the zone band; a world without a content zone uses `level_at`.

use rb_sim_content::ContentDb;
use rb_sim_content::common::{Difficulty, MonsterRank};
use rb_sim_content::ids::{MonsterId, SpawnGroupId};
use rb_sim_content::world::SpawnWho;
use rb_sim_math::{TAU, atan2, cos, len2, sin, sqrt};

use crate::rpg::{rng_chance, stats::level_at};
use crate::zone::state::{
    AFFIX_SLOTS, AiState, MonsterAi, MonsterLife, MonsterPos, MonsterRef, NONE, NpcSlot,
    SpecialState, Statuses, Threat,
};
use crate::zone::systems::movement::water_depth;
use crate::zone::systems::{endgame, flood, nemesis, quests, spots};
use crate::zone::terrain::{BIOME_COUNT, BiomeId, WorldGen, ZoneTerrain, biome_weights};
use crate::zone::world::{
    MAX_NPCS, ZoneConfig, ZoneEvent, ZoneEventKind, ZoneKind, ZoneWorld, rank_index,
};

/// Packs spawn at least this far from an avatar (`NEAR`).
pub const NEAR: f32 = 26.0;
/// And at most this far (`FAR`).
pub const FAR: f32 = 58.0;
/// Ambient monsters this far from every avatar despawn (`DESPAWN`).
pub const DESPAWN: f32 = 82.0;
/// Seconds between spawner passes.
pub const INTERVAL: f32 = 0.35;
/// Dens stock within this distance of an avatar and unstock beyond [`DEN_FORGET`].
pub const DEN_NEAR: f32 = 70.0;
pub const DEN_FORGET: f32 = 200.0;
/// Side of a biome lookup cell.
const BIOME_CELL: f32 = 16.0;
/// Monsters per biome table.
const BIOME_MONSTERS: usize = 4;

/// What the spawner keeps between passes; sized at construction.
#[derive(Clone, Debug)]
pub struct SpawnerState {
    timer: f32,
    /// Per site: its den elite is out.
    den_stocked: Vec<bool>,
    /// Biome of each [`BIOME_CELL`] cell of the zone.
    biome_x0: f32,
    biome_z0: f32,
    biome_w: u32,
    biome_h: u32,
    biomes: Vec<u8>,
    /// Per biome: up to four `(monster, weight)`.
    table: [[(MonsterId, u8); BIOME_MONSTERS]; BIOME_COUNT],
    table_len: [u8; BIOME_COUNT],
    cragling: Option<MonsterId>,
    /// Round-robin over avatars, one spawn try per pass.
    next_avatar: u16,
}

impl SpawnerState {
    pub(crate) fn new(db: &ContentDb, cfg: &ZoneConfig, terrain: &ZoneTerrain) -> Self {
        let mut table = [[(MonsterId(0), 0_u8); BIOME_MONSTERS]; BIOME_COUNT];
        let mut table_len = [0_u8; BIOME_COUNT];
        for b in 0..BIOME_COUNT {
            let Some(id) = BiomeId::from_index(b as u8) else {
                continue;
            };
            for &(key, weight) in id.def().monsters {
                let n = table_len[b] as usize;
                if n >= BIOME_MONSTERS {
                    break;
                }
                if let Some(i) = db.monsters.find(key) {
                    table[b][n] = (MonsterId(i as u16), weight);
                    table_len[b] += 1;
                }
            }
        }
        let (ox, oz) = terrain.collision().origin();
        let (cw, ch) = terrain.collision().dimensions();
        let mut biomes = Vec::new();
        let (mut bw, mut bh) = (0, 0);
        if cfg.kind == ZoneKind::Overworld && cfg.spawning {
            bw = cw.div_ceil(BIOME_CELL as u32);
            bh = ch.div_ceil(BIOME_CELL as u32);
            biomes.reserve_exact((bw * bh) as usize);
            let wgen = WorldGen::new(cfg.world_seed);
            let mut weights = [0.0_f32; BIOME_COUNT];
            for j in 0..bh {
                for i in 0..bw {
                    let x = ox as f32 + (i as f32 + 0.5) * BIOME_CELL;
                    let z = oz as f32 + (j as f32 + 0.5) * BIOME_CELL;
                    let elev = wgen.natural_height(x, z);
                    let c = wgen.sample_climate(x, z, elev);
                    biomes.push(biome_weights(&c, &mut weights) as u8);
                }
            }
        }
        Self {
            timer: INTERVAL,
            den_stocked: vec![false; terrain.sites().len()],
            biome_x0: ox as f32,
            biome_z0: oz as f32,
            biome_w: bw,
            biome_h: bh,
            biomes,
            table,
            table_len,
            cragling: db.monsters.find("cragling").map(|i| MonsterId(i as u16)),
            next_avatar: 0,
        }
    }

    fn biome_at(&self, x: f32, z: f32) -> usize {
        if self.biomes.is_empty() {
            return 0;
        }
        let i =
            (((x - self.biome_x0) / BIOME_CELL).floor() as i64).clamp(0, self.biome_w as i64 - 1);
        let j =
            (((z - self.biome_z0) / BIOME_CELL).floor() as i64).clamp(0, self.biome_h as i64 - 1);
        self.biomes[(j as usize) * self.biome_w as usize + i as usize] as usize
    }
}

/// Distance from `(x, z)` to the nearest live avatar.
fn nearest_avatar(w: &ZoneWorld, x: f32, z: f32) -> f32 {
    let mut best = f32::MAX;
    for a in 0..w.avatars.used.len() {
        if w.avatars.used[a] && !w.avatars.life[a].dead {
            let v = &w.avatars.mv[a];
            best = best.min(len2(v.x - x, v.z - z));
        }
    }
    if best == f32::MAX { best } else { sqrt(best) }
}

/// The spawner system.
pub fn run(w: &mut ZoneWorld) {
    w.spawner.timer -= w.dt;
    if w.spawner.timer > 0.0 {
        return;
    }
    w.spawner.timer += INTERVAL;
    if w.cfg.kind == ZoneKind::Dungeon || !w.cfg.spawning {
        return;
    }
    // Despawn ambient monsters no avatar is near, unless they are fighting.
    for m in 0..w.monsters.used.len() {
        if !w.monsters.used[m] || w.monsters.life[m].dead || !w.monsters.info[m].ambient {
            continue;
        }
        if matches!(
            w.monsters.ai[m].state,
            AiState::Chase | AiState::Attack | AiState::Special
        ) {
            continue;
        }
        let p = w.monsters.pos[m];
        if nearest_avatar(w, p.x, p.z) > DESPAWN {
            free_monster(w, m);
        }
    }
    dens(w);
    // Spots go first: they take their monsters from the pool before the ambient packs.
    spots::run(w);
    ambient(w);
    nemesis::run(w);
}

/// The level band of the content zone (`zones.json`).
fn zone_band(w: &ZoneWorld) -> Option<[u8; 2]> {
    let zone = w.quests.zone?;
    w.db.zones.get(zone.index()).map(|z| z.band)
}

/// Den elites (`den` sites): one per den while an avatar is near.
fn dens(w: &mut ZoneWorld) {
    for s in 0..w.terrain.sites().len() {
        let site = &w.terrain.sites()[s];
        if !site.den {
            continue;
        }
        let (sx, sz, biome) = (site.x, site.z, site.biome as usize);
        let d = nearest_avatar(w, sx, sz);
        if w.spawner.den_stocked[s] {
            if d > DEN_FORGET {
                w.spawner.den_stocked[s] = false;
            }
            continue;
        }
        if d >= DEN_NEAR || w.spawner.table_len[biome] == 0 {
            continue;
        }
        let def = w.spawner.table[biome][0].0;
        // One above the ground around it, but never above the zone band.
        let level = match (w.spots.levels_at(w.db, sx, sz), zone_band(w)) {
            (Some([_, hi]), Some([_, top])) => hi.saturating_add(1).min(top),
            _ => (level_at(sqrt(len2(sx, sz))) + 1).clamp(1, 99) as u8,
        };
        if let Some(r) = spawn_monster(w, def, MonsterRank::Elite, level, sx + 2.5, sz, 1) {
            w.monsters.info[r.slot as usize].resident = true;
            w.spawner.den_stocked[s] = true;
        }
    }
}

/// Is `(x, z)` dry ground a monster can stand on, away from safe sites and duel grounds?
pub fn clear(w: &ZoneWorld, x: f32, z: f32) -> bool {
    if !w.terrain.is_walkable(x, z)
        || water_depth(&w.terrain, x, z) > 0.1
        || quests::near_duel_ground(w, x, z, 6.0)
    {
        return false;
    }
    !w.terrain.sites().iter().any(|s| {
        let r = s.safe + 6.0;
        s.safe > 0.0 && len2(s.x - x, s.z - z) < r * r
    })
}

/// One ambient pack try near the next avatar, while it has fewer than `ambient_cap` around.
fn ambient(w: &mut ZoneWorld) {
    let n = w.avatars.used.len();
    if w.monsters.free.is_empty() || n == 0 {
        return;
    }
    let mut a = NONE as usize;
    for k in 0..n {
        let i = (w.spawner.next_avatar as usize + k) % n;
        if w.avatars.used[i] && !w.avatars.life[i].dead {
            a = i;
            break;
        }
    }
    if a == NONE as usize {
        return;
    }
    w.spawner.next_avatar = ((a + 1) % n) as u16;
    let v = w.avatars.mv[a];
    let reach = FAR + 8.0;
    let mut around = 0;
    for m in 0..w.monsters.used.len() {
        if w.monsters.used[m] && !w.monsters.life[m].dead && w.monsters.info[m].ambient {
            let p = &w.monsters.pos[m];
            if len2(p.x - v.x, p.z - v.z) < reach * reach {
                around += 1;
            }
        }
    }
    let flood = flood::density(w);
    let cap = flood.map_or(w.cfg.ambient_cap, |f| {
        (f32::from(w.cfg.ambient_cap) * f.ambient_cap_mul).round() as u16
    });
    if around >= cap {
        return;
    }
    let rng = &mut w.rng_spawn;
    let ang = rng.next_f32() * TAU;
    let r = NEAR + rng.next_f32() * (FAR - NEAR);
    let (x, z) = (v.x + cos(ang) * r, v.z + sin(ang) * r);
    if !clear(w, x, z) || w.spots.covers(x, z, w.db.spot_rules.ambient_margin) {
        return;
    }
    let b = w.spawner.biome_at(x, z);
    let len = w.spawner.table_len[b] as usize;
    if len == 0 {
        return;
    }
    let total: u32 = w.spawner.table[b][..len]
        .iter()
        .map(|e| u32::from(e.1))
        .sum();
    let mut pick = w.rng_spawn.below(total.max(1));
    let mut def = w.spawner.table[b][0].0;
    for e in &w.spawner.table[b][..len] {
        if pick < u32::from(e.1) {
            def = e.0;
            break;
        }
        pick -= u32::from(e.1);
    }
    let rng = &mut w.rng_spawn;
    let spread = if Some(def) == w.spawner.cragling {
        1.5
    } else {
        3.2
    };
    let pack =
        1 + (rng.next_f32() * spread) as u32 + flood.map_or(0, |f| u32::from(f.ambient_pack_add));
    let level = match w.spots.levels_at(w.db, x, z) {
        // As the spots roll their packs: any level of the range.
        Some([lo, hi]) => lo + rng.below(u32::from(hi.saturating_sub(lo)) + 1) as u8,
        None => {
            let bump = u32::from(rng_chance(rng, 0.3));
            (level_at(sqrt(len2(x, z))) + bump).clamp(1, 99) as u8
        }
    };
    let elite_chance = tier_elite_chance(w)
        + flood.map_or(0.0, |f| f.elite_chance)
        + 0.05
        + 0.08 * w.night
        + match w.cfg.difficulty {
            Difficulty::Veteran => 0.03,
            Difficulty::Nightmare => 0.06,
            _ => 0.0,
        };
    for i in 0..pack {
        let rng = &mut w.rng_spawn;
        let ox = rng.range_f32(-2.5, 2.5);
        let oz = rng.range_f32(-2.5, 2.5);
        let elite = i == 0 && level >= 2 && rng_chance(rng, elite_chance);
        let rank = if elite {
            MonsterRank::Elite
        } else {
            MonsterRank::Normal
        };
        if let Some(r) = spawn_monster(w, def, rank, level, x + ox, z + oz, 0) {
            w.monsters.info[r.slot as usize].ambient = true;
        }
    }
}

/// What the instance's world tier adds to the chance of an elite (§14.1).
pub(crate) fn tier_elite_chance(w: &ZoneWorld) -> f32 {
    w.endgame.tier.map_or(0.0, |t| t.elite_chance)
}

/// The HP factor of a boss for the `avatars` in its instance when it spawns.
pub(crate) fn boss_crowd(avatars: u16) -> f32 {
    1.0 + 0.75 * f32::from(avatars.max(1) - 1)
}

/// The share of its life the barrier of a Warded monster takes: a boss has far more life, so half.
pub(crate) fn ward_share(boss: bool) -> f32 {
    if boss { 0.15 } else { 0.3 }
}

/// Elite affixes of a monster: row indexes and how many.
pub(crate) type Affixes = ([u8; AFFIX_SLOTS], u8);

/// Picks elite affixes (`rollAffixes`): `max(min, 1 + (level ≥ 15) + (boss and level ≥ 30))`.
fn roll_affixes(w: &mut ZoneWorld, rank: MonsterRank, level: u8, min: u8) -> Affixes {
    let mut out = [0_u8; AFFIX_SLOTS];
    let rows = w.db.elite_affixes.len().min(8);
    let n = if rank == MonsterRank::Normal {
        min
    } else {
        min.max(1 + u8::from(level >= 15) + u8::from(rank == MonsterRank::Boss && level >= 30))
    };
    let n = if rank == MonsterRank::Normal {
        usize::from(n)
    } else {
        // The world tier multiplies an elite's affixes; the key's Overdraw adds to them.
        let mul = w.endgame.tier.map_or(1.0, |t| t.elite_affix_mul);
        (f32::from(n) * mul).ceil() as usize + usize::from(endgame::keys::spawn_mods(w, rank).1)
    };
    let n = n.min(rows).min(AFFIX_SLOTS);
    let mut pool = [0_u8; 8];
    for (i, p) in pool.iter_mut().enumerate() {
        *p = i as u8;
    }
    for i in 0..n {
        let j = i + w.rng_spawn.below((rows - i) as u32) as usize;
        pool.swap(i, j);
        out[i] = pool[i];
    }
    (out, n as u8)
}

/// Spawns one monster (`scaleMonster` and the spawn half of `spawnMonster`).
pub(crate) fn spawn_monster(
    w: &mut ZoneWorld,
    def_id: MonsterId,
    rank: MonsterRank,
    level: u8,
    x: f32,
    z: f32,
    min_affixes: u8,
) -> Option<MonsterRef> {
    spawn(w, def_id, rank, level, x, z, min_affixes, None)
}

/// [`spawn_monster`] with the affixes of another monster (a champion pack's), when given.
#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn(
    w: &mut ZoneWorld,
    def_id: MonsterId,
    rank: MonsterRank,
    level: u8,
    x: f32,
    z: f32,
    min_affixes: u8,
    shared: Option<Affixes>,
) -> Option<MonsterRef> {
    let def = w.db.monsters.get(def_id.index())?;
    let slot = w.monsters.free.pop()? as usize;
    let tier = w.endgame.tier;
    let level = level.max(tier.map_or(0, |t| t.level_floor)).clamp(1, 99);
    let (affixes, affix_len) = match shared {
        Some(a) => a,
        None => roll_affixes(w, rank, level, min_affixes),
    };
    let mut affix_mask = 0_u8;
    let (mut speed_mul, mut cd_mul, mut taken) = (1.0_f32, 1.0_f32, 1.0_f32);
    for &i in &affixes[..affix_len as usize] {
        affix_mask |= 1 << i;
        if let Some(d) = w.db.elite_affixes.get(i as usize) {
            speed_mul *= d.speed_mul.unwrap_or(1.0);
            cd_mul *= d.cd_mul.unwrap_or(1.0);
            taken *= d.taken.unwrap_or(1.0);
        }
    }
    let sc = &w.scales;
    let rs = sc.rank[rank_index(rank)];
    let k = f32::from(level - 1);
    let boss = rank == MonsterRank::Boss;
    let crowd = if boss {
        boss_crowd(w.avatars.count)
    } else {
        1.0
    };
    let (tier_hp, tier_atk) = tier.map_or((1.0, 1.0), |t| (t.monster_hp, t.monster_atk));
    let key_hp = endgame::keys::spawn_mods(w, rank).0;
    // A keystone rift's own factor (§14.3); 1 elsewhere.
    let power = w.rift.power();
    let max_hp =
        (def.hp * (1.0 + sc.hp_per_level * k) * rs[0] * sc.diff_hp * crowd) * tier_hp * key_hp;
    let max_hp = (max_hp * power).round().max(1.0);
    let atk = def.atk * (1.0 + sc.atk_per_level * k) * rs[1] * sc.diff_atk * tier_atk * power;
    let xp_scale = w.db.progression.monster_xp_scale(level);
    let tier_xp = endgame::tier_of(w.cfg.world_tier).xp_mul();
    let xp = (def.xp as f32 * (1.0 + sc.xp_per_level * k) * rs[2] * sc.diff_xp * xp_scale * tier_xp)
        .round() as u32;
    let elite = rank != MonsterRank::Normal;
    let radius = def.radius * if elite { 1.4 } else { 1.0 } * if boss { 1.25 } else { 1.0 };

    let ms = &mut w.monsters;
    ms.used[slot] = true;
    ms.generation[slot] = ms.generation[slot].wrapping_add(1);
    let info = &mut ms.info[slot];
    info.def = def_id;
    info.rank = rank;
    info.level = level;
    info.affixes = affixes;
    info.affix_len = affix_len;
    info.affix_mask = affix_mask;
    info.atk = atk;
    info.xp = xp;
    info.armor = f32::from(level) * 1.5;
    info.dr = 1.0 - taken + if boss { 0.1 } else { 0.0 };
    info.radius = radius;
    info.speed_mul = speed_mul;
    info.cd_mul = cd_mul;
    info.personal_to = NONE;
    info.party_to = 0;
    info.group = NONE;
    info.resident = false;
    info.ambient = false;
    let warded = affix_mask & w.keys.a.warded != 0;
    ms.life[slot] = MonsterLife {
        hp: max_hp,
        max_hp,
        barrier: if warded {
            max_hp * ward_share(boss)
        } else {
            0.0
        },
        ..MonsterLife::default()
    };
    let rng = &mut w.rng_spawn;
    ms.pos[slot] = MonsterPos {
        x,
        z,
        yaw: rng.next_f32() * TAU,
        lift: 0.0,
    };
    ms.ai[slot] = MonsterAi {
        state: AiState::Idle,
        hx: x,
        hz: z,
        gx: x,
        gz: z,
        timer: rng.next_f32() * 3.0,
        scd: 1.0 + rng.next_f32() * 2.5,
        affix_t: 2.0,
        target: NONE,
        ..MonsterAi::default()
    };
    ms.sp[slot] = SpecialState::default();
    ms.statuses[slot] = Statuses::new();
    ms.threat[slot] = Threat::default();
    let r = MonsterRef {
        slot: slot as u16,
        generation: ms.generation[slot],
    };
    w.events.push(
        ZoneEvent::new(
            ZoneEventKind::MonsterSpawned,
            r.slot,
            rank_index(rank) as u16,
        )
        .at(x, z)
        .value(u32::from(def_id.0)),
    );
    Some(r)
}

/// Spawns content spawn group `group` around `(x, z)` at `level` plus each member's offset.
pub(crate) fn spawn_group(w: &mut ZoneWorld, group: usize, x: f32, z: f32, level: u8) -> u16 {
    spawn_group_owned(w, group, x, z, level, NONE, 0)
}

/// [`spawn_group`] for a quest action (§12.4): every member is tagged with the group and, when
/// `owner` is an avatar, seen and fought only by it (and by party `party` when not 0). NPCs reuse
/// a free slot first. Returns how many monsters spawned.
pub(crate) fn spawn_group_owned(
    w: &mut ZoneWorld,
    group: usize,
    x: f32,
    z: f32,
    level: u8,
    owner: u16,
    party: u16,
) -> u16 {
    let Some(g) = w.db.spawn_groups.get(group) else {
        return 0;
    };
    let mut n = 0;
    for member in &g.members {
        for _ in 0..member.count {
            let ox = w.rng_spawn.range_f32(-g.spread, g.spread);
            let oz = w.rng_spawn.range_f32(-g.spread, g.spread);
            match member.who {
                SpawnWho::Monster {
                    monster,
                    rank,
                    level: off,
                } => {
                    let lvl = (i16::from(level) + i16::from(off)).clamp(1, 99) as u8;
                    if let Some(r) = spawn_monster(w, monster, rank, lvl, x + ox, z + oz, 0) {
                        let info = &mut w.monsters.info[r.slot as usize];
                        info.group = group as u16;
                        info.personal_to = owner;
                        info.party_to = if owner == NONE { 0 } else { party };
                        // An event's boss, not one of a player's quest.
                        if owner == NONE {
                            endgame::bosses::track(w, r);
                        }
                        n += 1;
                    }
                }
                SpawnWho::Npc { npc } => {
                    let slot = NpcSlot {
                        npc: Some(npc),
                        role: 0xFF,
                        site: NONE,
                        x: x + ox,
                        z: z + oz,
                        yaw: 0.0,
                        owner,
                        party: if owner == NONE { 0 } else { party },
                        group: group as u16,
                    };
                    if let Some(free) = w.npcs.list.iter().position(NpcSlot::is_free) {
                        w.npcs.list[free] = slot;
                    } else if w.npcs.list.len() < MAX_NPCS {
                        w.npcs.list.push(slot);
                    }
                }
            }
        }
    }
    n
}

/// A boss's summons at half health (`summonAround`): `n` of its kind, a level lower, chasing.
pub(crate) fn summon_around(w: &mut ZoneWorld, m: usize, n: u32) {
    let info = w.monsters.info[m];
    let p = w.monsters.pos[m];
    let target = w.monsters.ai[m].target;
    for i in 0..n {
        let ang = i as f32 / n as f32 * TAU;
        let (x, z) = (p.x + cos(ang) * 3.0, p.z + sin(ang) * 3.0);
        let level = info.level.saturating_sub(1).max(1);
        let Some(r) = spawn_monster(w, info.def, MonsterRank::Normal, level, x, z, 0) else {
            return;
        };
        let s = r.slot as usize;
        w.monsters.info[s].personal_to = info.personal_to;
        w.monsters.info[s].party_to = info.party_to;
        let ai = &mut w.monsters.ai[s];
        ai.provoked = true;
        if target != NONE {
            ai.state = AiState::Chase;
            ai.target = target;
            w.monsters.threat[s].add(target, 1.0);
        }
    }
}

/// A summoner calls the monsters of `group` around itself, up to `cap` alive at once, and
/// sets them on its target (variety.md). Returns how many came.
pub(crate) fn spawn_adds(w: &mut ZoneWorld, m: usize, group: SpawnGroupId, cap: u32) -> u16 {
    let info = w.monsters.info[m];
    let mut alive = 0_u32;
    for s in 0..w.monsters.used.len() {
        if w.monsters.used[s]
            && !w.monsters.life[s].dead
            && w.monsters.info[s].group == group.0
            && w.monsters.info[s].personal_to == info.personal_to
        {
            alive += 1;
        }
    }
    if alive >= cap {
        return 0;
    }
    let p = w.monsters.pos[m];
    let target = w.monsters.ai[m].target;
    let n = spawn_group_owned(
        w,
        group.index(),
        p.x,
        p.z,
        info.level,
        info.personal_to,
        info.party_to,
    );
    if target != NONE {
        for s in 0..w.monsters.used.len() {
            if w.monsters.used[s]
                && !w.monsters.life[s].dead
                && w.monsters.info[s].group == group.0
                && w.monsters.info[s].personal_to == info.personal_to
                && w.monsters.ai[s].target == NONE
            {
                let ai = &mut w.monsters.ai[s];
                ai.provoked = true;
                ai.state = AiState::Chase;
                ai.target = target;
                w.monsters.threat[s].add(target, 1.0);
            }
        }
    }
    n
}

/// Places the NPCs of every site (`spawnSiteNpcs`).
pub(crate) fn spawn_site_npcs(w: &mut ZoneWorld) {
    for s in 0..w.terrain.sites().len() {
        let site = &w.terrain.sites()[s];
        for k in 0..site.npc_count as usize {
            if w.npcs.list.len() >= MAX_NPCS {
                return;
            }
            let n = site.npcs[k];
            w.npcs.list.push(NpcSlot {
                npc: None,
                role: n.role as u8,
                site: s as u16,
                x: n.x,
                z: n.z,
                yaw: atan2(n.x - site.x, -(n.z - site.z)),
                owner: NONE,
                party: 0,
                group: NONE,
            });
        }
    }
}

/// Frees monster slot `m` (despawn or a cleared corpse).
pub(crate) fn free_monster(w: &mut ZoneWorld, m: usize) {
    let ms = &mut w.monsters;
    if !ms.used[m] {
        return;
    }
    ms.used[m] = false;
    ms.life[m].dead = true;
    ms.threat[m].clear();
    ms.statuses[m].clear();
    ms.free.push(m as u16);
}
