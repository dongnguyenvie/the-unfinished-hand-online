//! The Strider's Needle branch (`docs/specs/mmo.md` §15.16, issue #403) on the shipped content:
//! openings are read by Shadow Fang, Twin Cut and Thread Through, a Needle gets Breath back for
//! each one it takes, Smoke Pouch and Grapple make them, and Weak Spot crits only in one. Every
//! fork of the branch's rows is played once.

use super::footwork_tests::{dummy, rival, shown, stun, swing, turn};
use super::skill_rule_tests::{AT, Hero, close, near, skill_id};
use super::strider_tests::ready;
use super::warden_tests::{POST, hurt, life, with_key};
use crate::zone::state::MonsterRef;
use crate::zone::systems::skills::{self, CastRequest};
use crate::zone::world::{ZoneCommand, ZoneCommandKind, ZoneEventKind};

/// Puts `key` in bar slot `slot` (a slot other than the one the hero was built with) and takes
/// its cooldown off.
fn put(h: &mut Hero, slot: u8, key: &str) {
    let i = h.i();
    let mut sheet = h.w.avatars.sheet[i];
    sheet.bar[usize::from(slot)] = Some(skill_id(key));
    h.w.set_sheet(h.slot(), &sheet);
    h.w.skills.avatars[i].cooldowns = Default::default();
    h.w.avatars.act[i].cast = None;
}

/// Casts bar slot `slot` at foe `m`, runs that tick, and whether the cast went off.
fn cast_foe(h: &mut Hero, slot: u8, m: MonsterRef) -> bool {
    let me = h.slot();
    let skill = h.w.avatars.sheet[h.i()].bar[usize::from(slot)].unwrap();
    h.w.apply(&[ZoneCommand {
        avatar: me,
        kind: ZoneCommandKind::Cast(CastRequest {
            slot,
            target: Some(m),
            point: None,
        }),
    }]);
    h.w.tick();
    h.w.events().iter().any(|e| {
        e.kind == ZoneEventKind::SkillCast && e.actor == me && e.value == u32::from(skill.0)
    })
}

/// Puts foe `m` at `dx, dz` from the start point and nothing more.
fn place(h: &mut Hero, m: MonsterRef, dx: f32, dz: f32) {
    let i = usize::from(m.slot);
    (h.w.monsters.pos[i].x, h.w.monsters.pos[i].z) = (AT.0 + dx, AT.1 + dz);
}

/// Moves the hero to `dx, dz` from the start point.
fn teleport(h: &mut Hero, dx: f32, dz: f32) {
    let i = h.i();
    (h.w.avatars.mv[i].x, h.w.avatars.mv[i].z) = (AT.0 + dx, AT.1 + dz);
}

/// Whether the hero has an opening on `m` now.
fn open_to_hero(h: &Hero, m: MonsterRef) -> bool {
    shown(h, h.slot(), m)
}

/// Damage events of the hero's blows on `m` over the last ticks, as their count.
fn hits_on(h: &Hero, m: MonsterRef) -> usize {
    h.w.events()
        .iter()
        .filter(|e| {
            e.kind == ZoneEventKind::Damage
                && e.other == m.slot
                && e.flags & crate::zone::world::event_flags::TO_MONSTER != 0
                && e.flags & crate::zone::world::event_flags::DOT == 0
        })
        .count()
}

/// Casts bar slot 1 aimed at `aim` with Breath topped up, and counts the blows each of `foes`
/// takes from it over two seconds.
fn cuts(h: &mut Hero, aim: MonsterRef, foes: &[MonsterRef]) -> Vec<usize> {
    ready(h, "shadowfang");
    h.set(100.0);
    let (x, z) = h.foe_at(aim);
    let me = h.slot();
    h.w.apply(&[ZoneCommand {
        avatar: me,
        kind: ZoneCommandKind::Cast(CastRequest {
            slot: 1,
            target: Some(aim),
            point: Some((x, z)),
        }),
    }]);
    let mut got = vec![0; foes.len()];
    for _ in 0..40 {
        h.at_full_life();
        h.w.tick();
        for (n, &m) in got.iter_mut().zip(foes) {
            *n += hits_on(h, m);
        }
    }
    got
}

/// The damage the hero deals to `m` with `cast`: its life, put back to [POST] first and read after
/// the cast has run out.
fn dealt(h: &mut Hero, m: MonsterRef, cast: impl Fn(&mut Hero) -> bool) -> f32 {
    h.set(100.0);
    // A heavy weapon, so that the shares do not drown in whole damage numbers.
    let i = h.i();
    let weapon = &mut h.w.avatars.build[i].derived.weapon;
    (weapon.min, weapon.max) = (10_000.0, 10_000.0);
    h.w.monsters.life[usize::from(m.slot)].hp = POST;
    assert!(cast(h), "cast");
    h.run(1.2);
    POST - life(h, m)
}

/// Runs until foe `m` has struck its blow and that blow is over.
fn blow_over(h: &mut Hero, m: MonsterRef) {
    let i = usize::from(m.slot);
    h.w.monsters.ai[i].cd = 0.0;
    let mut swinging = false;
    for _ in 0..80 {
        h.at_full_life();
        h.w.tick();
        let now = h.w.monsters.ai[i].action;
        if swinging && !now {
            break;
        }
        swinging |= now;
    }
    assert!(swinging, "the foe swung");
    h.w.monsters.ai[i].cd = 1.0e9;
}

// ---------------------------------------------------------------------------------------------
// The openings themselves

#[test]
fn shadow_fang_lands_every_cut_on_an_open_foe_and_spreads_them_otherwise() {
    let mut h = Hero::new("shadowfang");
    let foes = [
        dummy(&mut h, 1.4, 0.0),
        dummy(&mut h, 1.4, 0.8),
        dummy(&mut h, 1.4, -0.8),
    ];
    assert_eq!(cuts(&mut h, foes[0], &foes), [1, 1, 1], "none open: spread");
    stun(&mut h, foes[2], 5.0);
    assert_eq!(
        cuts(&mut h, foes[0], &foes),
        [0, 0, 3],
        "the open one takes all"
    );
}

#[test]
fn an_opening_returns_twenty_breath_to_a_needle() {
    let after = |open: bool| {
        let mut h = Hero::new("shadowfang");
        let m = dummy(&mut h, 1.4, 0.0);
        if open {
            stun(&mut h, m, 5.0);
        }
        h.set(60.0);
        assert!(h.cast_at(1, 1.4, 0.0), "cast");
        h.run(1.0);
        h.res()
    };
    let (plain, opened) = (after(false), after(true));
    assert!(close(opened - plain, 20.0), "{plain} {opened}");
}

#[test]
fn an_opening_turns_flurry_into_three_cuts_on_the_open_foe_and_three_on_the_nearest_other() {
    let mut h = Hero::with("shadowfang", &["shadowfang:a"]);
    let a = dummy(&mut h, 1.4, 0.0);
    let b = dummy(&mut h, 1.4, 0.8);
    let free = cuts(&mut h, a, &[a, b]);
    assert_eq!(free, [6, 0], "six cuts into the one foe aimed at");
    stun(&mut h, a, 5.0);
    assert_eq!(cuts(&mut h, a, &[a, b]), [3, 3], "three and three");
}

#[test]
fn deep_stitch_hits_an_opening_for_four_point_two_and_anything_else_for_one_point_two() {
    let mut h = Hero::with("shadowfang", &["shadowfang:b"]);
    let i = h.i();
    h.w.avatars.build[i].derived.crit_chance = -1.0;
    let m = dummy(&mut h, 1.4, 0.0);
    let plain = dealt(&mut h, m, |h| h.cast_at(1, 1.4, 0.0));
    stun(&mut h, m, 5.0);
    let open = dealt(&mut h, m, |h| h.cast_at(1, 1.4, 0.0));
    assert!(plain > 0.0 && open > 0.0, "{plain} {open}");
    let ratio = open / plain;
    assert!((ratio - 4.2 / 1.2).abs() < 0.01, "{ratio}");
}

#[test]
fn needle_patience_keeps_a_blow_s_opening_open_past_one_point_three_seconds() {
    let open_after = |key: &str| {
        let mut h = Hero::with("shadowfang", &[key]);
        let a = h.slot();
        let m = dummy(&mut h, 1.2, 0.0);
        blow_over(&mut h, m);
        h.run(1.4);
        shown(&h, a, m)
    };
    assert!(!open_after("shadowfang:a"), "1.3 s without it");
    assert!(open_after("needle_patience"), "1.5 s with it");
}

#[test]
fn needle_seam_makes_twin_cut_hit_an_open_foe_for_a_tenth_more() {
    let mut h = Hero::with("twincut", &["needle_seam"]);
    let i = h.i();
    h.w.avatars.build[i].derived.crit_chance = -1.0;
    let m = dummy(&mut h, 1.4, 0.0);
    let plain = dealt(&mut h, m, |h| h.cast_at(1, 1.4, 0.0));
    stun(&mut h, m, 5.0);
    let open = dealt(&mut h, m, |h| h.cast_at(1, 1.4, 0.0));
    assert!(plain > 0.0, "{plain}");
    let ratio = open / plain;
    assert!((ratio - 1.1).abs() < 0.01, "{ratio}");
}

#[test]
fn weak_spot_crits_every_blow_on_an_opening_and_none_otherwise() {
    let mut h = Hero::new("twincut");
    with_key(&mut h, "nightwalker");
    let a = h.slot();
    let m = dummy(&mut h, 1.4, 0.0);
    let plain = swing(&mut h, a, 1, m);
    assert!(!plain.is_empty() && plain.iter().all(|&c| !c), "{plain:?}");
    stun(&mut h, m, 5.0);
    let open = swing(&mut h, a, 1, m);
    assert!(!open.is_empty() && open.iter().all(|&c| c), "{open:?}");
}

// ---------------------------------------------------------------------------------------------
// The forks

#[test]
fn a_veil_of_thick_cloud_holds_foes_open_for_three_seconds_and_leaves_you_touchable() {
    let mut h = Hero::with("smokepouch", &["smokepouch:a"]);
    let i = h.i();
    let m = dummy(&mut h, 1.0, 0.0);
    h.set(0.0);
    assert!(h.cast());
    assert!(
        h.w.avatars.life[i].invuln <= 0.0,
        "not untouchable as it drops"
    );
    h.run(2.0);
    assert!(open_to_hero(&h, m), "held open past the stun");

    let mut plain = Hero::new("smokepouch");
    let p = dummy(&mut plain, 1.0, 0.0);
    assert!(plain.cast());
    plain.run(2.0);
    assert!(!open_to_hero(&plain, p), "the stun alone is over");
}

#[test]
fn false_seam_gives_no_breath_and_the_next_strike_is_an_opening() {
    let strike = |smoke: bool| {
        let mut h = Hero::with("smokepouch", &["smokepouch:b"]);
        put(&mut h, 2, "shadowfang");
        let m = dummy(&mut h, 5.0, 0.0);
        h.set(50.0);
        if smoke {
            assert!(h.cast());
            assert!(h.res() < 51.0, "no Breath back: {}", h.res());
        }
        place(&mut h, m, 1.4, 0.0);
        h.run(0.2);
        let before = h.res();
        assert!(cast_foe(&mut h, 2, m), "strike");
        h.run(1.0);
        h.res() - before
    };
    let (plain, seam) = (strike(false), strike(true));
    assert!(close(seam - plain, 20.0), "{plain} {seam}");
}

#[test]
fn backstep_hook_readies_hook_for_an_opening_within_a_second_and_a_half_of_landing() {
    let mut h = Hero::with("grapple", &["grapple:a"]);
    put(&mut h, 2, "shadowfang");
    let m = dummy(&mut h, 6.0, 0.0);
    assert!(cast_foe(&mut h, 1, m), "hook");
    h.run(0.6);
    assert!(h.w.cooldown_left(h.slot(), skill_id("grapple")) > 5.0);
    teleport(&mut h, 5.0, 0.0);
    stun(&mut h, m, 2.0);
    h.set(60.0);
    assert!(cast_foe(&mut h, 2, m), "strike on the opening");
    h.run(0.4);
    assert!(
        h.w.cooldown_left(h.slot(), skill_id("grapple")) < 0.15,
        "ready at once"
    );
}

#[test]
fn taut_line_pulls_you_back_to_where_you_jumped_from_after_an_opening() {
    let mut h = Hero::with("grapple", &["grapple:b"]);
    put(&mut h, 2, "shadowfang");
    let m = dummy(&mut h, 6.0, 0.0);
    assert!(cast_foe(&mut h, 1, m), "hook");
    h.run(0.6);
    teleport(&mut h, 5.0, 0.0);
    stun(&mut h, m, 2.0);
    h.set(60.0);
    assert!(cast_foe(&mut h, 2, m), "strike on the opening");
    h.run(0.8);
    assert!(near(h.at(), AT, 1.0), "pulled back: {:?}", h.at());
}

#[test]
fn long_needle_dashes_past_three_foes_and_opens_those_on_the_way() {
    let mut h = Hero::with("thread_through", &["thread_through:a"]);
    let target = dummy(&mut h, 1.6, 0.0);
    let on_way = [
        dummy(&mut h, 3.0, 1.0),
        dummy(&mut h, 4.2, -1.0),
        dummy(&mut h, 5.2, 1.0),
    ];
    assert!(cast_foe(&mut h, 1, target), "dash");
    h.run(0.6);
    assert!(
        h.at().0 > AT.0 + 6.5,
        "seven paces past the target: {:?}",
        h.at()
    );
    let struck = std::iter::once(target)
        .chain(on_way)
        .filter(|&m| hurt(&h, m))
        .count();
    assert_eq!(struck, 3, "up to three foes");
}

#[test]
fn double_thread_is_ready_at_once_after_a_missed_swing_and_three_seconds_longer_otherwise() {
    // No swing on the way: the cooldown grows by three seconds (eight in all).
    let mut h = Hero::with("thread_through", &["thread_through:b"]);
    let m = dummy(&mut h, 1.4, 0.0);
    assert!(cast_foe(&mut h, 1, m));
    h.run(0.5);
    let longer = h.w.cooldown_left(h.slot(), skill_id("thread_through"));
    assert!(longer > 10.0 && longer < 11.5, "{longer}");

    // A swing on the way misses: ready at once.
    let mut h = Hero::with("thread_through", &["thread_through:b"]);
    let m = dummy(&mut h, 1.4, 0.0);
    let i = usize::from(m.slot);
    h.w.monsters.info[i].atk = 30.0;
    h.w.monsters.ai[i].cd = 0.0;
    for _ in 0..40 {
        h.at_full_life();
        h.w.tick();
        if h.w.monsters.ai[i].action {
            break;
        }
    }
    assert!(h.w.monsters.ai[i].action, "the foe swings");
    h.w.monsters.ai[i].cd = 1.0e9;
    assert!(cast_foe(&mut h, 1, m));
    assert!(h.w.monsters.ai[i].struck, "its swing was on the way");
    assert!(
        h.w.cooldown_left(h.slot(), skill_id("thread_through")) == 0.0,
        "ready at once"
    );
    h.run(0.6);
    assert!(open_to_hero(&h, m), "and it is open");
}

// ---------------------------------------------------------------------------------------------
// The way in and the rest

#[test]
fn thread_through_slip_opens_a_foe_whose_swing_misses_on_the_way() {
    let mut h = Hero::new("thread_through");
    let a = h.slot();
    let m = dummy(&mut h, 1.4, 0.0);
    let i = usize::from(m.slot);
    h.w.monsters.info[i].atk = 30.0;
    h.w.monsters.ai[i].cd = 0.0;
    for _ in 0..40 {
        h.at_full_life();
        h.w.tick();
        if h.w.monsters.ai[i].action {
            break;
        }
    }
    assert!(h.w.monsters.ai[i].action && !h.w.monsters.ai[i].struck);
    h.w.monsters.ai[i].cd = 1.0e9;
    h.at_full_life();
    let hp = h.hp();
    assert!(cast_foe(&mut h, 1, m));
    assert!(close(h.hp(), hp), "the swing missed");
    assert!(h.w.monsters.ai[i].struck);
    h.run(0.6);
    turn(&mut h, m, false);
    assert!(shown(&h, a, m));
}

#[test]
fn grapple_lands_on_the_far_side_of_its_foe_and_never_hooks_past_its_range() {
    let mut h = Hero::new("grapple");
    let m = dummy(&mut h, 6.0, 0.0);
    assert!(cast_foe(&mut h, 1, m));
    h.run(0.6);
    let (x, _) = h.foe_at(m);
    assert!(h.at().0 > x + 1.0, "landed past it: {:?}", h.at());

    // The reach is the grapple's range (8 paces); its `distance` does not reach a foe further off.
    let mut far = Hero::new("grapple");
    let f = dummy(&mut far, 9.0, 0.0);
    assert!(!cast_foe(&mut far, 1, f), "out of range");
}

#[test]
fn smoke_pouch_deals_nothing_and_uses_up_no_opening() {
    let mut h = Hero::new("smokepouch");
    let a = h.slot();
    let m = dummy(&mut h, 1.0, 0.0);
    // Open already, as a foe is after its own blow, and longer than the smoke's stun.
    stun(&mut h, m, 6.0);
    assert!(shown(&h, a, m));
    assert!(h.cast());
    h.run(0.4);
    assert!(shown(&h, a, m), "the opening is still there to strike");
}

#[test]
fn the_three_cuts_on_an_open_player_are_one_blow_under_its_cap() {
    let mut h = Hero::new("shadowfang");
    let b = rival(&mut h, 1.2);
    let i = h.i();
    let weapon = &mut h.w.avatars.build[i].derived.weapon;
    (weapon.min, weapon.max) = (10_000.0, 10_000.0);
    skills::want_evade(&mut h.w, usize::from(b), 0.0, 1.0);
    h.run(0.5);
    // Back beside the hero after its roll; the opening stays.
    let (x, z) = (AT.0 + 1.2, AT.1);
    let mv = &mut h.w.avatars.mv[usize::from(b)];
    (mv.x, mv.z) = (x, z);
    let me = h.slot();
    let full = h.w.avatars.life[usize::from(b)].max_hp;
    h.set(100.0);
    h.w.apply(&[ZoneCommand {
        avatar: me,
        kind: ZoneCommandKind::Cast(CastRequest {
            slot: 1,
            target: None,
            point: Some((x, z)),
        }),
    }]);
    let mut cuts = 0;
    for _ in 0..16 {
        h.w.tick();
        cuts +=
            h.w.events()
                .iter()
                .filter(|e| {
                    e.kind == ZoneEventKind::Damage
                        && e.other == b
                        && e.flags & crate::zone::world::event_flags::TO_MONSTER == 0
                })
                .count();
    }
    let left = h.w.avatars.life[usize::from(b)].hp;
    assert_eq!(cuts, 3, "all three on the open one");
    assert!(left >= full * 0.59, "two fifths at most: {left} of {full}");
}
