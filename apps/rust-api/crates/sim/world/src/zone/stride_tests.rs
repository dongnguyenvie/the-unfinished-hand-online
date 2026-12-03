//! Statuses that pay by the metre (`systems::stride`, issue #403), as two forks of a buff would: a free Quick
//! Shot each 8 m, and stacks for the next Longdraw. On a fixture of unused statuses of the shipped content.

use std::sync::OnceLock;

use rb_sim_content::combat::{CastBonus, Stacking, StatusDef, Stride, StrideStatus};
use rb_sim_content::ids::{SkillId, StatusId};
use rb_sim_content::{ContentDb, Table};

use super::skill_rule_tests::{AT, Hero, db, skill_id, status_id};
use crate::zone::systems::movement::InputFrame;
use crate::zone::systems::status;
use crate::zone::world::{ZoneCommand, ZoneCommandKind};

/// Wind Step, the gathering and what it gathers, each in place of a status these tests do not need.
const STEP: &str = "holding_chalk";
const GATHER: &str = "holding_graphite";
const GATHERED: &str = "holding_sepia";

fn fixture() -> &'static ContentDb {
    static DB: OnceLock<ContentDb> = OnceLock::new();
    DB.get_or_init(|| {
        let mut new = db().clone();
        let mut rows: Vec<StatusDef> = db().statuses.rows().to_vec();
        let row = |key| status_id(key).index();
        for key in [STEP, GATHER, GATHERED] {
            rows[row(key)].mods.clear();
        }
        rows[row(STEP)].stride = Some(Stride {
            every: 8.0,
            max: 4,
            cast: Some(skill_id("quickshot")),
            gives: None,
        });
        rows[row(GATHER)].stride = Some(Stride {
            every: 5.0,
            max: 5,
            cast: None,
            gives: Some(StrideStatus {
                status: status_id(GATHERED),
                duration: 10.0,
            }),
        });
        let gathered = &mut rows[row(GATHERED)];
        gathered.stacking = Stacking::Stack;
        gathered.max_stacks = Some(5);
        gathered.cast_bonus = Some(CastBonus {
            tag: None,
            more: Some(0.1),
            crit: None,
            pierce: None,
            skill: Some(skill_id("longdraw")),
            stacks: true,
            consume: true,
        });
        new.statuses = Table::new(rows);
        new
    })
}

/// `skill`'s hero, who holds `status` for `seconds`.
fn hero(skill: &str, status: &str, seconds: f32) -> Hero {
    let mut h = Hero::on(fixture(), skill, &[], false);
    let i = h.i();
    status::apply_avatar(&mut h.w, i, status_id(status), seconds, 0.0, 1);
    h
}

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

/// Runs back and forth round the start until it has gone `metres`; the shots that left.
fn run(h: &mut Hero, metres: f32) -> u32 {
    let (mut gone, mut shots, mut dir) = (0.0, 0, 1.0);
    while gone < metres {
        let (x, _) = h.at();
        if (x - AT.0) * dir > 4.0 {
            dir = -dir;
        }
        walk(h, dir);
        let before = h.w.skills().shots().len();
        h.w.tick();
        shots += h.w.skills().shots().len().saturating_sub(before) as u32;
        gone += (h.at().0 - x).abs();
        // Each shot is gone before the next leaves.
        if shots > 0 {
            h.w.skills.shots.clear();
        }
    }
    walk(h, 0.0);
    shots
}

fn stacks(h: &Hero) -> u8 {
    let list = &h.w.avatars.statuses[h.i()];
    list.get(status_id(GATHERED)).map_or(0, |s| s.stacks)
}

#[test]
fn every_so_many_metres_loose_a_free_shot() {
    let mut h = hero("quickshot", STEP, 60.0);
    h.foe(0.0, 8.0);
    h.set(0.0);
    assert_eq!(run(&mut h, 7.5), 0);
    assert_eq!(run(&mut h, 1.0), 1);
    // Four at most, and no cast of the hero's own.
    assert_eq!(run(&mut h, 60.0), 3);
    assert!(h.w.avatars.act[h.i()].cast.is_none());
    // The status again counts from the start.
    let i = h.i();
    status::apply_avatar(&mut h.w, i, status_id(STEP), 90.0, 0.0, 1);
    assert_eq!(run(&mut h, 60.0), 4);
}

#[test]
fn a_free_shot_builds_no_breath() {
    // Two heroes run the same way, one of them with Wind Step.
    let breath = |status: &str| {
        let mut h = hero("quickshot", status, 60.0);
        h.foe(0.0, 8.0);
        h.set(0.0);
        let shots = run(&mut h, 30.0);
        h.w.tick();
        (shots, h.res())
    };
    let (shots, with) = breath(STEP);
    let (none, without) = breath("warded");
    assert_eq!((shots, none), (3, 0));
    assert_eq!(with, without);
}

#[test]
fn no_foe_in_range_spends_no_shot_and_standing_or_rolling_is_no_way() {
    let mut h = hero("quickshot", STEP, 60.0);
    assert_eq!(run(&mut h, 40.0), 0);
    h.foe(0.0, 8.0);
    assert_eq!(run(&mut h, 60.0), 4);

    let mut h = hero("quickshot", GATHER, 60.0);
    h.run(2.0);
    for _ in 0..4 {
        let avatar = h.slot();
        h.w.apply(&[ZoneCommand {
            avatar,
            kind: ZoneCommandKind::Evade {
                dir_x: 1.0,
                dir_z: 0.0,
            },
        }]);
        h.run(4.5);
    }
    assert!(h.at().0 > AT.0 + 5.0);
    assert_eq!(stacks(&h), 0);
}

#[test]
fn metres_add_up_for_one_skill_whose_next_cast_takes_them_all() {
    let more = |h: &Hero| h.w.skills.avatars[h.i()].winding.unwrap().more;
    // What Longdraw has without them, at the same Breath.
    let mut plain = hero("longdraw", "warded", 60.0);
    run(&mut plain, 60.0);
    plain.set(20.0);
    assert!(plain.cast());

    let mut h = hero("longdraw", GATHER, 60.0);
    run(&mut h, 12.0);
    assert_eq!(stacks(&h), 2);
    run(&mut h, 60.0);
    assert_eq!(stacks(&h), 5);
    // Another shot neither gains nor takes them.
    let bar: [Option<SkillId>; 2] = [Some(skill_id("quickshot")), Some(skill_id("longdraw"))];
    let i = h.i();
    h.w.avatars.sheet[i].bar[..2].copy_from_slice(&bar);
    assert!(h.cast_at(0, 4.0, 0.0));
    assert_eq!((more(&h), stacks(&h)), (0.0, 5));
    h.run(1.0);
    h.set(20.0);
    assert!(h.cast());
    assert!((more(&h) - more(&plain) - 0.5).abs() < 1e-4);
    h.run(0.1);
    assert_eq!(stacks(&h), 0);
}

#[test]
fn a_stack_bonus_is_taken_one_at_a_time_as_before() {
    let ambush: StatusId = status_id("ambush");
    let mut h = Hero::on(fixture(), "quickshot", &[], false);
    let i = h.i();
    status::apply_avatar(&mut h.w, i, ambush, 9.0, 0.0, 3);
    assert!(h.cast());
    assert_eq!(h.w.avatars.statuses[i].get(ambush).unwrap().stacks, 2);
    let more = h.w.skills.avatars[i].winding.unwrap().more;
    assert!((more - 0.6).abs() < 1e-4, "{more}");
}
