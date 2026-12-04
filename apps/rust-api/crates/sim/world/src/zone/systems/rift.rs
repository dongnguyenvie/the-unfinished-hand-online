//! Rifts (`docs/specs/mmo.md` §14.3): a timed dungeon with a progress bar and a guardian.
//!
//! A rift instance is a dungeon with [`ZoneConfig::rift`] set: `Some(0)` a normal rift,
//! `Some(n)` a keystone rift of level `n`, whose monsters have `level_factor^n` times the HP and
//! the attack. A few seconds after the first player arrives the halls fill and the clock starts.
//! Kills fill the bar; a full bar brings the guardian. Its death pays the rewards and, in time,
//! raises the keystones. The instance then closes. The numbers are content (`rifts.json`).
//!
//! Opening one is an endgame request at a town's rift obelisk. Heap-free after
//! [`RiftState::new`].
//!
//! The **weekly rift** (#198) is a rift of the fixed level `rifts.json` `weekly.level` whose
//! seed, theme and key affixes follow from the week alone ([`weekly`]): everyone meets the same
//! rift from Monday 00:00 UTC to the next. It costs nothing to open, never touches the keystone,
//! and its first clear of a week pays a small chest (`weekly.counter` marks it paid) with the
//! torn page roll of a rift chest.
//!
//! [`ZoneConfig::rift`]: crate::zone::world::ZoneConfig::rift

use rb_sim_content::ContentDb;
use rb_sim_content::common::{MonsterRank, Rarity};
use rb_sim_content::endgame::{MAX_RIFT_LEVEL, RiftRules, rift_affix_mask};
use rb_sim_content::ids::GemId;
use rb_sim_math::{TAU, cos, len2, sin};

use crate::rpg::inventory::{add_gem, spend_gem, spend_material};
use crate::rpg::items::{DropSource, RollOptions, generate_item};
use crate::rpg::rng_chance;
use crate::zone::state::MonsterRef;
use crate::zone::systems::economy::{self, GoldReason};
use crate::zone::systems::loot::{self, DropPayload};
use crate::zone::systems::quests::{self, quest_code};
use crate::zone::systems::{endgame, spawner, zones};
use crate::zone::terrain::DungeonRoomKind;
use crate::zone::world::ZoneWorld;

/// The most players in a rift, the opener included (a party).
pub const RIFT_PARTY: usize = 5;
/// Party members this close to the opener go in with it.
const OPEN_RANGE: f32 = 30.0;
/// The halls fill this long after the first player, so the party is in when the clock starts.
const POPULATE_S: f32 = 3.0;

/// [`endgame::EndgameOp::OpenRift`] with a rift key: a normal rift.
pub const OPEN_NORMAL: u8 = 0;
/// [`endgame::EndgameOp::OpenRift`] with the character's keystone.
pub const OPEN_KEYSTONE: u8 = 1;
/// [`endgame::EndgameOp::OpenRift`]: this week's weekly rift (#198), free.
pub const OPEN_WEEKLY: u8 = 2;

/// The rift every character meets in one week (#198): what the room is built from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WeeklyRift {
    pub week: u16,
    /// The dungeon terrain seed.
    pub seed: i32,
    /// The dungeon theme (`DungeonTheme` as u8).
    pub theme: u8,
    /// The fixed rift level.
    pub level: u8,
    /// The key affixes it runs (bit: `keys.json` row).
    pub affixes: u16,
}

/// The weekly rift of `week` in world `world_seed`: a pure function of the two and the content,
/// so every room built for that week runs the same layout, theme and affixes, and the next week
/// another.
pub fn weekly(db: &ContentDb, world_seed: i32, week: u16) -> WeeklyRift {
    let rules = &db.rifts.weekly;
    // splitmix-style finish over the world seed and the week.
    let mut h = (u64::from(world_seed as u32) << 32 | u64::from(week))
        .wrapping_add(0x5745_454B_4C59_5246)
        .wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;
    let seed = (h as u32 & i32::MAX as u32) as i32;
    WeeklyRift {
        week,
        seed,
        theme: ((h >> 33) & 1) as u8,
        level: rules.level.clamp(1, MAX_RIFT_LEVEL),
        affixes: rift_affix_mask(
            usize::from(rules.affixes),
            db.key_affixes.len(),
            h.rotate_left(17),
        ),
    }
}

/// The week a weekly rift opened now belongs to (Monday 00:00 UTC; never 0, which means none).
pub fn current_week(w: &ZoneWorld) -> u16 {
    let week = quests::log::week_of(quests::now_ms(w));
    u16::try_from(week).unwrap_or(u16::MAX).max(1)
}

/// How far a rift is.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u8)]
pub enum RiftPhase {
    /// No player long enough yet.
    #[default]
    Waiting = 1,
    /// The clock runs and kills fill the bar.
    Running = 2,
    /// The bar is full and the guardian is in.
    Guardian = 3,
    /// The guardian died.
    Cleared = 4,
}

/// What clients and the room read of a rift instance.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RiftStatus {
    /// The keystone level, 0 for a normal rift.
    pub level: u8,
    pub phase: RiftPhase,
    /// The progress bar, 0..=100.
    pub percent: u8,
    /// While it runs, the tick the time limit ends; once cleared, the tick the instance
    /// closes; 0 while waiting.
    pub end_tick: u64,
    /// Cleared within the time limit.
    pub in_time: bool,
    /// Milliseconds the clock ran: from the start to now, or to the guardian's death; 0 while
    /// waiting.
    pub run_ms: u32,
    /// The week of a weekly rift (#198), 0 for any other.
    pub week: u16,
}

#[derive(Clone, Debug)]
pub struct RiftState {
    /// The factor on monster HP and attack.
    power: f32,
    phase: RiftPhase,
    populate_t: f32,
    start_tick: u64,
    clear_tick: u64,
    points: u32,
    need: u32,
    /// The guardian, once it is in.
    guardian: Option<MonsterRef>,
    guardian_level: u8,
    /// Where the guardian died, once it did.
    fell_at: Option<(f32, f32)>,
}

impl RiftState {
    pub(crate) fn new(db: &ContentDb, rift: Option<u8>) -> Self {
        let mut power = 1.0_f32;
        for _ in 0..rift.unwrap_or(0).min(MAX_RIFT_LEVEL) {
            power *= db.rifts.level_factor;
        }
        Self {
            power,
            phase: RiftPhase::Waiting,
            populate_t: 0.0,
            start_tick: 0,
            clear_tick: 0,
            points: 0,
            need: 1,
            guardian: None,
            guardian_level: 1,
            fell_at: None,
        }
    }

    /// The factor on the HP and attack of every monster of this instance.
    #[inline]
    pub(crate) fn power(&self) -> f32 {
        self.power
    }
}

fn ticks(w: &ZoneWorld, secs: u16) -> u64 {
    u64::from(secs) * u64::from(w.cfg.tick_hz.max(1))
}

/// The tick the instance closes: `max_s` after the start, sooner once cleared.
fn close_tick(w: &ZoneWorld) -> u64 {
    let rules = &w.db.rifts;
    let hard = w.rift.start_tick + ticks(w, rules.max_s);
    if w.rift.phase == RiftPhase::Cleared {
        hard.min(w.rift.clear_tick + ticks(w, rules.close_s))
    } else {
        hard
    }
}

/// Whole seconds from the start to the guardian's death.
fn clear_secs(w: &ZoneWorld) -> u32 {
    let run = w.rift.clear_tick.saturating_sub(w.rift.start_tick);
    u32::try_from(run / u64::from(w.cfg.tick_hz.max(1))).unwrap_or(u32::MAX)
}

fn cleared_in_time(w: &ZoneWorld) -> bool {
    w.rift.phase == RiftPhase::Cleared
        && w.rift.clear_tick - w.rift.start_tick <= ticks(w, w.db.rifts.time_limit_s)
}

/// The rift of this instance, `None` elsewhere.
pub fn status(w: &ZoneWorld) -> Option<RiftStatus> {
    let level = w.cfg.rift?;
    let r = &w.rift;
    let percent = match r.phase {
        RiftPhase::Waiting => 0,
        RiftPhase::Running => (u64::from(r.points) * 100 / u64::from(r.need.max(1))).min(100) as u8,
        RiftPhase::Guardian | RiftPhase::Cleared => 100,
    };
    let end_tick = match r.phase {
        RiftPhase::Waiting => 0,
        RiftPhase::Running | RiftPhase::Guardian => {
            r.start_tick + ticks(w, w.db.rifts.time_limit_s)
        }
        RiftPhase::Cleared => close_tick(w),
    };
    let ran = match r.phase {
        RiftPhase::Waiting => 0,
        RiftPhase::Running | RiftPhase::Guardian => w.tick.saturating_sub(r.start_tick),
        RiftPhase::Cleared => r.clear_tick.saturating_sub(r.start_tick),
    };
    let hz = u64::from(w.cfg.tick_hz.max(1));
    Some(RiftStatus {
        level,
        phase: r.phase,
        percent,
        end_tick,
        in_time: cleared_in_time(w),
        run_ms: u32::try_from(ran * 1000 / hz).unwrap_or(u32::MAX),
        week: w.cfg.rift_week,
    })
}

/// Monster slot `m` died: it fills the bar, or it was the guardian.
pub(crate) fn on_slay(w: &mut ZoneWorld, m: usize) {
    if w.cfg.rift.is_none() {
        return;
    }
    let guardian = w
        .rift
        .guardian
        .is_some_and(|r| usize::from(r.slot) == m && r.generation == w.monsters.generation[m]);
    match w.rift.phase {
        RiftPhase::Running => {
            let points = if w.monsters.info[m].elite() {
                u32::from(w.db.rifts.elite_points)
            } else {
                1
            };
            w.rift.points = w.rift.points.saturating_add(points);
        }
        RiftPhase::Guardian if guardian => {
            let p = w.monsters.pos[m];
            w.rift.fell_at = Some((p.x, p.z));
        }
        _ => {}
    }
}

/// The rift step: fill the halls, bring the guardian, pay out, close.
pub fn run(w: &mut ZoneWorld) {
    if w.cfg.rift.is_none() {
        return;
    }
    match w.rift.phase {
        RiftPhase::Waiting => populate(w),
        RiftPhase::Running if w.rift.points >= w.rift.need => bring_guardian(w),
        RiftPhase::Guardian if w.rift.fell_at.is_some() => clear(w),
        _ => {}
    }
    if w.rift.phase != RiftPhase::Waiting && w.tick >= close_tick(w) {
        close(w);
    }
}

/// The halls fill once, a moment after the first player, and the clock starts.
fn populate(w: &mut ZoneWorld) {
    if w.avatars.count == 0 {
        return;
    }
    w.rift.populate_t += w.dt;
    if w.rift.populate_t < POPULATE_S {
        return;
    }
    let db = w.db;
    let rules = &db.rifts;
    let roster = w
        .terrain
        .theme()
        .and_then(|t| endgame::bosses::roster(db, t as u8))
        .filter(|r| !r.trash.is_empty());
    let mut next = 0;
    let mut total = 0_u32;
    if let Some(roster) = roster {
        for i in 0..w.terrain.dungeon_rooms().len() {
            let room = w.terrain.dungeon_rooms()[i];
            if room.kind != DungeonRoomKind::Hall {
                continue;
            }
            for k in 0..rules.hall_pack {
                let def = roster.trash[next % roster.trash.len()];
                next += 1;
                let elite = rng_chance(&mut w.rng_spawn, rules.elite_chance);
                let rank = if elite {
                    MonsterRank::Elite
                } else {
                    MonsterRank::Normal
                };
                let ang = f32::from(k) / f32::from(rules.hall_pack) * TAU;
                let (x, z) = zones::walkable_near(
                    &w.terrain,
                    room.x + cos(ang) * 2.5,
                    room.z + sin(ang) * 2.5,
                );
                if spawner::spawn_monster(w, def, rank, 1, x, z, 0).is_some() {
                    total += if elite {
                        u32::from(rules.elite_points)
                    } else {
                        1
                    };
                }
            }
        }
    }
    w.rift.start_tick = w.tick;
    // A layout without halls has an empty bar: the guardian comes at once.
    w.rift.need = (total as f32 * rules.need_share).ceil() as u32;
    w.rift.phase = RiftPhase::Running;
}

/// The bar is full: the theme's boss comes to the boss room.
fn bring_guardian(w: &mut ZoneWorld) {
    let db = w.db;
    let Some(roster) = w
        .terrain
        .theme()
        .and_then(|t| endgame::bosses::roster(db, t as u8))
    else {
        return;
    };
    let room = w
        .terrain
        .dungeon_rooms()
        .iter()
        .find(|r| r.kind == DungeonRoomKind::Boss)
        .copied();
    let Some(room) = room else {
        return;
    };
    let (x, z) = zones::walkable_near(&w.terrain, room.x, room.z);
    // A full monster pool tries again next tick.
    if let Some(r) = spawner::spawn_monster(w, roster.boss, MonsterRank::Boss, 1, x, z, 0) {
        w.rift.guardian = Some(r);
        w.rift.guardian_level = w.monsters.info[usize::from(r.slot)].level;
        w.rift.phase = RiftPhase::Guardian;
    }
}

/// The keystone levels a clear with `left_s` seconds left is worth.
pub fn keystone_gain(rules: &RiftRules, left_s: u32) -> u8 {
    rules
        .gain
        .iter()
        .take_while(|g| u32::from(g.left_s) <= left_s)
        .last()
        .map_or(1, |g| g.levels)
}

/// The guardian died: every player in the rift gets the rewards.
fn clear(w: &mut ZoneWorld) {
    let Some(level) = w.cfg.rift else {
        return;
    };
    w.rift.phase = RiftPhase::Cleared;
    w.rift.clear_tick = w.tick;
    let secs = clear_secs(w);
    let in_time = cleared_in_time(w);
    let left = u32::from(w.db.rifts.time_limit_s).saturating_sub(secs);
    if w.cfg.rift_week != 0 {
        clear_weekly(w, secs, in_time);
        return;
    }
    let next = if !in_time {
        0
    } else if level == 0 {
        1
    } else {
        level
            .saturating_add(keystone_gain(&w.db.rifts, left))
            .min(MAX_RIFT_LEVEL)
    };
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] {
            continue;
        }
        pay(w, a, level, in_time);
        loot::torn_page(w, a, loot::PageSource::Chest, u32::from(level));
        crate::zone::systems::book::on_rift(w, a, level);
        let log = &mut w.quests.logs[a];
        if next > log.keystone {
            log.keystone = next;
        }
        let keystone = log.keystone;
        log.version = log.version.wrapping_add(1);
        quests::note(
            w,
            a as u16,
            quest_code::RIFT,
            u16::from(in_time),
            u16::from(keystone),
            secs,
        );
        if in_time {
            let mut e =
                quests::QuestEvent::new(quests::Ev::RiftCleared, a as u16, u16::from(level));
            e.b = u16::try_from(secs).unwrap_or(u16::MAX);
            quests::external(w, e);
        }
    }
}

/// The weekly rift's end (#198): no keystone and no rift rewards; each avatar whose chest of this
/// week is unpaid gets it. The ladder rank is the room's result (`rift.result`).
fn clear_weekly(w: &mut ZoneWorld, secs: u32, in_time: bool) {
    let rules = w.db.rifts.weekly;
    let counter = rules.counter.map(|c| c.index());
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] {
            continue;
        }
        let paid = counter.is_none_or(|c| quests::counter(w, a, c) > 0);
        if !paid && let Some(c) = counter {
            quests::counter_add(w, a as u16, c, 1);
            if let Some(g) = w.goods.get_mut(a) {
                let before = g.gold;
                g.gold = g.gold.saturating_add(rules.gold);
                let got = i64::from(g.gold - before);
                economy::note(w, a, GoldReason::Rift, got);
            }
            for _ in 0..rules.gems {
                first_grade_gem(w, a);
            }
            // The weekly chest is a rift chest: it rolls a torn page like any other (§13.4).
            loot::torn_page(w, a, loot::PageSource::Chest, u32::from(w.cfg.rift_week));
        }
        let keystone = w.quests.logs[a].keystone;
        // `other`: bit 0 in time, then [`WEEKLY_NOTE`] and [`CHEST_NOTE`]; `a` the keystone,
        // unchanged; `b` the seconds.
        quests::note(
            w,
            a as u16,
            quest_code::RIFT,
            u16::from(in_time) | WEEKLY_NOTE | if paid { 0 } else { CHEST_NOTE },
            u16::from(keystone),
            secs,
        );
    }
}

/// Bit of the `RIFT` quest note's `other`: the run was the weekly rift.
pub const WEEKLY_NOTE: u16 = 2;
/// Bit of the `RIFT` quest note's `other`: this clear paid the weekly chest.
pub const CHEST_NOTE: u16 = 4;

/// Gold, gems, gem upgrades and the legendary roll of avatar `a`. A clear over the time limit
/// pays half and neither upgrades nor keystone levels.
fn pay(w: &mut ZoneWorld, a: usize, level: u8, in_time: bool) {
    let rewards = w.db.rifts.rewards;
    let share = if in_time { 1.0 } else { 0.5 };

    let gold = rewards.gold + rewards.gold_per_level * u32::from(level);
    let gold = if in_time { gold } else { gold / 2 };
    if let Some(g) = w.goods.get_mut(a) {
        let before = g.gold;
        g.gold = g.gold.saturating_add(gold);
        let got = i64::from(g.gold - before);
        economy::note(w, a, GoldReason::Rift, got);
    }

    let gems = if in_time {
        rewards.gems
    } else {
        rewards.gems.div_ceil(2)
    };
    for _ in 0..gems {
        first_grade_gem(w, a);
    }
    if in_time {
        for _ in 0..rewards.gem_upgrades {
            if rng_chance(&mut w.rng_loot, rewards.upgrade_chance) {
                upgrade_gem(w, a);
            }
        }
    }

    let chance =
        (rewards.legendary_chance + rewards.legendary_per_level * f32::from(level)).min(1.0);
    if rng_chance(&mut w.rng_loot, chance * share) {
        let uid = loot::take_uid(w);
        let tier = loot::world_tier(w);
        let item = generate_item(
            w.db,
            &mut w.rng_loot,
            uid,
            &RollOptions {
                ilvl: u16::from(w.rift.guardian_level),
                rarity: Some(Rarity::Legendary),
                class_id: Some(w.avatars.sheet[a].class_id),
                tier,
                source: DropSource {
                    zone: w.quests.zone,
                    monster: None,
                },
                ..RollOptions::default()
            },
        );
        let (x, z) = w
            .rift
            .fell_at
            .unwrap_or((w.avatars.mv[a].x, w.avatars.mv[a].z));
        loot::scatter_one(w, DropPayload::Item(item), a as u16, x, z);
    }
}

/// One random gem of the lowest grade, into avatar `a`'s gem pouch.
pub(crate) fn first_grade_gem(w: &mut ZoneWorld, a: usize) {
    let db = w.db;
    let firsts = || {
        db.gems
            .rows()
            .iter()
            .enumerate()
            .filter(|(_, g)| g.grade == 1)
    };
    let n = firsts().count() as u32;
    if n == 0 {
        return;
    }
    let pick = w.rng_loot.below(n) as usize;
    if let Some((i, _)) = firsts().nth(pick) {
        add_gem(&mut w.avatars.sheet[a].inventory.gems, GemId(i as u16), 1);
    }
}

/// One of the lowest graded gems avatar `a` owns goes up a grade.
fn upgrade_gem(w: &mut ZoneWorld, a: usize) {
    let gems = &mut w.avatars.sheet[a].inventory.gems;
    let lowest =
        w.db.gems
            .rows()
            .iter()
            .enumerate()
            .filter(|&(i, g)| g.next.is_some() && gems.get(i).is_some_and(|&n| n > 0))
            .min_by_key(|(_, g)| g.grade);
    if let Some((i, def)) = lowest
        && let Some(next) = def.next
        && spend_gem(gems, GemId(i as u16), 1)
    {
        add_gem(gems, next, 1);
    }
}

/// Everyone still in goes back out.
fn close(w: &mut ZoneWorld) {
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

/// May avatar `a` go into a rift right now?
fn ready(w: &ZoneWorld, a: usize) -> bool {
    w.avatars.used[a]
        && !w.avatars.life[a].dead
        && !zones::leaving(w, a)
        && endgame::in_town(w, a)
        && endgame::allowed_tier(w, a) >= w.db.rifts.unlock_tier
}

/// Opens a rift at the town's obelisk: the opener pays the rift key or stakes its keystone, and
/// it and the party members standing with it leave for the rift. A keystone drops by one level
/// as it opens a rift; only a clear in time raises it again.
pub(crate) fn open(w: &mut ZoneWorld, a: usize, how: u8) {
    if !endgame::in_town(w, a) {
        zones::refuse(w, a, zones::refused::NO_STATUE, 0);
        return;
    }
    let unlock = w.db.rifts.unlock_tier;
    let allowed = endgame::allowed_tier(w, a);
    if allowed < unlock {
        zones::refuse(w, a, zones::refused::TIER_LOCKED, u32::from(unlock));
        return;
    }
    let level = match how {
        OPEN_NORMAL => {
            let Some(key) = w.db.rifts.key_material else {
                return;
            };
            if !spend_material(&mut w.avatars.sheet[a].inventory.materials, key, 1) {
                zones::refuse(w, a, zones::refused::NO_MATERIAL, u32::from(key.0));
                return;
            }
            0
        }
        OPEN_KEYSTONE => {
            let level = w.quests.logs[a].keystone;
            if level == 0 {
                zones::refuse(w, a, zones::refused::NO_KEYSTONE, 0);
                return;
            }
            w.quests.logs[a].keystone = (level - 1).max(1);
            level.min(MAX_RIFT_LEVEL)
        }
        OPEN_WEEKLY => w.db.rifts.weekly.level.clamp(1, MAX_RIFT_LEVEL),
        _ => return,
    };
    let week = if how == OPEN_WEEKLY {
        current_week(w)
    } else {
        0
    };
    let log = &mut w.quests.logs[a];
    log.tier_unlocked = log.tier_unlocked.max(allowed);
    log.version = log.version.wrapping_add(1);

    // The nonce names this rift's instance: no later or other opening may land in it.
    let seconds = (quests::now_ms(w) / 1000) as u32;
    let target = zones::ZoneTarget::Rift {
        level,
        nonce: seconds.wrapping_mul(0x9E37_79B1) ^ w.rng_spawn.next_u32(),
        week,
    };
    let party = w.avatars.party[a];
    let at = (w.avatars.mv[a].x, w.avatars.mv[a].z);
    let mut group = 1;
    for c in 0..w.avatars.used.len() {
        if c == a || party == 0 || w.avatars.party[c] != party || group >= RIFT_PARTY {
            continue;
        }
        let v = &w.avatars.mv[c];
        if len2(v.x - at.0, v.z - at.1) > OPEN_RANGE * OPEN_RANGE || !ready(w, c) {
            continue;
        }
        group += 1;
        zones::leave(w, c, target, zones::ZoneEntry::Start);
    }
    zones::leave(w, a, target, zones::ZoneEntry::Start);
}

/// The rift key drop of a kill by avatar `b`: elites and bosses, from the unlock tier up.
pub(crate) fn key_drop(w: &mut ZoneWorld, b: usize, rank: MonsterRank, x: f32, z: f32) {
    let rules = &w.db.rifts;
    if w.cfg.world_tier < rules.unlock_tier {
        return;
    }
    let chance = match rank {
        MonsterRank::Elite => rules.key_elite,
        MonsterRank::Boss => rules.key_boss,
        MonsterRank::Normal => return,
    };
    let key = rules.key_material;
    if chance > 0.0
        && rng_chance(&mut w.rng_loot, chance)
        && let Some(id) = key
    {
        loot::scatter_one(w, DropPayload::Material { id, count: 1 }, b as u16, x, z);
    }
}

pub(crate) fn hash_state(h: &mut crate::StateHasher, w: &ZoneWorld) {
    let Some(level) = w.cfg.rift else {
        return;
    };
    let r = &w.rift;
    h.u32(u32::from(level) | (r.phase as u32) << 8 | u32::from(w.cfg.rift_week) << 16);
    h.f32(r.populate_t);
    h.u64(r.start_tick);
    h.u64(r.clear_tick);
    h.u32(r.points);
    h.u32(r.need);
    h.u32(r.guardian.map_or(u32::MAX, |g| u32::from(g.slot)));
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use rb_sim_content::Content;
    use rb_sim_content::endgame::{RiftGain, RiftRules};
    use rb_sim_content::ids::ClassId;
    use rb_sim_rng::Pcg32;

    use super::{RiftPhase, keystone_gain, status};
    use crate::rpg::build::CharacterSheet;
    use crate::zone::systems::quests::{QuestLog, quest_code};
    use crate::zone::systems::zones::{ZoneEntry, entry_point, walkable_near};
    use crate::zone::terrain::{DungeonTheme, ZoneTerrain};
    use crate::zone::world::{ZoneConfig, ZoneWorld};
    use crate::zone::{ZoneCommand, ZoneCommandKind, ZoneEventKind};

    fn content() -> &'static Content {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../../content/gen/content.bin"
        );
        let bytes = std::fs::read(path).unwrap();
        Box::leak(Box::new(Content::decode(&bytes).unwrap()))
    }

    /// A rift instance of keystone `level` with one player who holds `keystone`.
    fn rift(content: &'static Content, level: u8, keystone: u8) -> (ZoneWorld, u16) {
        let cfg = ZoneConfig {
            rift: Some(level),
            world_tier: content.db.rifts.tier,
            ..ZoneConfig::dungeon(9)
        };
        let terrain = ZoneTerrain::generate_dungeon(9, DungeonTheme::from_u8(0));
        let start = entry_point(&terrain, ZoneEntry::Start, u16::MAX);
        let mut w = ZoneWorld::new(cfg, &content.db, terrain).unwrap();
        let class = ClassId(content.db.classes.find("warden").unwrap() as u16);
        let mut uid = 1;
        let mut s =
            CharacterSheet::new_starter(&content.db, class, &mut Pcg32::new(5, 1), &mut uid);
        s.level = 99;
        let a = w.join_avatar(&s, start.0, start.1).unwrap();
        let mut log = QuestLog::new();
        log.keystone = keystone;
        w.set_quests(a, &log);
        (w, a)
    }

    /// What a fight to the guardian's death saw.
    #[derive(Default)]
    struct Fight {
        /// The progress bar when the guardian came, and while it filled.
        bars: Vec<u8>,
        guardian_seen: bool,
        /// The own `RIFT` quest event: `(in time, keystone)`.
        told: Option<(u16, u16)>,
    }

    /// Plays the rift with the real fight: the player is moved beside one monster after another
    /// and strikes it. Monsters are left with 1 HP and no barrier, and the player is kept
    /// whole, so that a starter's gear wins.
    fn fight(w: &mut ZoneWorld, a: u16, late: bool) -> Fight {
        let i = usize::from(a);
        let mut seen = Fight::default();
        let mut aged = false;
        for _ in 0..40_000 {
            let phase = status(w).unwrap().phase;
            if phase == RiftPhase::Cleared {
                return seen;
            }
            seen.guardian_seen |= phase == RiftPhase::Guardian;
            if late && !aged && phase == RiftPhase::Guardian {
                // The clock runs past the limit.
                w.tick += super::ticks(w, w.db.rifts.time_limit_s) + 1;
                aged = true;
            }
            let guardian = w.rift.guardian;
            let target = (0..w.monsters.used.len())
                .filter(|&m| w.monsters.used[m] && !w.monsters.life[m].dead)
                .max_by_key(|&m| guardian.is_some_and(|g| usize::from(g.slot) == m));
            w.avatars.life[i].hp = w.avatars.life[i].max_hp;
            if let Some(m) = target {
                w.monsters.life[m].hp = w.monsters.life[m].hp.min(1.0);
                w.monsters.life[m].barrier = 0.0;
                let p = w.monsters.pos[m];
                let mv = w.avatars.mv[i];
                if rb_sim_math::len2(mv.x - p.x, mv.z - p.z) > 4.0 {
                    let (x, z) = walkable_near(&w.terrain, p.x + 1.0, p.z);
                    w.gm_teleport(a, x, z);
                }
                if let Some(r) = w.monster_ref(m as u16) {
                    w.apply(&[ZoneCommand {
                        avatar: a,
                        kind: ZoneCommandKind::Target {
                            target: Some(r),
                            pursue: true,
                        },
                    }]);
                }
            }
            w.tick();
            let s = status(w).unwrap();
            if seen.bars.last() != Some(&s.percent) {
                seen.bars.push(s.percent);
            }
            for e in w.events() {
                if e.kind == ZoneEventKind::Quest && e.actor == a && e.value == quest_code::RIFT {
                    seen.told = Some((e.other, e.a as u16));
                }
            }
        }
        panic!("the guardian did not fall: {:?}", status(w));
    }

    /// §14.3: kills fill the bar, the full bar brings the guardian, and its death in time pays
    /// gold and raises the keystone by what the time left is worth.
    #[test]
    fn a_run_to_the_guardians_death_pays_and_raises_the_keystone() {
        let content = content();
        let rules = &content.db.rifts;
        // The keystone of 3 dropped to 2 when it opened this rift.
        let (mut w, a) = rift(content, 3, 2);
        assert_eq!(status(&w).unwrap().phase, RiftPhase::Waiting);
        let gold = w.goods[usize::from(a)].gold;
        let seen = fight(&mut w, a, false);

        assert!(seen.guardian_seen);
        assert!(
            seen.bars.windows(2).all(|b| b[0] <= b[1]),
            "the bar only fills: {:?}",
            seen.bars
        );
        assert!(seen.bars.len() > 2, "{:?}", seen.bars);
        let s = status(&w).unwrap();
        assert_eq!((s.level, s.percent, s.in_time), (3, 100, true));
        assert!(s.run_ms > 0 && s.run_ms < u32::from(rules.time_limit_s) * 1000);
        // Cleared with all but a few seconds left: the biggest step.
        let left = u32::from(rules.time_limit_s) - s.run_ms / 1000;
        let raised = 3 + keystone_gain(rules, left);
        assert!(raised > 4, "a fast clear is worth several levels");
        assert_eq!(w.quests.logs[usize::from(a)].keystone, raised);
        assert_eq!(seen.told, Some((1, u16::from(raised))));
        let reward = rules.rewards.gold + rules.rewards.gold_per_level * 3;
        assert!(w.goods[usize::from(a)].gold >= gold + reward);
        // The instance closes soon after.
        assert!(s.end_tick <= w.tick + super::ticks(&w, rules.close_s));
    }

    /// §14.3: a clear over the time limit raises no keystone and says so; a normal rift cleared
    /// in time gives the first keystone, and never takes a better one away.
    #[test]
    fn the_clock_and_the_kind_of_rift_decide_the_keystone() {
        let content = content();
        let (mut w, a) = rift(content, 3, 2);
        let seen = fight(&mut w, a, true);
        assert!(!status(&w).unwrap().in_time);
        assert_eq!(w.quests.logs[usize::from(a)].keystone, 2);
        assert_eq!(seen.told, Some((0, 2)));

        for (had, has) in [(0, 1), (7, 7)] {
            let (mut w, a) = rift(content, 0, had);
            fight(&mut w, a, false);
            assert_eq!(w.quests.logs[usize::from(a)].keystone, has);
        }
    }

    /// #198: the weekly rift is a function of the world and the week alone. The same week gives
    /// the same seed, theme, level and affixes (and so the same layout); another week another
    /// rift; the level and the affix count are content's.
    #[test]
    fn the_same_week_gives_the_same_rift() {
        let db = &content().db;
        let rules = db.rifts.weekly;
        for week in [1, 2970, 2971, u16::MAX] {
            let r = super::weekly(db, 1234, week);
            assert_eq!(r, super::weekly(db, 1234, week));
            assert_eq!(r.week, week);
            assert_eq!(r.level, rules.level);
            assert!(r.seed >= 0 && r.theme <= 1);
            assert_eq!(r.affixes.count_ones(), u32::from(rules.affixes));
            assert!(usize::try_from(r.affixes.trailing_zeros()).unwrap() < db.key_affixes.len());
            // The layout follows from the seed and theme: built twice, the same floor.
            let t = |r: &super::WeeklyRift| {
                let t = ZoneTerrain::generate_dungeon(r.seed, DungeonTheme::from_u8(r.theme));
                entry_point(&t, ZoneEntry::Start, u16::MAX)
            };
            assert_eq!(t(&r), t(&super::weekly(db, 1234, week)));
        }
        let year: Vec<_> = (2970..2970 + 52)
            .map(|w| super::weekly(db, 1234, w))
            .collect();
        let seeds: std::collections::BTreeSet<_> = year.iter().map(|r| r.seed).collect();
        assert_eq!(seeds.len(), year.len(), "a new layout each week");
        assert!(year.iter().any(|r| r.theme != year[0].theme));
        assert!(year.iter().any(|r| r.affixes != year[0].affixes));
        assert_ne!(super::weekly(db, 1234, 2970), super::weekly(db, 99, 2970));
    }

    /// #198: a weekly clear leaves the keystone alone and pays its chest once a week.
    #[test]
    fn a_weekly_clear_pays_the_chest_once_a_week() {
        let content = content();
        let rules = content.db.rifts.weekly;
        let counter = rules.counter.unwrap().index();
        let weekly = |log: Option<QuestLog>| {
            let (mut w, a) = rift(content, rules.level, 4);
            w.cfg.rift_week = 2970;
            if let Some(log) = log {
                w.set_quests(a, &log);
            }
            (w, a)
        };
        let (mut w, a) = weekly(None);
        let gold = w.goods[usize::from(a)].gold;
        let seen = fight(&mut w, a, false);
        assert_eq!(status(&w).unwrap().week, 2970);
        assert_eq!(
            w.quests.logs[usize::from(a)].keystone,
            4,
            "never the keystone"
        );
        assert_eq!(
            seen.told.map(|t| t.0),
            Some(1 | super::WEEKLY_NOTE | super::CHEST_NOTE)
        );
        assert!(w.goods[usize::from(a)].gold >= gold + rules.gold);
        assert_eq!(
            crate::zone::systems::quests::counter(&w, usize::from(a), counter),
            1
        );

        // Again the same week: cleared and ranked, but no second chest.
        let log = w.quests.logs[usize::from(a)];
        let (mut w, a) = weekly(Some(log));
        let seen = fight(&mut w, a, false);
        assert_eq!(seen.told.map(|t| t.0), Some(1 | super::WEEKLY_NOTE));
        assert_eq!(
            crate::zone::systems::quests::counter(&w, usize::from(a), counter),
            1
        );
    }

    #[test]
    fn the_time_left_sets_the_keystone_gain() {
        let gain = [(0, 1), (180, 2), (300, 3), (420, 4), (540, 5)];
        let rules = RiftRules {
            gain: gain
                .into_iter()
                .map(|(left_s, levels)| RiftGain { left_s, levels })
                .collect(),
            ..RiftRules::default()
        };
        assert_eq!(keystone_gain(&rules, 0), 1);
        assert_eq!(keystone_gain(&rules, 179), 1);
        assert_eq!(keystone_gain(&rules, 180), 2);
        assert_eq!(keystone_gain(&rules, 539), 4);
        assert_eq!(keystone_gain(&rules, 900), 5);
    }
}
