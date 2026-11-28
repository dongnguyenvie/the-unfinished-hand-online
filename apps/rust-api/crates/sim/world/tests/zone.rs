//! `ZoneWorld` (MMO P5, `docs/specs/mmo.md` §8): unit tests, a headless fight where avatars kill
//! monsters, die, respawn and gain xp, determinism, and zero allocation per tick.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::OnceLock;

use allocation_counter::measure;
use rb_sim_content::common::MonsterRank;
use rb_sim_content::ids::{ClassId, MonsterId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_math::{len2, sin_cos};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use rb_sim_world::zone::{
    AiState, InputFrame, MonsterRef, ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneError,
    ZoneEventKind, ZoneWorld,
};

fn db() -> &'static ContentDb {
    static CONTENT: OnceLock<Content> = OnceLock::new();
    &CONTENT
        .get_or_init(|| {
            let path = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../../../content/gen/content.bin"
            );
            let bytes = std::fs::read(path)
                .expect("content/gen/content.bin missing; run `pnpm generate:content` first");
            Content::decode(&bytes).expect("valid content.bin")
        })
        .db
}

fn terrain() -> ZoneTerrain {
    static T: OnceLock<ZoneTerrain> = OnceLock::new();
    T.get_or_init(|| {
        ZoneTerrain::generate_overworld_rect(DEFAULT_WORLD_SEED, 0, 0, -128, -128, 256, 256)
    })
    .clone()
}

fn monster(key: &str) -> MonsterId {
    MonsterId(db().monsters.find(key).unwrap() as u16)
}

fn sheet(class: &str, seed: u64) -> CharacterSheet {
    let cid = ClassId(db().classes.find(class).unwrap() as u16);
    let mut rng = Pcg32::new(seed, 1);
    let mut uid = 1;
    CharacterSheet::new_starter(db(), cid, &mut rng, &mut uid)
}

/// A walkable, dry point with walkable ground in a 12-unit box around it.
fn open_ground(t: &ZoneTerrain) -> (f32, f32) {
    for r in 0..100 {
        for k in 0..(8 * r.max(1)) {
            let ang = k as f32 / (8 * r.max(1)) as f32 * std::f32::consts::TAU;
            let (s, c) = sin_cos(ang);
            let (x, z) = (c * r as f32 * 2.0, s * r as f32 * 2.0);
            let ok = (-6..=6)
                .all(|i| (-6..=6).all(|j| t.is_walkable(x + i as f32 * 2.0, z + j as f32 * 2.0)));
            if ok {
                return (x, z);
            }
        }
    }
    panic!("no open ground in the test terrain");
}

/// A zone without the ambient spawner, so only the monsters a test spawns exist.
fn quiet_zone(seed: u64) -> (ZoneWorld, (f32, f32)) {
    let t = terrain();
    let spot = open_ground(&t);
    let w = ZoneWorld::new(ZoneConfig::dungeon(seed), db(), t).unwrap();
    (w, spot)
}

fn attack(w: &mut ZoneWorld, a: u16, m: MonsterRef) {
    w.apply(&[ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::Target {
            target: Some(m),
            pursue: true,
        },
    }]);
}

/// The nearest live monster to avatar `a`.
fn nearest(w: &ZoneWorld, a: u16) -> Option<MonsterRef> {
    let p = w.avatars().mv[a as usize];
    let ms = w.monsters();
    (0..ms.used.len())
        .filter(|&m| ms.used[m] && !ms.life[m].dead)
        .min_by(|&i, &j| {
            let di = len2(ms.pos[i].x - p.x, ms.pos[i].z - p.z);
            let dj = len2(ms.pos[j].x - p.x, ms.pos[j].z - p.z);
            di.total_cmp(&dj)
        })
        .and_then(|m| w.monster_ref(m as u16))
}

/// Keeps every live avatar attacking its nearest monster.
fn hunt(w: &mut ZoneWorld) {
    for a in 0..w.avatars().used.len() as u16 {
        let i = a as usize;
        if !w.avatars().used[i] || w.avatars().life[i].dead {
            continue;
        }
        let target = w.avatars().act[i].target;
        let live = target.is_some_and(|t| w.monster_ref(t.slot) == Some(t));
        if !live && let Some(m) = nearest(w, a) {
            attack(w, a, m);
        }
    }
}

#[derive(Default, Debug)]
struct Tally {
    damage_to_monster: u32,
    damage_to_avatar: u32,
    monster_died: u32,
    kill: u32,
    xp: u32,
    avatar_died: u32,
    respawned: u32,
    telegraph: u32,
}

fn tally(w: &ZoneWorld, t: &mut Tally) {
    use rb_sim_world::zone::event_flags::{FROM_MONSTER, TO_MONSTER};
    for e in w.events() {
        match e.kind {
            ZoneEventKind::Damage if e.flags & TO_MONSTER != 0 => t.damage_to_monster += 1,
            ZoneEventKind::Damage if e.flags & FROM_MONSTER != 0 => t.damage_to_avatar += 1,
            ZoneEventKind::MonsterDied => t.monster_died += 1,
            ZoneEventKind::Kill => t.kill += 1,
            ZoneEventKind::Xp => t.xp += e.value,
            ZoneEventKind::AvatarDied => t.avatar_died += 1,
            ZoneEventKind::AvatarRespawned => t.respawned += 1,
            ZoneEventKind::Telegraph => t.telegraph += 1,
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Unit tests

#[test]
fn new_rejects_bad_config() {
    let mut cfg = ZoneConfig::overworld(1);
    cfg.tick_hz = 0;
    assert!(matches!(
        ZoneWorld::new(cfg, db(), terrain()),
        Err(ZoneError::Config(_))
    ));
    let mut cfg = ZoneConfig::overworld(1);
    cfg.max_avatars = 0;
    assert!(ZoneWorld::new(cfg, db(), terrain()).is_err());
    assert!(ZoneWorld::new(ZoneConfig::overworld(1), db(), terrain()).is_ok());
}

#[test]
fn join_fills_up_and_leave_frees_the_slot() {
    let mut cfg = ZoneConfig::dungeon(3);
    cfg.max_avatars = 2;
    let t = terrain();
    let (x, z) = open_ground(&t);
    let mut w = ZoneWorld::new(cfg, db(), t).unwrap();
    let a = w.join_avatar(&sheet("warden", 1), x, z).unwrap();
    let b = w.join_avatar(&sheet("strider", 2), x, z).unwrap();
    assert_ne!(a, b);
    assert!(w.join_avatar(&sheet("warden", 3), x, z).is_none());
    let life = w.avatars().life[a as usize];
    assert!(life.max_hp > 0.0 && life.hp == life.max_hp);
    w.leave(a);
    assert_eq!(w.avatars().count, 1);
    assert_eq!(w.join_avatar(&sheet("warden", 4), x, z), Some(a));
}

#[test]
fn monsters_scale_with_level_and_rank() {
    let (mut w, (x, z)) = quiet_zone(5);
    let hog = monster("bristlehog");
    let low = w.spawn_monster(hog, MonsterRank::Normal, 1, x, z).unwrap();
    let high = w
        .spawn_monster(hog, MonsterRank::Normal, 20, x + 4.0, z)
        .unwrap();
    let elite = w
        .spawn_monster(hog, MonsterRank::Elite, 1, x - 4.0, z)
        .unwrap();
    let ms = w.monsters();
    let (l, h, e) = (low.slot as usize, high.slot as usize, elite.slot as usize);
    assert!(ms.life[h].max_hp > ms.life[l].max_hp * 2.0);
    assert!(ms.info[h].xp > ms.info[l].xp);
    assert!(ms.life[e].max_hp > ms.life[l].max_hp);
    assert!(ms.info[e].affix_len >= 1, "elites carry an affix");
    assert!(ms.info[e].radius > ms.info[l].radius);
    assert_eq!(w.monster_count(), 3);
    assert_eq!(
        w.events()
            .iter()
            .filter(|e| e.kind == ZoneEventKind::MonsterSpawned)
            .count(),
        3
    );
}

#[test]
fn spawn_group_places_its_members() {
    let (mut w, (x, z)) = quiet_zone(6);
    let g = db().spawn_groups.find("road_ambush").unwrap();
    let n = w.spawn_group(g, x, z, 3);
    assert!(n > 0);
    assert_eq!(w.monster_count(), n as usize);
    let npcs_before = w.npcs().list.len();
    let walker = db().spawn_groups.find("corvin_escort").unwrap();
    assert_eq!(w.spawn_group(walker, x, z, 3), 0);
    assert_eq!(w.npcs().list.len(), npcs_before + 1);
}

#[test]
fn stale_and_bad_commands_are_ignored() {
    let (mut w, (x, z)) = quiet_zone(7);
    let a = w.join_avatar(&sheet("warden", 1), x, z).unwrap();
    let m = w
        .spawn_monster(monster("sproutling"), MonsterRank::Normal, 1, x + 30.0, z)
        .unwrap();
    let stale = MonsterRef {
        slot: m.slot,
        generation: m.generation.wrapping_add(1),
    };
    attack(&mut w, a, stale);
    assert_eq!(w.avatars().act[a as usize].target, None);
    w.apply(&[ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::Input(InputFrame {
            move_x: f32::NAN,
            move_z: 1.0,
            flags: 0,
        }),
    }]);
    w.apply(&[ZoneCommand {
        avatar: 99,
        kind: ZoneCommandKind::Stop,
    }]);
    w.tick();
    let p = w.avatars().mv[a as usize];
    assert!(p.x.is_finite() && p.z.is_finite());
    assert_eq!((p.x, p.z), (x, z), "a NaN stick does not move the avatar");
}

#[test]
fn an_avatar_walks_with_its_stick() {
    let (mut w, (x, z)) = quiet_zone(8);
    let a = w.join_avatar(&sheet("strider", 1), x, z).unwrap();
    w.apply(&[ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::Input(InputFrame {
            move_x: 1.0,
            move_z: 0.0,
            flags: 0,
        }),
    }]);
    for _ in 0..20 {
        w.tick();
    }
    assert!(w.avatars().mv[a as usize].x > x + 1.0);
}

#[test]
fn a_monster_notices_chases_and_goes_home() {
    let (mut w, (x, z)) = quiet_zone(9);
    let m = w
        .spawn_monster(monster("bristlehog"), MonsterRank::Normal, 1, x + 5.0, z)
        .unwrap();
    let a = w.join_avatar(&sheet("warden", 1), x, z).unwrap();
    let mut chased = false;
    for _ in 0..40 {
        w.tick();
        let ai = w.monsters().ai[m.slot as usize];
        chased |= ai.state == AiState::Chase || ai.state == AiState::Attack;
    }
    assert!(
        chased,
        "an aggressive monster notices an avatar 5 units away"
    );
    // The avatar runs off past the leash; the monster gives up and heads home.
    w.leave(a);
    for _ in 0..200 {
        w.tick();
    }
    let ai = w.monsters().ai[m.slot as usize];
    assert!(matches!(ai.state, AiState::Idle | AiState::Home));
}

// ---------------------------------------------------------------------------------------------
// The scenario

/// Two partied avatars hunt a pack: they hit, kill, get kill credit and party xp. Then an elite
/// far above their level kills one, which respawns at home with full health.
#[test]
fn avatars_fight_die_respawn_and_gain_xp() {
    let (mut w, (x, z)) = quiet_zone(42);
    let a = w.join_avatar(&sheet("warden", 1), x, z).unwrap();
    let b = w.join_avatar(&sheet("emberwright", 2), x - 1.5, z).unwrap();
    w.set_party(a, 7);
    w.set_party(b, 7);
    for i in 0..4 {
        w.spawn_monster(
            monster("sproutling"),
            MonsterRank::Normal,
            1,
            x + 6.0 + i as f32,
            z + 1.0,
        )
        .unwrap();
    }
    let mut t = Tally::default();
    for _ in 0..20 * 60 {
        hunt(&mut w);
        w.tick();
        tally(&w, &mut t);
        if w.monster_count() == 0 {
            break;
        }
    }
    assert_eq!(w.monster_count(), 0, "the pack dies: {t:?}");
    // Each kill credits every party member near it: one `Kill` per member.
    assert!(
        t.damage_to_monster > 0 && t.monster_died == 4 && t.kill == 8,
        "{t:?}"
    );
    let (pa, pb) = (
        w.avatars().progress[a as usize],
        w.avatars().progress[b as usize],
    );
    assert!(
        pa.kills <= 4 && pb.kills <= 4 && pa.kills + pb.kills >= 4,
        "{pa:?} {pb:?}"
    );
    assert!(
        pa.xp > 0 && pb.xp > 0,
        "both party members gain xp: {pa:?} {pb:?}"
    );
    assert!(t.xp >= pa.xp + pb.xp - 1);

    // The bruiser: a level-30 elite cragling. Nobody survives it.
    let home = w.avatars().home[a as usize];
    w.leave(b);
    let brute = w
        .spawn_monster(monster("cragling"), MonsterRank::Elite, 30, x + 4.0, z)
        .unwrap();
    attack(&mut w, a, brute);
    let mut died_at = None;
    for tick in 0..20 * 90 {
        w.tick();
        tally(&w, &mut t);
        if died_at.is_none() && w.avatars().life[a as usize].dead {
            died_at = Some(tick);
        }
        if t.respawned > 0 {
            break;
        }
    }
    assert!(died_at.is_some(), "the elite kills the avatar: {t:?}");
    assert!(
        t.damage_to_avatar > 0 && t.avatar_died >= 1 && t.respawned >= 1,
        "{t:?}"
    );
    let life = w.avatars().life[a as usize];
    assert!(!life.dead && life.hp == life.max_hp && life.invuln > 0.0);
    assert_eq!(w.avatars().progress[a as usize].deaths, 1);
    let p = w.avatars().mv[a as usize];
    assert!((p.x - home.0).abs() < 3.0 && (p.z - home.1).abs() < 0.01);
    // The elite dropped the dead avatar.
    assert_ne!(w.monsters().ai[brute.slot as usize].target, a);
}

#[test]
fn the_overworld_spawner_fills_the_area_around_an_avatar_and_despawns() {
    let t = terrain();
    let (x, z) = open_ground(&t);
    let mut w = ZoneWorld::new(ZoneConfig::overworld(11), db(), t).unwrap();
    let a = w.join_avatar(&sheet("strider", 1), x, z).unwrap();
    for _ in 0..20 * 30 {
        w.tick();
    }
    let n = w.monster_count();
    assert!(n > 0, "ambient packs spawn around the avatar");
    assert!(n <= ZoneConfig::overworld(11).ambient_cap as usize + 8);
    w.leave(a);
    for _ in 0..20 * 3 {
        w.tick();
    }
    assert!(
        w.monster_count() < n,
        "ambient monsters with nobody near despawn"
    );
}

// ---------------------------------------------------------------------------------------------
// Determinism and allocation

fn scripted_run(seed: u64, ticks: u32) -> Vec<u64> {
    let t = terrain();
    let (x, z) = open_ground(&t);
    let mut w = ZoneWorld::new(ZoneConfig::overworld(seed), db(), t).unwrap();
    for (i, class) in ["warden", "emberwright", "strider", "cyborg"]
        .iter()
        .enumerate()
    {
        w.join_avatar(&sheet(class, i as u64), x + i as f32, z)
            .unwrap();
    }
    w.set_night(0.6);
    let mut hashes = Vec::with_capacity(ticks as usize);
    for _ in 0..ticks {
        hunt(&mut w);
        w.tick();
        hashes.push(w.state_hash());
    }
    hashes
}

#[test]
fn same_seed_same_states() {
    let a = scripted_run(77, 20 * 40);
    let b = scripted_run(77, 20 * 40);
    assert_eq!(a, b);
    let c = scripted_run(78, 20 * 40);
    assert_ne!(a.last(), c.last(), "the seed matters");
}

/// Without this, a counter that is not installed would pass the test below.
#[test]
fn the_counter_sees_allocations() {
    let mut v: Vec<u32> = Vec::new();
    assert!(measure(|| v = std::hint::black_box(Vec::with_capacity(4))).count_total > 0);
}

#[test]
fn apply_and_tick_do_not_allocate() {
    let t = terrain();
    let (x, z) = open_ground(&t);
    let mut w = ZoneWorld::new(ZoneConfig::overworld(5), db(), t).unwrap();
    let mut slots = Vec::new();
    for i in 0..8 {
        let class = ["warden", "emberwright", "strider", "cyborg"][i % 4];
        slots.push(
            w.join_avatar(&sheet(class, i as u64), x + i as f32, z)
                .unwrap(),
        );
    }
    for i in 0..6 {
        w.spawn_monster(
            monster("bristlehog"),
            MonsterRank::Elite,
            4,
            x + 8.0,
            z + i as f32,
        );
    }
    w.set_party(slots[0], 1);
    w.set_party(slots[1], 1);
    w.set_night(1.0);
    // Warm up: the spawner fills in, fights start, the event buffer reaches its size.
    for _ in 0..20 * 20 {
        hunt(&mut w);
        w.tick();
    }
    let mut cmds = [ZoneCommand {
        avatar: 0,
        kind: ZoneCommandKind::Stop,
    }; 8];
    let mut seen = [0u32; 64];
    let info = measure(|| {
        for tick in 0..20 * 60 {
            for (k, c) in cmds.iter_mut().enumerate() {
                c.avatar = slots[k];
                c.kind = if (tick + k) % 40 < 20 {
                    ZoneCommandKind::Input(InputFrame {
                        move_x: if k % 2 == 0 { 1.0 } else { -1.0 },
                        move_z: 0.3,
                        flags: 0,
                    })
                } else {
                    let target = (0..w.monsters().used.len() as u16).find_map(|m| w.monster_ref(m));
                    ZoneCommandKind::Target {
                        target,
                        pursue: true,
                    }
                };
            }
            w.apply(&cmds);
            w.tick();
            for e in w.events() {
                seen[e.kind as usize] += 1;
            }
        }
    });
    assert_eq!(info.count_total, 0, "apply + tick allocated: {info:?}");
    assert!(
        seen[ZoneEventKind::Damage as usize] > 0,
        "the measured ticks had fights: {seen:?}"
    );
}

#[test]
fn filling_and_respawning_training_spots_does_not_allocate() {
    let hearthmere = db()
        .spots
        .rows()
        .iter()
        .find(|s| s.key == "commons_hedges")
        .unwrap();
    let [x, z] = hearthmere.at;
    let mut cfg = ZoneConfig::overworld(21);
    cfg.ambient_cap = 0;
    let mut w = ZoneWorld::new(cfg, db(), terrain()).unwrap();
    for (k, class) in ["warden", "emberwright", "strider"].iter().enumerate() {
        let a = w
            .join_avatar(&sheet(class, k as u64 + 1), x + k as f32, z)
            .unwrap();
        // Three parties: the spot scales up.
        w.set_party(a, k as u16 + 1);
    }
    let mut kills = 0;
    let mut spawned = 0;
    let info = measure(|| {
        w.set_zone(hearthmere.zone);
        // Past two respawn timers.
        for t in 0..1800 {
            if t % 4 == 0 {
                hunt(&mut w);
            }
            w.tick();
            for e in w.events().iter() {
                match e.kind {
                    ZoneEventKind::MonsterSpawned => spawned += 1,
                    ZoneEventKind::MonsterDied => kills += 1,
                    _ => {}
                }
            }
        }
    });
    assert!(
        spawned > 20 && kills > 0,
        "{spawned} spawned, {kills} killed"
    );
    assert_eq!(info.count_total, 0, "{info:?}");
}
