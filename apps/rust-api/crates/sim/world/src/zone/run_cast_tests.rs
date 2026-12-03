//! Casting while running (`systems::run_cast`, issue #403) on a fixture: Quick Shot with a `cast_run`, and
//! Haste as a buff with one for ranged skills. The client's side is `rb_game_room`'s `run_cast` test.

use std::sync::OnceLock;

use allocation_counter::measure;
use rb_sim_content::combat::CastRun;
use rb_sim_content::common::SkillTag;
use rb_sim_content::{ContentDb, Table};

use super::skill_rule_tests::{Hero, db, status_id};
use crate::zone::systems::movement::{AVATAR_SPEED, InputFrame};
use crate::zone::systems::run_cast::RunCast;
use crate::zone::systems::status;
use crate::zone::world::{ZoneCommand, ZoneCommandKind};

fn fixture() -> &'static ContentDb {
    static DB: OnceLock<ContentDb> = OnceLock::new();
    DB.get_or_init(|| {
        let mut new = db().clone();
        let mut skills = db().skills.rows().to_vec();
        skills[db().skills.find("quickshot").unwrap()].cast_run = Some(0.85);
        new.skills = Table::new(skills);
        let mut statuses = db().statuses.rows().to_vec();
        let buff = &mut statuses[db().statuses.find("haste").unwrap()];
        buff.mods.clear();
        buff.cast_run = Some(CastRun {
            tag: Some(SkillTag::Ranged),
            share: 1.0,
        });
        new.statuses = Table::new(statuses);
        new
    })
}

fn send(h: &mut Hero, kind: ZoneCommandKind) {
    let avatar = h.slot();
    h.w.apply(&[ZoneCommand { avatar, kind }]);
}

/// The hero on the run, north.
fn runner(db: &'static ContentDb, skill: &str) -> Hero {
    let mut h = Hero::on(db, skill, &[], false);
    h.set(100.0);
    send(
        &mut h,
        ZoneCommandKind::Input(InputFrame {
            move_x: 0.0,
            move_z: 1.0,
            flags: 0,
        }),
    );
    h.w.tick();
    h
}

/// One tick: the pace as a share of the run, in hundredths.
fn pace(h: &mut Hero) -> i32 {
    let z = h.at().1;
    h.w.tick();
    let run = AVATAR_SPEED * h.w.avatars.build[h.i()].derived.move_speed * 0.05;
    ((h.at().1 - z) / run * 100.0).round() as i32
}

/// Casts bar slot 1 to the east: the pace of its ticks until the hero runs again, the cast's own first.
fn paces(h: &mut Hero) -> Vec<i32> {
    let z = h.at().1;
    assert!(h.cast());
    let run = AVATAR_SPEED * h.w.avatars.build[h.i()].derived.move_speed * 0.05;
    let mut all = vec![((h.at().1 - z) / run * 100.0).round() as i32];
    while all.len() < 40 {
        all.push(pace(h));
        if h.w.avatars.act[h.i()].cast.is_none() {
            break;
        }
    }
    all
}

#[test]
fn a_skill_without_it_slows_to_a_fifth_as_before() {
    let mut h = runner(fixture(), "piercingshot");
    let p = paces(&mut h);
    assert_eq!(p[0], 20);
    assert!(p.iter().all(|&v| v == 20 || v == 100), "{p:?}");
    assert_eq!(h.w.run_cast(h.slot()), RunCast::default());
    // The same ticks as on the shipped content.
    assert_eq!(p, paces(&mut runner(db(), "piercingshot")));
}

#[test]
fn a_skill_keeps_its_share_of_the_run_and_says_until_when() {
    let mut h = runner(fixture(), "quickshot");
    let slot = h.slot();
    assert!(h.cast());
    let told = h.w.run_cast(slot);
    assert_eq!(told.percent, 85);
    let yaw = h.w.avatars.mv[h.i()].yaw;
    let mut slowed = 1;
    for _ in 0..20 {
        let p = pace(&mut h);
        let tick = h.w.tick_count() as u32;
        // The client's walk of this tick.
        let want = (told.slow_at(tick, 1.0) * 100.0).round() as i32;
        assert_eq!(p, want, "tick {tick} of {told:?}");
        // Told once.
        assert_eq!(h.w.run_cast(slot), told);
        slowed += i32::from(p == 85);
        if h.w.avatars.act[h.i()].cast.is_some() {
            // It runs north and faces what it shoots at.
            assert_eq!(h.w.avatars.mv[h.i()].yaw, yaw);
        }
    }
    // As long as the slow of the shipped skill.
    let old = paces(&mut runner(db(), "quickshot"));
    assert_eq!(slowed, old.iter().filter(|&&v| v == 20).count() as i32);
}

#[test]
fn a_buff_lets_every_skill_with_its_tag_run() {
    let haste = status_id("haste");
    for skill in ["quickshot", "piercingshot"] {
        let mut h = runner(fixture(), skill);
        let i = h.i();
        status::apply_avatar(&mut h.w, i, haste, 4.0, 0.0, 1);
        let p = paces(&mut h);
        assert!(p.iter().all(|&v| v == 100), "{skill} {p:?}");
        assert_eq!(h.w.run_cast(h.slot()).percent, 100);
    }
    // Not a skill without the tag.
    let mut h = runner(fixture(), "strike");
    let i = h.i();
    status::apply_avatar(&mut h.w, i, haste, 4.0, 0.0, 1);
    assert_eq!(paces(&mut h)[0], 20);
}

#[test]
fn a_cast_keeps_the_share_it_started_with() {
    let mut h = runner(fixture(), "piercingshot");
    let i = h.i();
    status::apply_avatar(&mut h.w, i, status_id("haste"), 0.1, 0.0, 1);
    let p = paces(&mut h);
    assert!(!h.has("haste"));
    assert!(p.iter().all(|&v| v == 100), "{p:?}");
    // And the next one does not.
    h.w.skills.avatars[i].cooldowns = Default::default();
    h.set(100.0);
    assert_eq!(paces(&mut h)[0], 20);
    assert_eq!(h.w.run_cast(h.slot()), RunCast::default());
}

#[test]
fn an_evade_ends_it() {
    let mut h = runner(fixture(), "quickshot");
    assert!(h.cast());
    send(
        &mut h,
        ZoneCommandKind::Evade {
            dir_x: 0.0,
            dir_z: 1.0,
        },
    );
    h.w.tick();
    assert_eq!(h.w.run_cast(h.slot()), RunCast::default());
    while h.w.avatar_motion(h.slot()).dash.is_some() {
        h.w.tick();
    }
    assert_eq!(pace(&mut h), 100);
}

#[test]
fn it_allocates_nothing() {
    let mut h = runner(fixture(), "quickshot");
    paces(&mut h);
    let info = measure(|| {
        for _ in 0..3 {
            assert!(h.cast());
            for _ in 0..20 {
                h.w.tick();
            }
        }
    });
    assert_eq!(info.count_total, 0);
}
