//! World bosses and boss lairs (`docs/specs/mmo.md` §14.4, §5.2), and the monsters of a keyed or
//! lair dungeon. `bosses.json` says which monster is what.
//!
//! A world boss grows with the players around it and pays each player who dealt its share of the
//! damage, once a day. A lair boss is summoned with materials from a town; the lair closes a
//! minute after it dies.

use rb_sim_content::ContentDb;
use rb_sim_content::common::{MonsterRank, Rarity};
use rb_sim_content::endgame::{BossDef, BossRule, MAX_WORLD_BOSSES};
use rb_sim_content::ids::{ItemBaseId, MonsterId};
use rb_sim_content::items::DelveRoster;
use rb_sim_math::{TAU, cos, len2, sin};

use crate::rpg::inventory::spend_material;
use crate::rpg::items::{DropSource, RollOptions, generate_item};
use crate::rpg::rng_chance;
use crate::zone::state::{MonsterRef, NONE};
use crate::zone::systems::loot::{self, DropPayload};
use crate::zone::systems::quests::{self, day_of};
use crate::zone::systems::{monster_ref_live, spawner, zones};
use crate::zone::terrain::DungeonRoomKind;
use crate::zone::world::{ZoneKind, ZoneWorld, rank_index};

/// Players this close to a world boss count towards its HP.
const CROWD_RANGE: f32 = 40.0;
/// Party members this close to the summoner enter the lair with it.
const SUMMON_RANGE: f32 = 30.0;
/// The most players a summon takes along, the summoner included (a raid group).
const LAIR_GROUP: usize = 20;
/// A keyed or lair dungeon fills this long after its first player, so the rest of the group is in
/// when its boss counts them.
const POPULATE_S: f32 = 3.0;
/// A lair closes this long after its boss died (§5.2).
const LAIR_CLOSE_S: f32 = 60.0;
/// Monsters in each hall of a keyed dungeon.
const HALL_PACK: usize = 4;
/// The chance that a hall pack is led by an elite.
const HALL_ELITE: f32 = 0.5;

/// One live world boss. Its damage ledger is [`BossState::damage`].
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct WorldBoss {
    pub monster: MonsterRef,
    /// The `bosses.json` row.
    pub row: u16,
    /// Max HP for one player.
    base_hp: f32,
    /// The player count its HP was scaled to.
    players: u8,
}

#[derive(Clone, Debug)]
pub struct BossState {
    tracked: [Option<WorldBoss>; MAX_WORLD_BOSSES],
    /// HP each avatar took off each tracked boss: `tracker * stride + avatar`.
    damage: Vec<f32>,
    populate_t: f32,
    populated: bool,
    /// The boss of a lair instance, once it is in.
    lair: Option<MonsterRef>,
    /// Seconds since the lair boss died.
    lair_dead_t: f32,
}

impl BossState {
    pub(super) fn new(avatars: usize) -> Self {
        Self {
            tracked: [None; MAX_WORLD_BOSSES],
            damage: vec![0.0; MAX_WORLD_BOSSES * avatars],
            populate_t: 0.0,
            populated: false,
            lair: None,
            lair_dead_t: 0.0,
        }
    }
}

impl BossState {
    /// Damage slots of one tracked boss: one per avatar slot.
    fn stride(&self) -> usize {
        self.damage.len() / MAX_WORLD_BOSSES
    }
}

/// The world boss row of monster `def`.
fn world_row(db: &ContentDb, def: MonsterId) -> Option<(usize, &BossDef)> {
    db.bosses
        .rows()
        .iter()
        .enumerate()
        .find(|(_, b)| b.monster == def && matches!(b.rule, BossRule::World { .. }))
}

/// The tracker of monster slot `m`.
fn tracker(w: &ZoneWorld, m: usize) -> Option<usize> {
    w.endgame.bosses.tracked.iter().position(|t| {
        t.is_some_and(|t| {
            usize::from(t.monster.slot) == m && t.monster.generation == w.monsters.generation[m]
        })
    })
}

/// Monster slot `m` is a tracked world boss.
pub(crate) fn is_world_boss(w: &ZoneWorld, m: usize) -> bool {
    tracker(w, m).is_some()
}

/// Starts tracking `r` when it is a world boss. Its HP drops to what one player faces; the crowd
/// step raises it again.
pub(crate) fn track(w: &mut ZoneWorld, r: MonsterRef) {
    let m = usize::from(r.slot);
    let info = w.monsters.info[m];
    if !info.boss() {
        return;
    }
    let Some((row, _)) = world_row(w.db, info.def) else {
        return;
    };
    let tracked = &w.endgame.bosses.tracked;
    let Some(t) = tracked
        .iter()
        .position(|t| t.is_none_or(|t| !monster_ref_live(w, t.monster)))
    else {
        return;
    };
    let crowd = spawner::boss_crowd(w.avatars.count);
    let l = &mut w.monsters.life[m];
    let base_hp = (l.max_hp / crowd).round().max(1.0);
    l.max_hp = base_hp;
    l.hp = base_hp;
    w.endgame.bosses.tracked[t] = Some(WorldBoss {
        monster: r,
        row: row as u16,
        base_hp,
        players: 1,
    });
    let n = w.endgame.bosses.stride();
    w.endgame.bosses.damage[t * n..(t + 1) * n].fill(0.0);
}

/// Avatar `src` took `hp` off monster `m`.
pub(crate) fn on_damage(w: &mut ZoneWorld, m: usize, src: u16, hp: f32) {
    let Some(t) = tracker(w, m) else {
        return;
    };
    let n = w.endgame.bosses.stride();
    if usize::from(src) < n {
        w.endgame.bosses.damage[t * n + usize::from(src)] += hp;
    }
}

pub(super) fn forget_avatar(w: &mut ZoneWorld, a: usize) {
    let n = w.endgame.bosses.stride();
    if a < n {
        for t in 0..MAX_WORLD_BOSSES {
            w.endgame.bosses.damage[t * n + a] = 0.0;
        }
    }
}

/// Whether avatar `a` gets the world boss loot of dead monster `m`: it dealt its share and had
/// none from this boss today. A yes uses today's claim.
pub(crate) fn claim_loot(w: &mut ZoneWorld, m: usize, a: usize) -> bool {
    let Some(t) = tracker(w, m) else {
        return false;
    };
    let Some(boss) = w.endgame.bosses.tracked[t] else {
        return false;
    };
    let n = w.endgame.bosses.stride();
    let Some(BossRule::World { contribution, .. }) =
        w.db.bosses.get(usize::from(boss.row)).map(|b| b.rule)
    else {
        return false;
    };
    if !w.avatars.used[a]
        || w.endgame.bosses.damage[t * n + a] < contribution * w.monsters.life[m].max_hp
    {
        return false;
    }
    let day = day_of(quests::now_ms(w));
    let log = &mut w.quests.logs[a];
    if log.boss_claimed(boss.row, day) {
        return false;
    }
    log.claim_boss(boss.row, day);
    log.version = log.version.wrapping_add(1);
    true
}

/// The mount of boss slot `m` (`BossDef.mount`, mmo.md §13.3) when it is the tracked world
/// boss or this lair's boss.
pub(crate) fn own_mount(w: &ZoneWorld, m: usize) -> Option<ItemBaseId> {
    let lair = w
        .endgame
        .bosses
        .lair
        .is_some_and(|r| usize::from(r.slot) == m && r.generation == w.monsters.generation[m]);
    if !lair && !is_world_boss(w, m) {
        return None;
    }
    let def = w.monsters.info[m].def;
    w.db.bosses
        .rows()
        .iter()
        .find(|b| b.monster == def)
        .and_then(|b| b.mount)
}

/// The lair boss's own roll for one more unique, for eligible avatar `a`.
pub(crate) fn lair_unique(w: &mut ZoneWorld, m: usize, a: usize, x: f32, z: f32) {
    let is_lair_boss = w
        .endgame
        .bosses
        .lair
        .is_some_and(|r| usize::from(r.slot) == m && r.generation == w.monsters.generation[m]);
    if !is_lair_boss {
        return;
    }
    let Some(BossRule::Lair { unique_chance, .. }) =
        w.db.bosses.get(usize::from(w.cfg.lair)).map(|b| b.rule)
    else {
        return;
    };
    if !rng_chance(&mut w.rng_loot, unique_chance) {
        return;
    }
    let uid = loot::take_uid(w);
    let tier = loot::world_tier(w);
    let item = generate_item(
        w.db,
        &mut w.rng_loot,
        uid,
        &RollOptions {
            ilvl: u16::from(w.monsters.info[m].level),
            rarity: Some(Rarity::Unique),
            class_id: Some(w.avatars.sheet[a].class_id),
            tier,
            source: DropSource {
                zone: w.quests.zone,
                monster: Some(w.monsters.info[m].def),
            },
            ..RollOptions::default()
        },
    );
    loot::scatter_one(w, DropPayload::Item(item), a as u16, x, z);
}

/// The HP of every world boss follows the players around it. It only grows, and keeps its share
/// of HP left.
fn scale_crowds(w: &mut ZoneWorld) {
    for t in 0..MAX_WORLD_BOSSES {
        let Some(boss) = w.endgame.bosses.tracked[t] else {
            continue;
        };
        if !monster_ref_live(w, boss.monster) {
            continue;
        }
        let Some(BossRule::World {
            hp_per_player,
            max_players,
            level_below,
            level_above,
            ..
        }) = w.db.bosses.get(usize::from(boss.row)).map(|b| b.rule)
        else {
            continue;
        };
        let m = usize::from(boss.monster.slot);
        let at = w.monsters.pos[m];
        let level = w.monsters.info[m].level;
        let lo = level.saturating_sub(level_below);
        let hi = if w.cfg.world_tier >= 3 {
            u8::MAX
        } else {
            level.saturating_add(level_above)
        };
        let around = (0..w.avatars.used.len())
            .filter(|&a| {
                let v = &w.avatars.mv[a];
                w.avatars.used[a]
                    && !w.avatars.life[a].dead
                    && (lo..=hi).contains(&w.avatars.sheet[a].level)
                    && len2(v.x - at.x, v.z - at.z) < CROWD_RANGE * CROWD_RANGE
            })
            .count()
            .min(usize::from(max_players)) as u8;
        if around <= boss.players {
            continue;
        }
        let l = &mut w.monsters.life[m];
        let left = l.hp / l.max_hp.max(1.0);
        l.max_hp = (boss.base_hp * (1.0 + hp_per_player * f32::from(around - 1))).round();
        l.hp = left * l.max_hp;
        w.endgame.bosses.tracked[t] = Some(WorldBoss {
            players: around,
            ..boss
        });
    }
}

/// The monsters of a dungeon of `theme`.
pub(crate) fn roster(db: &'static ContentDb, theme: u8) -> Option<&'static DelveRoster> {
    db.monster_rules.delves.iter().find(|d| d.theme == theme)
}

/// What a floor burst of this dungeon hits with: its trash monster's attack and its level.
pub(super) fn floor_striker(w: &ZoneWorld) -> Option<(f32, u8)> {
    let theme = w.terrain.theme()? as u8;
    let def = roster(w.db, theme)?
        .trash
        .first()
        .and_then(|&id| w.db.monsters.get(id.index()))?;
    let tier = w.endgame.tier?;
    let level = tier.level_floor.clamp(1, 99);
    let atk = def.atk
        * (1.0 + w.scales.atk_per_level * f32::from(level - 1))
        * w.scales.rank[rank_index(MonsterRank::Normal)][1]
        * w.scales.diff_atk
        * tier.monster_atk;
    Some((atk, level))
}

/// The monsters of a keyed or lair dungeon, once, a moment after its first player.
fn populate(w: &mut ZoneWorld) {
    if w.endgame.bosses.populated
        || w.cfg.kind != ZoneKind::Dungeon
        || (w.cfg.key_affixes == 0 && w.cfg.lair == NONE)
        || w.avatars.count == 0
    {
        return;
    }
    w.endgame.bosses.populate_t += w.dt;
    if w.endgame.bosses.populate_t < POPULATE_S {
        return;
    }
    w.endgame.bosses.populated = true;
    let db = w.db;
    let Some(theme) = w.terrain.theme() else {
        return;
    };
    let Some(roster) = roster(db, theme as u8) else {
        return;
    };
    let lair = db.bosses.get(usize::from(w.cfg.lair));
    let mut next = 0;
    for i in 0..w.terrain.dungeon_rooms().len() {
        let room = w.terrain.dungeon_rooms()[i];
        match room.kind {
            DungeonRoomKind::Boss => {
                let (def, level) = lair.map_or((roster.boss, 1), |b| (b.monster, b.level));
                let (x, z) = zones::walkable_near(&w.terrain, room.x, room.z);
                let r = spawner::spawn_monster(w, def, MonsterRank::Boss, level, x, z, 0);
                if lair.is_some() {
                    w.endgame.bosses.lair = r;
                }
            }
            DungeonRoomKind::Hall if lair.is_none() && !roster.trash.is_empty() => {
                for k in 0..HALL_PACK {
                    let def = roster.trash[next % roster.trash.len()];
                    next += 1;
                    let rank = if k == 0 && rng_chance(&mut w.rng_spawn, HALL_ELITE) {
                        MonsterRank::Elite
                    } else {
                        MonsterRank::Normal
                    };
                    let ang = k as f32 / HALL_PACK as f32 * TAU;
                    let (x, z) = zones::walkable_near(
                        &w.terrain,
                        room.x + cos(ang) * 2.0,
                        room.z + sin(ang) * 2.0,
                    );
                    spawner::spawn_monster(w, def, rank, 1, x, z, 0);
                }
            }
            _ => {}
        }
    }
}

/// A minute after the lair boss dies, everyone still in goes back out.
fn close_lair(w: &mut ZoneWorld) {
    let Some(boss) = w.endgame.bosses.lair else {
        return;
    };
    if monster_ref_live(w, boss) {
        return;
    }
    w.endgame.bosses.lair_dead_t += w.dt;
    if w.endgame.bosses.lair_dead_t < LAIR_CLOSE_S {
        return;
    }
    for a in 0..w.avatars.used.len() {
        if w.avatars.used[a] && !w.avatars.life[a].dead && !zones::leaving(w, a) {
            zones::leave(
                w,
                a,
                zones::ZoneTarget::Exit,
                zones::ZoneEntry::Door { site: 0 },
            );
        }
    }
}

pub(super) fn run(w: &mut ZoneWorld) {
    if w.tick.is_multiple_of(u64::from(w.cfg.tick_hz.max(1))) {
        scale_crowds(w);
    }
    populate(w);
    close_lair(w);
}

/// May avatar `a` go into the lair of a boss met at `level` right now?
fn lair_ready(w: &ZoneWorld, a: usize, level: u8) -> bool {
    w.avatars.used[a]
        && !w.avatars.life[a].dead
        && !zones::leaving(w, a)
        && w.avatars.sheet[a].level >= level
        && super::in_town(w, a)
}

/// Summons lair boss `row`: the summoner pays the materials, and it and the party members
/// standing with it leave for the lair.
pub(super) fn summon(w: &mut ZoneWorld, a: usize, row: u16) {
    let Some(boss) = w.db.bosses.get(usize::from(row)) else {
        return;
    };
    let BossRule::Lair {
        tier_min,
        material,
        count,
        ..
    } = boss.rule
    else {
        return;
    };
    let level = boss.level;
    if !super::in_town(w, a) {
        zones::refuse(w, a, zones::refused::NO_STATUE, 0);
        return;
    }
    if w.cfg.world_tier < tier_min {
        zones::refuse(w, a, zones::refused::TIER_LOCKED, u32::from(tier_min));
        return;
    }
    if w.avatars.sheet[a].level < level {
        zones::refuse(w, a, zones::refused::LEVEL, u32::from(level));
        return;
    }
    if !spend_material(
        &mut w.avatars.sheet[a].inventory.materials,
        material,
        u32::from(count),
    ) {
        zones::refuse(w, a, zones::refused::NO_MATERIAL, u32::from(material.0));
        return;
    }
    // The nonce keeps a later summon out of the instance of an earlier fight.
    let target = zones::ZoneTarget::Lair {
        boss: row,
        nonce: (quests::now_ms(w) / 1000) as u32,
    };
    let party = w.avatars.party[a];
    let at = (w.avatars.mv[a].x, w.avatars.mv[a].z);
    let mut group = 1;
    for c in 0..w.avatars.used.len() {
        if c == a || party == 0 || w.avatars.party[c] != party || group >= LAIR_GROUP {
            continue;
        }
        let v = &w.avatars.mv[c];
        if len2(v.x - at.0, v.z - at.1) > SUMMON_RANGE * SUMMON_RANGE || !lair_ready(w, c, level) {
            continue;
        }
        group += 1;
        zones::leave(w, c, target, zones::ZoneEntry::Start);
    }
    zones::leave(w, a, target, zones::ZoneEntry::Start);
}

pub(super) fn hash_state(h: &mut crate::StateHasher, w: &ZoneWorld) {
    let b = &w.endgame.bosses;
    for (t, boss) in b.tracked.iter().enumerate() {
        let Some(boss) = boss else {
            continue;
        };
        if !monster_ref_live(w, boss.monster) {
            continue;
        }
        h.u32(u32::from(boss.monster.slot) | u32::from(boss.players) << 16);
        for d in &b.damage[t * b.stride()..(t + 1) * b.stride()] {
            h.f32(*d);
        }
    }
    if w.cfg.key_affixes != 0 || w.cfg.lair != NONE {
        h.u32(u32::from(b.populated));
        h.f32(b.populate_t);
        h.f32(b.lair_dead_t);
    }
}
