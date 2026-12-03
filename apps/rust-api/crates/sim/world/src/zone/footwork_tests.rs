//! Footwork and openings (`docs/specs/mmo.md` §15.16, issue #403) on fixtures: the shipped content
//! with the parameters of the mechanic and a few Strider rows of the tests' own. `wind` is the
//! resource that running feeds, `needle` the one that openings feed.

use std::sync::OnceLock;

use allocation_counter::measure;
use rb_sim_content::combat::{Behavior, ParamDef, ResourceRule, SkillDef, Targeting};
use rb_sim_content::ids::{ParamId, SkillId};
use rb_sim_content::{ContentDb, Table};

use super::skill_rule_tests::{AT, Hero, close, db};
use super::warden_tests::{blows, life, post, strike_hero};
use crate::zone::state::{AiState, MonsterRef};
use crate::zone::systems::movement::{InputFrame, yaw_from_dir};
use crate::zone::systems::openings;
use crate::zone::systems::pvp::{PkMode, PvpRestore};
use crate::zone::systems::skills::{self, CastCtx, CastRequest};
use crate::zone::systems::tally::Debtor;
use crate::zone::systems::{behaviors, combat, status};
use crate::zone::world::{ZoneCommand, ZoneCommandKind, ZoneEventKind, event_flags};

/// The parameters of the mechanic, which no shipped row has yet.
const PARAMS: [&str; 29] = [
    "stillFor",
    "stillMore",
    "stillLess",
    "loadRun",
    "returnAfter",
    "openGen",
    "openFocus",
    "openOnly",
    "openCritDamage",
    "through",
    "slip",
    "coefOpen",
    "focusCuts",
    "focusNext",
    "veilDur",
    "openNext",
    "returns",
    "returnStill",
    "returnPerS",
    "returnMax",
    "openReady",
    "openReadyEvery",
    "openReadyMax",
    "openBack",
    "openBackSafe",
    "slipFoes",
    "slipReady",
    "slipOpen",
    "slipIdle",
];

fn set(db: &ContentDb, s: &mut SkillDef, params: &[(&str, f32)]) {
    for &(key, v) in params {
        let id = ParamId(db.params.find(key).expect(key) as u16);
        s.params.0.retain(|(k, _)| *k != id);
        s.params.0.push((id, v));
    }
    s.params.0.sort_by_key(|(k, _)| *k);
}

type Edit = (&'static str, &'static [(&'static str, f32)]);

/// The shipped content with the mechanic's parameters, `rules` on top of the Strider's Steady and
/// each row of `edits` changed.
fn fixture(rules: &[ResourceRule], edits: &[Edit]) -> &'static ContentDb {
    let mut new = db().clone();
    let mut params = new.params.rows().to_vec();
    for key in PARAMS {
        if new.params.find(key).is_none() {
            params.push(ParamDef {
                key: key.to_owned(),
            });
        }
    }
    new.params = Table::new(params);

    let class = new.classes.find("strider").unwrap();
    let mut classes = new.classes.rows().to_vec();
    let mut own: Vec<ResourceRule> = classes[class]
        .resource
        .rules
        .iter()
        .filter(|r| matches!(r, ResourceRule::Steady { .. }))
        .cloned()
        .collect();
    own.extend_from_slice(rules);
    classes[class].resource.rules = own;
    new.classes = Table::new(classes);
    // The rules above are the class's: the shipped branches have their own.
    let mut branches = new.branches.rows().to_vec();
    for b in branches.iter_mut().filter(|b| b.class.index() == class) {
        b.resource_rules = None;
    }
    new.branches = Table::new(branches);

    let old = new.clone();
    let mut rows = old.skills.rows().to_vec();
    // Luồn Kim: a short dash through the target, in Tumble's place.
    let tumble = old.skills.find("tumble").unwrap();
    rows[tumble].behavior = Behavior::Dash;
    rows[tumble].targeting = Targeting::Enemy;
    rows[tumble].range = 5.0;
    rows[tumble].params.0.clear();
    set(
        &old,
        &mut rows[tumble],
        &[
            ("coef", 0.5),
            ("speed", 26.0),
            ("distance", 4.0),
            ("castTime", 0.2),
            ("cooldown", 8.0),
            ("through", 1.5),
            ("slip", 0.3),
        ],
    );
    for &(key, edit) in edits {
        let i = old.skills.find(key).expect(key);
        set(&old, &mut rows[i], edit);
        rows[i].players = true;
    }
    new.skills = Table::new(rows);
    Box::leak(Box::new(new))
}

const LONGDRAW: Edit = (
    "longdraw",
    &[("stillFor", 1.0), ("stillMore", 0.35), ("loadRun", 14.0)],
);
const FOLDED: Edit = (
    "piercingshot",
    &[
        ("returnAfter", 1.5),
        ("life", 0.5),
        ("speed", 20.0),
        ("cost", 0.0),
        ("castTime", 0.2),
        ("pierce", 0.0),
    ],
);
/// The shipped Shadow Fang opens an Opening on a focused foe: a Wind-Bow avatar reads none.
const NO_FOCUS: Edit = ("shadowfang", &[("openFocus", 0.0)]);
const STITCH: Edit = ("twincut", &[("openOnly", 1.0), ("openCritDamage", 1.0)]);
const FANG: Edit = (
    "shadowfang",
    &[
        ("hits", 1.0),
        ("targets", 3.0),
        ("openFocus", 1.0),
        ("cost", 0.0),
    ],
);

fn wind() -> &'static ContentDb {
    static DB: OnceLock<&'static ContentDb> = OnceLock::new();
    DB.get_or_init(|| {
        let run = ResourceRule::Run {
            per_m: 1.8,
            max_per_s: 14.0,
        };
        fixture(&[run], &[LONGDRAW, FOLDED, NO_FOCUS])
    })
}

fn needle() -> &'static ContentDb {
    static DB: OnceLock<&'static ContentDb> = OnceLock::new();
    DB.get_or_init(|| {
        let opened = ResourceRule::OnOpening { amount: 20.0 };
        fixture(&[opened], &[STITCH, FANG])
    })
}

/// Another skill in bar slot 1, ready.
fn take_up(h: &mut Hero, db: &ContentDb, skill: &str) {
    let id = SkillId(db.skills.find(skill).expect(skill) as u16);
    let mut sheet = h.w.avatars.sheet[h.i()];
    sheet.bar[1] = Some(id);
    h.w.set_sheet(h.slot(), &sheet);
    ready(h);
}

fn ready(h: &mut Hero) {
    let i = h.i();
    h.w.skills.avatars[i].cooldowns = Default::default();
    h.w.avatars.act[i].cast = None;
}

/// A context of a free cast of `skill` at `m`, as a fork would have it with `with` on top.
fn ctx_at(h: &Hero, db: &ContentDb, skill: &str, m: MonsterRef, with: &[(&str, f32)]) -> CastCtx {
    let id = SkillId(db.skills.find(skill).expect(skill) as u16);
    let def = db.skills.get(id.index()).unwrap();
    let aim = skills::aim(&h.w, h.i(), def, Some(m), None);
    let mut ctx = skills::free_ctx(&h.w, h.slot(), id, aim).unwrap();
    for &(key, v) in with {
        ctx.params
            .set(ParamId(db.params.find(key).expect(key) as u16), v);
    }
    ctx
}

/// Where the hero's stick points: `(0, 0)` lets go.
fn stick(h: &mut Hero, x: f32, z: f32) {
    let i = h.i();
    h.w.avatars.act[i].input = InputFrame {
        move_x: x,
        move_z: z,
        flags: 0,
    };
}

/// Walks east and back, `metres` in all, within the open ground.
pub(super) fn jog(h: &mut Hero, metres: f32) {
    let mut done = 0.0;
    while done < metres {
        let east = h.at().0 < AT.0 + 2.0;
        let west = h.at().0 > AT.0 + 8.0;
        let i = h.i();
        let now = h.w.avatars.act[i].input.move_x;
        if now == 0.0 || east {
            stick(h, 1.0, 0.0);
        } else if west {
            stick(h, -1.0, 0.0);
        }
        let from = h.at().0;
        h.run(0.05);
        done += (h.at().0 - from).abs();
    }
    stick(h, 0.0, 0.0);
}

fn teleport(h: &mut Hero, dx: f32, dz: f32) {
    let i = h.i();
    (h.w.avatars.mv[i].x, h.w.avatars.mv[i].z) = (AT.0 + dx, AT.1 + dz);
}

/// Turns `m` toward the hero, or its back to it.
pub(super) fn turn(h: &mut Hero, m: MonsterRef, away: bool) {
    let (at, p) = (h.at(), h.foe_at(m));
    let sign = if away { -1.0 } else { 1.0 };
    h.w.monsters.pos[usize::from(m.slot)].yaw =
        yaw_from_dir(sign * (at.0 - p.0), sign * (at.1 - p.1));
}

/// A foe that stands, faces the hero and does nothing.
pub(super) fn dummy(h: &mut Hero, dx: f32, dz: f32) -> MonsterRef {
    let m = post(h, dx, dz);
    let i = usize::from(m.slot);
    h.w.monsters.info[i].speed_mul = 0.0;
    h.w.monsters.ai[i].cd = 1.0e9;
    h.w.monsters.ai[i].scd = 1.0e9;
    turn(h, m, false);
    m
}

pub(super) fn stun(h: &mut Hero, m: MonsterRef, seconds: f32) {
    let id = h.w.keys.s.stun;
    status::apply_monster(&mut h.w, usize::from(m.slot), id, seconds, 0.0, 1, None);
}

/// The hero's attacker `a` is shown an opening on `m`.
pub(super) fn shown(h: &Hero, a: u16, m: MonsterRef) -> bool {
    h.w.openings_of(a).as_slice().contains(&Debtor::Monster(m))
}

/// Whether each direct blow on `m` of the last tick crit.
pub(super) fn crits(h: &Hero, m: MonsterRef) -> Vec<bool> {
    h.w.events()
        .iter()
        .filter(|e| {
            e.kind == ZoneEventKind::Damage
                && e.other == m.slot
                && e.flags & event_flags::TO_MONSTER != 0
                && e.flags & event_flags::DOT == 0
        })
        .map(|e| e.flags & event_flags::CRIT != 0)
        .collect()
}

/// Casts slot `slot` of avatar `a` at `m` and runs until it struck; whether each blow crit.
pub(super) fn swing(h: &mut Hero, a: u16, slot: u8, m: MonsterRef) -> Vec<bool> {
    let (x, z) = h.foe_at(m);
    h.w.apply(&[ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::Cast(CastRequest {
            slot,
            target: Some(m),
            point: Some((x, z)),
        }),
    }]);
    let mut out = Vec::new();
    for _ in 0..10 {
        h.at_full_life();
        h.w.tick();
        out.extend(crits(h, m));
    }
    let i = usize::from(a);
    h.w.skills.avatars[i].cooldowns = Default::default();
    h.w.avatars.act[i].cast = None;
    h.w.avatars.act[i].target = None;
    out
}

// ---------------------------------------------------------------------------------------------
// Running

#[test]
fn running_feeds_the_resource_by_the_metre_and_standing_gives_none() {
    let mut h = Hero::on(wind(), "longdraw", &[], false);
    h.set(0.0);
    h.run(2.0);
    assert!(close(h.res(), 0.0), "standing: {}", h.res());
    let from = h.at().0;
    stick(&mut h, 1.0, 0.0);
    h.run(1.0);
    let metres = h.at().0 - from;
    assert!(
        (h.res() - 1.8 * metres).abs() < 0.05,
        "{} {metres}",
        h.res()
    );

    // The cap a second: much faster legs give 14 and no more.
    let i = h.i();
    h.w.avatars.build[i].derived.move_speed = 3.0;
    h.set(0.0);
    h.run(1.0);
    assert!((h.res() - 14.0).abs() < 0.05, "{}", h.res());

    // A dash is not run.
    stick(&mut h, 0.0, 0.0);
    h.set(0.0);
    let from = h.at();
    skills::want_evade(&mut h.w, i, -1.0, 0.0);
    h.run(1.0);
    assert!(from.0 - h.at().0 > 3.0, "it rolled");
    assert!(close(h.res(), 0.0), "{}", h.res());
}

#[test]
fn a_cast_after_a_second_of_standing_deals_more() {
    let mut h = Hero::on(wind(), "longdraw", &[], false);
    let more = |h: &mut Hero| {
        ready(h);
        h.set(20.0);
        assert!(h.cast_at(1, 6.0, 0.0));
        let i = h.i();
        let more = h.w.skills.avatars[i].winding.unwrap().more;
        h.run(2.0);
        more
    };
    h.run(1.2);
    let stood = more(&mut h);
    jog(&mut h, 3.0);
    let ran = more(&mut h);
    assert!(close(stood - ran, 0.35), "{stood} {ran}");
    // And `stillLess` takes from the cast made on the move.
    let i = h.i();
    let id = h.w.avatars.sheet[i].bar[1].unwrap();
    let mut params = h.w.avatars.build[i].skill(id).unwrap().params;
    let less = ParamId(wind().params.find("stillLess").unwrap() as u16);
    params.set(less, 0.2);
    jog(&mut h, 2.0);
    assert!(close(
        crate::zone::systems::footwork::still_more(&h.w, i, &params),
        -0.2
    ));
    h.run(1.2);
    assert!(close(
        crate::zone::systems::footwork::still_more(&h.w, i, &params),
        0.35
    ));
}

#[test]
fn fourteen_metres_run_unhit_load_a_shot_that_waits_to_be_fired() {
    let mut h = Hero::on(wind(), "longdraw", &[], false);
    let a = h.slot();
    h.set(100.0);
    let line = |h: &Hero| {
        let id = SkillId(wind().skills.find("quickshot").unwrap() as u16);
        let def = wind().skills.get(id.index()).unwrap();
        crate::zone::systems::resource::before(&h.w, h.i(), def, def.element).steady
    };
    assert!(!line(&h), "full Breath makes no Steady for a loader");
    jog(&mut h, 8.0);
    strike_hero(&mut h, 1);
    jog(&mut h, 9.0);
    assert!(!h.w.loaded_shot(a), "a blow starts the run again");
    jog(&mut h, 6.0);
    assert!(h.w.loaded_shot(a));
    strike_hero(&mut h, 1);
    h.run(10.0);
    assert!(h.w.loaded_shot(a), "it waits, hit or not");

    // Another skill leaves it loaded.
    assert!(h.cast_at(0, 6.0, 0.0));
    assert!(h.w.loaded_shot(a));
    h.run(1.0);
    ready(&mut h);
    h.set(100.0);
    assert!(h.cast_at(1, 6.0, 0.0));
    let i = h.i();
    let ctx = h.w.skills.avatars[i].winding.unwrap();
    assert!(ctx.crit >= 1.0, "Steady, and a sure crit: {}", ctx.crit);
    assert!(!h.w.loaded_shot(a));
    h.run(2.0);
    ready(&mut h);
    h.set(100.0);
    assert!(h.cast_at(1, 6.0, 0.0));
    assert!(h.w.skills.avatars[i].winding.unwrap().crit < 0.5);
}

// ---------------------------------------------------------------------------------------------
// The returning missile

#[test]
fn a_returning_missile_flies_back_to_where_the_caster_is_then() {
    let mut h = Hero::on(wind(), "piercingshot", &[], false);
    let out = dummy(&mut h, 5.0, 0.0);
    let past = dummy(&mut h, 8.0, 0.0);
    let way_back = dummy(&mut h, 5.0, 4.2);
    assert!(h.cast_at(1, 9.0, 0.0));
    h.run(1.0);
    assert!(life(&h, out) < 1.0e6, "on the way out");
    assert!(life(&h, past) < 1.0e6, "through the first foe");
    assert!(close(life(&h, way_back), 1.0e6));
    assert_eq!(h.w.skills.shots().len(), 1, "it waits");
    teleport(&mut h, 0.0, 8.0);
    // A client is told where it turned, where it flies to and for how long.
    let mut turned = None;
    for _ in 0..30 {
        h.at_full_life();
        h.w.tick();
        turned = turned.or(h
            .w
            .events()
            .iter()
            .find(|e| e.kind == ZoneEventKind::TurnedBack)
            .copied());
    }
    let e = turned.expect("it turned");
    assert_eq!(e.actor, h.slot());
    assert!(e.x > AT.0 + 8.0 && close(e.a, AT.0) && close(e.b, AT.1 + 8.0));
    let way = rb_sim_math::sqrt(rb_sim_math::len2(e.x - e.a, e.z - e.b));
    assert!(
        (e.value as f32 / 1000.0 - way / 20.0).abs() < 0.01,
        "{}",
        e.value
    );
    assert!(life(&h, way_back) < 1.0e6, "on the way to the caster");
    assert!(h.w.skills.shots().is_empty(), "it arrived");
}

#[test]
fn a_returning_missile_meets_a_foe_twice_and_leaves_a_wall() {
    let mut h = Hero::on(wind(), "piercingshot", &[], true);
    let near = dummy(&mut h, 1.4, 0.0);
    assert!(h.cast_at(1, 9.0, 0.0));
    assert_eq!(blows(&mut h, near, 2.5).len(), 2);
    assert!(h.w.skills.shots().is_empty());

    // A fallen caster calls nothing back.
    ready(&mut h);
    assert!(h.cast_at(1, 9.0, 0.0));
    h.run(0.8);
    strike_hero(&mut h, 1_000_000);
    h.w.tick();
    for _ in 0..30 {
        h.w.tick();
    }
    assert!(h.w.skills.shots().is_empty());
}

// ---------------------------------------------------------------------------------------------
// Openings

#[test]
fn a_foe_is_open_after_its_blow_while_stunned_or_winded_and_from_behind() {
    let mut h = Hero::on(needle(), "shadowfang", &[], false);
    let a = h.slot();
    let m = dummy(&mut h, 1.2, 0.0);
    let i = usize::from(m.slot);
    h.run(0.5);
    assert!(!shown(&h, a, m), "facing the hero, doing nothing");

    h.w.monsters.ai[i].cd = 0.0;
    let mut swinging = false;
    for _ in 0..80 {
        h.at_full_life();
        h.w.tick();
        let now = h.w.monsters.ai[i].action;
        if swinging && !now {
            break;
        }
        assert!(!now || !shown(&h, a, m), "not during the blow");
        swinging |= now;
    }
    assert!(swinging);
    h.w.monsters.ai[i].cd = 1.0e9;
    assert!(shown(&h, a, m), "after the blow");
    h.run(1.1);
    assert!(shown(&h, a, m));
    h.run(0.3);
    assert!(!shown(&h, a, m), "1.3 s");

    stun(&mut h, m, 0.5);
    assert!(shown(&h, a, m), "stunned");
    h.run(0.6);
    assert!(!shown(&h, a, m));
    h.w.monsters.ai[i].stun = 0.5;
    assert!(shown(&h, a, m), "winded");
    h.run(0.6);
    turn(&mut h, m, true);
    assert!(shown(&h, a, m), "from behind");
    // An avatar that reads no opening is shown none.
    let mut other = Hero::on(wind(), "longdraw", &[], false);
    let b = dummy(&mut other, 2.0, 0.0);
    turn(&mut other, b, true);
    assert!(other.w.openings_of(other.slot()).as_slice().is_empty());
}

#[test]
fn one_opening_a_foe_in_a_second_and_a_half_for_each_attacker() {
    let mut h = Hero::on(needle(), "twincut", &[], false);
    let a = h.slot();
    let sheet = h.w.avatars.sheet[h.i()];
    let b = h.w.join_avatar(&sheet, AT.0, AT.1 + 0.4).unwrap();
    let m = dummy(&mut h, 1.2, 0.0);
    stun(&mut h, m, 60.0);
    h.set(0.0);
    let first = swing(&mut h, a, 1, m);
    assert_eq!(first, [true, true], "both cuts of the cast share it");
    // `generate` 12 and 20 for the one opening.
    assert!(close(h.res(), 32.0), "{}", h.res());
    assert!(!shown(&h, a, m), "used");
    assert!(shown(&h, b, m), "the other still has its own");
    h.set(0.0);
    assert_eq!(swing(&mut h, a, 1, m), [false, false]);
    assert!(close(h.res(), 12.0), "{}", h.res());
    assert_eq!(swing(&mut h, b, 1, m), [true, true]);
    h.run(1.5);
    assert!(shown(&h, a, m));
    assert_eq!(swing(&mut h, a, 1, m), [true, true]);
}

#[test]
fn open_only_never_crits_elsewhere_and_turns_its_chance_into_crit_damage() {
    let mut h = Hero::on(needle(), "twincut", &[], false);
    let a = h.slot();
    let m = dummy(&mut h, 1.2, 0.0);
    for _ in 0..20 {
        assert_eq!(swing(&mut h, a, 1, m), [false, false]);
        turn(&mut h, m, false);
    }
    let ctx = ctx_at(&h, needle(), "twincut", m, &[]);
    let shut = openings::blow(&h.w, &ctx, Debtor::Monster(m));
    assert!(!shut.open && shut.crit < -1.0 && close(shut.crit_more, 0.0));
    stun(&mut h, m, 5.0);
    let open = openings::blow(&h.w, &ctx, Debtor::Monster(m));
    let d = &h.w.avatars.build[h.i()].derived;
    assert!(open.open && open.crit > 1.0);
    // The avatar's chance and what the cast would have added (Steady, at full Breath).
    let chance = d.crit_chance + ctx.crit;
    assert!(
        close(open.crit_more * d.crit_mult, chance),
        "{} {chance}",
        open.crit_more
    );
}

#[test]
fn on_an_opening_all_the_cuts_go_to_one_foe() {
    let mut h = Hero::on(needle(), "shadowfang", &[], false);
    let foes = [
        dummy(&mut h, 1.4, 0.0),
        dummy(&mut h, 1.4, 0.8),
        dummy(&mut h, 1.4, -0.8),
    ];
    let cuts = |h: &mut Hero, aimed: MonsterRef| {
        ready(h);
        h.run(1.6);
        let mut got = [0; 3];
        let (x, z) = h.foe_at(aimed);
        h.w.apply(&[ZoneCommand {
            avatar: h.slot(),
            kind: ZoneCommandKind::Cast(CastRequest {
                slot: 1,
                target: Some(aimed),
                point: Some((x, z)),
            }),
        }]);
        for _ in 0..10 {
            h.at_full_life();
            h.w.tick();
            for (n, &m) in got.iter_mut().zip(&foes) {
                *n += crits(h, m).len();
            }
        }
        let i = h.i();
        h.w.avatars.act[i].target = None;
        got
    };
    for &m in &foes {
        turn(&mut h, m, false);
    }
    assert_eq!(cuts(&mut h, foes[0]), [1, 1, 1], "none open: spread");
    stun(&mut h, foes[2], 5.0);
    assert_eq!(cuts(&mut h, foes[0]), [0, 0, 3]);
}

#[test]
fn a_player_is_open_after_an_evade_to_a_skill_that_opted_in() {
    let mut h = Hero::on(needle(), "shadowfang", &[], false);
    let a = h.slot();
    let b = rival(&mut h, 1.2);
    let there = |h: &Hero| h.w.openings_of(a).as_slice().contains(&Debtor::Avatar(b));
    assert!(!there(&h));
    skills::want_evade(&mut h.w, usize::from(b), 0.0, 1.0);
    h.run(0.1);
    assert!(!there(&h), "still untouchable");
    h.run(0.4);
    assert!(there(&h));
    h.run(1.3);
    assert!(!there(&h));

    // A skill without `players` has no openings on one.
    skills::want_evade(&mut h.w, usize::from(b), 0.0, -1.0);
    h.run(4.5);
    skills::want_evade(&mut h.w, usize::from(b), 0.0, 1.0);
    h.run(0.5);
    let m = dummy(&mut h, 3.0, 0.0);
    let mut ctx = ctx_at(&h, needle(), "twincut", m, &[]);
    assert!(openings::blow(&h.w, &ctx, Debtor::Avatar(b)).open);
    // Hawk's Eye is a buff, which has no `players`.
    ctx.skill = SkillId(needle().skills.find("hawkseye").unwrap() as u16);
    assert!(!openings::blow(&h.w, &ctx, Debtor::Avatar(b)).open);
}

/// A second player `dx` east, both free to fight.
pub(super) fn rival(h: &mut Hero, dx: f32) -> u16 {
    let mut sheet = h.w.avatars.sheet[h.i()];
    sheet.level = 50;
    let b = h.w.join_avatar(&sheet, AT.0 + dx, AT.1).unwrap();
    for (slot, key) in [(h.slot(), 100), (b, 101)] {
        h.w.set_pvp(
            slot,
            &PvpRestore {
                mode: PkMode::Party as u8,
                key,
                ..PvpRestore::default()
            },
        );
    }
    h.w.tick();
    b
}

#[test]
fn a_dash_through_makes_the_blow_on_its_way_miss_and_opens_the_foe() {
    let mut h = Hero::on(needle(), "tumble", &["twincut"], false);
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
    swing(&mut h, a, 1, m);
    assert!(h.at().0 > h.foe_at(m).0 + 0.8, "past it: {:?}", h.at());
    assert!(close(h.hp(), hp), "the swing missed");
    assert!(life(&h, m) < 1.0e6, "the dash struck on the way");

    // Another foe's blow that comes while the hero slips misses and opens that foe.
    let other = dummy(&mut h, 4.0, 0.0);
    let o = usize::from(other.slot);
    h.run(2.0);
    teleport(&mut h, 3.0, 0.0);
    turn(&mut h, other, false);
    assert!(!shown(&h, a, other));
    let ctx = ctx_at(&h, needle(), "tumble", other, &[]);
    openings::slip(&mut h.w, &ctx);
    h.w.monsters.ai[o].target = a;
    h.w.monsters.ai[o].state = AiState::Attack;
    let hp = h.hp();
    combat::maul(&mut h.w, o);
    assert!(close(h.hp(), hp));
    turn(&mut h, other, false);
    assert!(shown(&h, a, other));
}

#[test]
fn a_blow_after_the_slip_opens_nobody() {
    let mut h = Hero::on(needle(), "tumble", &[], false);
    let a = h.slot();
    let m = dummy(&mut h, 1.2, 0.0);
    let ctx = ctx_at(&h, needle(), "tumble", m, &[]);
    openings::slip(&mut h.w, &ctx);
    h.run(0.5);
    let i = h.i();
    h.w.avatars.life[i].invuln = 1.0;
    h.w.monsters.ai[usize::from(m.slot)].target = a;
    combat::maul(&mut h.w, usize::from(m.slot));
    turn(&mut h, m, false);
    assert!(!shown(&h, a, m));
}

// ---------------------------------------------------------------------------------------------
// Cost and replay

#[test]
fn footwork_and_openings_do_not_allocate_and_replay_to_the_same_state() {
    let run = |db: &'static ContentDb, load: &[&str], count: bool| {
        let mut h = Hero::on(db, load[0], &[], false);
        for (n, skill) in load.iter().enumerate() {
            for k in 0..4 {
                let m = post(&mut h, 1.5 + k as f32, (k % 3) as f32 - 1.0);
                if (n + k) % 2 == 0 {
                    stun(&mut h, m, 3.0);
                }
            }
            take_up(&mut h, db, skill);
            h.set(100.0);
            teleport(&mut h, 0.0, 0.0);
            stick(&mut h, if n % 2 == 0 { 1.0 } else { 0.0 }, 0.0);
            h.w.tick();
            let cmd = [ZoneCommand {
                avatar: h.slot(),
                kind: ZoneCommandKind::Cast(CastRequest {
                    slot: 1,
                    target: None,
                    point: Some((AT.0 + 4.0, AT.1)),
                }),
            }];
            for t in 0..50 {
                h.at_full_life();
                let info = measure(|| {
                    if t == 5 {
                        h.w.apply(&cmd);
                    }
                    h.w.tick();
                    std::hint::black_box(h.w.openings_of(h.slot()));
                });
                assert!(
                    !count || info.count_total == 0,
                    "{skill}, tick {t}: {info:?}"
                );
            }
        }
        h.w.state_hash()
    };
    for (db, load) in [
        (
            wind(),
            ["longdraw", "piercingshot", "longdraw", "piercingshot"],
        ),
        (needle(), ["shadowfang", "tumble", "twincut", "shadowfang"]),
    ] {
        assert_eq!(run(db, &load, true), run(db, &load, false));
    }
}

// ---------------------------------------------------------------------------------------------
// What upgrade forks hang on it

#[test]
fn an_open_blow_may_use_another_coefficient_and_split_its_cuts() {
    let mut h = Hero::on(needle(), "shadowfang", &[], false);
    let foes = [
        dummy(&mut h, 1.4, 0.0),
        dummy(&mut h, 1.4, 0.9),
        dummy(&mut h, 4.5, 0.0),
    ];
    stun(&mut h, foes[0], 5.0);
    let cut = [
        ("hits", 1.0),
        ("targets", 6.0),
        ("focusCuts", 3.0),
        ("focusNext", 4.0),
    ];
    let mut ctx = ctx_at(&h, needle(), "shadowfang", foes[0], &cut);
    // A cast of its own, whose blows share its openings.
    ctx.serial = 7;
    behaviors::fire(&mut h.w, &ctx, fang());
    assert_eq!(foes.map(|m| crits(&h, m).len()), [3, 3, 0]);

    // `coefOpen` in an opening, `coef` outside one.
    let m = dummy(&mut h, 1.4, -0.9);
    let deep = [("coef", 1.0), ("coefOpen", 4.0)];
    let ctx = ctx_at(&h, needle(), "shadowfang", m, &deep);
    let b = openings::blow(&h.w, &ctx, Debtor::Monster(m));
    let k = h.w.skills.keys;
    assert_eq!(openings::coef(&h.w, &ctx, &b, k.coef), k.coef);
    stun(&mut h, m, 5.0);
    let b = openings::blow(&h.w, &ctx, Debtor::Monster(m));
    assert_eq!(openings::coef(&h.w, &ctx, &b, k.coef), k.coef_open);
}

fn fang() -> &'static SkillDef {
    let id = needle().skills.find("shadowfang").unwrap();
    needle().skills.get(id).unwrap()
}

#[test]
fn a_veil_holds_foes_open_and_a_marked_next_strike_needs_nothing() {
    let mut h = Hero::on(needle(), "shadowfang", &[], false);
    let a = h.slot();
    let (inside, outside) = (dummy(&mut h, 1.5, 0.0), dummy(&mut h, 8.0, 0.0));
    let ctx = ctx_at(&h, needle(), "shadowfang", inside, &[("veilDur", 3.0)]);
    openings::forks::fired(&mut h.w, &ctx, fang());
    h.run(1.0);
    assert!(shown(&h, a, inside) && !shown(&h, a, outside));
    h.run(2.2);
    assert!(!shown(&h, a, inside));

    let ctx = ctx_at(&h, needle(), "shadowfang", inside, &[("openNext", 3.0)]);
    openings::forks::fired(&mut h.w, &ctx, fang());
    assert!(shown(&h, a, outside), "whomever it lands on first");
    let strike = ctx_at(&h, needle(), "twincut", outside, &[]);
    let b = openings::blow(&h.w, &strike, Debtor::Monster(outside));
    openings::take(&mut h.w, &strike, &b);
    assert!(b.open && !shown(&h, a, inside), "one strike");
}

#[test]
fn an_opening_after_a_leap_readies_it_or_pulls_back() {
    let mut h = Hero::on(needle(), "grapple", &[], false);
    let id = SkillId(needle().skills.find("grapple").unwrap() as u16);
    let m = dummy(&mut h, 1.5, 0.0);
    let leap = [
        ("openReady", 1.5),
        ("openReadyEvery", 6.0),
        ("openReadyMax", 3.0),
        ("openBack", 3.0),
        ("openBackSafe", 0.3),
    ];
    let ctx = ctx_at(&h, needle(), "grapple", m, &leap);
    teleport(&mut h, -5.0, 0.0);
    openings::forks::fired(&mut h.w, &ctx, needle().skills.get(id.index()).unwrap());
    teleport(&mut h, 0.0, 0.0);
    openings::forks::landed(&mut h.w, &ctx);
    let i = h.i();
    let ord = usize::from(h.w.skills.ordinal[id.index()]);
    h.w.skills.avatars[i].cooldowns[ord] = 200;
    stun(&mut h, m, 5.0);
    let strike = ctx_at(&h, needle(), "twincut", m, &[]);
    let b = openings::blow(&h.w, &strike, Debtor::Monster(m));
    openings::take(&mut h.w, &strike, &b);
    assert_eq!(h.w.skills.avatars[i].cooldowns[ord], 0);
    h.run(0.5);
    assert!(h.at().0 < AT.0 - 4.0, "pulled back: {:?}", h.at());

    // The same foe readies it once in six seconds.
    teleport(&mut h, 0.0, 0.0);
    h.run(1.6);
    openings::forks::landed(&mut h.w, &ctx);
    h.w.skills.avatars[i].cooldowns[ord] = 200;
    let b = openings::blow(&h.w, &strike, Debtor::Monster(m));
    assert!(b.open);
    openings::take(&mut h.w, &strike, &b);
    assert!(h.w.skills.avatars[i].cooldowns[ord] > 0);
}

#[test]
fn a_slip_a_blow_missed_is_ready_at_once_and_one_none_missed_waits_longer() {
    let mut h = Hero::on(needle(), "tumble", &[], false);
    let id = SkillId(needle().skills.find("tumble").unwrap() as u16);
    let ord = usize::from(h.w.skills.ordinal[id.index()]);
    let i = h.i();
    let a = h.slot();
    let m = dummy(&mut h, 3.0, 0.0);
    let fork = [("slipReady", 6.0), ("slipOpen", 2.0), ("slipIdle", 3.0)];
    let ctx = ctx_at(&h, needle(), "tumble", m, &fork);
    openings::slip(&mut h.w, &ctx);
    h.w.skills.avatars[i].cooldowns[ord] = 100;
    h.w.monsters.ai[usize::from(m.slot)].target = a;
    combat::maul(&mut h.w, usize::from(m.slot));
    assert_eq!(h.w.skills.avatars[i].cooldowns[ord], 0);
    h.run(1.8);
    assert!(shown(&h, a, m), "two seconds");
    h.run(0.3);
    assert!(!shown(&h, a, m));

    openings::slip(&mut h.w, &ctx);
    h.w.skills.avatars[i].cooldowns[ord] = 100;
    h.run(0.5);
    // 100 ticks, ten run, and 60 more.
    assert_eq!(h.w.skills.avatars[i].cooldowns[ord], 150);

    // `slipFoes`: the swings of those on the way miss too.
    let near = dummy(&mut h, 1.2, 0.3);
    let n = usize::from(near.slot);
    h.w.monsters.ai[n].target = a;
    h.w.monsters.ai[n].action = true;
    h.w.monsters.ai[n].struck = false;
    let ctx = ctx_at(&h, needle(), "tumble", m, &[("slipFoes", 3.0)]);
    openings::slip(&mut h.w, &ctx);
    assert!(h.w.monsters.ai[n].struck);
}

#[test]
fn a_missile_may_come_back_twice_or_when_its_caster_stands() {
    let mut h = Hero::on(wind(), "piercingshot", &[], false);
    let m = dummy(&mut h, 1.4, 0.0);
    let shot = ctx_at(&h, wind(), "piercingshot", m, &[("returns", 2.0)]);
    let def = |key: &str| {
        let id = wind().skills.find(key).unwrap();
        wind().skills.get(id).unwrap()
    };
    behaviors::fire(&mut h.w, &shot, def("piercingshot"));
    h.run(1.6);
    assert_eq!(h.w.skills.shots().len(), 1);
    teleport(&mut h, 0.0, 6.0);
    h.run(2.0);
    assert!(h.w.skills.shots().is_empty(), "back twice and there");

    teleport(&mut h, 0.0, 0.0);
    stick(&mut h, 0.0, 1.0);
    let wait = [
        ("returnAfter", 6.0),
        ("returnStill", 1.0),
        ("returnPerS", 0.12),
        ("returnMax", 0.6),
    ];
    let shot = ctx_at(&h, wind(), "piercingshot", m, &wait);
    behaviors::fire(&mut h.w, &shot, def("piercingshot"));
    h.run(2.0);
    assert!(h.w.skills.shots()[0].back.waiting, "its caster walks");
    stick(&mut h, 0.0, 0.0);
    h.run(0.8);
    assert!(h.w.skills.shots()[0].back.waiting);
    h.run(0.4);
    // Called back: it flies, or has arrived.
    assert!(h.w.skills.shots().iter().all(|s| s.back.turn <= 0.0));
}
