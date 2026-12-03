//! The mechanics of the Warden's branches (`docs/specs/mmo.md` §15.14, issue #403) on a fixture: the
//! shipped content with the Warden's rows changed as the branches will have them, and their five new
//! skills. The shipped content itself has none of it, and its Warden plays as before
//! (`warden_tests`).

use std::sync::OnceLock;

use allocation_counter::measure;
use rb_sim_content::combat::{Behavior, ResourceRule, SkillDef, Targeting};
use rb_sim_content::common::{Element, MonsterRank, SkillCategory};
use rb_sim_content::ids::{ParamId, SkillId};
use rb_sim_content::{ContentDb, Table};

use super::skill_rule_tests::{AT, Hero, db, near};
use super::warden_tests::{POST, barrier, life, post};
use crate::rpg::stats::StatId;
use crate::zone::state::{MonsterRef, NONE};
use crate::zone::systems::combat::{self, Striker};
use crate::zone::systems::pvp::{PkMode, PvpRestore};
use crate::zone::systems::{placed, soak, status, tally};
use crate::zone::world::{ZoneEventKind, event_flags};

fn set(db: &ContentDb, s: &mut SkillDef, params: &[(&str, f32)]) {
    for &(key, v) in params {
        let id = ParamId(db.params.find(key).expect(key) as u16);
        s.params.0.retain(|(k, _)| *k != id);
        s.params.0.push((id, v));
    }
    s.params.0.sort_by_key(|(k, _)| *k);
}

/// The Warden with its branches' numbers. `players` opts every skill in.
fn fixture() -> &'static ContentDb {
    static DB: OnceLock<ContentDb> = OnceLock::new();
    DB.get_or_init(|| {
        let old = db();
        let mut new = old.clone();
        let mut rows = old.skills.rows().to_vec();
        const DEBT: [(&str, f32); 3] = [("tallyMax", 10.0), ("tallyLife", 6.0), ("tallyGrow", 2.0)];
        const CASH: [(&str, f32); 3] = [("coefCash", 0.4), ("cashGen", 3.0), ("cashGenMax", 30.0)];
        let find = |key: &str| old.skills.find(key).expect(key);
        let like = |from: &str, key: &str| {
            let mut s = old.skills.rows()[find(from)].clone();
            s.key = key.to_owned();
            s
        };

        let mut cut = like("strike", "debt_cut");
        set(old, &mut cut, &DEBT);
        set(
            old,
            &mut cut,
            &[("coef", 0.5), ("hits", 2.0), ("tally", 1.0)],
        );
        rows.push(cut);
        let mut call = like("charge", "call_in");
        set(old, &mut call, &DEBT);
        set(old, &mut call, &CASH);
        set(
            old,
            &mut call,
            &[
                ("cash", 0.5),
                ("cashBack", 5.0),
                ("cashBackEvery", 6.0),
                ("knock", 0.0),
                ("taunt", 0.0),
            ],
        );
        rows.push(call);
        let mut page = like("reaping", "page_ripper");
        page.category = SkillCategory::Ultimate;
        set(old, &mut page, &CASH);
        set(
            old,
            &mut page,
            &[
                ("cash", 1.0),
                ("cashMul", 1.5),
                ("cashGenMax", 60.0),
                ("writeMul", 2.0),
                ("writeDur", 6.0),
                ("reach", 9.0),
                ("arc", 0.8),
                ("bleed", 0.0),
            ],
        );
        rows.push(page);
        let mut take = like("charge", "take_fire");
        set(
            old,
            &mut take,
            &[
                ("pickUp", 1.0),
                ("waveSize", 2.0),
                ("coef", 0.0),
                ("knock", 0.0),
                ("taunt", 0.0),
            ],
        );
        rows.push(take);
        let mut door = like("ironhide", "keep_door");
        door.behavior = Behavior::Brace;
        door.targeting = Targeting::Direction;
        door.status = None;
        door.params.0.clear();
        set(
            old,
            &mut door,
            &[
                ("duration", 2.5),
                ("less", 0.7),
                ("free", 0.9),
                ("freeGen", 20.0),
                ("heavyAt", 0.25),
                ("drain", 12.0),
                ("cooldown", 10.0),
                ("radius", 3.5),
                ("coef", 0.8),
                ("knock", 4.0),
                ("soakBack", 1.0),
                ("soakMax", 0.6),
            ],
        );
        rows.push(door);
        // A cord across the way (Trip Cord, Frost Rule) and a point (a rod): the `place` behaviour.
        let mut cord = like("earthsplitter", "cord");
        cord.behavior = Behavior::Place;
        cord.params.0.clear();
        set(
            old,
            &mut cord,
            &[
                ("length", 6.0),
                ("across", 1.0),
                ("lineDur", 8.0),
                ("lineMax", 2.0),
                ("coefCross", 0.5),
                ("slow", 0.3),
            ],
        );
        let mut rod = cord.clone();
        rod.key = "rod".to_owned();
        set(old, &mut rod, &[("length", 0.0), ("lineWidth", 1.0)]);
        rows.push(cord);
        rows.push(rod);

        let whirl = find("whirl");
        set(old, &mut rows[whirl], &DEBT);
        set(
            old,
            &mut rows[whirl],
            &[("tally", 1.0), ("tallyEvery", 2.0)],
        );
        let reaping = find("reaping");
        set(old, &mut rows[reaping], &CASH);
        set(old, &mut rows[reaping], &[("cash", 1.0), ("bleed", 0.0)]);
        let pyre = find("pyreline");
        set(
            old,
            &mut rows[pyre],
            &[
                ("cost", 0.0),
                ("lineDur", 8.0),
                ("lineMax", 3.0),
                ("lineWidth", 0.5),
                ("coefCross", 0.6),
                ("crossEvery", 1.0),
                ("crossGen", 6.0),
                ("crossGenMax", 24.0),
            ],
        );
        let cinder = find("cinderstroke");
        set(
            old,
            &mut rows[cinder],
            &[("wave", 5.0), ("waveWidth", 0.8), ("coefWave", 0.5)],
        );
        let brand = find("brand");
        set(old, &mut rows[brand], &[("waveOn", 1.0)]);
        let hauling = find("hauling");
        rows[hauling].behavior = Behavior::Blast;
        set(
            old,
            &mut rows[hauling],
            &[("cost", 0.0), ("haul", 7.0), ("delay", 0.1), ("pull", 0.0)],
        );
        let avalanche = find("avalanche");
        set(old, &mut rows[avalanche], &[("onLines", 1.0)]);
        let strike = find("strike");
        set(
            old,
            &mut rows[strike],
            &[("slow", 0.3), ("slowDur", 2.0), ("slowEvery", 3.0)],
        );
        let earth = find("earthsplitter");
        set(
            old,
            &mut rows[earth],
            &[
                ("barrierLeft", 0.2),
                ("soakMore", 0.5),
                ("soakWindow", 3.0),
                ("soakMax", 0.6),
            ],
        );
        for s in &mut rows {
            s.players = s.targeting != Targeting::Own || s.behavior == Behavior::Zone;
        }
        new.skills = Table::new(rows);
        let warden = new.skills.rows()[whirl].class;
        let mut classes = new.classes.rows().to_vec();
        classes[warden.index()]
            .resource
            .rules
            .push(ResourceRule::OnSoak { per_pct: 0.6 });
        new.classes = Table::new(classes);
        new
    })
}

fn hero(skill: &str) -> Hero {
    Hero::on(fixture(), skill, &[], false)
}

/// Another skill in bar slot 1, ready.
fn take_up(h: &mut Hero, skill: &str) {
    let id = SkillId(fixture().skills.find(skill).expect(skill) as u16);
    let mut sheet = h.w.avatars.sheet[h.i()];
    sheet.bar[1] = Some(id);
    h.w.set_sheet(h.slot(), &sheet);
    let i = h.i();
    h.w.skills.avatars[i].cooldowns = Default::default();
    h.w.avatars.act[i].cast = None;
}

/// Adds to a stat of the build (a key passive's work).
fn give_stat(h: &mut Hero, stat: StatId, v: f32) {
    let i = h.i();
    h.w.avatars.build[i].totals.add[stat.index()] = v;
}

fn debt(h: &Hero, m: MonsterRef) -> u8 {
    tally::on_monster(&h.w, h.i(), usize::from(m.slot))
}

/// Writes up to `n` Debt on `m`, as blows of `debt_cut` do.
fn owe(h: &mut Hero, m: MonsterRef, n: u32) {
    take_up(h, "debt_cut");
    let ctx = {
        let id = SkillId(fixture().skills.find("debt_cut").unwrap() as u16);
        let aim = crate::zone::systems::skills::aim(
            &h.w,
            h.i(),
            fixture().skills.get(id.index()).unwrap(),
            Some(m),
            None,
        );
        crate::zone::systems::skills::free_ctx(&h.w, h.slot(), id, aim).unwrap()
    };
    for _ in 0..n {
        tally::struck(&mut h.w, &ctx, usize::from(m.slot), true, 0.0);
    }
}

fn boss(h: &mut Hero, dx: f32) -> MonsterRef {
    let m = h.spawn(MonsterRank::Boss, dx, 0.0);
    let i = usize::from(m.slot);
    h.w.monsters.life[i].max_hp = POST;
    h.w.monsters.life[i].hp = POST;
    h.w.monsters.info[i].atk = 0.0;
    m
}

fn pin(h: &mut Hero, m: MonsterRef) {
    let id = h.w.keys.s.rooted;
    status::apply_monster(&mut h.w, usize::from(m.slot), id, 600.0, 0.0, 1, None);
}

/// The direct and the paid-out damage of the hero on `m` in the last tick.
fn dealt(h: &Hero, m: MonsterRef) -> (u32, u32) {
    let mut out = (0, 0);
    for e in h.w.events() {
        if e.kind == ZoneEventKind::Damage
            && e.other == m.slot
            && e.flags & event_flags::TO_MONSTER != 0
        {
            if e.flags & event_flags::DOT != 0 {
                out.1 += e.value;
            } else {
                out.0 += e.value;
            }
        }
    }
    out
}

/// Fires bar slot 1 at `dx, dz` with `params` on top of the row's, as a fork would have it.
fn fire_with(h: &mut Hero, dx: f32, dz: f32, params: &[(&str, f32)]) {
    let i = h.i();
    let id = h.w.avatars.sheet[i].bar[1].unwrap();
    let def: &'static SkillDef = fixture().skills.get(id.index()).unwrap();
    let at = Some((AT.0 + dx, AT.1 + dz));
    let aim = crate::zone::systems::skills::aim(&h.w, i, def, None, at);
    let mut ctx = crate::zone::systems::skills::free_ctx(&h.w, h.slot(), id, aim).unwrap();
    for &(key, v) in params {
        ctx.params
            .set(ParamId(fixture().params.find(key).expect(key) as u16), v);
    }
    let mv = &mut h.w.avatars.mv[i];
    mv.yaw = crate::zone::systems::movement::yaw_from_dir(ctx.aim.dir_x, ctx.aim.dir_z);
    crate::zone::systems::behaviors::fire(&mut h.w, &ctx, def);
}

/// A second player `dx` east, both free to fight.
fn rival(h: &mut Hero, dx: f32) -> u16 {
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

// ---------------------------------------------------------------------------------------------
// The owned tally

#[test]
fn two_cuts_write_two_and_blows_keep_the_debt_growing() {
    let mut h = hero("debt_cut");
    let m = post(&mut h, 1.4, 0.0);
    pin(&mut h, m);
    assert!(h.cast_at(1, 1.4, 0.0));
    h.run(0.4);
    assert_eq!(debt(&h, m), 2);
    // Any blow keeps it, and 2 s of blows add one.
    for _ in 0..5 {
        take_up(&mut h, "strike");
        assert!(h.cast_at(1, 1.4, 0.0));
        h.run(0.5);
    }
    assert_eq!(debt(&h, m), 3);
    // Untouched it stays for 6 s; the last blow was in the second 2 s, so it grows once more.
    h.run(5.0);
    assert_eq!(debt(&h, m), 4);
    h.run(1.5);
    assert_eq!(debt(&h, m), 0);
    assert_eq!(h.w.tally(h.slot()).count(), 0);
}

#[test]
fn a_foe_owes_ten_at_most_and_six_foes_owe() {
    let mut h = hero("debt_cut");
    let foes: Vec<_> = (0..7).map(|i| post(&mut h, 3.0, i as f32)).collect();
    for &m in &foes {
        owe(&mut h, m, 12);
    }
    let owed: Vec<u8> = foes.iter().map(|&m| debt(&h, m)).collect();
    assert_eq!(owed, [10, 10, 10, 10, 10, 10, 0]);
}

#[test]
fn whirl_writes_on_every_second_turn() {
    let mut h = hero("whirl");
    let m = post(&mut h, 1.4, 0.0);
    pin(&mut h, m);
    h.set(100.0);
    assert!(h.cast());
    h.run(2.4);
    assert_eq!(
        debt(&h, m),
        2,
        "five turns write on the second and the fourth"
    );
}

#[test]
fn reaping_collects_everything_for_resolve_up_to_a_cap() {
    let pays = |n: u32| {
        let mut h = hero("reaping");
        let m = post(&mut h, 1.4, 0.0);
        pin(&mut h, m);
        owe(&mut h, m, n);
        take_up(&mut h, "reaping");
        h.set(50.0);
        assert!(h.cast());
        let before = h.res();
        let mut paid = (0, 0);
        for _ in 0..10 {
            h.run(0.05);
            let d = dealt(&h, m);
            paid = (paid.0 + d.0, paid.1 + d.1);
        }
        assert_eq!(debt(&h, m), 0);
        (paid.0, paid.1, h.res() - before)
    };
    let (blow, nothing, _) = pays(0);
    assert!(blow > 0 && nothing == 0);
    let (_, five, gain) = pays(5);
    assert!((gain - 15.0).abs() < 1.0, "3 a point: {gain}");
    let (_, ten, gain) = pays(10);
    assert!((gain - 30.0).abs() < 1.0, "{gain}");
    // The weapon's roll aside.
    let ratio = ten as f32 / five as f32;
    assert!((1.3..3.2).contains(&ratio), "{five} → {ten}");
}

#[test]
fn call_in_takes_half_and_comes_back_once_in_six_seconds() {
    let mut h = hero("call_in");
    let m = post(&mut h, 3.0, 0.0);
    pin(&mut h, m);
    owe(&mut h, m, 10);
    take_up(&mut h, "call_in");
    assert!(h.cast());
    h.run(0.5);
    assert_eq!(debt(&h, m), 5);
    let id = h.w.avatars.sheet[h.i()].bar[1].unwrap();
    assert_eq!(h.w.cooldown_ticks(h.slot(), id), 0, "back at once");
    // Full again, but the same debtor does it once in 6 s.
    owe(&mut h, m, 10);
    take_up(&mut h, "call_in");
    let i = h.i();
    (h.w.avatars.mv[i].x, h.w.avatars.mv[i].z) = AT;
    assert!(h.cast());
    h.run(0.5);
    assert_eq!(debt(&h, m), 5);
    assert!(h.w.cooldown_ticks(h.slot(), id) > 0);
    // Under five it does not come back either.
    let n = post(&mut h, 3.0, 3.0);
    owe(&mut h, n, 4);
    assert_eq!(debt(&h, n), 4);
}

#[test]
fn page_ripper_collects_half_again_and_doubles_what_is_written() {
    let mut h = hero("page_ripper");
    let far = post(&mut h, 7.5, 0.0);
    pin(&mut h, far);
    owe(&mut h, far, 10);
    take_up(&mut h, "page_ripper");
    h.set(100.0);
    assert!(h.cast());
    h.run(0.6);
    assert_eq!(debt(&h, far), 0, "the cone is long");
    let m = post(&mut h, 1.4, 0.0);
    owe(&mut h, m, 2);
    assert_eq!(debt(&h, m), 4, "each written twice");
    h.run(6.0);
    let n = post(&mut h, 1.4, 1.0);
    owe(&mut h, n, 2);
    assert_eq!(debt(&h, n), 2);
}

#[test]
fn debt_of_the_dead_moves_to_the_nearest_foe_with_the_stat_only() {
    let passed = |stat: bool| {
        let mut h = hero("debt_cut");
        let m = post(&mut h, 2.0, 0.0);
        let close = post(&mut h, 3.5, 0.0);
        let far = post(&mut h, 8.0, 0.0);
        owe(&mut h, m, 6);
        owe(&mut h, close, 7);
        if stat {
            give_stat(&mut h, StatId::TallyMove, 5.0);
        }
        let a = Some(h.slot());
        combat::damage_monster(
            &mut h.w,
            usize::from(m.slot),
            10_000_000,
            a,
            Element::Physical,
            0,
        );
        (debt(&h, close), debt(&h, far), h.w.tally(h.slot()).count())
    };
    assert_eq!(passed(false), (7, 0, 1));
    assert_eq!(passed(true), (10, 0, 1), "joined, up to the cap");
}

#[test]
fn debt_within_reach_does_not_lapse_with_the_stat() {
    let mut h = hero("debt_cut");
    let m = post(&mut h, 4.0, 0.0);
    pin(&mut h, m);
    owe(&mut h, m, 3);
    give_stat(&mut h, StatId::TallyHold, 15.0);
    h.run(10.0);
    assert_eq!(debt(&h, m), 3);
    give_stat(&mut h, StatId::TallyHold, 0.0);
    h.run(6.5);
    assert_eq!(debt(&h, m), 0);
}

#[test]
fn the_forks_of_the_ledger_run_on_parameters() {
    let cast = |params: &[(&str, f32)], owed: u32, skill: &str| {
        let mut h = hero(skill);
        let m = post(&mut h, 1.4, 0.0);
        let beside = post(&mut h, 1.4, 2.6);
        pin(&mut h, m);
        pin(&mut h, beside);
        owe(&mut h, m, owed);
        take_up(&mut h, skill);
        h.set(100.0);
        let i = h.i();
        let id = h.w.avatars.sheet[i].bar[1].unwrap();
        let mut def = fixture().skills.get(id.index()).unwrap().clone();
        set(fixture(), &mut def, params);
        let aim = crate::zone::systems::skills::aim(&h.w, i, &def, Some(m), None);
        let mut ctx = crate::zone::systems::skills::free_ctx(&h.w, h.slot(), id, aim).unwrap();
        for (k, v) in def.params.iter() {
            ctx.params.set(k, v);
        }
        let def: &'static SkillDef = fixture().skills.get(id.index()).unwrap();
        crate::zone::systems::behaviors::fire(&mut h.w, &ctx, def);
        h.run(0.5);
        (debt(&h, m), debt(&h, beside), h)
    };
    // Double Entry: the second cut writes on a foe near too.
    let (m, beside, _) = cast(&[("tallySpill", 3.0)], 0, "debt_cut");
    assert_eq!((m, beside), (2, 1));
    // Passing Cut: only on who owed nothing.
    let (m, _, _) = cast(&[("tallyNew", 1.0), ("cash", 0.0)], 0, "call_in");
    assert_eq!(m, 1);
    let (m, _, _) = cast(&[("tallyNew", 1.0), ("cash", 0.0)], 4, "call_in");
    assert_eq!(m, 4);
    // Reopened Account: two back after collecting, and the haste of Swift Ledger.
    let back = [
        ("tallyBack", 2.0),
        ("tallyMax", 10.0),
        ("tallyLife", 6.0),
        ("cashHaste", 0.1),
        ("cashHasteDur", 3.0),
    ];
    let (m, _, h) = cast(&back, 8, "reaping");
    assert_eq!(m, 2);
    assert!(h.has("haste"));
    // Redline's copy, and its kinds.
    let copy = [("tallyCopy", 3.0), ("tallyRange", 4.0), ("tallyKind", 2.0)];
    let (m, beside, h) = cast(&copy, 5, "debt_cut");
    assert!(m >= 6 && beside >= 5, "{m} {beside}");
    assert!(h.w.tally(h.slot()).all(|e| e.kinds == 0b010));
}

#[test]
fn a_player_owes_too_is_paid_out_at_the_player_scale_and_the_gate_ends_it() {
    let mut h = hero("debt_cut");
    let b = rival(&mut h, 1.4);
    assert!(h.cast_at(1, 1.4, 0.0));
    h.run(0.4);
    let owed: Vec<_> = h.w.tally_on(b).map(|(a, e)| (a, e.count)).collect();
    assert_eq!(owed, [(h.slot(), 2)]);
    take_up(&mut h, "reaping");
    h.set(100.0);
    assert!(h.cast_at(1, 1.4, 0.0));
    let mut paid = 0;
    for _ in 0..10 {
        h.run(0.05);
        paid +=
            h.w.events()
                .iter()
                .filter(|e| {
                    e.kind == ZoneEventKind::Damage
                        && e.other == b
                        && e.flags & event_flags::DOT != 0
                        && e.flags & event_flags::FROM_AVATAR != 0
                })
                .count();
    }
    assert_eq!(paid, 1, "one payout, credited to the collector");
    assert_eq!(h.w.tally_on(b).count(), 0);
    // Written again, then both in one party: nothing is owed any more.
    take_up(&mut h, "debt_cut");
    assert!(h.cast_at(1, 1.4, 0.0));
    h.run(0.4);
    assert_eq!(h.w.tally_on(b).count(), 1);
    h.w.set_party(h.slot(), 7);
    h.w.set_party(b, 7);
    h.run(0.6);
    assert_eq!(h.w.tally_on(b).count(), 0);
}

#[test]
fn who_leaves_owes_and_is_owed_nothing() {
    let mut h = hero("debt_cut");
    let b = rival(&mut h, 1.4);
    assert!(h.cast_at(1, 1.4, 0.0));
    h.run(0.4);
    assert_eq!(h.w.tally(h.slot()).count(), 1);
    h.w.leave(b);
    assert_eq!(h.w.tally(h.slot()).count(), 0);
}

// ---------------------------------------------------------------------------------------------
// Placed marks

/// Puts `m` at `dx, dz` as a walk would: the next look sees the way.
fn walk(h: &mut Hero, m: MonsterRef, dx: f32, dz: f32) {
    let p = &mut h.w.monsters.pos[usize::from(m.slot)];
    (p.x, p.z) = (AT.0 + dx, AT.1 + dz);
}

/// The bursts `m` took over `seconds`, the beam's own ticks long past.
fn bursts(h: &mut Hero, m: MonsterRef, seconds: f32) -> usize {
    let mut n = 0;
    for _ in 0..(seconds * 20.0).round() as u32 {
        h.run(0.05);
        n += usize::from(dealt(h, m).0 > 0);
    }
    n
}

/// A line from the hero eastward.
fn line(h: &mut Hero, dx: f32, dz: f32) {
    take_up(h, "pyreline");
    assert!(h.cast_at(1, dx, dz));
    h.run(0.6);
}

#[test]
fn a_line_bursts_who_crosses_once_a_second_and_gives_resolve() {
    let mut h = hero("pyreline");
    line(&mut h, 6.0, 0.0);
    assert_eq!(h.w.placed(h.slot()).count(), 1);
    let m = post(&mut h, 4.0, 3.0);
    pin(&mut h, m);
    h.run(0.25);
    h.set(0.0);
    walk(&mut h, m, 4.0, -3.0);
    assert_eq!(bursts(&mut h, m, 0.3), 1);
    assert!((h.res() - 6.0).abs() < 0.2, "{}", h.res());
    assert!(h.foe_has(m, "burn"));
    // Back within the second: nothing. After it: again.
    walk(&mut h, m, 4.0, 3.0);
    assert_eq!(bursts(&mut h, m, 0.3), 0);
    h.run(0.8);
    walk(&mut h, m, 4.0, -3.0);
    assert_eq!(bursts(&mut h, m, 0.3), 1);
    // Standing in it is one step in, not one a second.
    h.run(1.0);
    walk(&mut h, m, 4.0, 0.0);
    assert_eq!(bursts(&mut h, m, 2.5), 1);
}

#[test]
fn crossings_give_twenty_four_resolve_a_second_at_most() {
    let mut h = hero("pyreline");
    line(&mut h, 6.0, 0.0);
    let foes: Vec<_> = (0..7)
        .map(|i| post(&mut h, 1.5 + 0.7 * i as f32, 3.0))
        .collect();
    for &m in &foes {
        pin(&mut h, m);
    }
    h.run(0.25);
    h.set(0.0);
    for (i, &m) in foes.iter().enumerate() {
        walk(&mut h, m, 1.5 + 0.7 * i as f32, -3.0);
    }
    h.run(0.3);
    assert!((h.res() - 24.0).abs() < 0.2, "{}", h.res());
}

#[test]
fn the_oldest_line_goes_for_a_fourth_and_all_burn_out() {
    let mut h = hero("pyreline");
    for dz in [0.0, 3.0, 6.0] {
        line(&mut h, 6.0, dz);
    }
    let first = h.w.placed(h.slot()).next().unwrap().to;
    line(&mut h, -6.0, 0.0);
    let mine: Vec<_> = h.w.placed(h.slot()).map(|m| m.to).collect();
    assert_eq!(mine.len(), 3);
    assert!(!mine.contains(&first));
    h.run(8.2);
    assert_eq!(h.w.placed(h.slot()).count(), 0);
}

#[test]
fn one_hard_drag_counts_every_line_it_passes_and_leaves_bosses() {
    let mut h = hero("pyreline");
    // Two lines across the way, laid from the side.
    let i = h.i();
    for x in [3.0, 5.0] {
        (h.w.avatars.mv[i].x, h.w.avatars.mv[i].z) = (AT.0 + x, AT.1 - 4.0);
        line(&mut h, x, 4.0);
    }
    (h.w.avatars.mv[i].x, h.w.avatars.mv[i].z) = AT;
    let m = post(&mut h, 7.5, 0.0);
    let big = boss(&mut h, 7.5);
    pin(&mut h, m);
    pin(&mut h, big);
    h.run(1.2);
    take_up(&mut h, "hauling");
    h.set(0.0);
    assert!(h.cast_at(1, 7.5, 0.0));
    h.run(0.6);
    let at = h.foe_at(m);
    assert!(near(at, AT, 1.6), "{at:?}");
    assert!(near(h.foe_at(big), (AT.0 + 7.5, AT.1), 2.5), "a boss stays");
    assert!((h.res() - 12.0).abs() < 0.2, "two lines: {}", h.res());
}

#[test]
fn take_up_the_fire_turns_lines_into_larger_waves() {
    let mut h = hero("pyreline");
    line(&mut h, 6.0, 0.0);
    line(&mut h, 6.0, 1.0);
    take_up(&mut h, "take_fire");
    assert!(h.cast_at(1, 6.0, 0.0));
    let gone =
        h.w.events()
            .iter()
            .filter(|e| e.kind == ZoneEventKind::Placed && e.value & 0xFFFF == 0)
            .count();
    assert!(gone >= 1, "the clients are told at once");
    h.run(0.6);
    assert_eq!(h.w.placed(h.slot()).count(), 0);
    let i = h.i();
    assert_eq!(h.w.skills.avatars[i].waves.loads, 2);
    (h.w.avatars.mv[i].x, h.w.avatars.mv[i].z) = AT;
    // A wave of 10 m, twice the 5.
    let m = post(&mut h, 8.5, 0.0);
    pin(&mut h, m);
    take_up(&mut h, "cinderstroke");
    for want in [1, 1, 0] {
        h.w.skills.avatars[i].cooldowns = Default::default();
        h.w.avatars.act[i].cast = None;
        assert!(h.cast_at(1, 8.5, 0.0));
        assert_eq!(bursts(&mut h, m, 0.5), want);
    }
}

#[test]
fn the_brand_arms_a_wave_a_swing_for_its_time() {
    let mut h = hero("cinderstroke");
    let m = post(&mut h, 4.0, 0.0);
    pin(&mut h, m);
    assert!(h.cast_at(1, 4.0, 0.0));
    assert_eq!(bursts(&mut h, m, 0.6), 0, "no wave without the brand");
    take_up(&mut h, "brand");
    assert!(h.cast());
    h.run(0.5);
    take_up(&mut h, "cinderstroke");
    assert!(h.cast_at(1, 4.0, 0.0));
    assert_eq!(bursts(&mut h, m, 0.6), 1);
    h.run(8.0);
    assert!(h.cast_at(1, 4.0, 0.0));
    assert_eq!(bursts(&mut h, m, 0.6), 0);
}

#[test]
fn avalanche_falls_along_the_lines_or_toward_the_target() {
    let falls = |lines: bool| {
        let mut h = hero("avalanche");
        if lines {
            line(&mut h, 0.0, 6.0);
            take_up(&mut h, "avalanche");
        }
        assert!(h.cast_at(1, 6.0, 0.0));
        h.run(0.4);
        let at: Vec<_> = h.w.skills.blasts().iter().map(|b| (b.x, b.z)).collect();
        assert_eq!(at.len(), 5);
        at
    };
    assert!(
        falls(true)
            .iter()
            .all(|p| (p.0 - AT.0).abs() < 1.0 && p.1 > AT.1)
    );
    assert!(
        falls(false)
            .iter()
            .all(|p| (p.1 - AT.1).abs() < 0.5 && p.0 > AT.0)
    );
}

#[test]
fn place_lays_a_cord_across_the_way_and_a_point() {
    let mut h = hero("cord");
    assert!(h.cast_at(1, 5.0, 0.0));
    h.run(0.4);
    let cord = *h.w.placed(h.slot()).next().unwrap();
    assert!((cord.from.0 - AT.0 - 5.0).abs() < 0.1 && (cord.to.0 - AT.0 - 5.0).abs() < 0.1);
    assert!(((cord.from.1 - cord.to.1).abs() - 6.0).abs() < 0.1);
    let m = post(&mut h, 8.0, 1.0);
    pin(&mut h, m);
    h.run(0.25);
    walk(&mut h, m, 2.0, 1.0);
    assert_eq!(bursts(&mut h, m, 0.3), 1);
    assert!(h.foe_has(m, "slow"));
    take_up(&mut h, "rod");
    assert!(h.cast_at(1, 4.0, 4.0));
    h.run(0.4);
    let rod = h.w.placed(h.slot()).last().unwrap();
    assert_eq!(rod.from, rod.to);
    walk(&mut h, m, 4.0, 4.0);
    assert_eq!(bursts(&mut h, m, 0.3), 1);
}

#[test]
fn a_line_bursts_players_of_a_skill_that_opted_in_and_never_moves_them() {
    let mut h = hero("cord");
    let b = rival(&mut h, 8.0);
    assert!(h.cast_at(1, 5.0, 0.0));
    h.run(0.4);
    h.w.avatars.mv[usize::from(b)].x = AT.0 + 3.0;
    h.run(0.3);
    let hurt = &h.w.avatars.life[usize::from(b)];
    assert!(hurt.hp < hurt.max_hp);
    assert!(h.w.avatars.statuses[usize::from(b)].has(h.w.keys.s.slow));
    assert!(near(
        (h.w.avatars.mv[usize::from(b)].x, AT.1),
        (AT.0 + 3.0, AT.1),
        0.1
    ));
    h.w.leave(h.slot());
    assert_eq!(h.w.placed(0).count(), 0);
}

#[test]
fn a_mark_is_told_when_it_is_laid_and_every_two_seconds() {
    let mut h = hero("pyreline");
    assert!(h.cast_at(1, 6.0, 0.0));
    let mut told = Vec::new();
    for t in 0..100 {
        h.run(0.05);
        for e in h.w.events() {
            if e.kind == ZoneEventKind::Placed {
                assert_eq!((e.actor, e.value >> 16 & 3), (h.slot(), 0));
                assert_eq!(e.value >> 18 & 7, Element::Fire as u32);
                assert_eq!(e.value >> 21, 5);
                told.push((t, e.value & 0xFFFF));
            }
        }
    }
    assert_eq!(told.len(), 3, "{told:?}");
    assert_eq!(told[0].1, 160);
    for w in told.windows(2) {
        assert_eq!(w[1].0 - w[0].0, w[0].1 as i32 - w[1].1 as i32);
    }
}

#[test]
fn the_way_between_two_segments() {
    let d = |a, b, c, e| placed::ways_distance2(a, b, c, e);
    assert_eq!(d((0.0, -1.0), (0.0, 1.0), (-1.0, 0.0), (1.0, 0.0)), 0.0);
    assert_eq!(d((3.0, 0.0), (5.0, 0.0), (0.0, 0.0), (1.0, 0.0)), 4.0);
    assert_eq!(d((0.0, 2.0), (4.0, 2.0), (1.0, 0.0), (1.0, 0.0)), 4.0);
}

// ---------------------------------------------------------------------------------------------
// Soak memory and the brace

/// A blow of a monster `dx` east for about `amount`.
fn blow(h: &mut Hero, dx: f32, atk: f32, heavy: bool) -> f32 {
    let s = Striker {
        slot: NONE,
        atk,
        level: 50,
        affix_mask: 0,
        hp_frac: 1.0,
        x: AT.0 + dx,
        z: AT.1,
        heavy,
    };
    let i = h.i();
    let before = h.hp() + barrier(h);
    for _ in 0..50 {
        if combat::hurt_avatar(&mut h.w, s, i, 1.0, false, Element::Fire) {
            break;
        }
    }
    before - h.hp() - barrier(h)
}

#[test]
fn a_brace_takes_seventy_percent_off_the_front_only() {
    let mut h = hero("keep_door");
    h.set(50.0);
    let open = blow(&mut h, 3.0, 150.0, false);
    h.at_full_life();
    assert!(h.cast());
    let (front, behind) = (
        blow(&mut h, 3.0, 150.0, false),
        blow(&mut h, -3.0, 150.0, false),
    );
    // A blow rolls 15 % either way.
    assert!((0.2..0.42).contains(&(front / open)), "{open} → {front}");
    assert!((0.7..1.4).contains(&(behind / open)), "{open} → {behind}");
    // The resource drains, and the brace ends after its time.
    h.set(50.0);
    h.run(1.0);
    assert!(h.res() < 50.0 - 8.0);
    assert!(soak::bracing(&h.w, h.i()));
    h.run(1.6);
    assert!(!soak::bracing(&h.w, h.i()));
}

#[test]
fn a_heavy_blow_in_the_free_time_pays_the_brace_back() {
    let after = |wait: f32, heavy: bool| {
        let mut h = hero("keep_door");
        h.set(50.0);
        assert!(h.cast());
        h.run(wait);
        blow(&mut h, 3.0, 100.0, heavy);
        h.run(0.5);
        h.res()
    };
    let resolve = after(0.6, true);
    // And what the blow itself gave.
    assert!((70.0..75.0).contains(&resolve), "50 and 20: {resolve}");
    assert!(after(0.6, false) < 45.0, "a small blow is no reason");
    assert!(after(1.1, true) < 45.0, "too late");
}

#[test]
fn the_shove_gives_back_what_was_soaked_up_to_its_cap() {
    let shove = |blows: u32, atk: f32| {
        let mut h = hero("keep_door");
        let m = post(&mut h, 2.0, 0.0);
        let behind = post(&mut h, -2.0, 0.0);
        pin(&mut h, m);
        pin(&mut h, behind);
        h.set(100.0);
        assert!(h.cast());
        for _ in 0..blows {
            h.at_full_life();
            blow(&mut h, 3.0, atk, false);
        }
        h.run(1.0);
        // A second tap once the free time is over.
        assert!(!h.cast());
        assert!(!soak::bracing(&h.w, h.i()));
        // Its own blows on the hero come back as a few points of thorns.
        assert!(POST - life(&h, behind) < 20.0);
        (POST - life(&h, m), h.max_hp())
    };
    let (plain, _) = shove(0, 0.0);
    assert!(plain > 0.0);
    let (some, _) = shove(1, 400.0);
    assert!(some > plain, "{plain} → {some}");
    let (full, max) = shove(12, 1500.0);
    assert!(
        full > 0.6 * max && full < 0.6 * max + plain * 3.0,
        "{full} of {max}"
    );
}

#[test]
fn a_brace_stops_missiles_holds_the_basic_attack_and_ends_with_another_cast() {
    let mut h = hero("keep_door");
    h.set(100.0);
    assert!(h.cast());
    let i = h.i();
    assert!(soak::stops(&h.w, i, -8.0, 0.0), "flying at its face");
    assert!(!soak::stops(&h.w, i, 8.0, 0.0), "from behind");
    assert!(!h.cast_at(0, 2.0, 0.0), "no basic attack");
    assert!(soak::bracing(&h.w, i));
    let m = post(&mut h, 2.0, 0.0);
    h.run(0.1);
    let mut sheet = h.w.avatars.sheet[i];
    sheet.bar[2] = Some(SkillId(fixture().skills.find("cleave").unwrap() as u16));
    h.w.set_sheet(h.slot(), &sheet);
    assert!(h.cast_at(2, 2.0, 0.0));
    assert!(!soak::bracing(&h.w, i));
    assert!(life(&h, m) < POST, "the shove came first");
    // A stun breaks it without one.
    take_up(&mut h, "keep_door");
    assert!(h.cast());
    let left = life(&h, m);
    let stun = h.w.keys.s.stun;
    status::apply_avatar(&mut h.w, i, stun, 0.5, 0.0, 1);
    h.run(0.05);
    assert!(!soak::bracing(&h.w, i));
    assert_eq!(life(&h, m), left);
}

#[test]
fn soaked_blows_give_resolve_and_feed_earthsplitter_for_three_seconds() {
    let splits = |wait: f32, soak_first: bool| {
        let mut h = hero("earthsplitter");
        let m = post(&mut h, 4.0, 0.0);
        pin(&mut h, m);
        let i = h.i();
        let max = h.max_hp();
        let big = max * 0.5;
        if soak_first {
            combat::barrier_avatar(&mut h.w, i, 0.6, 30.0);
            let held = barrier(&h);
            h.set(0.0);
            combat::damage_avatar(&mut h.w, i, big as u32, NONE, Element::Physical, 0);
            assert!(barrier(&h) < held && h.hp() >= max - 1.0);
            assert!((h.res() - 30.0).abs() < 1.0, "50 % at 0.6: {}", h.res());
            combat::break_barrier(&mut h.w, i);
        }
        h.run(wait);
        let ctx = soak::more(
            &h.w,
            i,
            &h.w.avatars.build[i]
                .skill(h.w.avatars.sheet[i].bar[1].unwrap())
                .unwrap()
                .params,
        );
        assert!(h.cast_at(1, 4.0, 0.0));
        h.run(1.2);
        (ctx, POST - life(&h, m))
    };
    let (none, plain) = splits(0.2, false);
    assert!(none == 0.0 && plain > 0.0);
    let (more, _) = splits(0.2, true);
    assert!(
        (more - 2.5).abs() < 0.1,
        "half a tenth's worth, five times: {more}"
    );
    let (late, _) = splits(3.2, true);
    assert_eq!(late, 0.0);
}

#[test]
fn barriers_add_up_to_the_cap_and_do_not_time_out_with_the_stat() {
    let mut h = hero("keep_door");
    let i = h.i();
    let max = h.max_hp();
    let share = |h: &Hero| barrier(h) / max;
    combat::barrier_avatar(&mut h.w, i, 0.15, 1.0);
    combat::barrier_avatar(&mut h.w, i, 0.15, 1.0);
    let one = share(&h);
    assert!((0.14..0.2).contains(&one), "the stronger holds: {one}");
    h.run(1.2);
    assert_eq!(barrier(&h), 0.0);
    // A recompile would read the stat from the build again: the test keeps it clean.
    for (stat, v) in [
        (StatId::BarrierAdds, 0.4),
        (StatId::BarrierPvp, 0.2),
        (StatId::HealLess, 0.5),
    ] {
        give_stat(&mut h, stat, v);
    }
    combat::barrier_avatar(&mut h.w, i, 0.15, 1.0);
    combat::barrier_avatar(&mut h.w, i, 0.15, 1.0);
    assert!((share(&h) - 2.0 * one).abs() < 0.01);
    combat::barrier_avatar(&mut h.w, i, 0.15, 1.0);
    assert!((share(&h) - 0.4).abs() < 0.001);
    for _ in 0..60 {
        h.w.tick();
        for (stat, v) in [(StatId::BarrierAdds, 0.4), (StatId::BarrierPvp, 0.2)] {
            give_stat(&mut h, stat, v);
        }
    }
    assert!((share(&h) - 0.4).abs() < 0.001, "{}", share(&h));
    // A player's blow finds half of it.
    soak::before_player_blow(&mut h.w, i, event_flags::FROM_AVATAR);
    assert!((share(&h) - 0.2).abs() < 0.001);
}

// ---------------------------------------------------------------------------------------------
// Forks

#[test]
fn every_third_strike_slows() {
    let mut h = hero("strike");
    let m = post(&mut h, 1.4, 0.0);
    pin(&mut h, m);
    let mut slowed = Vec::new();
    for _ in 0..6 {
        take_up(&mut h, "strike");
        assert!(h.cast_at(1, 1.4, 0.0));
        h.run(0.5);
        slowed.push(h.foe_has(m, "slow"));
        h.w.monsters.statuses[usize::from(m.slot)].remove(h.w.keys.s.slow);
    }
    assert_eq!(slowed, [false, false, true, false, false, true]);
}

#[test]
fn earthsplitter_leaves_a_fifth_of_the_barrier_and_cracks_in_a_lane() {
    let mut h = hero("earthsplitter");
    let i = h.i();
    combat::barrier_avatar(&mut h.w, i, 0.4, 30.0);
    let held = barrier(&h);
    assert!(h.cast_at(1, 4.0, 0.0));
    assert!((barrier(&h) - held * 0.2).abs() < 2.0);

    let mut h = hero("earthsplitter");
    let (inside, beside) = (post(&mut h, 5.5, 0.0), post(&mut h, 4.0, 2.6));
    pin(&mut h, inside);
    pin(&mut h, beside);
    let lane = [("column", 6.0), ("width", 1.0), ("knock", 0.0)];
    fire_with(&mut h, 4.0, 0.0, &lane);
    h.run(0.7);
    assert!(life(&h, inside) < POST && life(&h, beside) == POST);
}

#[test]
fn the_door_heals_what_it_takes_and_covers_who_stands_behind() {
    let mut h = hero("keep_door");
    let sheet = h.w.avatars.sheet[h.i()];
    let behind = h.w.join_avatar(&sheet, AT.0 - 3.0, AT.1).unwrap();
    let ahead = h.w.join_avatar(&sheet, AT.0 + 3.0, AT.1).unwrap();
    for b in [h.slot(), behind, ahead] {
        h.w.set_party(b, 7);
    }
    h.set(100.0);
    let fork = [("guardHeal", 0.05), ("shelter", 1.0), ("allies", 8.0)];
    fire_with(&mut h, 3.0, 0.0, &fork);
    h.w.tick();
    let covered = |h: &Hero, b: u16| h.w.avatars.statuses[usize::from(b)].has(h.w.keys.s.sheltered);
    assert!(covered(&h, behind) && !covered(&h, ahead));
    let i = h.i();
    let max = h.max_hp();
    h.w.avatars.life[i].hp = max * 0.5;
    blow(&mut h, 3.0, 1.0, false);
    let healed = h.hp() / max;
    assert!(healed > 0.54, "{healed}");
    blow(&mut h, 3.0, 1.0, false);
    assert!(h.hp() / max <= healed, "once a second");
}

#[test]
fn the_forks_of_the_oath_run_on_parameters() {
    // Three Pyres, held while the Warden is near (the key), then burnt out.
    let mut h = hero("pyreline");
    let three = [("heads", 3.0), ("length", 4.0), ("lineHold", 10.0)];
    fire_with(&mut h, 4.0, 0.0, &three);
    assert_eq!(h.w.placed(h.slot()).count(), 3);
    h.run(12.0);
    assert_eq!(h.w.placed(h.slot()).count(), 3);
    let i = h.i();
    h.w.avatars.mv[i].x += 20.0;
    h.run(8.3);
    assert_eq!(h.w.placed(h.slot()).count(), 0);

    // Stored Heat stuns the Burning, and the wave goes farther.
    let mut h = hero("cinderstroke");
    let (hot, cold) = (post(&mut h, 4.0, 0.0), post(&mut h, 5.0, 0.0));
    let far = post(&mut h, 12.0, 0.0);
    for m in [hot, cold, far] {
        pin(&mut h, m);
    }
    let burn = h.w.keys.s.burn;
    status::apply_monster(&mut h.w, usize::from(hot.slot), burn, 5.0, 1.0, 1, None);
    let i = h.i();
    h.w.skills.avatars[i].waves = crate::zone::systems::wave::Waves {
        until: 0,
        loads: 1,
        size: 2.0,
        keep: u64::MAX,
    };
    let stored = [("waveStun", 0.6), ("waveReach", 2.0), ("burn", 0.0)];
    fire_with(&mut h, 4.0, 0.0, &stored);
    assert!(h.foe_has(hot, "stun") && !h.foe_has(cold, "stun"));
    assert!(life(&h, cold) < POST && life(&h, far) < POST);

    // Torn Margin: the cone's ground slows.
    let mut h = hero("page_ripper");
    let m = post(&mut h, 6.0, 0.0);
    pin(&mut h, m);
    fire_with(&mut h, 6.0, 0.0, &[("zoneDur", 4.0), ("zoneSlow", 0.3)]);
    h.run(0.5);
    assert!(h.foe_has(m, "slow"));
}

// ---------------------------------------------------------------------------------------------
// The tick

#[test]
fn the_mechanics_do_not_allocate_and_replay_to_the_same_state() {
    let run = |count: bool| {
        let mut h = hero("pyreline");
        let load = [
            "pyreline",
            "debt_cut",
            "pyreline",
            "keep_door",
            "hauling",
            "brand",
            "cinderstroke",
            "whirl",
            "call_in",
            "cord",
            "take_fire",
            "cinderstroke",
            "page_ripper",
            "avalanche",
            "reaping",
        ];
        for (n, skill) in load.iter().enumerate() {
            for k in 0..3 {
                let m = post(&mut h, 2.0 + k as f32, (n % 3) as f32 - 1.0);
                h.w.monsters.life[usize::from(m.slot)].hp = 300.0 + 900.0 * k as f32;
            }
            take_up(&mut h, skill);
            h.set(100.0);
            let i = h.i();
            (h.w.avatars.mv[i].x, h.w.avatars.mv[i].z) = AT;
            h.w.tick();
            let cmd = [crate::zone::world::ZoneCommand {
                avatar: h.slot(),
                kind: crate::zone::world::ZoneCommandKind::Cast(
                    crate::zone::systems::skills::CastRequest {
                        slot: 1,
                        target: None,
                        point: Some((AT.0 + 4.0, AT.1)),
                    },
                ),
            }];
            for t in 0..30 {
                h.at_full_life();
                let info = measure(|| {
                    if t == 0 {
                        h.w.apply(&cmd);
                    }
                    h.w.tick();
                });
                assert!(
                    !count || info.count_total == 0,
                    "{skill}, tick {t}: {info:?}"
                );
            }
        }
        h.w.state_hash()
    };
    assert_eq!(run(true), run(false));
}

/// The load of `docs/performance.md`, "Placed marks": 100 avatars and 500 monsters that all walk, in
/// a 40 m square, for `TICKS` ticks. `MARKS` is 0 for none, 1 for 4 an avatar whose crossings deal
/// nothing, 2 with their bursts. The sim has no clock: time the run from outside.
#[test]
#[ignore = "a load to time, run by hand"]
fn marks_load() {
    let env = |key: &str, or: u32| {
        std::env::var(key)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(or)
    };
    let (marks, ticks) = (env("MARKS", 2), env("TICKS", 2000));
    let mut h = hero("pyreline");
    let sheet = h.w.avatars.sheet[0];
    for i in 1..100 {
        let (dx, dz) = ((i % 10) as f32 * 3.0, (i / 10) as f32 * 3.0);
        h.w.join_avatar(&sheet, AT.0 - 14.0 + dx, AT.1 - 14.0 + dz)
            .unwrap();
    }
    for i in 0..500 {
        let (dx, dz) = ((i % 25) as f32 * 1.6, (i / 25) as f32 * 1.6);
        post(&mut h, dx - 18.0, dz - 16.0);
    }
    let id = h.w.avatars.sheet[0].bar[1].unwrap();
    for n in 0..if marks > 0 { 400 } else { 0 } {
        let a = n / 4;
        let mv = h.w.avatars.mv[a];
        let (s, c) = rb_sim_math::sin_cos((n % 4) as f32 * 1.5 + a as f32);
        let aim = crate::zone::systems::skills::Aim {
            x: mv.x,
            z: mv.z,
            dir_x: c,
            dir_z: s,
            target: None,
        };
        let mut ctx = crate::zone::systems::skills::free_ctx(&h.w, a as u16, id, aim).unwrap();
        ctx.params.set(h.w.skills.keys.line_max, 4.0);
        ctx.params.set(h.w.skills.keys.line_dur, 3000.0);
        if marks == 1 {
            ctx.params.set(h.w.skills.keys.coef_cross, 0.0);
            ctx.params.set(h.w.keys.p.burn, 0.0);
        }
        let to = (mv.x + c * 7.0, mv.z + s * 7.0);
        placed::lay(&mut h.w, &ctx, (mv.x, mv.z), to);
    }
    for t in 0..ticks {
        for l in &mut h.w.avatars.life {
            l.hp = l.max_hp;
        }
        for m in 0..500_usize {
            h.w.monsters.life[m].hp = POST;
            let back = (t / 20 + m as u32).is_multiple_of(2);
            h.w.monsters.pos[m].x += if back { 0.2 } else { -0.2 };
        }
        h.w.tick();
    }
    let live: usize = (0..100).map(|a| h.w.placed(a).count()).sum();
    assert_eq!(live, if marks > 0 { 400 } else { 0 });
}
