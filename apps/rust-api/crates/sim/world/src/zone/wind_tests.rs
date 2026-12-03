//! The Strider's Wind-Bow branch (`docs/specs/mmo.md` §15.16, issue #403) on the shipped content: Breath
//! from the paces run on foot and none from anything else, Quick Shot cast at 85 % run speed without
//! Breath, Folded Arrow that comes back to where the hero stands, Run the Wind with its two forks, and
//! the branch's Precision and passives. Every fork of the branch's rows is played once.

use rb_sim_content::ids::ParamId;

use super::footwork_tests::{dummy, jog};
use super::skill_rule_tests::{AT, Hero, close, db, skill_id, status_id};
use super::warden_tests::{POST, life, with_key};
use crate::zone::state::MonsterRef;
use crate::zone::systems::movement::InputFrame;
use crate::zone::systems::{skills, status};
use crate::zone::world::{ZoneCommand, ZoneCommandKind, ZoneEventKind};

/// The hero's bow and heavy blows: its weapon is 10 000 and it never crits by chance, so that a
/// blow's share of its damage is a whole number.
fn heavy(h: &mut Hero) {
    let i = h.i();
    let derived = &mut h.w.avatars.build[i].derived;
    (derived.weapon.min, derived.weapon.max) = (10_000.0, 10_000.0);
    derived.crit_chance = 0.0;
}

/// Holds the stick at `x` (east +, west -).
fn walk(h: &mut Hero, x: f32) {
    let avatar = h.slot();
    h.w.apply(&[ZoneCommand {
        avatar,
        kind: ZoneCommandKind::Input(InputFrame {
            move_x: x,
            move_z: 0.0,
            flags: 0,
        }),
    }]);
}

/// Walks east for `seconds`, and the metres it covered.
fn walked(h: &mut Hero, seconds: f32) -> f32 {
    let from = h.at().0;
    walk(h, 1.0);
    h.run(seconds);
    walk(h, 0.0);
    (h.at().0 - from).abs()
}

/// Runs back and forth round the start until it has gone `metres`; the shots that left.
fn pace(h: &mut Hero, metres: f32) -> u32 {
    let (mut gone, mut shots, mut dir) = (0.0, 0, 1.0);
    while gone < metres {
        let x = h.at().0;
        if (x - AT.0) * dir > 4.0 {
            dir = -dir;
        }
        walk(h, dir);
        let before = h.w.skills().shots().len();
        h.w.tick();
        shots += h.w.skills().shots().len().saturating_sub(before) as u32;
        gone += (h.at().0 - x).abs();
        // Each shot is gone before the next leaves.
        h.w.skills.shots.clear();
    }
    walk(h, 0.0);
    shots
}

/// Puts `skill` in bar slot `slot` and takes every cooldown off.
fn use_slot(h: &mut Hero, slot: u8, skill: &str) {
    let i = h.i();
    let mut sheet = h.w.avatars.sheet[i];
    sheet.bar[usize::from(slot)] = Some(skill_id(skill));
    h.w.set_sheet(h.slot(), &sheet);
    h.w.skills.avatars[i].cooldowns = Default::default();
    h.w.avatars.act[i].cast = None;
}

/// The stacks the hero holds of `status`.
fn stacks(h: &Hero, status: &str) -> u8 {
    h.w.avatars.statuses[h.i()]
        .get(status_id(status))
        .map_or(0, |s| s.stacks)
}

/// The damage of each blow the hero's shots deal to `m` over `seconds`.
fn hits(h: &mut Hero, m: MonsterRef, seconds: f32) -> Vec<u32> {
    let mut out = Vec::new();
    for _ in 0..(seconds * 20.0).ceil() as u32 {
        h.run(0.05);
        out.extend(
            h.w.events()
                .iter()
                .filter(|e| {
                    e.kind == ZoneEventKind::Damage
                        && e.other == m.slot
                        && e.flags & crate::zone::world::event_flags::TO_MONSTER != 0
                        && e.flags & crate::zone::world::event_flags::DOT == 0
                })
                .map(|e| e.value),
        );
    }
    out
}

/// Moves the hero to `dx, dz` from the start point.
fn teleport(h: &mut Hero, dx: f32, dz: f32) {
    let i = h.i();
    (h.w.avatars.mv[i].x, h.w.avatars.mv[i].z) = (AT.0 + dx, AT.1 + dz);
}

// ---------------------------------------------------------------------------------------------
// Breath

#[test]
fn running_feeds_breath_standing_gives_none_and_nothing_comes_back_by_itself() {
    let mut h = Hero::new("folded_arrow");
    h.set(0.0);
    h.run(2.0);
    assert!(close(h.res(), 0.0), "standing: {}", h.res());

    let before = h.res();
    let m = walked(&mut h, 1.0);
    assert!(m > 1.0, "{m}");
    assert!((h.res() - before - 1.8 * m).abs() < 0.1, "{} {m}", h.res());

    // A dash is no pace.
    let (i, before) = (h.i(), h.res());
    skills::want_evade(&mut h.w, i, -1.0, 0.0);
    h.run(1.0);
    assert!((h.res() - before).abs() < 0.05, "{} {before}", h.res());

    // Breath no longer returns by itself.
    h.set(50.0);
    h.run(3.0);
    assert!(close(h.res(), 50.0), "{}", h.res());
}

#[test]
fn quick_shot_gives_no_breath_and_is_cast_at_eighty_five_percent_run_speed() {
    let mut h = Hero::new("folded_arrow");
    let foe = dummy(&mut h, 6.0, 0.0);
    // Standing: the shot builds no Breath (a basic gives 10 to the other branches).
    h.set(0.0);
    assert!(h.cast_at(0, 6.0, 0.0));
    h.run(1.0);
    assert!(close(h.res(), 0.0), "{}", h.res());
    assert!(life(&h, foe) < POST, "it hit");

    // Walking: the same shot, cast while running, keeps 85 % of the pace.
    walk(&mut h, 1.0);
    h.run(0.5);
    let step = |h: &mut Hero| {
        let from = h.at().0;
        h.w.tick();
        (h.at().0 - from).abs()
    };
    let free = step(&mut h);
    let i = h.i();
    let slot = h.slot();
    let target = h.foe_at(foe);
    h.w.apply(&[ZoneCommand {
        avatar: slot,
        kind: ZoneCommandKind::Cast(crate::zone::systems::skills::CastRequest {
            slot: 0,
            target: Some(foe),
            point: Some(target),
        }),
    }]);
    let told = h.w.run_cast(slot);
    assert_eq!(told.percent, 85, "{told:?}");
    let cast = step(&mut h);
    assert!(h.w.avatars.act[i].cast.is_some(), "the cast is on");
    walk(&mut h, 0.0);
    assert!(
        (cast / free - 0.85).abs() < 0.06,
        "walking {free}, casting {cast}"
    );
}

// ---------------------------------------------------------------------------------------------
// Folded Arrow

#[test]
fn folded_arrow_flies_back_to_where_the_hero_stands_then() {
    let mut h = Hero::new("folded_arrow");
    let out = dummy(&mut h, 4.0, 0.0);
    let way_back = dummy(&mut h, 5.0, 4.0);
    assert!(h.cast_at(1, 9.0, 0.0));
    h.run(1.0);
    assert!(life(&h, out) < POST, "on the way out");
    assert!(close(life(&h, way_back), POST));
    assert_eq!(h.w.skills.shots().len(), 1, "it waits at its far end");

    // The hero walks off to (0, 8); the arrow comes back there, not to where it was shot from.
    teleport(&mut h, 0.0, 8.0);
    h.run(3.0);
    assert!(life(&h, way_back) < POST, "on the way back");
    assert!(h.w.skills.shots().is_empty(), "it arrived");
}

#[test]
fn enhance_flies_it_twenty_percent_faster_out_and_back() {
    let speed = |enhanced: bool| {
        let mut h = if enhanced {
            Hero::with("folded_arrow", &["folded_arrow+"])
        } else {
            Hero::new("folded_arrow")
        };
        dummy(&mut h, 4.0, 0.0);
        assert!(h.cast_at(1, 9.0, 0.0));
        h.run(0.45);
        let out = h.w.skills.shots()[0];
        let out = (out.vx * out.vx + out.vz * out.vz).sqrt();
        // It turns at the far end and flies back from there at the same speed.
        h.run(1.6);
        let shot = h.w.skills.shots()[0];
        let back = (shot.vx * shot.vx + shot.vz * shot.vz).sqrt();
        (out, back)
    };
    let (out, back) = speed(false);
    let (out_e, back_e) = speed(true);
    assert!((out_e / out - 1.2).abs() < 0.01, "{out} {out_e}");
    assert!((back_e - out_e).abs() < 0.01, "{back_e} {out_e}");
    assert!((back - out).abs() < 0.01, "{back} {out}");
}

#[test]
fn double_fold_comes_back_twice_and_every_way_deals_seventy_percent() {
    // What one way out deals, without the fork.
    let mut plain = Hero::new("folded_arrow");
    heavy(&mut plain);
    let foe = dummy(&mut plain, 4.0, 0.0);
    assert!(plain.cast_at(1, 9.0, 0.0));
    let one = hits(&mut plain, foe, 0.6)[0] as f32;

    let mut h = Hero::with("folded_arrow", &["folded_arrow:a"]);
    heavy(&mut h);
    let near = dummy(&mut h, 4.0, 0.0);
    let far = dummy(&mut h, 0.0, 3.0);
    assert!(h.cast_at(1, 9.0, 0.0));
    // Out and back past the near foe, and the hero stands where it was.
    let first = hits(&mut h, near, 2.5);
    assert_eq!(first.len(), 2, "out and back: {first:?}");
    for v in &first {
        assert!((*v as f32 - 0.7 * one).abs() < 0.01 * one, "{v} {one}");
    }
    // Then the hero moves, and the second way back goes to where it stands then.
    teleport(&mut h, 0.0, 6.0);
    let second = hits(&mut h, far, 1.5);
    assert_eq!(second.len(), 1, "past the far foe on the second way");
    assert!(
        (second[0] as f32 - 0.7 * one).abs() < 0.01 * one,
        "{second:?}"
    );
    h.run(1.0);
    assert!(h.w.skills.shots().is_empty(), "it is done");
}

#[test]
fn held_fold_waits_until_the_hero_stands_still_and_comes_back_with_more() {
    let mut h = Hero::with("folded_arrow", &["folded_arrow:b"]);
    heavy(&mut h);
    let foe = dummy(&mut h, 4.0, 0.0);
    assert!(h.cast_at(1, 9.0, 0.0));
    // The way out: over the foe in about half a second.
    let mut hit = hits(&mut h, foe, 0.6);
    // Walking away (west) it waits at its far end, and does not come back while the hero moves.
    walk(&mut h, -1.0);
    hit.extend(hits(&mut h, foe, 1.5));
    assert_eq!(h.w.skills.shots().len(), 1, "it waits while the hero walks");
    // Standing still for a second, it comes back, through the foe, with more damage.
    walk(&mut h, 0.0);
    hit.extend(hits(&mut h, foe, 2.5));
    assert_eq!(hit.len(), 2, "out and back: {hit:?}");
    assert!(
        hit[1] as f32 > hit[0] as f32 * 1.1,
        "the return is the bigger: {hit:?}"
    );
    assert!(h.w.skills.shots().is_empty());
}

// ---------------------------------------------------------------------------------------------
// Run the Wind

#[test]
fn run_the_wind_casts_at_full_speed_and_wind_step_looses_free_shots_each_eight_paces() {
    let mut h = Hero::with("run_wind", &["run_wind:a"]);
    assert!(h.cast_at(1, 0.0, 0.0));
    assert!(h.has("windstep"), "Wind Step is on");
    h.run(4.2);
    assert!(!h.has("windstep"), "for four seconds");

    // Each eight paces run a free Quick Shot, four at most, and none of them builds Breath.
    let mut free = Hero::new("run_wind");
    free.foe(0.0, 8.0);
    let mut plain = Hero::new("run_wind");
    plain.foe(0.0, 8.0);
    let i = free.i();
    status::apply_avatar(&mut free.w, i, status_id("windstep"), 60.0, 0.0, 1);
    free.set(0.0);
    plain.set(0.0);
    let shots = pace(&mut free, 30.0);
    let none = pace(&mut plain, 30.0);
    assert_eq!((shots, none), (3, 0));
    assert!(
        (free.res() - plain.res()).abs() < 0.05,
        "{} {}",
        free.res(),
        plain.res()
    );
    assert_eq!(pace(&mut free, 60.0), 1, "four at most");
}

#[test]
fn drawn_gale_stacks_for_the_next_longdraw_and_the_longdraw_uses_them_up() {
    let mut h = Hero::with("run_wind", &["run_wind:b"]);
    assert!(h.cast_at(1, 0.0, 0.0));
    assert!(h.has("galestring"), "Drawn Gale is on");
    // Twelve paces: a stack each five, two of them.
    pace(&mut h, 12.0);
    assert!(h.has("galestring"), "six seconds: still on");
    assert_eq!(stacks(&h, "gathered"), 2);

    let plain = {
        let mut b = Hero::new("longdraw");
        b.set(100.0);
        assert!(b.cast_at(1, 6.0, 0.0));
        b.w.skills.avatars[b.i()].winding.unwrap().more
    };
    use_slot(&mut h, 1, "longdraw");
    h.set(100.0);
    assert!(h.cast_at(1, 6.0, 0.0));
    let more = h.w.skills.avatars[h.i()].winding.unwrap().more;
    assert!(
        close(more - plain, 0.2),
        "two stacks, 10 % each: {more} against {plain}"
    );
    assert_eq!(stacks(&h, "gathered"), 0, "that Longdraw used them up");

    h.run(6.0);
    assert!(!h.has("galestring"), "and it ends after six seconds");
}

// ---------------------------------------------------------------------------------------------
// Precision, Bow Tension and Light Foot

#[test]
fn precision_loads_a_shot_after_fourteen_paces_and_the_next_bow_shot_fires_it_steady() {
    let mut h = Hero::new("folded_arrow");
    with_key(&mut h, "precision");
    let (i, slot) = (h.i(), h.slot());
    h.set(100.0);
    // Breath gives no Steady to a Precision hero: the loaded shot does.
    assert!(!h.before("quickshot").steady, "no Steady from Breath");

    jog(&mut h, 13.0);
    assert!(!h.w.loaded_shot(slot), "not yet at 13 paces");
    jog(&mut h, 2.0);
    assert!(h.w.loaded_shot(slot), "loaded at 14 paces");

    assert!(h.cast_at(1, 9.0, 0.0));
    let ctx = h.w.skills.avatars[i].winding.unwrap();
    // Steady: the line's crit chance (0.15), which a cast not Steady does not have.
    assert!(ctx.crit >= 0.15 - 1e-4, "Steady: {}", ctx.crit);
    assert!(close(ctx.crit_more, 0.4), "{}", ctx.crit_more);
    assert!(!h.w.loaded_shot(slot), "fired");
}

#[test]
fn bow_tension_draws_longdraw_thirteen_percent_quicker_and_light_foot_is_six_percent_above_half_breath()
 {
    let cast_time = |nodes: &[&str]| {
        let h = Hero::with("longdraw", nodes);
        let i = h.i();
        let id = h.w.avatars.sheet[i].bar[1].unwrap();
        let params = h.w.avatars.build[i].skill(id).unwrap().params;
        params
            .get(ParamId(db().params.find("castTime").unwrap() as u16))
            .unwrap()
    };
    let base = cast_time(&[]);
    assert!(close(cast_time(&["wind_draw"]) / base, 0.87), "{base}");

    let walk_at = |breath: f32| {
        let mut h = Hero::with("folded_arrow", &["wind_stride"]);
        h.set(breath);
        walked(&mut h, 1.0)
    };
    let high = walk_at(60.0);
    let low = walk_at(10.0);
    assert!((high / low - 1.06).abs() < 0.02, "{high} {low}");
}

// ---------------------------------------------------------------------------------------------
// Shooting on the run

#[test]
fn a_shot_cast_while_running_past_a_foe_still_flies_at_it() {
    let mut h = Hero::new("quickshot");
    let m = dummy(&mut h, 8.0, 0.0);
    heavy(&mut h);
    let i = h.i();
    let me = h.slot();
    // Across the line of fire.
    h.w.apply(&[ZoneCommand {
        avatar: me,
        kind: ZoneCommandKind::Input(InputFrame {
            move_x: 0.0,
            move_z: 1.0,
            flags: 0,
        }),
    }]);
    h.w.apply(&[ZoneCommand {
        avatar: me,
        kind: ZoneCommandKind::Cast(skills::CastRequest {
            slot: 1,
            target: Some(m),
            point: None,
        }),
    }]);
    let got = hits(&mut h, m, 1.5);
    assert!(h.w.avatars.mv[i].z - AT.1 > 2.0, "it ran across");
    assert_eq!(got.len(), 1, "and the arrow found the foe: {got:?}");
}

// ---------------------------------------------------------------------------------------------
// A foe inside the arrow's starting distance

/// Casts bar slot 1 aimed at `(dx, dz)` from the start point.
fn shoot(h: &mut Hero, dx: f32, dz: f32) {
    let avatar = h.slot();
    h.w.apply(&[ZoneCommand {
        avatar,
        kind: ZoneCommandKind::Cast(skills::CastRequest {
            slot: 1,
            target: None,
            point: Some((AT.0 + dx, AT.1 + dz)),
        }),
    }]);
}

#[test]
fn a_shot_hits_a_foe_on_the_archer_s_own_spot() {
    // On the spot, and between the archer and where the arrow starts. (Bodies push a monster that
    // stands anywhere behind well clear of a hero; only players overlap, below.)
    for dx in [0.0, 0.3] {
        let mut h = Hero::new("quickshot");
        let m = dummy(&mut h, dx, 0.0);
        let i = h.i();
        h.w.avatars.mv[i].yaw = crate::zone::systems::movement::yaw_from_dir(1.0, 0.0);
        shoot(&mut h, dx, 0.0);
        let mut got = 0;
        for _ in 0..20 {
            // Held there: bodies push a monster off a hero while the bow is drawn.
            place(&mut h, m, dx, 0.0);
            h.w.tick();
            got +=
                h.w.events()
                    .iter()
                    .filter(|e| e.kind == ZoneEventKind::Damage && e.other == m.slot)
                    .count();
        }
        assert_eq!(got, 1, "at {dx}");
    }
}

/// Puts foe `m` at `dx, dz` from the start point.
fn place(h: &mut Hero, m: MonsterRef, dx: f32, dz: f32) {
    let i = usize::from(m.slot);
    (h.w.monsters.pos[i].x, h.w.monsters.pos[i].z) = (AT.0 + dx, AT.1 + dz);
}

#[test]
fn a_shot_hits_a_player_on_the_archer_s_own_spot() {
    for dx in [0.0, -0.12, 0.3] {
        let mut h = Hero::new("quickshot");
        let b = super::footwork_tests::rival(&mut h, dx);
        let i = h.i();
        h.w.avatars.mv[i].yaw = crate::zone::systems::movement::yaw_from_dir(1.0, 0.0);
        let full = h.w.avatars.life[usize::from(b)].hp;
        shoot(&mut h, dx, 0.0);
        h.run(1.0);
        assert!(h.w.avatars.life[usize::from(b)].hp < full, "at {dx}");
    }
}

#[test]
fn a_shot_flies_past_a_foe_that_stands_behind_the_archer() {
    let mut h = Hero::new("quickshot");
    // At the archer's back, where bodies leave a monster that stands close.
    let behind = dummy(&mut h, -0.85, 0.0);
    let ahead = dummy(&mut h, 5.0, 0.0);
    shoot(&mut h, 5.0, 0.0);
    let mut got = [0, 0];
    for _ in 0..20 {
        h.w.tick();
        for e in h.w.events() {
            if e.kind == ZoneEventKind::Damage {
                got[0] += usize::from(e.other == behind.slot);
                got[1] += usize::from(e.other == ahead.slot);
            }
        }
    }
    assert_eq!(got, [0, 1]);
}
