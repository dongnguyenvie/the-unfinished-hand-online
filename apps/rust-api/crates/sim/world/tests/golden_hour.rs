//! Daily golden hour (`docs/specs/mmo.md` §14.12) on the shipped content:
//! - kill XP multiplier just before, inside, and just after the hour
//! - rested bonus interaction (additive on base kill XP, does not drain rested faster)
//! - agreement across two rooms and a room created mid-hour
//! - world boss spawning once per scheduled time (13:15 and 13:40 UTC) and announcements
//!   without breaking the regular 14:00 Inkwell schedule.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::LazyLock;

use rb_sim_content::common::MonsterRank;
use rb_sim_content::ids::{ClassId, MonsterId, ZoneId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::zone::systems::golden_hour::{self, step};
use rb_sim_world::zone::systems::progression::ProgressState;
use rb_sim_world::zone::systems::quests::quest_code;
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use rb_sim_world::zone::{
    NONE, ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneEventKind, ZoneWorld,
};

static CONTENT: LazyLock<Content> = LazyLock::new(|| {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../../content/gen/content.bin"
    );
    let bytes =
        std::fs::read(path).expect("content/gen/content.bin missing; run `pnpm generate` first");
    Content::decode(&bytes).expect("valid content.bin")
});

fn db() -> &'static ContentDb {
    &CONTENT.db
}

static LARKMEADOW: LazyLock<ZoneTerrain> =
    LazyLock::new(|| ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, -1));

static HEARTHMERE: LazyLock<ZoneTerrain> =
    LazyLock::new(|| ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, 0));

const MIN_MS: u64 = 60_000;
const DAY_MS: u64 = 86_400_000;
/// 00:00 UTC of a Wednesday (no weekly Hanging or Saturday Wall Holds).
const MIDNIGHT: u64 = 20_005 * DAY_MS;
/// 13:00 UTC (20:00 Vietnam).
const START: u64 = MIDNIGHT + 780 * MIN_MS;
/// 14:00 UTC (21:00 Vietnam).
const END: u64 = START + 60 * MIN_MS;

fn zone(key: &str) -> ZoneId {
    ZoneId(db().zones.find(key).expect(key) as u16)
}

struct H {
    w: ZoneWorld,
    t: u64,
    /// `(actor, code, other, a, b)` of every quest note.
    notes: Vec<(u16, u32, u16, u32, u32)>,
    /// `(actor, xp, rested)` of every Xp event.
    xp_events: Vec<(u16, u32, u32)>,
}

impl H {
    fn new(zone_key: &str, terrain: ZoneTerrain, t: u64) -> Self {
        let cfg = ZoneConfig {
            spawning: false,
            ..ZoneConfig::overworld(11)
        };
        let mut w = ZoneWorld::new(cfg, db(), terrain).unwrap();
        w.set_zone(zone(zone_key));
        w.set_clock(t);
        Self {
            w,
            t,
            notes: Vec::new(),
            xp_events: Vec::new(),
        }
    }

    fn join(&mut self, level: u8, x: f32, z: f32) -> u16 {
        let class = ClassId(db().classes.find("warden").unwrap() as u16);
        let mut uid = 1;
        let mut s = CharacterSheet::new_starter(db(), class, &mut Pcg32::new(5, 1), &mut uid);
        s.level = level;
        self.w.join_avatar(&s, x, z).unwrap()
    }

    fn step(&mut self, n: u32) {
        for _ in 0..n {
            self.t += 50;
            self.w.set_clock(self.t);
            self.w.tick();
            for e in self.w.events() {
                if e.kind == ZoneEventKind::Quest {
                    self.notes
                        .push((e.actor, e.value, e.other, e.a as u32, e.b as u32));
                } else if e.kind == ZoneEventKind::Xp {
                    self.xp_events.push((e.actor, e.value, e.a as u32));
                }
            }
        }
    }

    fn jump_to(&mut self, t: u64) {
        self.t = t;
        self.step(40);
    }

    /// Spawns a level-10 sproutling beside `a` and kills it; returns `(xp_gained, rested_used)`.
    fn kill_sproutling(&mut self, a: u16) -> (u32, u32) {
        let def = MonsterId(db().monsters.find("sproutling").unwrap() as u16);
        let p = self.w.avatars().mv[usize::from(a)];
        let m = self
            .w
            .spawn_monster(def, MonsterRank::Normal, 10, p.x + 1.5, p.z)
            .expect("room in the pool");
        let before = self.xp_events.len();
        for _ in 0..20 * 60 {
            self.w.apply(&[ZoneCommand {
                avatar: a,
                kind: ZoneCommandKind::Target {
                    target: Some(m),
                    pursue: true,
                },
            }]);
            self.step(1);
            let s = usize::from(m.slot);
            if !self.w.monsters().used[s] || self.w.monsters().life[s].dead {
                let ev = self.xp_events[before..]
                    .iter()
                    .find(|e| e.0 == a)
                    .expect("kill awarded xp");
                return (ev.1, ev.2);
            }
        }
        panic!("the sproutling outlived a level 20 warden");
    }

    fn live_monsters_of(&self, monster_key: &str) -> usize {
        let def = MonsterId(db().monsters.find(monster_key).unwrap() as u16);
        let ms = self.w.monsters();
        (0..ms.used.len())
            .filter(|&i| ms.used[i] && !ms.life[i].dead && ms.info[i].def == def)
            .count()
    }
}

#[test]
fn multiplier_before_inside_and_after_the_hour() {
    let d = db();
    // Pure clock checks at exact boundaries.
    assert_eq!(golden_hour::xp_mul_at(d, START - 1), 1.0);
    assert_eq!(golden_hour::xp_mul_at(d, START), 1.5);
    assert_eq!(golden_hour::xp_mul_at(d, END - 1), 1.5);
    assert_eq!(golden_hour::xp_mul_at(d, END), 1.0);

    // Live kill XP checks across both boundaries (same day/night phase on each pair).
    let mut h = H::new("larkmeadow", LARKMEADOW.clone(), START - 20_000);
    let a = h.join(10, 0.0, 0.0);
    h.step(20);
    let (xp_before, _) = h.kill_sproutling(a);

    h.jump_to(START + 10_000);
    let (xp_at_start, _) = h.kill_sproutling(a);

    h.jump_to(END - 20_000);
    let (xp_before_end, _) = h.kill_sproutling(a);

    h.jump_to(END + 10_000);
    let (xp_after, _) = h.kill_sproutling(a);

    assert_eq!(
        xp_at_start,
        (f64::from(xp_before) * 1.5).round() as u32,
        "1.5x kill xp right after golden hour starts"
    );
    assert_eq!(
        xp_before_end,
        (f64::from(xp_after) * 1.5).round() as u32,
        "1.5x kill xp just before golden hour ends, dropping back to 1.0x right after"
    );
}

#[test]
fn rested_bonus_is_additive_and_does_not_drain_faster() {
    let mut h_off = H::new("larkmeadow", LARKMEADOW.clone(), START - 30_000);
    let a_off = h_off.join(10, 0.0, 0.0);
    h_off.step(20);
    let (base_xp, _) = h_off.kill_sproutling(a_off);

    // Outside golden hour with rested pool: 2.0x total, drains `base_xp`.
    let pool_start = 10_000u64;
    h_off.w.set_progression(
        a_off,
        &ProgressState {
            rested_xp: pool_start,
            ..ProgressState::default()
        },
    );
    let (xp_rested_off, rested_used_off) = h_off.kill_sproutling(a_off);
    assert_eq!(xp_rested_off, base_xp * 2);
    assert_eq!(rested_used_off, base_xp);
    assert_eq!(
        h_off.w.progression(a_off).unwrap().rested_xp,
        pool_start - u64::from(base_xp)
    );

    // Inside golden hour with rested pool: additive 1.5x + 1.0x = 2.5x, drains `base_xp` (1:1).
    let mut h_on = H::new("larkmeadow", LARKMEADOW.clone(), START + 10_000);
    let a_on = h_on.join(10, 0.0, 0.0);
    h_on.step(20);
    h_on.w.set_progression(
        a_on,
        &ProgressState {
            rested_xp: pool_start,
            ..ProgressState::default()
        },
    );
    let (xp_rested_on, rested_used_on) = h_on.kill_sproutling(a_on);
    let expected = (f64::from(base_xp) * 1.5).round() as u32 + base_xp;
    assert_eq!(
        xp_rested_on, expected,
        "golden hour + rested is additive (2.5x), not 3.0x"
    );
    assert_eq!(
        rested_used_on, base_xp,
        "rested pool drains at 1:1 of base xp, not 1.5x"
    );
    assert_eq!(
        h_on.w.progression(a_on).unwrap().rested_xp,
        pool_start - u64::from(base_xp)
    );
}

#[test]
fn two_rooms_agree_and_mid_hour_room_takes_it_up() {
    // Room 1 starts before golden hour and crosses 13:00 UTC.
    let mut room1 = H::new("larkmeadow", LARKMEADOW.clone(), START - 2 * MIN_MS);
    let a1 = room1.join(10, 0.0, 0.0);
    room1.jump_to(START + 27 * MIN_MS);

    // Room 2 is created in the middle of golden hour at 13:27 UTC.
    let mut room2 = H::new("hearthmere", HEARTHMERE.clone(), START + 27 * MIN_MS);
    let a2 = room2.join(10, 0.0, 0.0);
    room2.step(40);

    let r1 = golden_hour::status(&room1.w).expect("room 1 active");
    let r2 = golden_hour::status(&room2.w).expect("room 2 active mid-hour");
    assert_eq!(r1.start_min, r2.start_min, "both rooms agree on start_min");
    assert_eq!(r1.ends_ms, r2.ends_ms, "both rooms agree on ends_ms");
    assert_eq!(r2.ends_ms, END);

    // Mid-hour room takes it up quietly without a late STARTED toast.
    assert!(
        !room2
            .notes
            .iter()
            .any(|n| n.1 == quest_code::GOLDEN_HOUR && n.2 == step::STARTED),
        "room created mid-hour does not emit a late STARTED notice"
    );

    // Both rooms award the exact same 1.5x kill XP.
    let (xp1, _) = room1.kill_sproutling(a1);
    let (xp2, _) = room2.kill_sproutling(a2);
    assert_eq!(xp1, xp2, "both rooms pay the same golden hour kill xp");
}

#[test]
fn boss_spawns_once_per_scheduled_time_and_announces_worldwide() {
    let mut lark = H::new("larkmeadow", LARKMEADOW.clone(), START - 11 * MIN_MS);
    let mut town = H::new("hearthmere", HEARTHMERE.clone(), START - 11 * MIN_MS);
    lark.step(40);
    town.step(40);

    // 12:50 UTC: 10-minute warning in every room.
    lark.jump_to(START - 10 * MIN_MS);
    town.jump_to(START - 10 * MIN_MS);
    let warn_note = (NONE, quest_code::GOLDEN_HOUR, step::WARN, 0, 10);
    assert!(
        lark.notes.contains(&warn_note),
        "larkmeadow hears 10-min warn"
    );
    assert!(
        town.notes.contains(&warn_note),
        "hearthmere hears 10-min warn"
    );

    // 13:00 UTC: golden hour starts.
    lark.jump_to(START);
    town.jump_to(START);
    assert!(
        lark.notes
            .iter()
            .any(|n| n.1 == quest_code::GOLDEN_HOUR && n.2 == step::STARTED)
    );
    assert!(
        town.notes
            .iter()
            .any(|n| n.1 == quest_code::GOLDEN_HOUR && n.2 == step::STARTED)
    );
    assert_eq!(lark.live_monsters_of("inkwell"), 0);

    // 13:15 UTC: first Inkwell spawn + worldwide BOSS notice; stays at 1 across multiple seconds.
    let boss1 = START + 15 * MIN_MS;
    lark.jump_to(boss1);
    town.jump_to(boss1);
    lark.step(200); // 10 more seconds inside minute 13:15
    assert_eq!(
        lark.live_monsters_of("inkwell"),
        1,
        "Inkwell spawns exactly once at 13:15 UTC"
    );
    assert_eq!(
        town.live_monsters_of("inkwell"),
        0,
        "Inkwell does not spawn in hearthmere"
    );
    let ev_id = db().events.find("the_inkwell").unwrap() as u32;
    let lark_id = u32::from(zone("larkmeadow").0);
    let boss_note = (NONE, quest_code::GOLDEN_HOUR, step::BOSS, ev_id, lark_id);
    assert_eq!(
        lark.notes.iter().filter(|&&n| n == boss_note).count(),
        1,
        "one BOSS notice at 13:15 in larkmeadow"
    );
    assert_eq!(
        town.notes.iter().filter(|&&n| n == boss_note).count(),
        1,
        "one BOSS notice at 13:15 in hearthmere"
    );

    // 13:36 UTC: first Inkwell (duration 20 min) has timed out and despawned.
    lark.jump_to(START + 36 * MIN_MS);
    assert_eq!(lark.live_monsters_of("inkwell"), 0);

    // 13:40 UTC: second Inkwell spawn + worldwide BOSS notice.
    let boss2 = START + 40 * MIN_MS;
    lark.jump_to(boss2);
    town.jump_to(boss2);
    lark.step(200);
    assert_eq!(
        lark.live_monsters_of("inkwell"),
        1,
        "Inkwell spawns exactly once at 13:40 UTC"
    );
    assert_eq!(
        town.notes.iter().filter(|&&n| n == boss_note).count(),
        2,
        "second BOSS notice at 13:40 in hearthmere"
    );

    // 14:00 UTC: golden hour ends, and the regular 4-hour 14:00 Inkwell still starts!
    lark.jump_to(END);
    assert!(golden_hour::status(&lark.w).is_none());
    assert!(
        lark.notes
            .iter()
            .any(|n| n.1 == quest_code::GOLDEN_HOUR && n.2 == step::ENDED)
    );
    assert_eq!(
        lark.live_monsters_of("inkwell"),
        1,
        "regular 14:00 UTC Inkwell schedule still runs without breaking"
    );
}
