//! Kills, flags and the heal gate (§15.3, §15.5, §15.6): the paths that need a hit or a kill,
//! which the public API cannot make without a skill fight.

use std::sync::LazyLock;

use rb_sim_content::common::Element;
use rb_sim_content::ids::ClassId;
use rb_sim_content::{Content, ContentDb};
use rb_sim_rng::Pcg32;

use super::*;
use crate::rpg::build::CharacterSheet;
use crate::zone::systems::quests::QuestLog;
use crate::zone::terrain::{DEFAULT_WORLD_SEED, ZONE_SIZE, ZoneTerrain};
use crate::zone::world::ZoneConfig;

static CONTENT: LazyLock<Content> = LazyLock::new(|| {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../../content/gen/content.bin"
    );
    let bytes =
        std::fs::read(path).expect("content/gen/content.bin missing; run `pnpm generate` first");
    Content::decode(&bytes).expect("valid content.bin")
});

static OW_1_0: LazyLock<ZoneTerrain> =
    LazyLock::new(|| ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 1, 0));

const NOW_MS: u64 = 1_800_000_000_000;

fn db() -> &'static ContentDb {
    &CONTENT.db
}

fn sheet(level: u8) -> CharacterSheet {
    let mut rng = Pcg32::new(3, 1);
    let mut uid = 1;
    let mut s = CharacterSheet::new_starter(db(), ClassId(0), &mut rng, &mut uid);
    s.level = level;
    s
}

/// `n` level-25 avatars on open ground of ow:1:0, keyed `100 + slot`, all in Peace.
fn arena(n: usize) -> (ZoneWorld, Vec<usize>) {
    let t = &*OW_1_0;
    let cx = ZONE_SIZE as f32;
    let mut at = None;
    'find: for i in -50..=50 {
        for j in -50..=50 {
            let (x, z) = (cx + i as f32 * 8.0, j as f32 * 8.0);
            let clear = (0..n as i32 * 2 + 2).all(|d| t.is_walkable(x + d as f32, z));
            let far = t
                .sites()
                .iter()
                .all(|s| len2(s.x - x, s.z - z) > 60.0 * 60.0);
            if clear && far {
                at = Some((x, z));
                break 'find;
            }
        }
    }
    let (x, z) = at.expect("open ground");
    let mut w = ZoneWorld::new(
        ZoneConfig {
            spawning: false,
            ..ZoneConfig::overworld(7)
        },
        db(),
        t.clone(),
    )
    .unwrap();
    w.set_clock(NOW_MS);
    let slots: Vec<usize> = (0..n)
        .map(|i| {
            let s = w.join_avatar(&sheet(25), x + i as f32 * 2.0, z).unwrap();
            w.set_pvp(
                s,
                &PvpRestore {
                    key: 100 + u64::from(s),
                    ..PvpRestore::default()
                },
            );
            s as usize
        })
        .collect();
    w.tick();
    for &s in &slots {
        assert_eq!(policy(&w, s), PvpPolicy::Normal);
    }
    (w, slots)
}

fn mode(w: &mut ZoneWorld, a: usize, m: PkMode) {
    w.pvp.per[a].mode = m;
}

fn set_points(w: &mut ZoneWorld, a: usize, p: i16) {
    w.set_quests(
        a as u16,
        &QuestLog {
            pk_points: p,
            ..QuestLog::default()
        },
    );
}

/// Hits until one lands (a dodge is a roll).
fn land_hit(w: &mut ZoneWorld, a: usize, b: usize, base: f32) {
    let before = w.avatars.life[b].hp;
    for _ in 0..50 {
        hit_avatar(w, a, b, base, Element::Physical, &[], 1.0, 0.0);
        if w.avatars.life[b].hp < before {
            return;
        }
    }
    panic!("no hit landed");
}

#[test]
fn killing_a_non_hostile_is_unlawful_and_massacre_counts_double() {
    let (mut w, s) = arena(4);
    let (a, b, c, d) = (s[0], s[1], s[2], s[3]);
    // FreeKill on a Peace player: +2.
    mode(&mut w, a, PkMode::FreeKill);
    on_kill(&mut w, a, b);
    assert_eq!(points(&w, a), 2);
    let k = w.pvp.kills[0];
    assert!(!k.lawful);
    assert_eq!((k.reason, k.points), (kill_reason::UNLAWFUL, 2));
    // FreeKill on a Party player that could not touch it (same party): +1.
    w.avatars.party[a] = 0;
    mode(&mut w, c, PkMode::Party);
    w.avatars.party[c] = 3;
    w.avatars.party[d] = 3;
    mode(&mut w, d, PkMode::FreeKill);
    on_kill(&mut w, d, c);
    assert_eq!(points(&w, d), 1);
    // Two strangers in Party mode are hostile to each other: lawful, no points.
    let (mut w, s) = arena(2);
    mode(&mut w, s[0], PkMode::Party);
    mode(&mut w, s[1], PkMode::Party);
    on_kill(&mut w, s[0], s[1]);
    assert_eq!(points(&w, s[0]), 0);
    assert_eq!(w.pvp.kills[0].reason, kill_reason::HOSTILE);
}

#[test]
fn an_unlawful_hit_flags_the_attacker_for_self_defence() {
    let (mut w, s) = arena(3);
    let (a, b, c) = (s[0], s[1], s[2]);
    mode(&mut w, a, PkMode::FreeKill);
    // C is in A's party: its mode does not let it touch A.
    w.avatars.party[a] = 5;
    w.avatars.party[c] = 5;
    mode(&mut w, c, PkMode::Party);
    assert!(!can_damage(&w, c, a));
    land_hit(&mut w, a, b, 5.0);
    assert_eq!(w.pvp.per[a].aggressor, AGGRESSOR_S);
    assert!(engaged(&w, a));
    // Anyone not in Peace may now hit the aggressor, and killing it is lawful.
    assert!(can_damage(&w, c, a));
    assert!(!can_damage(&w, b, a), "Peace never hits");
    on_kill(&mut w, c, a);
    assert_eq!(points(&w, c), 0);
    assert_eq!(w.pvp.kills[0].reason, kill_reason::AGGRESSOR);
}

#[test]
fn a_vendetta_kill_is_lawful_and_ends_the_vendetta() {
    let (mut w, s) = arena(2);
    let (a, b) = (s[0], s[1]);
    w.pvp.per[a].vendettas[0] = Vendetta {
        target: w.pvp.per[b].key,
        until_ms: NOW_MS + VENDETTA_MS,
    };
    assert!(can_damage(&w, a, b));
    on_kill(&mut w, a, b);
    assert_eq!(points(&w, a), 0);
    assert_eq!(w.pvp.kills[0].reason, kill_reason::VENDETTA);
    assert_eq!(w.pvp.per[a].vendettas[0], Vendetta::EMPTY);
    assert!(
        w.events
            .as_slice()
            .iter()
            .any(|e| e.kind == ZoneEventKind::Vendetta && e.value == vendetta_code::DONE)
    );
    assert!(!can_damage(&w, a, b));
}

#[test]
fn a_red_name_loses_xp_when_it_dies() {
    let (mut w, s) = arena(2);
    let (a, b) = (s[0], s[1]);
    mode(&mut w, a, PkMode::Party);
    mode(&mut w, b, PkMode::Party);
    set_points(&mut w, b, 5);
    let level = w.avatars.sheet[b].level;
    w.avatars.progress[b].xp = xp_to_next(level) / 2;
    let before = w.avatars.progress[b].xp;
    on_kill(&mut w, a, b);
    let lost = before - w.avatars.progress[b].xp;
    assert_eq!(lost, (u64::from(xp_to_next(level)) * 5 / 100) as u32);
    // A clean name loses nothing.
    w.avatars.progress[a].xp = 100;
    on_kill(&mut w, b, a);
    assert_eq!(w.avatars.progress[a].xp, 100);
}

#[test]
fn a_guard_kill_at_dark_red_sends_to_jail() {
    let (mut w, s) = arena(2);
    set_points(&mut w, s[0], 4);
    on_guard_kill(&mut w, s[0]);
    assert!(!w.pvp.per[s[0]].jail);
    set_points(&mut w, s[1], DARK_RED);
    on_guard_kill(&mut w, s[1]);
    assert!(w.pvp.per[s[1]].jail);
}

#[test]
fn a_duel_stops_at_one_hp_without_a_death() {
    let (mut w, s) = arena(2);
    let (a, b) = (s[0], s[1]);
    for (x, y) in [(a, b), (b, a)] {
        w.pvp.per[x].duel = Duel {
            with: y as u16,
            phase: DuelPhase::Fight,
            ..Duel::NONE
        };
    }
    for _ in 0..200 {
        hit_avatar(&mut w, a, b, 1.0e6, Element::Physical, &[], 1.0, 0.0);
        if w.pvp.per[b].duel.phase == DuelPhase::None {
            break;
        }
    }
    assert!(!w.avatars.life[b].dead);
    assert_eq!(w.avatars.life[b].hp, 1.0);
    assert_eq!(w.pvp.per[a].duel.phase, DuelPhase::None);
    assert_eq!(points(&w, a), 0);
    assert_eq!(w.pvp.per[a].aggressor, 0.0);
}

/// Life is fractional (regeneration, percent heals): a duel must still end, and never at less than 1 hp.
#[test]
fn a_duel_ends_on_fractional_life() {
    for start in [1.2_f32, 1.5, 2.999, 17.25, 400.5] {
        let (mut w, s) = arena(2);
        let (a, b) = (s[0], s[1]);
        for (x, y) in [(a, b), (b, a)] {
            w.pvp.per[x].duel = Duel {
                with: y as u16,
                phase: DuelPhase::Fight,
                ..Duel::NONE
            };
        }
        w.avatars.life[b].hp = start;
        w.avatars.life[b].barrier = 0.0;
        // Blows of 1 and 2 points chip the life down in whole numbers, so it passes through
        // fractions below 2 that `hp <= 1` alone never reaches.
        for n in 0..2000 {
            hit_avatar(
                &mut w,
                a,
                b,
                if n % 2 == 0 { 1.0 } else { 3.0 },
                Element::Physical,
                &[],
                1.0,
                0.0,
            );
            if w.pvp.per[b].duel.phase == DuelPhase::None {
                break;
            }
        }
        let hp = w.avatars.life[b].hp;
        assert_eq!(
            w.pvp.per[a].duel.phase,
            DuelPhase::None,
            "start {start}: the duel went on at {hp} hp"
        );
        assert_eq!(w.pvp.per[b].duel.phase, DuelPhase::None);
        assert!(!w.avatars.life[b].dead, "start {start}");
        assert!(hp >= 1.0, "start {start}: {hp} hp");
    }
}

#[test]
fn taking_damage_breaks_the_peace_channel() {
    let (mut w, s) = arena(1);
    let a = s[0];
    w.pvp.per[a].pending = Some(PkMode::Guild);
    w.pvp.per[a].channel = CHANNEL_S;
    hurt(&mut w, a);
    assert_eq!(w.pvp.per[a].pending, None);
    assert!(
        w.events
            .as_slice()
            .iter()
            .any(|e| e.kind == ZoneEventKind::PkMode && e.flags == 2)
    );
}

#[test]
fn a_gear_swap_heals_nothing_in_a_player_fight() {
    for engaged_now in [false, true] {
        let (mut w, s) = arena(1);
        let a = s[0];
        combat::recompile(&mut w, a, true);
        let full = w.avatars.life[a].max_hp;
        assert!(full > 20.0);
        // As if the old gear gave half the life: the swap raises the max.
        w.avatars.life[a].max_hp = full / 2.0;
        w.avatars.life[a].hp = 10.0;
        if engaged_now {
            w.pvp.per[a].aggressor = AGGRESSOR_S;
        }
        combat::recompile(&mut w, a, true);
        let hp = w.avatars.life[a].hp;
        if engaged_now {
            assert_eq!(hp, 10.0);
        } else {
            assert_eq!(hp, 10.0 + full / 2.0);
        }
    }
}
