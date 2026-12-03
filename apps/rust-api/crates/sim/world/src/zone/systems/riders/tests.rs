//! Player riders on fixtures: the shipped content with `players` set on every skill that can
//! reach a player. Shipped, only the classes with branches opted in.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::LazyLock;

use rb_sim_content::combat::Behavior;
use rb_sim_content::ids::{ClassId, ParamId, SkillId};
use rb_sim_content::{Content, ContentDb, Table};
use rb_sim_rng::Pcg32;

use super::*;
use crate::rpg::build::CharacterSheet;
use crate::zone::state::{STATUS_SLOTS, Statuses};
use crate::zone::systems::pvp::{Duel, DuelPhase, PkMode, PvpRestore, Vendetta, kill_reason};
use crate::zone::systems::skills::{self, Aim};
use crate::zone::systems::{arena, combat, zones};
use crate::zone::terrain::{DEFAULT_WORLD_SEED, DungeonTheme, ZONE_SIZE, ZoneTerrain};
use crate::zone::world::{ZoneConfig, ZoneEventKind};

static SHIPPED: LazyLock<Content> = LazyLock::new(|| {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../../content/gen/content.bin"
    );
    let bytes =
        std::fs::read(path).expect("content/gen/content.bin missing; run `pnpm generate` first");
    Content::decode(&bytes).expect("valid content.bin")
});

static OPTED: LazyLock<ContentDb> = LazyLock::new(|| fixture(false));
/// The shipped content with no skill opted in.
static PLAIN: LazyLock<ContentDb> = LazyLock::new(|| {
    let mut db = SHIPPED.db.clone();
    let mut rows = db.skills.rows().to_vec();
    rows.iter_mut().for_each(|s| s.players = false);
    db.skills = Table::new(rows);
    db
});
static HALVED: LazyLock<ContentDb> = LazyLock::new(|| fixture(true));

fn fixture(halve_healing: bool) -> ContentDb {
    let mut db = SHIPPED.db.clone();
    let mut rows = db.skills.rows().to_vec();
    for s in &mut rows {
        s.players = !matches!(s.behavior, Behavior::Chain | Behavior::Beam);
    }
    db.skills = Table::new(rows);
    db.pvp.halve_healing = halve_healing;
    db
}

static EAST: LazyLock<ZoneTerrain> =
    LazyLock::new(|| ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 1, 0));

const NOW_MS: u64 = 1_800_000_000_000;
const A: usize = 0;
const B: usize = 1;

/// `n` level-25 players 2 units apart on open ground, all in Party mode without a party.
fn field(db: &'static ContentDb, n: usize) -> ZoneWorld {
    let t = &*EAST;
    let cx = ZONE_SIZE as f32;
    let (x, z) = (-50..=50)
        .flat_map(|i| (-50..=50).map(move |j| (cx + i as f32 * 8.0, j as f32 * 8.0)))
        .find(|&(x, z)| {
            let clear =
                (-2..20).all(|d| (-2..=2).all(|e| t.is_walkable(x + d as f32, z + e as f32)));
            clear
                && t.sites()
                    .iter()
                    .all(|s| rb_sim_math::len2(s.x - x, s.z - z) > 60.0 * 60.0)
        })
        .expect("open ground");
    let cfg = ZoneConfig {
        spawning: false,
        ..ZoneConfig::overworld(7)
    };
    let mut w = ZoneWorld::new(cfg, db, t.clone()).unwrap();
    w.set_clock(NOW_MS);
    for i in 0..n {
        let s = join(&mut w, x + i as f32 * 2.0, z);
        assert_eq!(s, i);
        w.set_pvp(
            s as u16,
            &PvpRestore {
                mode: PkMode::Party as u8,
                key: 100 + s as u64,
                ..PvpRestore::default()
            },
        );
    }
    w.tick();
    w
}

fn join(w: &mut ZoneWorld, x: f32, z: f32) -> usize {
    let mut uid = 1;
    let mut s = CharacterSheet::new_starter(w.db, ClassId(0), &mut Pcg32::new(3, 1), &mut uid);
    s.level = 25;
    usize::from(w.join_avatar(&s, x, z).unwrap())
}

fn ticks(w: &mut ZoneWorld, seconds: f32) {
    for _ in 0..(seconds * 20.0).round() as u32 {
        w.tick();
    }
}

fn param(w: &ZoneWorld, key: &str) -> ParamId {
    ParamId(w.db.params.find(key).expect(key) as u16)
}

/// A cast of `skill` by `a` toward player `b`, with only the parameters in `params`.
fn ctx(w: &ZoneWorld, a: usize, b: usize, skill: &str, params: &[(&str, f32)]) -> CastCtx {
    let id = SkillId(w.db.skills.find(skill).expect(skill) as u16);
    let (p, q) = (w.avatars.mv[a], w.avatars.mv[b]);
    let d = rb_sim_math::sqrt(rb_sim_math::len2(q.x - p.x, q.z - p.z));
    let aim = Aim {
        x: q.x,
        z: q.z,
        dir_x: (q.x - p.x) / d,
        dir_z: (q.z - p.z) / d,
        target: None,
    };
    let mut c = skills::free_ctx(w, a as u16, id, aim).unwrap();
    c.params = CompiledParams::new();
    for (key, v) in params {
        c.params.set(param(w, key), *v);
    }
    c
}

fn cast(w: &mut ZoneWorld, a: usize, b: usize, skill: &str, params: &[(&str, f32)]) {
    let c = ctx(w, a, b, skill, params);
    for o in 0..w.avatars.used.len() {
        let d = &mut w.avatars.build[o].derived;
        (d.dodge, d.block) = (0.0, 0.0);
    }
    behaviors::fire(w, &c, w.db.skills.get(c.skill.index()).unwrap());
}

fn list(w: &ZoneWorld, b: usize) -> Statuses {
    w.avatars.statuses[b]
}

fn heal_up(w: &mut ZoneWorld, b: usize) {
    let l = &mut w.avatars.life[b];
    l.hp = l.max_hp;
}

fn heal_all(w: &mut ZoneWorld) {
    for b in 0..w.avatars.used.len() {
        heal_up(w, b);
    }
}

/// A bleed of `per_s` unscaled damage a second.
fn bleed(w: &mut ZoneWorld, a: usize, b: usize, per_s: f32, dur: f32) -> bool {
    let id = w.keys.s.bleed;
    afflict(w, a, b, id, dur, per_s, 1)
}

fn duel(w: &mut ZoneWorld, a: usize, b: usize) {
    let (x, z) = (w.avatars.mv[a].x, w.avatars.mv[a].z);
    for (me, other) in [(a, b), (b, a)] {
        w.pvp.per[me].duel = Duel {
            with: other as u16,
            phase: DuelPhase::Fight,
            x,
            z,
            ..Duel::NONE
        };
    }
}

const ALL: [(&str, f32); 10] = [
    ("coef", 0.2),
    ("reach", 4.0),
    ("slow", 0.8),
    ("stun", 3.0),
    ("root", 3.0),
    ("vuln", 3.0),
    ("bleed", 0.5),
    ("burn", 0.5),
    ("freeze", 3.0),
    ("taunt", 3.0),
];

#[test]
fn a_skill_that_did_not_opt_in_is_damage_only() {
    let db = &SHIPPED.db;
    // Only a class with branches opts in: the others play as they did.
    for s in db.skills.rows().iter().filter(|s| s.players) {
        let branched = db.branches.rows().iter().any(|b| b.class == s.class);
        assert!(branched, "{}", s.key);
    }
    assert!(!db.pvp.halve_healing);
    let mut w = field(&PLAIN, 2);
    let at = w.avatars.mv[B];
    cast(&mut w, A, B, "twincut", &ALL);
    assert!(w.avatars.life[B].hp < w.avatars.life[B].max_hp, "the blow");
    assert!(list(&w, B).is_empty());
    // A mark, a dash and an armed trap do not see players.
    heal_up(&mut w, B);
    cast(&mut w, A, B, "huntersmark", &[("potency", 0.3)]);
    cast(&mut w, A, B, "snaretrap", &[("coef", 1.0), ("root", 2.0)]);
    cast(&mut w, A, B, "rollout", &[("coef", 1.0), ("distance", 4.0)]);
    ticks(&mut w, 2.0);
    assert!(list(&w, B).is_empty());
    assert_eq!(w.avatars.life[B].hp, w.avatars.life[B].max_hp);
    assert_eq!(w.skills.traps.len(), 1);
    assert_eq!((w.avatars.mv[B].x, w.avatars.mv[B].z), (at.x, at.z));
}

#[test]
fn an_opted_in_blow_takes_two_fifths_of_a_life_at_most() {
    let hit = |db: &'static ContentDb, coef: f32| {
        let mut w = field(db, 2);
        cast(&mut w, A, B, "twincut", &[("coef", coef), ("reach", 4.0)]);
        1.0 - w.avatars.life[B].hp / w.avatars.life[B].max_hp
    };
    assert!((hit(&OPTED, 1.0e4) - BLOW_MAX).abs() < 0.01);
    assert!(hit(&PLAIN, 1.0e4) > 0.99);
    // A payout has the same limit.
    let mut w = field(&OPTED, 2);
    assert!(payout(&mut w, A, B, 1.0e7, Element::Physical));
    let left = w.avatars.life[B].hp / w.avatars.life[B].max_hp;
    assert!((left - 1.0 + BLOW_MAX).abs() < 0.01, "{left}");
}

#[test]
fn an_opted_in_blow_leaves_capped_statuses_and_keeps_its_source() {
    let mut w = field(&OPTED, 2);
    let at = w.avatars.mv[B];
    let mut p = ALL.to_vec();
    p.extend([("knock", 9.0), ("pull", 9.0), ("slowDur", 3.0)]);
    cast(&mut w, A, B, "cleave", &p);
    let (l, k) = (list(&w, B), w.keys.s);
    assert!(l.as_slice().iter().all(|s| s.src == Some(A as u16)));
    assert_eq!(l.get(k.slow).unwrap().potency, SLOW_MAX);
    let stun = l.get(k.stun).unwrap();
    assert!(stun.left <= HOLD_MAX_S, "{}", stun.left);
    // The stun landed first, so the root of the same blow did not.
    assert!(!l.has(k.rooted));
    assert!(l.has(k.vulnerable) && l.has(k.bleed) && l.has(k.burn));
    assert!(!l.has(k.freeze) && !l.has(k.taunted));
    w.tick();
    assert!(w.avatars.mv[B].held);
    ticks(&mut w, 1.0);
    assert!(!w.avatars.mv[B].held);
    // It was never moved.
    assert_eq!((w.avatars.mv[B].x, w.avatars.mv[B].z), (at.x, at.z));
    // The build reads the slow: 30 % off the walk, no more.
    let slow = w.avatars.build[B].derived.move_speed;
    w.avatars.statuses[B].clear();
    w.avatars.dirty[B] = true;
    w.tick();
    let free = w.avatars.build[B].derived.move_speed;
    assert!((slow / free - 0.7).abs() < 1.0e-3, "{slow} of {free}");
}

#[test]
fn a_hold_gives_immunity_to_stun_and_root() {
    let mut w = field(&OPTED, 3);
    let k = w.keys.s;
    assert!(afflict(&mut w, A, B, k.rooted, 5.0, 0.0, 1));
    w.tick();
    assert!(w.avatars.mv[B].held, "a root stops the walk");
    assert!(!status::stopped(&list(&w, B), &w.keys), "not the casts");
    // Whoever asks, until 8 s after the hold was to end.
    ticks(&mut w, HOLD_MAX_S + HOLD_IMMUNE_S - 0.2);
    assert!(!list(&w, B).has(k.rooted));
    for by in [A, 2] {
        assert!(!afflict(&mut w, by, B, k.stun, 5.0, 0.0, 1));
        assert!(!afflict(&mut w, by, B, k.rooted, 5.0, 0.0, 1));
    }
    ticks(&mut w, 0.3);
    assert!(afflict(&mut w, 2, B, k.stun, 5.0, 0.0, 1));
    // Unstoppable refuses a slow and a hold.
    let un = k.unstoppable;
    status::apply_avatar(&mut w, A, un, 5.0, 0.0, 1);
    assert!(!afflict(&mut w, B, A, k.slow, 5.0, 0.3, 1));
    assert!(!afflict(&mut w, B, A, k.stun, 5.0, 0.0, 1));
}

#[test]
fn slows_do_not_add_up_and_a_chill_is_a_slow() {
    let mut w = field(&OPTED, 3);
    let k = w.keys.s;
    assert!(afflict(&mut w, A, B, k.chill, 2.0, 0.9, 1));
    assert!(!list(&w, B).has(k.chill));
    assert!(!afflict(&mut w, 2, B, k.slow, 9.0, 0.1, 1), "a weaker one");
    assert!(afflict(&mut w, 2, B, k.slow, 4.0, 0.5, 1));
    let l = list(&w, B);
    assert_eq!(l.len(), 1);
    let s = l.get(k.slow).unwrap();
    assert_eq!((s.potency, s.left, s.src), (SLOW_MAX, 4.0, Some(2)));
    // What no cap here would hold does not land.
    for key in ["taunted", "freeze", "warcry"] {
        let id = StatusId(w.db.statuses.find(key).unwrap() as u16);
        assert!(!afflict(&mut w, A, B, id, 5.0, 1.0, 1), "{key}");
    }
}

#[test]
fn eight_slots_hold_and_a_rider_never_costs_the_victim_a_buff() {
    let mut w = field(&OPTED, 2);
    let k = w.keys.s;
    // Seven buffs of its own.
    for key in [
        "rally", "haste", "thorns", "brand", "mending", "warcry", "wardrum",
    ] {
        let id = StatusId(w.db.statuses.find(key).unwrap() as u16);
        status::apply_avatar(&mut w, B, id, 9.0, 0.1, 1);
    }
    assert!(bleed(&mut w, A, B, 10.0, 20.0));
    assert!(!afflict(&mut w, A, B, k.vulnerable, 5.0, 0.0, 1), "full");
    assert!(bleed(&mut w, A, B, 12.0, 20.0), "what it holds renews");
    assert_eq!(list(&w, B).len(), STATUS_SLOTS);
    // An eighth buff takes the rider's place, though that has the most time left.
    status::apply_avatar(&mut w, B, k.sheltered, 5.0, 0.0, 1);
    let l = list(&w, B);
    assert!(l.len() == STATUS_SLOTS && l.has(k.sheltered) && !l.has(k.bleed));
}

#[test]
fn damage_over_time_is_scaled_per_source_and_apart_from_a_monsters() {
    let mut w = field(&OPTED, 3);
    let k = w.keys.s;
    let before = w.avatars.life[B].hp;
    // A monster's burn (no source) and the burns of two players keep to themselves.
    status::apply_avatar(&mut w, B, k.burn, 1.0, 1.0, 1);
    assert!(afflict(&mut w, A, B, k.burn, 1.0, 40.0, 1));
    assert!(afflict(&mut w, 2, B, k.burn, 1.0, 8.0, 1));
    assert_eq!(list(&w, B).len(), 3);
    let mut by = [0; 3];
    for _ in 0..20 {
        w.tick();
        for e in w.events.as_slice() {
            if e.kind == ZoneEventKind::Damage && e.other == B as u16 {
                assert!(e.flags & event_flags::DOT != 0);
                if e.flags & event_flags::FROM_AVATAR != 0 {
                    by[usize::from(e.actor)] += e.value;
                }
            }
        }
    }
    let resist = w.avatars.build[B].derived.resist.get(Element::Fire);
    let want = |per_s: f32| (per_s * 0.5 * OPTED.pvp.dot * (1.0 - resist)).round() as u32 * 2;
    assert_eq!((by[A], by[2]), (want(40.0), want(8.0)));
    assert!(w.avatars.life[B].hp < before);
    assert!(list(&w, B).is_empty());
}

#[test]
fn a_payout_cashes_in_only_the_casters_own() {
    let mut w = field(&OPTED, 3);
    let k = w.keys.s;
    assert!(bleed(&mut w, A, B, 20.0, 4.0) && bleed(&mut w, 2, B, 20.0, 4.0));
    cast(
        &mut w,
        A,
        B,
        "cleave",
        &[("coef", 0.1), ("reach", 4.0), ("consumeDot", 1.0)],
    );
    assert!(!holds(&w, B, k.bleed, A) && holds(&w, B, k.bleed, 2));
    let resist = w.avatars.build[B].derived.resist.get(Element::Physical);
    let want = (80.0 * OPTED.pvp.payout * (1.0 - resist)).round() as u32;
    let paid = w.events.as_slice().iter().any(|e| {
        e.kind == ZoneEventKind::Damage
            && e.value == want
            && e.actor == A as u16
            && e.flags & event_flags::DOT != 0
    });
    assert!(paid, "{want}");
}

/// Kills `b` with a bleed of `a`, with nobody else near.
fn bleed_out(w: &mut ZoneWorld, a: usize, b: usize) {
    assert!(bleed(w, a, b, 100.0, 3.0));
    w.avatars.life[b].hp = 3.0;
    ticks(w, 0.5);
    assert!(w.avatars.life[b].dead);
}

#[test]
fn a_death_by_a_status_is_its_sources_kill() {
    // Free-kill on a Peace player: unlawful, two points, and the flag.
    let mut w = field(&OPTED, 2);
    w.pvp.per[A].mode = PkMode::FreeKill;
    w.pvp.per[B].mode = PkMode::Peace;
    bleed_out(&mut w, A, B);
    assert_eq!(pvp::points(&w, A), 2);
    assert!(w.pvp.per[A].aggressor > 0.0);
    let died = |w: &ZoneWorld| {
        w.events.as_slice().iter().any(|e| {
            e.kind == ZoneEventKind::AvatarDied
                && e.other == A as u16
                && e.flags & event_flags::FROM_AVATAR != 0
        })
    };
    assert!(died(&w));

    // Hostile to each other: lawful.
    let mut w = field(&OPTED, 2);
    bleed_out(&mut w, A, B);
    assert_eq!((pvp::points(&w, A), w.pvp.per[A].aggressor), (0, 0.0));
    assert_eq!(pvp::kills(&w)[0].reason, kill_reason::HOSTILE);

    // Self-defence: the aggressor's death is lawful. C's party mode does not let it at A.
    let mut w = field(&OPTED, 3);
    w.pvp.per[A].mode = PkMode::FreeKill;
    w.pvp.per[B].mode = PkMode::Peace;
    (w.avatars.party[A], w.avatars.party[2]) = (4, 4);
    assert!(!bleed(&mut w, 2, A, 10.0, 3.0));
    let vulnerable = w.keys.s.vulnerable;
    assert!(afflict(&mut w, A, B, vulnerable, 3.0, 0.0, 1));
    assert!(w.pvp.per[A].aggressor > 0.0, "a status flags like a blow");
    bleed_out(&mut w, 2, A);
    assert_eq!(pvp::points(&w, 2), 0);
    assert_eq!(pvp::kills(&w)[0].reason, kill_reason::AGGRESSOR);

    // A vendetta: lawful, and settled.
    let mut w = field(&OPTED, 2);
    w.pvp.per[A].mode = PkMode::Peace;
    w.pvp.per[B].mode = PkMode::Peace;
    assert!(!bleed(&mut w, A, B, 10.0, 3.0), "Peace hurts nobody");
    w.pvp.per[A].vendettas[0] = Vendetta {
        target: w.pvp.per[B].key,
        until_ms: NOW_MS + 60_000,
    };
    bleed_out(&mut w, A, B);
    assert_eq!(pvp::points(&w, A), 0);
    assert_eq!(pvp::kills(&w)[0].reason, kill_reason::VENDETTA);
    assert_eq!(w.pvp.per[A].vendettas[0], Vendetta::EMPTY);
}

#[test]
fn a_duel_ends_at_one_life_by_a_status_and_takes_the_statuses_along() {
    let mut w = field(&OPTED, 2);
    for a in [A, B] {
        w.pvp.per[a].mode = PkMode::Peace;
    }
    duel(&mut w, A, B);
    let k = w.keys.s;
    assert!(afflict(&mut w, A, B, k.slow, 9.0, 0.3, 1));
    assert!(afflict(&mut w, B, A, k.vulnerable, 9.0, 0.0, 1));
    assert!(bleed(&mut w, A, B, 100.0, 9.0));
    w.avatars.life[B].hp = 5.5;
    ticks(&mut w, 0.5);
    assert!(!w.avatars.life[B].dead && w.avatars.life[B].hp >= 1.0);
    assert_eq!(w.pvp.per[A].duel.phase, DuelPhase::None);
    assert!(list(&w, A).is_empty() && list(&w, B).is_empty());
    assert_eq!((pvp::points(&w, A), w.pvp.per[A].aggressor), (0, 0.0));
    assert!(pvp::kills(&w).is_empty());
    // Out of the ring: the same.
    duel(&mut w, A, B);
    heal_up(&mut w, B);
    assert!(bleed(&mut w, A, B, 10.0, 9.0));
    w.avatars.mv[B].x += pvp::DUEL_RING + 5.0;
    w.tick();
    assert_eq!(w.pvp.per[B].duel.phase, DuelPhase::None);
    assert!(list(&w, B).is_empty());
}

#[test]
fn what_a_source_put_on_ends_with_the_gate() {
    let k = field(&OPTED, 2).keys.s;
    // Each shuts the gate in its way; the bleed deals no more, and is gone within half a second.
    type Shut = fn(&mut ZoneWorld);
    let ways: [(&str, Shut); 6] = [
        ("the source fell", |w| {
            combat::fall(w, A, crate::zone::state::NONE, 0)
        }),
        ("the target is protected", |w| w.pvp.per[B].protect = 5.0),
        ("the target joined its party", |w| {
            (w.avatars.party[A], w.avatars.party[B]) = (9, 9);
        }),
        ("the source went to Peace", |w| {
            w.pvp.per[A].mode = PkMode::Peace
        }),
        ("nobody fights here any more", |w| w.cfg.jail = true),
        ("the source is on its way to another zone", |w| {
            zones::send_to_jail(w, A);
            assert!(zones::leaving(w, A));
        }),
    ];
    for (why, shut) in ways {
        let mut w = field(&OPTED, 2);
        assert!(bleed(&mut w, A, B, 20.0, 9.0));
        assert!(afflict(&mut w, A, B, k.slow, 9.0, 0.3, 1));
        ticks(&mut w, 0.6);
        heal_up(&mut w, B);
        shut(&mut w);
        let mut dealt = 0;
        for _ in 0..10 {
            w.tick();
            dealt += w
                .events
                .as_slice()
                .iter()
                .filter(|e| e.kind == ZoneEventKind::Damage && e.other == B as u16)
                .count();
        }
        assert_eq!(dealt, 0, "{why}");
        assert!(list(&w, B).is_empty(), "{why}");
    }
}

#[test]
fn a_source_that_leaves_takes_its_statuses_so_its_slot_gets_no_credit() {
    let mut w = field(&OPTED, 3);
    assert!(bleed(&mut w, A, B, 50.0, 9.0) && bleed(&mut w, 2, B, 5.0, 9.0));
    let (x, z) = (w.avatars.mv[A].x, w.avatars.mv[A].z);
    w.leave(A as u16);
    assert!(list(&w, B).as_slice().iter().all(|s| s.src == Some(2)));
    let next = join(&mut w, x, z);
    assert_eq!(next, A, "the slot is used again");
    ticks(&mut w, 2.0);
    assert_eq!(w.pvp.per[A].idle, pvp::PEACE_IDLE_S);
    // The one that leaves sheds what it held, and its hold immunity.
    w.leave(B as u16);
    assert!(pvp::slot(&w, B as u16).is_none());
}

#[test]
fn a_dash_hits_each_player_once_and_carries_nobody() {
    let mut w = field(&OPTED, 3);
    w.avatars.party[A] = 5;
    w.avatars.party[2] = 5;
    let at = w.avatars.mv[B];
    let p = [
        ("coef", 0.5),
        ("width", 1.3),
        ("distance", 6.0),
        ("speed", 10.0),
        ("slow", 0.2),
        ("carry", 1.0),
        ("knock", 5.0),
        ("taunt", 3.0),
    ];
    cast(&mut w, A, B, "charge", &p);
    let mut hits = [0; 3];
    for _ in 0..20 {
        w.tick();
        for e in w.events.as_slice() {
            if e.kind == ZoneEventKind::Damage {
                hits[usize::from(e.other)] += 1;
            }
        }
    }
    assert_eq!(hits, [0, 1, 0], "not its party");
    assert_eq!(list(&w, B).get(w.keys.s.slow).unwrap().potency, 0.2);
    assert_eq!((w.avatars.mv[B].x, w.avatars.mv[B].z), (at.x, at.z));
    // A dash with nothing for players does nothing to them, and flags nobody.
    let mut w = field(&OPTED, 2);
    w.pvp.per[A].mode = PkMode::FreeKill;
    w.pvp.per[B].mode = PkMode::Peace;
    cast(&mut w, A, B, "charge", &[("distance", 6.0), ("taunt", 3.0)]);
    ticks(&mut w, 1.0);
    assert_eq!(w.pvp.per[A].aggressor, 0.0);
    assert!(list(&w, B).is_empty());
}

#[test]
fn a_trap_springs_on_a_player_it_may_hurt() {
    let p = [
        ("coef", 0.5),
        ("radius", 3.0),
        ("arm", 0.2),
        ("duration", 12.0),
        ("root", 2.0),
        ("snare", 1.0),
        ("mark", 0.3),
        ("markDur", 8.0),
    ];
    let mut w = field(&OPTED, 2);
    cast(&mut w, A, B, "snaretrap", &p);
    ticks(&mut w, 0.3);
    let l = list(&w, B);
    assert!(w.skills.traps.is_empty());
    assert!(l.has(w.keys.s.rooted) && holds(&w, B, w.skills.marked, A));
    // Its own layer, its party and a player in Peace walk over it.
    let mut w = field(&OPTED, 2);
    w.pvp.per[B].mode = PkMode::Peace;
    cast(&mut w, A, B, "snaretrap", &p);
    ticks(&mut w, 1.0);
    assert_eq!(w.skills.traps.len(), 1);
    assert!(list(&w, B).is_empty());
}

#[test]
fn a_mark_takes_the_player_at_the_aim_and_moves_with_the_next_cast() {
    let mut w = field(&OPTED, 3);
    let p = [("potency", 0.3), ("duration", 8.0), ("markJump", 10.0)];
    let marked = w.skills.marked;
    cast(&mut w, A, B, "huntersmark", &p);
    assert!(holds(&w, B, marked, A) && !list(&w, 2).has(marked));
    cast(&mut w, A, 2, "huntersmark", &p);
    assert!(!list(&w, B).has(marked) && holds(&w, 2, marked, A));
    // With a radius, all it may hurt within it.
    cast(
        &mut w,
        A,
        B,
        "huntersmark",
        &[("radius", 4.0), ("potency", 0.2)],
    );
    assert!(holds(&w, B, marked, A) && holds(&w, 2, marked, A));
    assert!(!list(&w, A).has(marked));
}

#[test]
fn a_slowing_patch_slows_players() {
    let mut w = field(&OPTED, 2);
    let p = [
        ("trail", 1.5),
        ("trailDur", 3.0),
        ("trailSlow", 0.5),
        ("distance", 4.0),
    ];
    cast(&mut w, A, B, "turnpage", &p);
    ticks(&mut w, 0.5);
    let l = list(&w, B);
    assert_eq!(l.get(w.keys.s.slow).unwrap().potency, SLOW_MAX);
    assert_eq!(w.avatars.life[B].hp, w.avatars.life[B].max_hp);
}

#[test]
fn healing_is_halved_only_in_a_player_fight_and_only_with_the_switch() {
    for (db, fight, share) in [
        (&*OPTED, true, 1.0),
        (&*HALVED, false, 1.0),
        (&*HALVED, true, 0.5),
    ] {
        let mut w = field(db, 2);
        if fight {
            pvp::acted(&mut w, A, B);
        }
        w.avatars.life[B].hp = 10.0;
        let full = 20.0 * w.avatars.build[B].derived.healing;
        combat::heal_avatar(&mut w, B, 20.0, false);
        assert_eq!(w.avatars.life[B].hp, 10.0 + full * share);
    }
}

#[test]
fn an_arena_match_can_be_won_by_a_status() {
    let t = ZoneTerrain::generate_dungeon(0x4152_454E, DungeonTheme::from_u8(0));
    let mut w = ZoneWorld::new(ZoneConfig::arena(7, 2), &OPTED, t).unwrap();
    for team in 0..2 {
        let a = join(&mut w, 0.0, 0.0);
        w.set_arena_team(a as u16, team);
    }
    w.tick();
    assert!(!bleed(&mut w, A, B, 10.0, 3.0), "not in the countdown");
    ticks(&mut w, 5.2);
    assert!(arena::opponents(&w, A, B));
    bleed_out(&mut w, A, B);
    assert_eq!(pvp::points(&w, A), 0);
    w.tick();
    assert_eq!(w.arena_result().unwrap().winner, Some(0));
}

#[test]
fn riders_do_not_allocate() {
    let mut w = field(&OPTED, 6);
    ticks(&mut w, 1.0);
    let casts: Vec<CastCtx> = [
        ("cleave", &ALL[..]),
        ("charge", &[("coef", 0.2), ("slow", 0.3), ("distance", 8.0)]),
        ("huntersmark", &[("radius", 9.0), ("potency", 0.2)]),
        ("snaretrap", &[("coef", 0.2), ("root", 1.0), ("arm", 0.1)]),
    ]
    .iter()
    .map(|(s, p)| ctx(&w, A, B, s, p))
    .collect();
    let home = w.avatars.mv[A];
    let info = allocation_counter::measure(|| {
        for i in 0..200 {
            w.avatars.mv[A] = home;
            heal_all(&mut w);
            let c = &casts[i % casts.len()];
            behaviors::fire(&mut w, c, OPTED.skills.get(c.skill.index()).unwrap());
            w.tick();
        }
        w.leave(B as u16);
    });
    assert_eq!(info.count_total, 0);
    assert!((2..6).any(|b| !list(&w, b).is_empty()));
}
