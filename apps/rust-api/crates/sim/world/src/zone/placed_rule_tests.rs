//! Rods, cords, lines, what is laid again, waiting doses and the bursting Barrier
//! (`docs/specs/mmo.md` §15.15, issue #403) on a fixture: the shipped content with a few rows of the
//! Emberwright and the Strider set to numbers of the tests' own.

use std::sync::OnceLock;

use allocation_counter::measure;
use rb_sim_content::combat::{Behavior, ParamDef, SkillDef, Targeting};
use rb_sim_content::common::Element;
use rb_sim_content::ids::{ParamId, SkillId};
use rb_sim_content::{ContentDb, Table};

use super::skill_rule_tests::{AT, Hero, db, near, status_id};
use super::warden_tests::{POST, barrier, life, post, strike_hero};
use crate::rpg::stats::StatId;
use crate::zone::state::{MonsterRef, NONE};
use crate::zone::systems::pvp::{PkMode, PvpRestore};
use crate::zone::systems::skills::{Aim, CastRequest};
use crate::zone::systems::{behaviors, combat, laid, placed, rods, skills, tally};
use crate::zone::world::{ZoneCommand, ZoneCommandKind, ZoneEventKind, event_flags};

mod forks;

/// The names this fixture adds to `content/params.json`, which has none of them until a row of the
/// content uses it.
const NAMES: [&str; 55] = [
    "rod",
    "atTarget",
    "rodJump",
    "toRod",
    "rodSnap",
    "rodStrikes",
    "coefTriangle",
    "triangleWidth",
    "ownCross",
    "cord",
    "crossMax",
    "layAgain",
    "layAgainMax",
    "coefStep",
    "tallyHeld",
    "laid",
    "coefBreak",
    "breakRadius",
    "asBeam",
    "snapFreeze",
    "snapRadius",
    "crossbar",
    "strikeLines",
    "strikeReach",
    "rodUses",
    "rodRestrike",
    "bareJumps",
    "rodBounce",
    "bounceMult",
    "bounceMax",
    "eachRod",
    "eachLaid",
    "eachRadius",
    "eachMax",
    "asTrap",
    "rodLink",
    "coefLink",
    "rodFork",
    "forkMult",
    "rodSwap",
    "rodBring",
    "heldCut",
    "tallySplit",
    "tallySplitMax",
    "crossStay",
    "snagPull",
    "splash",
    "splashAt",
    "splashTo",
    "splashMax",
    "splashRange",
    "springs",
    "layUnder",
    "layDoses",
    "layDoseRange",
];

fn param(db: &ContentDb, key: &str) -> ParamId {
    ParamId(db.params.find(key).expect(key) as u16)
}

fn set(db: &ContentDb, s: &mut SkillDef, params: &[(&str, f32)]) {
    for &(key, v) in params {
        let id = param(db, key);
        s.params.0.retain(|(k, _)| *k != id);
        s.params.0.push((id, v));
    }
    s.params.0.sort_by_key(|(k, _)| *k);
}

const DOSE: [(&str, f32); 4] = [
    ("tally", 1.0),
    ("tallyMax", 10.0),
    ("tallyLife", 60.0),
    ("tallyKind", 1.0),
];

/// The rows of the tests' own.
fn fixture() -> &'static ContentDb {
    static DB: OnceLock<ContentDb> = OnceLock::new();
    DB.get_or_init(|| {
        let mut new = db().clone();
        let mut params = new.params.rows().to_vec();
        for name in NAMES {
            if new.params.find(name).is_none() {
                params.push(ParamDef {
                    key: name.to_owned(),
                });
            }
        }
        new.params = Table::new(params);
        let old = new.clone();
        let mut rows = old.skills.rows().to_vec();
        let find = |key: &str| old.skills.find(key).expect(key);
        // A new row of the class of `from`, its parameters the test's alone.
        let row = |from: &str, key: &str, behavior: Behavior, targeting: Targeting, range: f32| {
            let mut s = old.skills.rows()[find(from)].clone();
            s.key = key.to_owned();
            s.behavior = behavior;
            s.targeting = targeting;
            s.range = range;
            s.status = None;
            s.params.0.clear();
            s
        };

        let mut nib = row(
            "chainlightning",
            "set_nib",
            Behavior::Place,
            Targeting::Enemy,
            11.0,
        );
        set(
            &old,
            &mut nib,
            &[
                ("rod", 1.0),
                ("atTarget", 1.0),
                ("lineDur", 30.0),
                ("lineMax", 2.0),
                ("charges", 2.0),
                ("cooldown", 30.0),
                ("castTime", 0.2),
                ("coefTriangle", 1.0),
            ],
        );
        let mut back = row(
            "galestep",
            "back_to_nib",
            Behavior::Dash,
            Targeting::Direction,
            14.0,
        );
        set(
            &old,
            &mut back,
            &[("toRod", 1.0), ("distance", 14.0), ("speed", 30.0)],
        );
        let mut rule = row(
            "chainlightning",
            "frost_rule",
            Behavior::Place,
            Targeting::Ground,
            12.0,
        );
        rule.element = Element::Frost;
        set(
            &old,
            &mut rule,
            &[
                ("length", 8.0),
                ("across", 1.0),
                ("lineDur", 30.0),
                ("lineMax", 2.0),
                ("chill", 0.22),
                ("slow", 0.3),
                ("ownCross", 1.0),
            ],
        );
        let mut cord = row(
            "snaretrap",
            "trip_cord",
            Behavior::Place,
            Targeting::Enemy,
            14.0,
        );
        set(&old, &mut cord, &DOSE);
        set(
            &old,
            &mut cord,
            &[
                ("cord", 1.0),
                ("lineDur", 30.0),
                ("crossMax", 4.0),
                ("stun", 0.5),
            ],
        );
        let mut end = row("hawkseye", "dead_end", Behavior::Buff, Targeting::Own, 0.0);
        set(&old, &mut end, &[("layAgain", 8.0), ("layAgainMax", 6.0)]);
        // A skill the content has by now takes the test's numbers in its place.
        for s in [nib, back, rule, cord, end] {
            match old.skills.find(&s.key) {
                Some(i) => rows[i] = s,
                None => rows.push(s),
            }
        }

        let chain = find("chainlightning");
        set(
            &old,
            &mut rows[chain],
            &[
                ("rodJump", 1.0),
                ("jumps", 4.0),
                ("jumpRange", 6.0),
                ("falloff", 0.1),
            ],
        );
        let ring = find("stormring");
        set(&old, &mut rows[ring], &[("rodSnap", 3.0)]);
        let call = find("stormcall");
        set(
            &old,
            &mut rows[call],
            &[("rodStrikes", 2.0), ("count", 4.0), ("unitsPerCount", 0.0)],
        );
        let ward = find("frostward");
        set(
            &old,
            &mut rows[ward],
            &[
                ("vent", 0.0),
                ("freeze", 0.0),
                ("coef", 0.0),
                ("barrierPct", 0.2),
                ("barrierDur", 5.0),
                ("coefBreak", 2.0),
                ("breakRadius", 4.0),
                ("cooldown", 0.0),
            ],
        );
        let thorn = find("thornshot");
        set(&old, &mut rows[thorn], &DOSE);
        set(
            &old,
            &mut rows[thorn],
            &[("coefStep", 0.5), ("poison", 0.0)],
        );
        let rain = find("rainofarrows");
        set(&old, &mut rows[rain], &DOSE);
        set(&old, &mut rows[rain], &[("tallyHeld", 1.0), ("cost", 0.0)]);
        let snare = find("snaretrap");
        set(
            &old,
            &mut rows[snare],
            &[("root", 0.0), ("mark", 0.0), ("cooldown", 0.0)],
        );
        let caltrops = find("caltrops");
        set(
            &old,
            &mut rows[caltrops],
            &[
                ("laid", 1.0),
                ("slow", 0.0),
                ("vuln", 0.0),
                ("duration", 20.0),
            ],
        );
        let venom = find("venomburst");
        set(
            &old,
            &mut rows[venom],
            &[("cash", 1.0), ("coefCash", 0.3), ("cost", 0.0)],
        );
        for s in &mut rows {
            if ["trip_cord", "thornshot", "snaretrap", "frost_rule"].contains(&s.key.as_str()) {
                s.players = true;
            }
        }
        new.skills = Table::new(rows);
        new
    })
}

fn hero(skill: &str) -> Hero {
    Hero::on(fixture(), skill, &[], false)
}

fn skill(key: &str) -> SkillId {
    SkillId(fixture().skills.find(key).expect(key) as u16)
}

/// Another skill in bar slot 1, ready.
fn take_up(h: &mut Hero, key: &str) {
    let mut sheet = h.w.avatars.sheet[h.i()];
    sheet.bar[1] = Some(skill(key));
    h.w.set_sheet(h.slot(), &sheet);
    let i = h.i();
    h.w.skills.avatars[i].cooldowns = Default::default();
    h.w.avatars.act[i].cast = None;
}

/// Casts bar slot 1 at foe `m` and runs that tick.
fn cast_on(h: &mut Hero, m: MonsterRef) {
    h.w.apply(&[ZoneCommand {
        avatar: h.slot(),
        kind: ZoneCommandKind::Cast(CastRequest {
            slot: 1,
            target: Some(m),
            point: None,
        }),
    }]);
    h.w.tick();
}

/// The cast of skill `key` as the hero would make it, aimed at `dx, dz`.
fn ctx(h: &Hero, key: &str, dx: f32, dz: f32) -> skills::CastCtx {
    let mv = h.w.avatars.mv[h.i()];
    let (x, z) = (AT.0 + dx, AT.1 + dz);
    let d = rb_sim_math::sqrt(rb_sim_math::len2(x - mv.x, z - mv.z)).max(1.0e-3);
    let aim = Aim {
        x,
        z,
        dir_x: (x - mv.x) / d,
        dir_z: (z - mv.z) / d,
        target: None,
    };
    skills::free_ctx(&h.w, h.slot(), skill(key), aim).unwrap()
}

/// A rod `dx, dz` from the start point.
fn rod(h: &mut Hero, dx: f32, dz: f32) {
    let c = ctx(h, "set_nib", dx, dz);
    let at = (AT.0 + dx, AT.1 + dz);
    placed::lay(&mut h.w, &c, at, at);
}

/// The marks of the hero, from the start point.
fn marks(h: &Hero) -> Vec<((f32, f32), (f32, f32))> {
    let from = |p: (f32, f32)| (p.0 - AT.0, p.1 - AT.1);
    h.w.placed(h.slot())
        .map(|m| (from(m.from), from(m.to)))
        .collect()
}

/// Puts monster `m` at `dx, dz` and gives the marks a look at its way there.
fn walk(h: &mut Hero, m: MonsterRef, dx: f32, dz: f32) {
    let i = usize::from(m.slot);
    (h.w.monsters.pos[i].x, h.w.monsters.pos[i].z) = (AT.0 + dx, AT.1 + dz);
    h.run(0.25);
}

/// A [`post`] that stays where it is put.
fn stake(h: &mut Hero, dx: f32, dz: f32) -> MonsterRef {
    let m = post(h, dx, dz);
    let id = h.w.keys.s.rooted;
    crate::zone::systems::status::apply_monster(
        &mut h.w,
        usize::from(m.slot),
        id,
        600.0,
        0.0,
        1,
        None,
    );
    m
}

/// What the hero dealt to `m` in `seconds`: blows and payouts.
fn dealt(h: &mut Hero, m: MonsterRef, seconds: f32) -> (Vec<u32>, u32) {
    let (mut blows, mut paid) = (Vec::new(), 0);
    for _ in 0..(seconds * 20.0).ceil() as u32 {
        h.run(0.05);
        for e in h.w.events() {
            if e.kind == ZoneEventKind::Damage
                && e.other == m.slot
                && e.flags & event_flags::TO_MONSTER != 0
            {
                if e.flags & event_flags::DOT != 0 {
                    paid += e.value;
                } else {
                    blows.push(e.value);
                }
            }
        }
    }
    (blows, paid)
}

fn debt(h: &Hero, m: MonsterRef) -> u8 {
    tally::on_monster(&h.w, h.i(), usize::from(m.slot))
}

/// Writes one dose on `m` with a hit of Thorn Shot's cast.
fn dose(h: &mut Hero, m: MonsterRef) {
    let c = ctx(h, "thornshot", 4.0, 0.0);
    tally::struck(&mut h.w, &c, usize::from(m.slot), true, 0.0);
}

/// A second player `dx, dz` from the start, both free to fight.
fn rival(h: &mut Hero, dx: f32, dz: f32) -> u16 {
    let mut sheet = h.w.avatars.sheet[h.i()];
    sheet.level = 50;
    let b = h.w.join_avatar(&sheet, AT.0 + dx, AT.1 + dz).unwrap();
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

// ---------------------------------------------------------------------------------------------
// Rods

#[test]
fn a_rod_goes_down_at_the_foe_or_at_the_feet_two_charges_and_two_at_most() {
    let mut h = hero("set_nib");
    let m = stake(&mut h, 6.0, 2.0);
    cast_on(&mut h, m);
    h.run(0.5);
    assert_eq!(marks(&h), [((6.0, 2.0), (6.0, 2.0))]);
    // Nobody to aim at: at the feet. The second charge.
    assert!(h.cast_at(1, 3.0, 0.0));
    h.run(0.5);
    assert_eq!(marks(&h)[1], ((0.0, 0.0), (0.0, 0.0)));
    assert!(!h.cast_at(1, 3.0, 0.0), "both charges are used");
    take_up(&mut h, "set_nib");
    assert!(h.cast_at(1, 3.0, 0.0));
    h.run(0.5);
    assert_eq!(marks(&h).len(), 2, "the oldest went");
}

#[test]
fn a_chain_jumps_through_a_rod_once_and_the_rod_renews_its_falloff() {
    // The second foe is out of a jump's reach; a rod between them is not.
    let run = |with_rod: bool| {
        let mut h = hero("chainlightning");
        let first = stake(&mut h, 5.0, 0.0);
        let far = stake(&mut h, 5.0, 10.0);
        let farther = stake(&mut h, 5.0, 14.0);
        if with_rod {
            rod(&mut h, 5.0, 5.0);
        }
        cast_on(&mut h, first);
        let mut hurt = [0.0; 3];
        let mut arcs = 0;
        for _ in 0..20 {
            h.run(0.05);
            let at = (AT.0 + 5.0, AT.1 + 5.0);
            arcs +=
                h.w.events()
                    .iter()
                    .filter(|e| e.kind == ZoneEventKind::Chain && near((e.a, e.b), at, 0.01))
                    .count();
        }
        for (v, m) in hurt.iter_mut().zip([first, far, farther]) {
            *v = POST - life(&h, m);
        }
        (hurt, arcs)
    };
    let (bare, none) = run(false);
    assert!(bare[0] > 0.0 && bare[1] == 0.0 && bare[2] == 0.0);
    assert_eq!(none, 0);
    let (through, arcs) = run(true);
    assert_eq!(arcs, 1, "once a cast");
    assert!(through[1] > through[0] * 0.5, "renewed: {through:?}");
    assert!(
        through[2] < through[1] * 0.5,
        "then it falls off again: {through:?}"
    );
}

#[test]
fn a_chain_passes_two_rods_to_reach_a_foe_and_no_foe_twice() {
    let mut h = hero("chainlightning");
    let first = stake(&mut h, 5.0, 0.0);
    let far = stake(&mut h, 5.0, 15.0);
    rod(&mut h, 5.0, 5.0);
    rod(&mut h, 5.0, 10.0);
    cast_on(&mut h, first);
    let (blows, _) = dealt(&mut h, first, 1.0);
    assert!(blows.len() <= 1, "no foe twice: {blows:?}");
    assert!(life(&h, far) < POST);
}

#[test]
fn a_dash_flies_to_the_farther_rod_and_pulls_it_up() {
    let mut h = hero("back_to_nib");
    assert!(!h.cast_at(1, 4.0, 0.0), "no rod, no cast");
    rod(&mut h, 3.0, 0.0);
    rod(&mut h, 0.0, 9.0);
    assert!(h.cast_at(1, 4.0, 0.0));
    h.run(0.6);
    let end = h.at();
    assert!(near(end, (AT.0, AT.1 + 9.0), 0.8), "{end:?}");
    assert_eq!(marks(&h), [((3.0, 0.0), (3.0, 0.0))]);
}

#[test]
fn a_zone_cast_beside_a_rod_stays_on_it() {
    let area = |rod_at: f32| {
        let mut h = hero("stormring");
        rod(&mut h, rod_at, 0.0);
        assert!(h.cast());
        h.run(0.5);
        let i = h.i();
        h.w.avatars.mv[i].z += 5.0;
        h.run(0.5);
        let a = h.w.skills().areas()[0];
        (a.x - AT.0, a.z - AT.1)
    };
    assert_eq!(area(2.0), (2.0, 0.0), "3 m: it stays on the rod");
    assert!(area(5.0).1 > 4.0, "farther: it follows the caster");
}

#[test]
fn the_first_strikes_of_a_blast_fall_on_the_rods() {
    let mut h = hero("stormcall");
    stake(&mut h, -4.0, 0.0);
    rod(&mut h, 9.0, 3.0);
    rod(&mut h, 9.0, -3.0);
    let c = ctx(&h, "stormcall", 4.0, 0.0);
    let def = fixture().skills.get(c.skill.index()).unwrap();
    behaviors::fire(&mut h.w, &c, def);
    let at: Vec<(f32, f32)> =
        h.w.skills()
            .blasts()
            .iter()
            .map(|b| (b.x - AT.0, b.z - AT.1))
            .collect();
    assert_eq!(at.len(), 4);
    assert_eq!(&at[..2], [(9.0, 3.0), (9.0, -3.0)]);
    assert!(
        at[2..].iter().all(|p| p.0 < 0.0),
        "the rest on the foe: {at:?}"
    );
}

#[test]
fn full_resource_runs_lightning_once_along_the_triangle_of_two_rods() {
    let run = |rods_down: usize| {
        let mut h = hero("set_nib");
        // On the side between the rods, inside the triangle, and outside it.
        let on = stake(&mut h, 8.0, 4.0);
        let inside = stake(&mut h, 5.0, 3.0);
        let off = stake(&mut h, 12.0, 4.0);
        for &(x, z) in [(8.0, 0.0), (8.0, 8.0)].iter().take(rods_down) {
            rod(&mut h, x, z);
        }
        let i = h.i();
        h.w.avatars.build[i].totals.add[StatId::VentAtFull.index()] = 50.0;
        h.set(99.0);
        combat::gain(&mut h.w, i, 5.0, false);
        let (on_hits, _) = dealt(&mut h, on, 0.2);
        (
            on_hits.len(),
            life(&h, inside) < POST,
            life(&h, off) < POST,
            h.res(),
        )
    };
    let (hits, inside, off, left) = run(2);
    assert_eq!((hits, inside, off), (1, false, false));
    assert!((left - 50.0).abs() < 2.5, "{left}");
    assert_eq!(run(1).0, 0, "one rod makes no triangle");
}

// ---------------------------------------------------------------------------------------------
// Lines and cords

#[test]
fn a_cold_line_chills_and_slows_who_crosses_and_tells_of_its_caster_dashing_across() {
    let mut h = hero("frost_rule");
    assert!(h.cast_at(1, 3.0, 0.0));
    h.run(1.0);
    let m = post(&mut h, 6.0, 0.0);
    h.run(0.25);
    walk(&mut h, m, 1.0, 0.0);
    assert!(h.foe_has(m, "chill") && h.foe_has(m, "slow"));
    assert_eq!(life(&h, m), POST, "no `coefCross`, no damage");
    let i = h.i();
    // Walking across is no event.
    (h.w.avatars.mv[i].x, h.w.avatars.mv[i].z) = (AT.0 + 4.0, AT.1);
    h.run(0.3);
    assert_eq!(h.w.skills.crossings.last[i], None);
    take_up(&mut h, "galestep");
    h.set(50.0);
    assert!(h.cast_at(1, 0.0, 0.0));
    h.run(0.4);
    let beat = h.w.skills.crossings.last[i].expect("a dash across");
    assert_eq!(
        (beat.element, beat.line),
        (Element::Fire, skill("frost_rule"))
    );
}

#[test]
fn a_trip_cord_runs_to_the_feet_and_is_spent_on_the_first_four_across() {
    let mut h = hero("trip_cord");
    let target = stake(&mut h, 10.0, 0.0);
    cast_on(&mut h, target);
    h.run(0.8);
    assert_eq!(marks(&h), [((10.0, 0.0), (0.0, 0.0))]);
    let foes: Vec<_> = (0..5).map(|i| post(&mut h, 2.0 + i as f32, 4.0)).collect();
    h.run(0.3);
    let mut caught = Vec::new();
    for (i, &m) in foes.iter().enumerate() {
        walk(&mut h, m, 2.0 + i as f32, -4.0);
        caught.push((h.foe_has(m, "stun"), debt(&h, m)));
        // The same foe again counts no more.
        walk(&mut h, m, 2.0 + i as f32, 4.0);
        if i < 3 {
            assert_eq!(debt(&h, m), 1);
        }
    }
    assert_eq!(caught[..4], [(true, 1); 4]);
    assert_eq!(caught[4], (false, 0), "spent");
    assert!(marks(&h).is_empty());
}

// ---------------------------------------------------------------------------------------------
// Laid again

#[test]
fn what_springs_is_laid_again_six_times_in_all_traps_and_cords() {
    let mut h = hero("snaretrap");
    let c = ctx(&h, "snaretrap", 6.0, 0.0);
    let def = fixture().skills.get(c.skill.index()).unwrap();
    behaviors::fire(&mut h.w, &c, def);
    take_up(&mut h, "dead_end");
    assert!(h.cast());
    h.run(0.6);
    let i = h.i();
    assert_eq!(laid::again_left(&h.w, i), 6);
    let m = stake(&mut h, 6.0, 0.0);
    let (blows, _) = dealt(&mut h, m, 6.5);
    assert_eq!(blows.len(), 7, "the trap and six laid again: {blows:?}");
    assert!(h.w.skills().traps().is_empty());
    assert_eq!(laid::again_left(&h.w, i), 0);

    // A cord that is spent is laid again with all its crossings.
    take_up(&mut h, "dead_end");
    assert!(h.cast());
    h.run(0.6);
    let mut c = ctx(&h, "trip_cord", 10.0, 0.0);
    c.params.set(param(fixture(), "crossMax"), 1.0);
    placed::lay(&mut h.w, &c, (AT.0 + 10.0, AT.1), AT);
    let foes: Vec<_> = (0..2).map(|i| post(&mut h, 3.0 + i as f32, 4.0)).collect();
    h.run(0.3);
    for (i, &f) in foes.iter().enumerate() {
        walk(&mut h, f, 3.0 + i as f32, -4.0);
        assert!(h.foe_has(f, "stun"), "{i}");
    }
    assert_eq!(marks(&h).len(), 1);
    assert_eq!(laid::again_left(&h.w, i), 4);
    // After the window it is spent for good.
    h.run(8.0);
    walk(&mut h, foes[0], 3.0, 4.0);
    assert!(marks(&h).is_empty());
}

// ---------------------------------------------------------------------------------------------
// Waiting doses

#[test]
fn doses_never_tick_and_land_when_the_foe_trips_a_trap_or_crosses_a_mark() {
    let mut h = hero("snaretrap");
    let m = stake(&mut h, 6.0, 0.0);
    for _ in 0..3 {
        dose(&mut h, m);
    }
    let (blows, paid) = dealt(&mut h, m, 3.0);
    assert!(blows.is_empty() && paid == 0, "they wait");
    assert_eq!(debt(&h, m), 3);
    let c = ctx(&h, "snaretrap", 6.0, 0.0);
    let def = fixture().skills.get(c.skill.index()).unwrap();
    behaviors::fire(&mut h.w, &c, def);
    let (_, three) = dealt(&mut h, m, 1.0);
    assert!(three > 0);
    assert_eq!(debt(&h, m), 0);

    // One dose across a cord: it lands, then the cord writes the next.
    let runner = post(&mut h, 3.0, 4.0);
    dose(&mut h, runner);
    let c = ctx(&h, "trip_cord", 10.0, 0.0);
    placed::lay(&mut h.w, &c, (AT.0 + 10.0, AT.1), AT);
    h.run(0.3);
    let i = usize::from(runner.slot);
    (h.w.monsters.pos[i].x, h.w.monsters.pos[i].z) = (AT.0 + 3.0, AT.1 - 4.0);
    let (_, one) = dealt(&mut h, runner, 0.3);
    assert!(one > 0 && one < three, "{one} < {three}");
    assert_eq!(debt(&h, runner), 1);
}

#[test]
fn doses_land_on_a_step_into_a_laid_zone_not_on_who_stands_in_it() {
    let mut h = hero("caltrops");
    let standing = stake(&mut h, 0.0, 1.0);
    let walker = stake(&mut h, 9.0, 0.0);
    dose(&mut h, standing);
    dose(&mut h, walker);
    h.run(0.3);
    assert!(h.cast_at(1, 3.0, 0.0), "caltrops at the feet");
    let (_, paid) = dealt(&mut h, standing, 1.0);
    assert_eq!((paid, debt(&h, standing)), (0, 1), "dropped on it");
    // Written while it stands there.
    dose(&mut h, standing);
    h.run(0.5);
    assert_eq!(debt(&h, standing), 2);
    let i = usize::from(walker.slot);
    h.w.monsters.pos[i].x = AT.0 + 1.0;
    let (_, paid) = dealt(&mut h, walker, 0.2);
    assert!(paid > 0);
    assert_eq!(debt(&h, walker), 0);
    // Out and in again.
    let i = usize::from(standing.slot);
    h.w.monsters.pos[i].z = AT.1 + 9.0;
    h.run(0.2);
    h.w.monsters.pos[i].z = AT.1 + 1.0;
    let (_, paid) = dealt(&mut h, standing, 0.2);
    assert!(paid > 0);
}

#[test]
fn a_cash_pops_doses_and_a_rain_adds_only_to_the_dosed() {
    let mut h = hero("rainofarrows");
    let dosed = stake(&mut h, 4.0, 0.0);
    let clean = stake(&mut h, 4.0, 2.0);
    dose(&mut h, dosed);
    assert!(h.cast_at(1, 4.0, 1.0));
    h.run(4.0);
    assert!(debt(&h, dosed) > 1);
    assert_eq!(debt(&h, clean), 0);
    take_up(&mut h, "venomburst");
    assert!(h.cast_at(1, 4.0, 0.0));
    let (_, paid) = dealt(&mut h, dosed, 1.5);
    assert!(paid > 0);
    assert_eq!(debt(&h, dosed), 0);
}

#[test]
fn on_a_player_doses_land_as_a_capped_payout_and_a_cord_stuns_briefly() {
    let mut h = hero("snaretrap");
    let b = usize::from(rival(&mut h, 3.0, 4.0));
    let c = ctx(&h, "thornshot", 3.0, 4.0);
    for _ in 0..10 {
        tally::struck_player(&mut h.w, &c, b);
    }
    let points = |h: &Hero| h.w.tally(h.slot()).map(|e| e.count).sum::<u8>();
    assert_eq!(points(&h), 10);
    let c = ctx(&h, "trip_cord", 10.0, 0.0);
    placed::lay(&mut h.w, &c, (AT.0 + 10.0, AT.1), AT);
    h.run(0.3);
    let max = h.w.avatars.life[b].max_hp;
    (h.w.avatars.mv[b].x, h.w.avatars.mv[b].z) = (AT.0 + 3.0, AT.1 - 4.0);
    let mut lost = 0;
    let stun = status_id("stun");
    let mut held = 0.0_f32;
    for _ in 0..6 {
        h.run(0.05);
        held = held.max(h.w.avatars.statuses[b].get(stun).map_or(0.0, |s| s.left));
        lost +=
            h.w.events()
                .iter()
                .filter(|e| e.kind == ZoneEventKind::Damage && usize::from(e.other) == b)
                .map(|e| e.value)
                .sum::<u32>();
    }
    assert!(
        lost > 0 && lost as f32 <= max * 0.4 + 1.0,
        "{lost} of {max}"
    );
    assert!(held > 0.0 && held <= 0.5, "{held}");
    assert_eq!(points(&h), 1, "the cord's own dose");
}

// ---------------------------------------------------------------------------------------------
// The Barrier that bursts

#[test]
fn a_barrier_bursts_when_damage_breaks_it_and_only_then() {
    let mut h = hero("frostward");
    let m = stake(&mut h, 3.0, 0.0);
    let out = stake(&mut h, 9.0, 0.0);
    assert!(h.cast());
    h.run(0.5);
    let up = barrier(&h);
    assert!(up > 0.0 && life(&h, m) == POST);
    strike_hero(&mut h, (up * 0.5) as u32);
    h.run(0.2);
    assert_eq!(life(&h, m), POST, "dented");
    strike_hero(&mut h, up as u32);
    let (blows, _) = dealt(&mut h, m, 0.2);
    assert_eq!(blows.len(), 1);
    assert_eq!(life(&h, out), POST);

    // One that runs out does not, nor does a plain Barrier raised after it.
    take_up(&mut h, "frostward");
    assert!(h.cast());
    h.run(6.0);
    assert_eq!(barrier(&h), 0.0);
    let i = h.i();
    combat::barrier_avatar(&mut h.w, i, 0.1, 5.0);
    let up = barrier(&h);
    strike_hero(&mut h, up as u32 + 1);
    assert_eq!(dealt(&mut h, m, 0.2).0, Vec::<u32>::new());
    // Nor one that is spent.
    take_up(&mut h, "frostward");
    assert!(h.cast());
    h.run(0.5);
    combat::break_barrier(&mut h.w, i);
    assert_eq!(dealt(&mut h, m, 0.2).0, Vec::<u32>::new());
}

#[test]
fn the_casters_own_burn_takes_the_barrier_before_life_and_may_break_it() {
    let mut h = hero("frostward");
    let m = stake(&mut h, 3.0, 0.0);
    assert!(h.cast());
    h.run(0.5);
    let i = h.i();
    let sliver = h.max_hp() * 0.01;
    h.w.avatars.life[i].barrier = sliver;
    h.w.avatars.life[i].overflow = 10.0;
    h.set(100.0);
    h.at_full_life();
    take_up(&mut h, "emberbolt");
    assert!(h.cast());
    let burnt = h.max_hp() - h.hp();
    assert!(
        burnt > 0.0 && burnt < h.max_hp() * 0.03 - sliver + 1.0,
        "{burnt}"
    );
    assert_eq!(barrier(&h), 0.0);
    h.run(0.1);
    assert!(life(&h, m) < POST, "it burst");
}

// ---------------------------------------------------------------------------------------------
// Cost

#[test]
fn none_of_it_allocates_in_the_tick_and_it_is_deterministic() {
    let run = |count: bool| {
        let mut h = hero("snaretrap");
        let first = stake(&mut h, 5.0, 0.0);
        let runner = post(&mut h, 3.0, 4.0);
        for round in 0..2 {
            for key in ["set_nib", "chainlightning", "stormring", "stormcall"] {
                let class = hero(key).w.avatars.sheet[0].class_id;
                assert_eq!(class, hero("frostward").w.avatars.sheet[0].class_id);
            }
            let strider = [
                "dead_end",
                "snaretrap",
                "trip_cord",
                "caltrops",
                "venomburst",
            ];
            for key in strider {
                take_up(&mut h, key);
                dose(&mut h, first);
                let cmd = [ZoneCommand {
                    avatar: h.slot(),
                    kind: ZoneCommandKind::Cast(CastRequest {
                        slot: 1,
                        target: Some(first),
                        point: None,
                    }),
                }];
                for t in 0..30_u32 {
                    h.at_full_life();
                    let i = usize::from(runner.slot);
                    let side = if (t / 8 + round).is_multiple_of(2) {
                        4.0
                    } else {
                        -4.0
                    };
                    h.w.monsters.pos[i].z = AT.1 + side;
                    let info = measure(|| {
                        if t == 0 {
                            h.w.apply(&cmd);
                        }
                        h.w.tick();
                    });
                    assert!(
                        !count || round == 0 || info.count_total == 0,
                        "{key}, tick {t}: {info:?}"
                    );
                }
            }
        }
        h.w.state_hash()
    };
    assert_eq!(run(true), run(false));
}

#[test]
fn the_storm_rules_do_not_allocate_in_the_tick() {
    let mut h = hero("chainlightning");
    let first = stake(&mut h, 5.0, 0.0);
    stake(&mut h, 5.0, 10.0);
    let i = h.i();
    for round in 0..2 {
        for key in [
            "chainlightning",
            "stormring",
            "stormcall",
            "back_to_nib",
            "frostward",
        ] {
            rod(&mut h, 5.0, 5.0);
            rod(&mut h, 0.0, 3.0);
            take_up(&mut h, key);
            h.set(99.0);
            h.w.avatars.build[i].totals.add[StatId::VentAtFull.index()] = 50.0;
            let cmd = [ZoneCommand {
                avatar: h.slot(),
                kind: ZoneCommandKind::Cast(CastRequest {
                    slot: 1,
                    target: Some(first),
                    point: None,
                }),
            }];
            for t in 0..30 {
                h.at_full_life();
                if t == 10 {
                    combat::gain(&mut h.w, i, 100.0, false);
                    combat::damage_avatar(&mut h.w, i, 1_000_000, NONE, Element::Physical, 0);
                    h.at_full_life();
                    h.w.avatars.life[i].dead = false;
                }
                let info = measure(|| {
                    if t == 0 {
                        h.w.apply(&cmd);
                    }
                    h.w.tick();
                });
                assert!(
                    round == 0 || info.count_total == 0,
                    "{key}, tick {t}: {info:?}"
                );
            }
        }
    }
    let _ = rods::of(&h.w, i);
}
