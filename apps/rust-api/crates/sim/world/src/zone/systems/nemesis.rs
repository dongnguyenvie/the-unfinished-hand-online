//! Nemeses (`docs/specs/mmo.md` §14.10): an elite that kills a player in the open world comes
//! back for them. It gets a name, levels and one more elite affix, and the character keeps it in
//! its quest log ([`QuestLog::nemeses`]) for a few days. While the character is in the zone where
//! it died, the nemesis walks in from out of sight and hunts it. Everyone else sees an ordinary
//! elite. Slain with the owner's credit it drops a better item, counts toward a title and is
//! gone. The numbers are content (`nemesis.json`). Heap-free after [`NemesisState::new`].
//!
//! [`QuestLog::nemeses`]: crate::zone::systems::quests::QuestLog

use rb_sim_content::common::MonsterRank;
use rb_sim_content::ids::MonsterId;
use rb_sim_math::{TAU, cos, len2, sin};

use crate::rpg::items::{DropSource, RollOptions, generate_item};
use crate::rpg::rng_chance;
use crate::zone::state::{AFFIX_SLOTS, AiState, MonsterRef, NONE};
use crate::zone::systems::loot::{self, DropPayload};
use crate::zone::systems::quests::{self, NEMESES, Nemesis, quest_code};
use crate::zone::systems::{avatar_fair, combat, monster_ref_live, spawner};
use crate::zone::world::{ZoneKind, ZoneWorld};

/// What a [`quest_code::NEMESIS`] note says (its `quest` field).
pub const BORN: u16 = 0;
/// The nemesis killed its owner once more and grew.
pub const STRONGER: u16 = 1;
/// The owner slew it.
pub const SLAIN: u16 = 2;
/// It gave up (its days ran out).
pub const GONE: u16 = 3;

const DAY_MS: u64 = 86_400_000;

/// One nemesis of one avatar in this instance: its monster while it hunts, and when it may come
/// again.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Hunt {
    monster: Option<MonsterRef>,
    /// The tick it may spawn again from.
    ready: u64,
}

impl Hunt {
    const NEW: Self = Self {
        monster: None,
        ready: 0,
    };
}

/// The live half of the nemeses: which monster hunts whom. The records live in the quest logs.
#[derive(Clone, Debug)]
pub struct NemesisState {
    per: Vec<[Hunt; NEMESES]>,
}

impl NemesisState {
    pub(crate) fn new(avatars: usize) -> Self {
        Self {
            per: vec![[Hunt::NEW; NEMESES]; avatars],
        }
    }
}

/// The monster of avatar `a`'s nemesis `i` while it is in the world.
pub fn hunter(w: &ZoneWorld, a: usize, i: usize) -> Option<MonsterRef> {
    w.nemesis
        .per
        .get(a)
        .and_then(|h| h.get(i))
        .and_then(|h| h.monster)
        .filter(|&r| monster_ref_live(w, r))
}

/// The world clock (unix ms once the room set it).
#[inline]
fn now(w: &ZoneWorld) -> u64 {
    quests::now_ms(w)
}

fn ticks(w: &ZoneWorld, secs: u16) -> u64 {
    u64::from(secs) * u64::from(w.cfg.tick_hz.max(1))
}

/// Nemeses can live here: the open world of a content zone, not a rift or a dungeon.
fn hunting_ground(w: &ZoneWorld) -> bool {
    w.cfg.kind == ZoneKind::Overworld
        && w.cfg.rift.is_none()
        && w.quests.zone.is_some()
        && w.db.nemesis.max_active > 0
}

/// Lets go of monster `r`: despawned unless it is fighting, else left as an ordinary elite the
/// ambient spawner clears.
fn release(w: &mut ZoneWorld, r: MonsterRef) {
    if !monster_ref_live(w, r) {
        return;
    }
    let m = usize::from(r.slot);
    if matches!(
        w.monsters.ai[m].state,
        AiState::Chase | AiState::Attack | AiState::Special
    ) {
        w.monsters.info[m].ambient = true;
    } else {
        spawner::free_monster(w, m);
    }
}

/// Avatar slot `a` was emptied or filled: its hunters go.
pub(crate) fn forget(w: &mut ZoneWorld, a: usize) {
    let Some(per) = w.nemesis.per.get_mut(a) else {
        return;
    };
    let hunts = *per;
    *per = [Hunt::NEW; NEMESES];
    for h in hunts {
        if let Some(r) = h.monster {
            release(w, r);
        }
    }
}

/// Which of avatar `a`'s nemeses monster `m` is.
fn hunt_of(w: &ZoneWorld, a: usize, m: usize) -> Option<usize> {
    let per = w.nemesis.per.get(a)?;
    per.iter().position(|h| {
        h.monster
            .is_some_and(|r| usize::from(r.slot) == m && r.generation == w.monsters.generation[m])
    })
}

/// Avatar `a` fell; `src` is the monster slot when a monster killed it (`flags` 0).
pub(crate) fn on_fall(w: &mut ZoneWorld, a: usize, src: u16, flags: u8) {
    let m = usize::from(src);
    if flags != 0 || src == NONE || m >= w.monsters.used.len() || !w.monsters.used[m] {
        return;
    }
    if !hunting_ground(w) || a >= w.quests.logs.len() {
        return;
    }
    let info = w.monsters.info[m];
    if info.rank != MonsterRank::Elite || info.personal_to != NONE {
        return;
    }
    let rules = &w.db.nemesis;
    let now = now(w);
    if let Some(i) = hunt_of(w, a, m) {
        // It killed its owner again: it grows, and leaves to come back later.
        let log = &mut w.quests.logs[a];
        let n = &mut log.nemeses[i];
        n.level = n.level.saturating_add(rules.levels).min(99);
        n.kills = n.kills.saturating_add(1);
        log.version = log.version.wrapping_add(1);
        let back = w.tick + ticks(w, rules.respawn_s);
        w.nemesis.per[a][i] = Hunt {
            monster: None,
            ready: back,
        };
        w.monsters.info[m].ambient = true;
        quests::note(
            w,
            a as u16,
            quest_code::NEMESIS,
            STRONGER,
            i as u16,
            u32::from(info.def.0),
        );
        return;
    }
    let max = usize::from(rules.max_active).min(NEMESES);
    let log = &w.quests.logs[a];
    // A free slot, else the oldest one.
    let i = (0..max)
        .find(|&i| !log.nemeses[i].used())
        .unwrap_or_else(|| {
            (0..max)
                .min_by_key(|&i| log.nemeses[i].until_ms)
                .unwrap_or(0)
        });
    let mut affixes = info.affixes;
    let mut len = usize::from(info.affix_len).min(AFFIX_SLOTS);
    let rows = w.db.elite_affixes.len().min(8);
    for _ in 0..rules.extra_affixes {
        if len >= AFFIX_SLOTS || len >= rows {
            break;
        }
        // The k-th row it does not have yet.
        let mut k = w.rng_spawn.below((rows - len) as u32) as usize;
        for row in 0..rows {
            if affixes[..len].contains(&(row as u8)) {
                continue;
            }
            if k == 0 {
                affixes[len] = row as u8;
                len += 1;
                break;
            }
            k -= 1;
        }
    }
    let first = w.rng_spawn.below(u32::from(rules.names_first.max(1))) as u8;
    let second = w.rng_spawn.below(u32::from(rules.names_second.max(1))) as u8;
    let zone = w.quests.zone.map_or(NONE, |z| z.0);
    let record = Nemesis {
        monster: info.def.0,
        level: info.level.saturating_add(rules.levels).min(99),
        affixes,
        affix_len: len as u8,
        first,
        second,
        zone,
        until_ms: now + u64::from(rules.days) * DAY_MS,
        kills: 1,
    };
    let back = w.tick + ticks(w, rules.respawn_s);
    if let Some(old) = w.nemesis.per[a][i].monster {
        release(w, old);
    }
    w.nemesis.per[a][i] = Hunt {
        monster: None,
        ready: back,
    };
    let log = &mut w.quests.logs[a];
    log.nemeses[i] = record;
    log.version = log.version.wrapping_add(1);
    quests::note(
        w,
        a as u16,
        quest_code::NEMESIS,
        BORN,
        i as u16,
        u32::from(info.def.0),
    );
}

/// Monster `m` died: when it hunted someone, the hunt ends, and with the owner's credit the
/// nemesis is slain for good.
pub(crate) fn on_slay(w: &mut ZoneWorld, m: usize) {
    let n = w.nemesis.per.len();
    let Some((a, i)) = (0..n).find_map(|a| hunt_of(w, a, m).map(|i| (a, i))) else {
        return;
    };
    let threat = w.monsters.threat[m];
    let pos = w.monsters.pos[m];
    let rules = &w.db.nemesis;
    if !combat::earns_kill(w, &threat, (pos.x, pos.z), a) {
        // Someone else got it: it comes back later.
        let back = w.tick + ticks(w, rules.respawn_s);
        w.nemesis.per[a][i] = Hunt {
            monster: None,
            ready: back,
        };
        return;
    }
    w.nemesis.per[a][i] = Hunt::NEW;
    let record = w.quests.logs[a].nemeses[i];
    {
        let log = &mut w.quests.logs[a];
        log.nemeses[i] = Nemesis::EMPTY;
        log.version = log.version.wrapping_add(1);
    }
    reward(w, a, m, pos.x, pos.z);
    crate::zone::systems::book::on_nemesis(w, a);
    if let Some(c) = rules.counter {
        let c = usize::from(c.0);
        quests::counter_add(w, a as u16, c, 1);
        let count = u32::from(w.quests.logs[a].counters.get(c).copied().unwrap_or(0));
        if let Some(t) = rules.title
            && count >= rules.title_at
            && !w.quests.logs[a].titles.has(usize::from(t.0))
        {
            quests::grant_title(w, a, t.0);
        }
    }
    quests::note(
        w,
        a as u16,
        quest_code::NEMESIS,
        SLAIN,
        i as u16,
        u32::from(record.monster),
    );
}

/// The owner's drop: one item of the content rarity (or legendary) and gold, theirs alone.
fn reward(w: &mut ZoneWorld, a: usize, m: usize, x: f32, z: f32) {
    let rules = &w.db.nemesis;
    let rarity = if rng_chance(&mut w.rng_loot, rules.legendary_chance) {
        rb_sim_content::common::Rarity::Legendary
    } else {
        rules.reward_rarity
    };
    let gold = rules.gold;
    let uid = loot::take_uid(w);
    let tier = loot::world_tier(w);
    let info = w.monsters.info[m];
    let item = generate_item(
        w.db,
        &mut w.rng_loot,
        uid,
        &RollOptions {
            ilvl: u16::from(info.level),
            rarity: Some(rarity),
            class_id: Some(w.avatars.sheet[a].class_id),
            tier,
            source: DropSource {
                zone: w.quests.zone,
                monster: Some(info.def),
            },
            ..RollOptions::default()
        },
    );
    loot::scatter_one(w, DropPayload::Item(item), a as u16, x, z);
    if gold > 0 {
        loot::scatter_one(w, DropPayload::Gold(gold), a as u16, x, z);
    }
}

/// The nemesis step, run with the spawner: records whose days ran out go, hunters walk in for
/// owners in their zone, and hunters whose owner died or left despawn.
pub fn run(w: &mut ZoneWorld) {
    if !hunting_ground(w) {
        return;
    }
    let now = now(w);
    let zone = w.quests.zone.map_or(NONE, |z| z.0);
    let max = usize::from(w.db.nemesis.max_active).min(NEMESES);
    for a in 0..w.avatars.used.len().min(w.nemesis.per.len()) {
        if !w.avatars.used[a] {
            continue;
        }
        for i in 0..max {
            let record = w.quests.logs[a].nemeses[i];
            if !record.used() {
                continue;
            }
            if record.until_ms <= now {
                expire(w, a, i);
                continue;
            }
            match w.nemesis.per[a][i].monster {
                Some(r) if monster_ref_live(w, r) => hunt(w, a, i, r),
                Some(_) => {
                    // Gone some other way (a despawn, a corpse cleared).
                    let back = w.tick + ticks(w, w.db.nemesis.respawn_s);
                    w.nemesis.per[a][i] = Hunt {
                        monster: None,
                        ready: back,
                    };
                }
                None => {
                    if record.zone == zone && w.tick >= w.nemesis.per[a][i].ready {
                        appear(w, a, i, &record);
                    }
                }
            }
        }
    }
}

/// Nemesis `i` of avatar `a` gave up.
fn expire(w: &mut ZoneWorld, a: usize, i: usize) {
    if let Some(r) = w.nemesis.per[a][i].monster {
        release(w, r);
    }
    w.nemesis.per[a][i] = Hunt::NEW;
    let monster = w.quests.logs[a].nemeses[i].monster;
    let log = &mut w.quests.logs[a];
    log.nemeses[i] = Nemesis::EMPTY;
    log.version = log.version.wrapping_add(1);
    quests::note(
        w,
        a as u16,
        quest_code::NEMESIS,
        GONE,
        i as u16,
        u32::from(monster),
    );
}

/// Walks in from out of sight of living avatar `a`, on clear ground.
fn appear(w: &mut ZoneWorld, a: usize, i: usize, record: &Nemesis) {
    if !avatar_fair(w, a) || w.monsters.free.is_empty() {
        return;
    }
    let rules = &w.db.nemesis;
    let (near, far) = (rules.near, rules.far);
    let v = w.avatars.mv[a];
    let rng = &mut w.rng_spawn;
    let ang = rng.next_f32() * TAU;
    let r = near + rng.next_f32() * (far - near);
    let (x, z) = (v.x + cos(ang) * r, v.z + sin(ang) * r);
    if !spawner::clear(w, x, z) {
        return;
    }
    let Some(m) = spawner::spawn(
        w,
        MonsterId(record.monster),
        MonsterRank::Elite,
        record.level,
        x,
        z,
        0,
        Some((record.affixes, record.affix_len)),
    ) else {
        return;
    };
    w.nemesis.per[a][i].monster = Some(m);
    hunt(w, a, i, m);
}

/// A hunter in the world: it chases its owner when it is not already fighting, and leaves when
/// the owner died or went far away.
fn hunt(w: &mut ZoneWorld, a: usize, i: usize, r: MonsterRef) {
    let m = usize::from(r.slot);
    let p = w.monsters.pos[m];
    let v = w.avatars.mv[a];
    let gone =
        w.avatars.life[a].dead || len2(v.x - p.x, v.z - p.z) > spawner::DESPAWN * spawner::DESPAWN;
    if gone {
        release(w, r);
        let back = w.tick + ticks(w, w.db.nemesis.respawn_s);
        w.nemesis.per[a][i] = Hunt {
            monster: None,
            ready: back,
        };
        return;
    }
    if !avatar_fair(w, a) {
        return;
    }
    let ai = &mut w.monsters.ai[m];
    if matches!(ai.state, AiState::Idle | AiState::Home) {
        // Home follows the owner, so the leash never pulls it back while it hunts.
        ai.hx = v.x;
        ai.hz = v.z;
        ai.target = a as u16;
        ai.state = AiState::Chase;
        ai.going = false;
        w.monsters.threat[m].add(a as u16, 1.0);
    }
}

pub(crate) fn hash_state(h: &mut crate::StateHasher, w: &ZoneWorld) {
    for (a, per) in w.nemesis.per.iter().enumerate() {
        if !w.avatars.used.get(a).copied().unwrap_or(false) {
            continue;
        }
        for (i, hunt) in per.iter().enumerate() {
            let n = &w.quests.logs[a].nemeses[i];
            if n.used() {
                h.u32(u32::from(n.monster) | u32::from(n.level) << 16 | u32::from(n.kills) << 24);
                h.u32(n.until_ms as u32);
            }
            if let Some(r) = hunt.monster {
                h.u32(u32::from(r.slot) | u32::from(r.generation) << 16);
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use rb_sim_content::Content;
    use rb_sim_content::common::{Element, MonsterRank, Rarity};
    use rb_sim_content::ids::{ClassId, MonsterId, ZoneId};
    use rb_sim_rng::Pcg32;

    use super::{BORN, GONE, SLAIN, hunter};
    use crate::rpg::build::CharacterSheet;
    use crate::zone::state::{AiState, MonsterRef, NONE};
    use crate::zone::systems::loot::DropPayload;
    use crate::zone::systems::quests::{Nemesis, quest_code};
    use crate::zone::systems::{combat, spawner};
    use crate::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
    use crate::zone::world::{ZoneConfig, ZoneWorld};
    use crate::zone::{ZoneEvent, ZoneEventKind};

    /// Out in the wilds of Hearthmere, away from the town's safe area.
    const WILDS: (f32, f32) = (90.0, 90.0);

    fn content() -> &'static Content {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../../content/gen/content.bin"
        );
        let bytes = std::fs::read(path).unwrap();
        Box::leak(Box::new(Content::decode(&bytes).unwrap()))
    }

    /// Hearthmere with no ambient spawns, and `n` players in the wilds.
    fn world(n: usize) -> (ZoneWorld, Vec<u16>) {
        let c = content();
        let cfg = ZoneConfig {
            spawning: false,
            ..ZoneConfig::overworld(11)
        };
        let terrain = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, 0);
        let mut w = ZoneWorld::new(cfg, &c.db, terrain).unwrap();
        w.set_zone(ZoneId(c.db.zones.find("hearthmere").unwrap() as u16));
        let class = ClassId(c.db.classes.find("warden").unwrap() as u16);
        let mut uid = 1;
        let avatars = (0..n)
            .map(|k| {
                let mut s = CharacterSheet::new_starter(
                    &c.db,
                    class,
                    &mut Pcg32::new(5, k as u64),
                    &mut uid,
                );
                s.level = 20;
                w.join_avatar(&s, WILDS.0 + k as f32, WILDS.1).unwrap()
            })
            .collect();
        w.tick();
        (w, avatars)
    }

    fn monster(w: &ZoneWorld, key: &str) -> MonsterId {
        MonsterId(w.db.monsters.find(key).unwrap() as u16)
    }

    /// An elite of `rank` next to the first player.
    fn spawn(w: &mut ZoneWorld, rank: MonsterRank) -> usize {
        let def = monster(w, "bristlehog");
        let r = spawner::spawn_monster(w, def, rank, 8, WILDS.0 + 2.0, WILDS.1, 1).unwrap();
        usize::from(r.slot)
    }

    fn notes(w: &ZoneWorld, a: u16) -> Vec<u16> {
        w.events()
            .iter()
            .filter(|e: &&ZoneEvent| {
                e.kind == ZoneEventKind::Quest && e.actor == a && e.value == quest_code::NEMESIS
            })
            .map(|e| e.other)
            .collect()
    }

    fn kill_avatar(w: &mut ZoneWorld, a: u16, m: usize) {
        combat::damage_avatar(w, usize::from(a), 1_000_000, m as u16, Element::Physical, 0);
    }

    /// A record of a nemesis in Hearthmere for the player.
    fn record(w: &ZoneWorld, until_ms: u64) -> Nemesis {
        Nemesis {
            monster: monster(w, "bristlehog").0,
            level: 12,
            affixes: [0, 1, 0, 0],
            affix_len: 2,
            first: 1,
            second: 2,
            zone: w.quests.zone.unwrap().0,
            until_ms,
            kills: 1,
        }
    }

    fn give(w: &mut ZoneWorld, a: u16, n: Nemesis) {
        let mut log = *w.quests(a).unwrap();
        log.nemeses[0] = n;
        w.set_quests(a, &log);
    }

    /// Runs the nemesis step until the hunter of record 0 is in the world.
    fn summon(w: &mut ZoneWorld, a: u16) -> MonsterRef {
        for _ in 0..200 {
            super::run(w);
            if let Some(r) = hunter(w, usize::from(a), 0) {
                return r;
            }
        }
        panic!("the nemesis never came");
    }

    #[test]
    fn an_elite_that_kills_a_player_becomes_its_nemesis() {
        let (mut w, av) = world(1);
        let a = av[0];
        let m = spawn(&mut w, MonsterRank::Elite);
        let info = w.monsters.info[m];
        kill_avatar(&mut w, a, m);
        let rules = &w.db.nemesis;
        let n = w.quests(a).unwrap().nemeses[0];
        assert!(n.used());
        assert_eq!(n.monster, info.def.0);
        assert_eq!(n.level, info.level + rules.levels);
        assert_eq!(n.affix_len, info.affix_len + rules.extra_affixes);
        assert_eq!(
            &n.affixes[..usize::from(info.affix_len)],
            &info.affixes[..usize::from(info.affix_len)]
        );
        let mut rows = n.affixes[..usize::from(n.affix_len)].to_vec();
        rows.sort_unstable();
        rows.dedup();
        assert_eq!(
            rows.len(),
            usize::from(n.affix_len),
            "the new affix is a new row"
        );
        assert_eq!(n.zone, w.quests.zone.unwrap().0);
        let now = crate::zone::systems::quests::now_ms(&w);
        assert_eq!(n.until_ms, now + u64::from(rules.days) * 86_400_000);
        assert!(u16::from(n.first) < rules.names_first && u16::from(n.second) < rules.names_second);
        assert_eq!(notes(&w, a), vec![BORN]);
    }

    #[test]
    fn only_an_elite_in_the_open_world_becomes_a_nemesis() {
        for rank in [MonsterRank::Normal, MonsterRank::Boss] {
            let (mut w, av) = world(1);
            let m = spawn(&mut w, rank);
            kill_avatar(&mut w, av[0], m);
            assert!(!w.quests(av[0]).unwrap().nemeses[0].used(), "{rank:?}");
        }
        // A quest spawn of another player is not one either.
        let (mut w, av) = world(1);
        let m = spawn(&mut w, MonsterRank::Elite);
        w.monsters.info[m].personal_to = 7;
        kill_avatar(&mut w, av[0], m);
        assert!(!w.quests(av[0]).unwrap().nemeses[0].used());
        // Nor a death to a player.
        let (mut w, av) = world(2);
        combat::damage_avatar(
            &mut w,
            usize::from(av[0]),
            1_000_000,
            av[1],
            Element::Physical,
            crate::zone::world::event_flags::FROM_AVATAR,
        );
        assert!(w.quests(av[0]).unwrap().nemeses.iter().all(|n| !n.used()));
    }

    #[test]
    fn a_full_list_replaces_the_oldest_nemesis() {
        let (mut w, av) = world(1);
        let a = av[0];
        let max = usize::from(w.db.nemesis.max_active);
        let mut log = *w.quests(a).unwrap();
        for i in 0..max {
            log.nemeses[i] = record(&w, 1_000_000 + i as u64);
        }
        w.set_quests(a, &log);
        let m = spawn(&mut w, MonsterRank::Elite);
        kill_avatar(&mut w, a, m);
        let log = w.quests(a).unwrap();
        assert_eq!(
            log.nemeses[0].level,
            w.monsters.info[m].level + w.db.nemesis.levels
        );
        assert!(log.nemeses[..max].iter().all(|n| n.used()));
    }

    #[test]
    fn a_nemesis_hunts_its_owner_in_its_zone() {
        let (mut w, av) = world(2);
        let a = av[0];
        let n = record(&w, u64::MAX);
        give(&mut w, a, n);
        let r = summon(&mut w, a);
        let m = usize::from(r.slot);
        let info = w.monsters.info[m];
        assert_eq!(info.def.0, n.monster);
        assert_eq!(info.rank, MonsterRank::Elite);
        assert_eq!(info.level, n.level);
        assert_eq!(&info.affixes[..2], &n.affixes[..2]);
        assert_eq!(info.affix_len, 2);
        assert_eq!(
            info.personal_to, NONE,
            "everyone else sees an ordinary elite"
        );
        let (p, v) = (w.monsters.pos[m], w.avatars.mv[usize::from(a)]);
        let d = rb_sim_math::sqrt(rb_sim_math::len2(p.x - v.x, p.z - v.z));
        assert!(
            d >= w.db.nemesis.near - 0.01 && d <= w.db.nemesis.far + 0.01,
            "{d}"
        );
        assert_eq!(w.monsters.ai[m].state, AiState::Chase);
        assert_eq!(w.monsters.ai[m].target, a);
        // The other player has no nemesis: nothing hunts it.
        assert!(hunter(&w, usize::from(av[1]), 0).is_none());
        // It does not come twice.
        super::run(&mut w);
        assert_eq!(hunter(&w, usize::from(a), 0), Some(r));
    }

    #[test]
    fn a_nemesis_appears_and_hunts_without_allocating() {
        let (mut w, av) = world(1);
        let a = av[0];
        let n = record(&w, u64::MAX);
        give(&mut w, a, n);
        w.tick();
        let stats = allocation_counter::measure(|| {
            for _ in 0..40 {
                super::run(&mut w);
                w.tick();
            }
        });
        assert!(hunter(&w, usize::from(a), 0).is_some());
        assert_eq!(stats.count_total, 0, "{stats:?}");
    }

    #[test]
    fn a_nemesis_stays_in_the_zone_where_it_killed() {
        let (mut w, av) = world(1);
        let a = av[0];
        let mut n = record(&w, u64::MAX);
        n.zone = w.db.zones.find("hearthmere").unwrap() as u16 + 1;
        give(&mut w, a, n);
        for _ in 0..50 {
            super::run(&mut w);
        }
        assert!(hunter(&w, usize::from(a), 0).is_none());
    }

    #[test]
    fn slaying_a_nemesis_pays_its_owner_and_counts_toward_the_title() {
        let (mut w, av) = world(1);
        let a = av[0];
        let rules = w.db.nemesis.clone();
        let counter = usize::from(rules.counter.unwrap().0);
        let title = usize::from(rules.title.unwrap().0);
        let mut log = *w.quests(a).unwrap();
        log.counters[counter] = (rules.title_at - 1) as u16;
        log.nemeses[0] = record(&w, u64::MAX);
        w.set_quests(a, &log);
        let r = summon(&mut w, a);
        let m = usize::from(r.slot);
        w.monsters.threat[m].credit(a);
        combat::slay(&mut w, m, Some(a));
        let log = w.quests(a).unwrap();
        assert!(!log.nemeses[0].used());
        assert_eq!(u32::from(log.counters[counter]), rules.title_at);
        assert!(log.titles.has(title));
        assert_eq!(notes(&w, a), vec![SLAIN]);
        let owned = |d: &&crate::zone::systems::loot::Drop| d.owner == a;
        let item = w
            .drops()
            .iter()
            .filter(owned)
            .find_map(|d| match &d.payload {
                DropPayload::Item(i) if i.rarity >= rules.reward_rarity => Some(i.rarity),
                _ => None,
            });
        assert!(
            matches!(item, Some(Rarity::Rare | Rarity::Legendary)),
            "{item:?}"
        );
        assert!(
            w.drops()
                .iter()
                .any(|d| d.owner == a
                    && matches!(d.payload, DropPayload::Gold(g) if g == rules.gold))
        );
        assert!(hunter(&w, usize::from(a), 0).is_none());
    }

    #[test]
    fn a_nemesis_slain_by_someone_else_comes_back() {
        let (mut w, av) = world(2);
        let (a, b) = (av[0], av[1]);
        let n = record(&w, u64::MAX);
        give(&mut w, a, n);
        let r = summon(&mut w, a);
        let m = usize::from(r.slot);
        w.monsters.threat[m].credit(b);
        combat::slay(&mut w, m, Some(b));
        assert!(w.quests(a).unwrap().nemeses[0].used());
        assert!(hunter(&w, usize::from(a), 0).is_none());
        w.tick += u64::from(w.db.nemesis.respawn_s) * u64::from(w.cfg.tick_hz) + 1;
        summon(&mut w, a);
    }

    #[test]
    fn a_nemesis_that_kills_its_owner_again_grows() {
        let (mut w, av) = world(1);
        let a = av[0];
        let n = record(&w, u64::MAX);
        give(&mut w, a, n);
        let r = summon(&mut w, a);
        kill_avatar(&mut w, a, usize::from(r.slot));
        let after = w.quests(a).unwrap().nemeses[0];
        assert_eq!(after.level, n.level + w.db.nemesis.levels);
        assert_eq!(after.kills, 2);
        assert_eq!(notes(&w, a), vec![super::STRONGER]);
        assert!(w.quests(a).unwrap().nemeses[1..].iter().all(|n| !n.used()));
        assert!(hunter(&w, usize::from(a), 0).is_none());
    }

    #[test]
    fn a_nemesis_gives_up_after_its_days() {
        let (mut w, av) = world(1);
        let a = av[0];
        let days = u64::from(w.db.nemesis.days) * 86_400_000;
        let n = record(&w, days);
        give(&mut w, a, n);
        let r = summon(&mut w, a);
        w.unix_ms = days - 1;
        super::run(&mut w);
        assert!(w.quests(a).unwrap().nemeses[0].used());
        w.unix_ms = days;
        super::run(&mut w);
        assert!(!w.quests(a).unwrap().nemeses[0].used());
        assert_eq!(notes(&w, a), vec![GONE]);
        // Its hunter is an ordinary elite now (it was chasing, so the ambient spawner clears it).
        assert!(hunter(&w, usize::from(a), 0).is_none());
        let m = usize::from(r.slot);
        assert!(!crate::zone::systems::monster_ref_live(&w, r) || w.monsters.info[m].ambient);
    }
}
