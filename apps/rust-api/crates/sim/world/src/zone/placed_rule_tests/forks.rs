//! The upgrade forks of the rules above, each on a row of its own beside the parent's.

use super::*;

/// A row of the parent fixture, and the parameters laid over it.
type Row = (&'static str, &'static [(&'static str, f32)]);

const LANCE: Row = (
    "icelance",
    &[
        ("asBeam", 1.0),
        ("length", 9.0),
        ("width", 0.5),
        ("lineDur", 30.0),
        ("lineMax", 2.0),
        ("coefCross", 0.1),
        ("chill", 0.22),
        ("slow", 0.3),
        ("ownCross", 1.0),
        ("vent", 0.0),
        ("minUnit", 0.0),
    ],
);
const SNAP: Row = ("frost_rule", &[("snapFreeze", 1.2), ("snapRadius", 2.0)]);
const CROSSBAR: Row = (
    "frost_rule",
    &[("crossbar", 1.0), ("length", 4.0), ("coefCross", 0.2)],
);
const ARCING: Row = (
    "chainlightning",
    &[("rodUses", 2.0), ("rodRestrike", 1.0), ("bareJumps", 2.0)],
);
const PEN: Row = (
    "chainlightning",
    &[("rodBounce", 12.0), ("bounceMax", 3.0), ("bounceMult", 0.8)],
);
const ANCHORED: Row = (
    "stormring",
    &[
        ("rodSnap", 0.0),
        ("eachRod", 12.0),
        ("eachRadius", 2.5),
        ("eachMax", 2.0),
        ("cooldown", 0.0),
    ],
);
const ARC_TRAP: Row = (
    "stormring",
    &[
        ("asTrap", 1.0),
        ("duration", 10.0),
        ("coef", 2.2),
        ("stun", 1.0),
        ("cooldown", 0.0),
    ],
);
const LINKED: Row = (
    "set_nib",
    &[("rodLink", 12.0), ("coefLink", 0.9), ("coefTriangle", 0.0)],
);
const AT_FEET: Row = ("set_nib", &[("atFeet", 1.0)]);
const SNAP_BACK: Row = ("back_to_nib", &[("rodSwap", 1.0)]);
const AWAY: Row = (
    "back_to_nib",
    &[("toRod", 0.0), ("rodBring", 1.0), ("distance", 7.0)],
);
const SLOW_THORN: Row = ("thornshot", &[("tally", 0.0), ("heldCut", 0.6)]);
const SPLIT_THORN: Row = ("thornshot", &[("tallySplit", 4.0), ("tallySplitMax", 2.0)]);
const WIRE: Row = (
    "trip_cord",
    &[
        ("stun", 0.0),
        ("tally", 2.0),
        ("crossMax", 8.0),
        ("crossStay", 1.0),
    ],
);
const SNAG: Row = (
    "trip_cord",
    &[
        ("stun", 0.0),
        ("root", 1.2),
        ("crossMax", 1.0),
        ("snagPull", 3.5),
        ("coefCross", 0.1),
    ],
);
const SPLASH: Row = (
    "venomburst",
    &[
        ("splash", 2.0),
        ("splashAt", 3.0),
        ("splashRange", 4.0),
        ("tallyMax", 10.0),
        ("tallyLife", 60.0),
    ],
);
const SPRINGS: Row = ("venomburst", &[("cash", 0.0), ("springs", 4.0)]);
const OWN_RAIN: Row = (
    "rainofarrows",
    &[("eachLaid", 13.0), ("eachRadius", 2.0), ("eachMax", 4.0)],
);
const OVERGROWN: Row = ("dead_end", &[("layUnder", 6.0)]);
const SOWN: Row = (
    "dead_end",
    &[
        ("layAgainMax", 3.0),
        ("layDoses", 2.0),
        ("layDoseRange", 3.0),
        ("tallyMax", 10.0),
        ("tallyLife", 60.0),
    ],
);
/// A swing and a beam, in the rows of two skills their tests do not need (their parameters their
/// own, [`shaped`]).
const TAP: Row = (
    "frost_rule",
    &[
        ("coef", 1.0),
        ("reach", 2.0),
        ("arc", 0.3),
        ("targets", 5.0),
        ("strikeLines", 12.0),
        ("strikeReach", 1.5),
    ],
);
const RULED: Row = (
    "stormcall",
    &[
        ("coef", 1.0),
        ("length", 12.0),
        ("width", 0.5),
        ("rodFork", 12.0),
        ("forkMult", 0.8),
    ],
);

/// A hero of the class of `row`'s skill, with that row changed.
fn hero(row: Row) -> Hero {
    changed(row, None)
}

/// [`hero`] with the row's skill made into one of `behavior`, with the parameters of `row` alone.
fn shaped(row: Row, behavior: Behavior) -> Hero {
    changed(row, Some(behavior))
}

/// The databases live as long as the test run.
fn changed((key, params): Row, shape: Option<Behavior>) -> Hero {
    let old = fixture();
    let mut rows = old.skills.rows().to_vec();
    let s = &mut rows[old.skills.find(key).expect(key)];
    if let Some(behavior) = shape {
        s.behavior = behavior;
        s.targeting = Targeting::Direction;
        s.range = 12.0;
        s.params.0.clear();
    }
    set(old, s, params);
    let mut new = old.clone();
    new.skills = Table::new(rows);
    Hero::on(Box::leak(Box::new(new)), key, &[], false)
}

fn cast_ctx(h: &Hero, key: &str, dx: f32, dz: f32) -> skills::CastCtx {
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

/// Fires skill `key` toward `dx, dz`, at no cost.
fn fire(h: &mut Hero, key: &str, dx: f32, dz: f32) {
    let c = cast_ctx(h, key, dx, dz);
    let def = h.w.db.skills.get(c.skill.index()).unwrap();
    behaviors::fire(&mut h.w, &c, def);
}

/// A line of skill `key` from `dx, -4` to `dx, 4`.
fn line(h: &mut Hero, key: &str, dx: f32) {
    let c = cast_ctx(h, key, dx, 0.0);
    placed::lay(
        &mut h.w,
        &c,
        (AT.0 + dx, AT.1 - 4.0),
        (AT.0 + dx, AT.1 + 4.0),
    );
}

/// A cord of skill `key` from `10, 0` to the start.
fn cord(h: &mut Hero, key: &str) {
    let c = cast_ctx(h, key, 10.0, 0.0);
    placed::lay(&mut h.w, &c, (AT.0 + 10.0, AT.1), AT);
}

fn at(h: &Hero, m: MonsterRef) -> (f32, f32) {
    let p = h.w.monsters.pos[usize::from(m.slot)];
    (p.x - AT.0, p.z - AT.1)
}

fn areas(h: &Hero) -> Vec<(f32, f32, f32, bool)> {
    h.w.skills()
        .areas()
        .iter()
        .map(|a| (a.x - AT.0, a.z - AT.1, a.r, a.follow))
        .collect()
}

#[test]
fn a_lance_may_be_a_beam_that_leaves_a_cold_line_among_the_two() {
    let mut h = hero(LANCE);
    let m = stake(&mut h, 5.0, 0.0);
    line(&mut h, "frost_rule", -6.0);
    fire(&mut h, "icelance", 8.0, 0.0);
    assert!(h.w.skills().shots().is_empty());
    assert!(life(&h, m) < POST);
    let down = marks(&h);
    assert_eq!(down.len(), 2);
    let (from, to) = down[1];
    assert!((to.0 - from.0 - 9.0).abs() < 0.1, "{from:?} {to:?}");
    fire(&mut h, "icelance", 0.0, 8.0);
    assert_eq!(marks(&h).len(), 2, "two lines at most");
}

#[test]
fn a_snap_line_waits_and_then_freezes_what_is_near_it_once() {
    let mut h = hero(SNAP);
    line(&mut h, "frost_rule", 4.0);
    let beside = post(&mut h, 5.5, 3.0);
    let far = post(&mut h, 9.0, 0.0);
    let walker = post(&mut h, 8.0, -1.0);
    h.run(0.3);
    assert!(!h.foe_has(beside, "freeze") && !h.foe_has(beside, "slow"));
    walk(&mut h, walker, 3.0, -1.0);
    assert!(h.foe_has(walker, "freeze") && h.foe_has(beside, "freeze"));
    assert!(!h.foe_has(far, "freeze") && !h.foe_has(walker, "slow"));
    assert!(marks(&h).is_empty());

    // Its caster dashing across sets it off too.
    line(&mut h, "frost_rule", 3.0);
    let other = post(&mut h, 4.0, 2.0);
    take_up(&mut h, "galestep");
    h.set(50.0);
    assert!(h.cast_at(1, 8.0, 0.0));
    h.run(0.4);
    assert!(h.foe_has(other, "freeze"));
    assert!(marks(&h).is_empty());
}

#[test]
fn crossed_lines_count_and_burst_as_one_rule() {
    let mut h = hero(CROSSBAR);
    fire(&mut h, "frost_rule", 6.0, 0.0);
    assert_eq!(marks(&h).len(), 2);
    let m = post(&mut h, 6.0, 4.0);
    h.run(0.25);
    let i = usize::from(m.slot);
    (h.w.monsters.pos[i].x, h.w.monsters.pos[i].z) = (AT.0 + 6.0, AT.1 - 4.0);
    assert_eq!(dealt(&mut h, m, 0.3).0.len(), 1, "once through the X");
    fire(&mut h, "frost_rule", -6.0, 0.0);
    fire(&mut h, "frost_rule", 0.0, 7.0);
    let down = marks(&h);
    assert_eq!(down.len(), 4, "two rules of two");
    assert!(down.iter().all(|(from, _)| from.0 < 3.0), "{down:?}");
    // A plain line takes the oldest rule, both its ways.
    line(&mut h, "set_nib", 5.0);
    assert_eq!(marks(&h).len(), 3);
}

#[test]
fn a_tap_falls_along_the_lines_and_puts_out_those_that_struck() {
    let mut h = shaped(TAP, Behavior::Melee);
    let front = stake(&mut h, 1.5, 0.0);
    let by_line = stake(&mut h, 9.0, 1.0);
    line(&mut h, "set_nib", 8.0);
    line(&mut h, "set_nib", -9.0);
    fire(&mut h, "frost_rule", 4.0, 0.0);
    assert!(life(&h, by_line) < POST);
    assert_eq!(life(&h, front), POST);
    assert_eq!(marks(&h), [((-9.0, -4.0), (-9.0, 4.0))]);
    let i = h.i();
    placed::leave(&mut h.w, i);
    fire(&mut h, "frost_rule", 4.0, 0.0);
    assert!(life(&h, front) < POST, "no line: in front");
}

#[test]
fn a_chain_may_come_back_through_a_rod_and_jumps_little_without_one() {
    let mut h = hero(ARCING);
    let first = stake(&mut h, 5.0, 0.0);
    rod(&mut h, 5.0, 3.0);
    rod(&mut h, 5.0, -3.0);
    fire(&mut h, "chainlightning", 5.0, 0.0);
    // Aimed at nobody it takes the foe nearest the aim.
    let (blows, _) = dealt(&mut h, first, 1.0);
    assert_eq!(blows.len(), 2, "two hits a foe at most");

    let mut h = hero(ARCING);
    let row: Vec<_> = (0..5)
        .map(|i| stake(&mut h, 4.0 + 2.0 * i as f32, 0.0))
        .collect();
    fire(&mut h, "chainlightning", 4.0, 0.0);
    h.run(1.0);
    let hurt = row.iter().filter(|&&m| life(&h, m) < POST).count();
    assert_eq!(hurt, 3);
}

#[test]
fn a_bolt_may_go_back_and_forth_between_its_target_and_the_rods() {
    let mut h = hero(PEN);
    let first = stake(&mut h, 5.0, 0.0);
    let beside = stake(&mut h, 7.0, 0.0);
    rod(&mut h, 5.0, 3.0);
    rod(&mut h, 5.0, -3.0);
    fire(&mut h, "chainlightning", 4.5, 0.0);
    let (blows, _) = dealt(&mut h, first, 1.0);
    assert_eq!(blows.len(), 3);
    assert_eq!(life(&h, beside), POST);
}

#[test]
fn a_ring_may_stand_on_each_rod_or_lie_in_wait() {
    let mut h = hero(ANCHORED);
    fire(&mut h, "stormring", 1.0, 0.0);
    assert_eq!(areas(&h), [(0.0, 0.0, 3.5, true)], "no rod: as ever");
    let mut h = hero(ANCHORED);
    rod(&mut h, 6.0, 0.0);
    rod(&mut h, -6.0, 0.0);
    fire(&mut h, "stormring", 1.0, 0.0);
    let mut on = areas(&h);
    on.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(on, [(-6.0, 0.0, 2.5, false), (6.0, 0.0, 2.5, false)]);

    let mut h = hero(ARC_TRAP);
    fire(&mut h, "stormring", 1.0, 0.0);
    fire(&mut h, "stormring", 1.0, 0.0);
    assert!(areas(&h).is_empty());
    assert_eq!(h.w.skills().traps().len(), 1, "one at a time");
    h.run(1.0);
    let m = stake(&mut h, 3.2, 0.0);
    let (blows, _) = dealt(&mut h, m, 0.5);
    assert_eq!(blows.len(), 1, "at the rim, once");
    assert!(h.foe_has(m, "stun"));
    assert!(h.w.skills().traps().is_empty());
}

#[test]
fn a_rod_may_be_linked_when_set_or_go_down_at_the_feet() {
    let mut h = hero(LINKED);
    let between = stake(&mut h, 6.0, 3.0);
    rod(&mut h, 6.0, 0.0);
    let c = cast_ctx(&h, "set_nib", 0.0, 6.0);
    let def = h.w.db.skills.get(c.skill.index()).unwrap();
    let i = h.i();
    // Set at the feet, which stand across from the other rod.
    (h.w.avatars.mv[i].x, h.w.avatars.mv[i].z) = (AT.0 + 6.0, AT.1 + 6.0);
    behaviors::fire(&mut h.w, &c, def);
    assert!(life(&h, between) < POST);

    let mut h = hero(AT_FEET);
    let m = stake(&mut h, 6.0, 0.0);
    cast_on(&mut h, m);
    h.run(0.5);
    assert_eq!(marks(&h), [((0.0, 0.0), (0.0, 0.0))]);
}

#[test]
fn a_beam_that_touches_a_rod_forks_to_the_other_once() {
    let mut h = shaped(RULED, Behavior::Beam);
    let on_beam = stake(&mut h, 9.0, 0.0);
    let on_fork = stake(&mut h, 5.0, 4.0);
    rod(&mut h, 5.0, 0.0);
    rod(&mut h, 5.0, 8.0);
    fire(&mut h, "stormcall", 9.0, 0.0);
    let (beam, fork) = (POST - life(&h, on_beam), POST - life(&h, on_fork));
    assert!(
        beam > 0.0 && fork > 0.0 && fork < beam * 1.5,
        "{beam} {fork}"
    );
    assert_eq!(dealt(&mut h, on_fork, 0.5).0, Vec::<u32>::new(), "once");
}

#[test]
fn a_dash_may_trade_places_with_a_rod_or_go_away_and_bring_one() {
    let mut h = hero(SNAP_BACK);
    rod(&mut h, 0.0, 9.0);
    assert!(h.cast_at(1, 4.0, 0.0));
    h.run(0.6);
    assert!(near(h.at(), (AT.0, AT.1 + 9.0), 0.8));
    assert_eq!(marks(&h), [((0.0, 0.0), (0.0, 0.0))]);

    let mut h = hero(AWAY);
    rod(&mut h, 3.0, 0.0);
    rod(&mut h, 0.0, 9.0);
    assert!(h.cast_at(1, 4.0, 0.0));
    h.run(0.6);
    let end = h.at();
    assert!(near(end, (AT.0 - 7.0, AT.1), 0.8), "{end:?}");
    let down = marks(&h);
    assert_eq!(down[0], ((3.0, 0.0), (3.0, 0.0)));
    assert!(
        near(down[1].0, (end.0 - AT.0, end.1 - AT.1), 0.1),
        "{down:?}"
    );
    // Without a rod it is only the dash.
    let i = h.i();
    placed::leave(&mut h.w, i);
    take_up(&mut h, "back_to_nib");
    assert!(h.cast_at(1, end.0 - AT.0 - 4.0, 0.0));
}

#[test]
fn a_blow_on_a_held_foe_takes_time_off_what_is_laid() {
    let mut h = hero(SLOW_THORN);
    let mut sheet = h.w.avatars.sheet[h.i()];
    sheet.bar[2] = Some(skill("caltrops"));
    h.w.set_sheet(h.slot(), &sheet);
    let m = stake(&mut h, 5.0, 0.0);
    let free = post(&mut h, -5.0, 0.0);
    let i = h.i();
    let ord = usize::from(h.w.skills.ordinal[skill("caltrops").index()]);
    h.w.skills.avatars[i].cooldowns[ord] = 100;
    let c = cast_ctx(&h, "thornshot", 5.0, 0.0);
    let coef = h.w.skills.keys.coef;
    behaviors::hit(&mut h.w, &c, usize::from(free.slot), coef, 1.0, None, false);
    assert_eq!(h.w.skills.avatars[i].cooldowns[ord], 100);
    behaviors::hit(&mut h.w, &c, usize::from(m.slot), coef, 1.0, None, false);
    assert_eq!(h.w.skills.avatars[i].cooldowns[ord], 88);
    assert_eq!(debt(&h, m), 0, "no dose");
}

#[test]
fn a_dose_may_split_to_the_two_nearest_and_else_stays() {
    let mut h = hero(SPLIT_THORN);
    let hit = stake(&mut h, 5.0, 0.0);
    let near_by = [stake(&mut h, 6.0, 0.0), stake(&mut h, 5.0, 2.0)];
    let third = stake(&mut h, 8.0, 0.0);
    let c = cast_ctx(&h, "thornshot", 5.0, 0.0);
    tally::struck(&mut h.w, &c, usize::from(hit.slot), false, 0.0);
    assert_eq!(near_by.map(|m| debt(&h, m)), [1, 1]);
    assert_eq!((debt(&h, hit), debt(&h, third)), (0, 0));
    let alone = stake(&mut h, -9.0, 0.0);
    tally::struck(&mut h.w, &c, usize::from(alone.slot), false, 0.0);
    assert_eq!(debt(&h, alone), 1);
}

#[test]
fn a_wire_stays_and_doses_eight_once_each() {
    let mut h = hero(WIRE);
    cord(&mut h, "trip_cord");
    let foes: Vec<_> = (0..9).map(|i| post(&mut h, 1.0 + i as f32, 4.0)).collect();
    h.run(0.3);
    for (i, &m) in foes.iter().enumerate() {
        walk(&mut h, m, 1.0 + i as f32, -4.0);
        assert!(!h.foe_has(m, "stun"));
    }
    // The tally has six entries a writer.
    assert_eq!(foes.iter().filter(|&&m| debt(&h, m) == 2).count(), 6);
    assert_eq!(marks(&h).len(), 1);
    walk(&mut h, foes[0], 1.0, 4.0);
    assert_eq!(debt(&h, foes[0]), 2);
}

#[test]
fn a_snag_catches_one_and_pulls_what_is_near_over_its_traps() {
    let mut h = hero(SNAG);
    cord(&mut h, "trip_cord");
    // A small trap between the pulled one and the catch, off the cord.
    let mut c = cast_ctx(&h, "snaretrap", 5.0, -2.3);
    c.params.set(param(h.w.db, "radius"), 0.5);
    let def = h.w.db.skills.get(c.skill.index()).unwrap();
    behaviors::fire(&mut h.w, &c, def);
    h.run(1.0);
    assert_eq!(h.w.skills().traps().len(), 1);
    let pulled = post(&mut h, 5.0, -3.9);
    let walker = post(&mut h, 5.0, 3.0);
    h.run(0.3);
    assert_eq!(h.w.skills().traps().len(), 1, "nobody on it yet");
    let i = usize::from(walker.slot);
    h.w.monsters.pos[i].z = AT.1 - 0.7;
    h.run(0.25);
    assert!(h.foe_has(walker, "rooted"));
    assert!(at(&h, pulled).1 > -2.0, "{:?}", at(&h, pulled));
    assert!(h.w.skills().traps().is_empty(), "pulled over it");
    assert!(life(&h, pulled) < POST);
    assert!(marks(&h).is_empty());
}

#[test]
fn a_burst_may_pass_doses_past_its_circle_or_spring_what_it_touches() {
    let mut h = hero(SPLASH);
    let popped = stake(&mut h, 4.0, 0.0);
    let beyond = [stake(&mut h, 7.6, 0.0), stake(&mut h, 4.0, 3.8)];
    for _ in 0..3 {
        dose(&mut h, popped);
    }
    fire(&mut h, "venomburst", 4.0, 0.0);
    h.run(1.0);
    assert_eq!(debt(&h, popped), 0);
    assert_eq!(beyond.map(|m| debt(&h, m)), [2, 2]);

    let mut h = hero(SPRINGS);
    fire(&mut h, "snaretrap", 4.0, 0.0);
    cord(&mut h, "trip_cord");
    h.run(1.0);
    let m = stake(&mut h, 6.0, 0.0);
    h.run(0.3);
    let dosed = debt(&h, m);
    fire(&mut h, "venomburst", 4.0, 0.0);
    h.run(0.6);
    assert!(h.w.skills().traps().is_empty());
    assert!(marks(&h).is_empty());
    assert!(debt(&h, m) > dosed, "the cord wrote on who stood on it");
}

#[test]
fn a_rain_may_fall_on_what_is_laid() {
    let mut h = hero(OWN_RAIN);
    fire(&mut h, "rainofarrows", 4.0, 0.0);
    assert_eq!(areas(&h), [(4.0, 0.0, 4.0, false)]);
    let mut h = hero(OWN_RAIN);
    fire(&mut h, "snaretrap", 6.0, 6.0);
    cord(&mut h, "trip_cord");
    fire(&mut h, "rainofarrows", 4.0, 0.0);
    let mut on = areas(&h);
    on.sort_by(|a, b| a.1.total_cmp(&b.1));
    assert_eq!(on, [(5.0, 0.0, 2.0, false), (6.0, 6.0, 2.0, false)]);
}

#[test]
fn what_springs_may_be_laid_again_under_another_foe() {
    let mut h = hero(OVERGROWN);
    fire(&mut h, "snaretrap", 6.0, 0.0);
    fire(&mut h, "dead_end", 1.0, 0.0);
    h.run(0.7);
    let other = stake(&mut h, 10.0, 0.0);
    let first = stake(&mut h, 6.0, 0.0);
    let (blows, _) = dealt(&mut h, other, 1.2);
    assert!(life(&h, first) < POST && !blows.is_empty());

    // A cord lies under the other foe and catches it once armed.
    let mut h = hero(OVERGROWN);
    let mut c = cast_ctx(&h, "trip_cord", 10.0, 0.0);
    c.params.set(param(h.w.db, "crossMax"), 1.0);
    placed::lay(&mut h.w, &c, (AT.0 + 10.0, AT.1), AT);
    fire(&mut h, "dead_end", 1.0, 0.0);
    let other = stake(&mut h, 8.0, 3.0);
    let walker = post(&mut h, 4.0, 2.0);
    h.run(0.3);
    walk(&mut h, walker, 4.0, -2.0);
    assert!(h.foe_has(walker, "stun") && !h.foe_has(other, "stun"));
    let down = marks(&h);
    assert_eq!(down.len(), 1);
    assert!(near(down[0].0, (13.0, 3.0), 0.1), "its middle: {down:?}");
    assert_eq!(debt(&h, other), 0, "not before it is armed");
    h.run(0.6);
    assert_eq!(debt(&h, other), 1);
}

#[test]
fn what_springs_may_write_doses_around_it() {
    let mut h = hero(SOWN);
    fire(&mut h, "snaretrap", 6.0, 0.0);
    fire(&mut h, "dead_end", 1.0, 0.0);
    h.run(0.7);
    let beside = stake(&mut h, 8.5, 0.0);
    let far = stake(&mut h, 11.0, 0.0);
    let i = h.i();
    assert_eq!(laid::again_left(&h.w, i), 3);
    stake(&mut h, 6.0, 0.0);
    h.run(0.2);
    assert_eq!((debt(&h, beside), debt(&h, far)), (2, 0));
    h.run(4.0);
    assert!(h.w.skills().traps().is_empty(), "three times");
    assert_eq!(debt(&h, beside), 8, "each that sprang");
}

#[test]
fn the_forks_do_not_allocate_in_the_tick() {
    // Made one at a time: a hero is large.
    let rows: [fn() -> Hero; 21] = [
        || hero(LANCE),
        || hero(SNAP),
        || hero(CROSSBAR),
        || shaped(TAP, Behavior::Melee),
        || hero(ARCING),
        || hero(PEN),
        || hero(ANCHORED),
        || hero(ARC_TRAP),
        || hero(LINKED),
        || shaped(RULED, Behavior::Beam),
        || hero(SNAP_BACK),
        || hero(AWAY),
        || hero(SLOW_THORN),
        || hero(SPLIT_THORN),
        || hero(WIRE),
        || hero(SNAG),
        || hero(SPLASH),
        || hero(SPRINGS),
        || hero(OWN_RAIN),
        || hero(OVERGROWN),
        || hero(SOWN),
    ];
    let keys = [
        "icelance",
        "frost_rule",
        "frost_rule",
        "frost_rule",
        "chainlightning",
        "chainlightning",
        "stormring",
        "stormring",
        "set_nib",
        "stormcall",
        "back_to_nib",
        "back_to_nib",
        "thornshot",
        "thornshot",
        "trip_cord",
        "trip_cord",
        "venomburst",
        "venomburst",
        "rainofarrows",
        "dead_end",
        "dead_end",
    ];
    for (n, (make, key)) in rows.into_iter().zip(keys).enumerate() {
        let mut h = make();
        let first = stake(&mut h, 5.0, 0.0);
        stake(&mut h, 7.0, 1.0);
        let runner = post(&mut h, 4.0, 4.0);
        let i = h.i();
        for round in 0..3_u32 {
            rod(&mut h, 5.0, 3.0);
            rod(&mut h, 5.0, -3.0);
            line(&mut h, "set_nib", 4.0);
            // What a row of the other class springs, cuts and lays again.
            if h.w.db.skills.get(skill(key).index()).unwrap().class
                == fixture()
                    .skills
                    .get(skill("dead_end").index())
                    .unwrap()
                    .class
            {
                fire(&mut h, "snaretrap", 5.0, 1.0);
                cord(&mut h, "trip_cord");
            }
            take_up(&mut h, key);
            h.set(99.0);
            dose(&mut h, first);
            (h.w.avatars.mv[i].x, h.w.avatars.mv[i].z) = AT;
            let cmd = [ZoneCommand {
                avatar: h.slot(),
                kind: ZoneCommandKind::Cast(CastRequest {
                    slot: 1,
                    target: Some(first),
                    point: None,
                }),
            }];
            for t in 0..40_u32 {
                h.at_full_life();
                let r = usize::from(runner.slot);
                let side = if (t / 8 + round).is_multiple_of(2) {
                    4.0
                } else {
                    -4.0
                };
                h.w.monsters.pos[r].z = AT.1 + side;
                let info = measure(|| {
                    if t == 0 {
                        h.w.apply(&cmd);
                    }
                    h.w.tick();
                });
                assert!(
                    round == 0 || info.count_total == 0,
                    "{n} {key}, tick {t}: {info:?}"
                );
            }
        }
    }
}
