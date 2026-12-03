//! Tests for P9 resource switches (`docs/specs/mmo.md` §15.14, issue #403):
//! - Reserve from laid traps (including `laid` zones) and standing sketch soldiers.
//! - Overheat hold until opened or life falls to 30%, growing self-burn, halved healing, and
//!   overheated cast counter (`perHotCast`, `hotCastMax`).
//! - Never overheat (`ResourceRule::NeverOverheat` and `StatId::NeverOverheat`).
//! - Alternating element (time window, 3 changes -> Freeze with ICD, same element preserves count,
//!   `noBeat` skips) and `VentBoost` (next cast of another element gains by resource just vented).

use std::sync::OnceLock;

use allocation_counter::measure;
use rb_sim_content::combat::{Effect, ResourceRule, SkillDef};
use rb_sim_content::ids::{BranchId, ParamId, SkillId, StatId as ContentStatId};
use rb_sim_content::num::Num;
use rb_sim_content::{ContentDb, Table};
use rb_sim_rng::Pcg32;

use super::skill_rule_tests::{Hero, db};
use crate::zone::state::MonsterRef;
use crate::zone::systems::combat;
use crate::zone::world::ZoneEventKind;

fn set(db: &ContentDb, s: &mut SkillDef, params: &[(&str, f32)]) {
    for &(key, v) in params {
        let id = ParamId(db.params.find(key).expect(key) as u16);
        s.params.0.retain(|(k, _)| *k != id);
        s.params.0.push((id, v));
    }
    s.params.0.sort_by_key(|(k, _)| *k);
}

fn set_slot(h: &mut Hero, db: &ContentDb, slot: usize, key: &str) {
    let i = h.i();
    let skill = SkillId(db.skills.find(key).expect(key) as u16);
    h.w.avatars.sheet[i].bar[slot] = Some(skill);
}

fn set_branch(h: &mut Hero, db: &ContentDb, key: &str) {
    let i = h.i();
    h.w.avatars.sheet[i].branches.main = Some(BranchId(db.branches.find(key).expect(key) as u16));
    h.w.avatars.dirty[i] = true;
    h.w.tick();
}

fn step(h: &mut Hero, seconds: f32) {
    for _ in 0..(seconds * 20.0).ceil() as u32 {
        h.w.tick();
    }
}

fn damage_to(h: &Hero, m: MonsterRef) -> u32 {
    h.w.events()
        .iter()
        .filter(|e| e.kind == ZoneEventKind::Damage && e.other == m.slot)
        .map(|e| e.value)
        .sum()
}

fn step_damage(h: &mut Hero, m: MonsterRef, seconds: f32) -> u32 {
    let mut total = damage_to(h, m);
    for _ in 0..(seconds * 20.0).ceil() as u32 {
        h.w.tick();
        total += damage_to(h, m);
    }
    total
}

/// Fixture cloning shipped content and wiring P9 rules onto test branches/skills:
/// - `bramble` (Strider): `ReserveTrap { reserve: 12, spring_gen: 20, max: 4 }`; `caltrops` gets `laid: 1`.
/// - `sketch_guard` (Glossator): `ReserveSoldier { reserve: 10, hold_decay: true }`.
/// - `kiln` (Emberwright): `OverheatHold { end_at_hp: 0.30, burn_step: 0.01, heal_less: 0.5 }`;
///   `vent` gets `perHotCast: 0.10`, `hotCastMax: 1.0`.
/// - `frost_ink` (Emberwright): `NeverOverheat`, `VentBoost { per_point: 0.01, max: 0.40 }`;
///   `frostshard` gets `noBeat: 1`; `shatter` key gets `alternateWindow: 4`, `alternateTarget: 3`,
///   `alternateFreeze: 2.0`, `alternateIcd: 6.0`.
fn fixture() -> &'static ContentDb {
    static DB: OnceLock<ContentDb> = OnceLock::new();
    DB.get_or_init(|| {
        let old = db();
        let mut new = old.clone();
        let mut skills = old.skills.rows().to_vec();
        let mut branches = old.branches.rows().to_vec();
        let mut passives = old.passives.rows().to_vec();

        let mut add_branch = |key: &str, class: &str, rules: Vec<ResourceRule>| {
            let mut b = branches[0].clone();
            b.key = key.to_owned();
            b.class = rb_sim_content::ids::ClassId(old.classes.find(class).expect(class) as u16);
            b.resource_rules = Some(rules);
            branches.push(b);
        };

        // Bramble: trap reserve.
        add_branch(
            "bramble",
            "strider",
            vec![ResourceRule::ReserveTrap {
                reserve: 12.0,
                spring_gen: 20.0,
                max: 4,
            }],
        );
        let caltrops = old.skills.find("caltrops").expect("caltrops");
        set(
            old,
            &mut skills[caltrops],
            &[("laid", 1.0), ("cooldown", 0.0), ("castTime", 0.0)],
        );
        let snare = old.skills.find("snaretrap").expect("snaretrap");
        set(
            old,
            &mut skills[snare],
            &[
                ("cooldown", 0.0),
                ("castTime", 0.0),
                ("arm", 0.0),
                ("duration", 2.0),
            ],
        );

        // Sketch-Guard: soldier reserve + hold decay.
        add_branch(
            "sketch_guard",
            "glossator",
            vec![
                ResourceRule::Regen { per_s: 2.0 },
                ResourceRule::Decay {
                    after: 1.0,
                    per_s: 10.0,
                    idle: rb_sim_content::combat::Idle::Cast,
                },
                ResourceRule::ReserveSoldier {
                    reserve: 10.0,
                    hold_decay: true,
                },
            ],
        );
        let draft = old.skills.find("draft_sword").expect("draft_sword");
        set(
            old,
            &mut skills[draft],
            &[
                ("cooldown", 0.0),
                ("cost", 0.0),
                ("consume", 0.0),
                ("minUnit", 0.0),
                ("castTime", 0.0),
            ],
        );

        // Kiln: OverheatHold + vent spending hot_casts.
        let overheated =
            rb_sim_content::ids::StatusId(old.statuses.find("overheat").expect("overheat") as u16);
        add_branch(
            "kiln",
            "emberwright",
            vec![
                ResourceRule::Overflow {
                    status: overheated,
                    seconds: 4.0,
                    burn: 0.03,
                },
                ResourceRule::OverheatHold {
                    end_at_hp: 0.30,
                    burn_step: 0.01,
                    heal_less: 0.50,
                },
            ],
        );
        let vent = old.skills.find("vent").expect("vent");
        set(
            old,
            &mut skills[vent],
            &[
                ("perHotCast", 0.10),
                ("hotCastMax", 1.0),
                ("cooldown", 0.0),
                ("castTime", 0.0),
            ],
        );
        let emberbolt = old.skills.find("emberbolt").expect("emberbolt");
        set(
            old,
            &mut skills[emberbolt],
            &[("cooldown", 0.0), ("castTime", 0.0)],
        );

        // Frost-Ink: NeverOverheat + VentBoost + Alternating element on `shatter` key.
        add_branch(
            "frost_ink",
            "emberwright",
            vec![
                ResourceRule::Overflow {
                    status: overheated,
                    seconds: 4.0,
                    burn: 0.03,
                },
                ResourceRule::NeverOverheat,
                ResourceRule::VentBoost {
                    per_point: 0.01,
                    max: 0.40,
                },
            ],
        );
        let frostshard = old.skills.find("frostshard").expect("frostshard");
        set(
            old,
            &mut skills[frostshard],
            &[("noBeat", 1.0), ("cooldown", 0.0), ("castTime", 0.0)],
        );
        let icelance = old.skills.find("icelance").expect("icelance");
        set(
            old,
            &mut skills[icelance],
            &[
                ("cooldown", 0.0),
                ("cost", 0.0),
                ("castTime", 0.0),
                ("vent", 30.0),
            ],
        );

        let stat = |key: &str, value: f32| Effect::Stat {
            stat: ContentStatId(old.stats.find(key).expect(key) as u16),
            value: Num::constant(value),
            more: false,
            when: None,
        };
        let rimereader = old.passives.find("rimereader").expect("rimereader");
        passives[rimereader].effects = vec![
            stat("neverOverheat", 1.0),
            stat("alternateWindow", 4.0),
            stat("alternateTarget", 3.0),
            stat("alternateFreeze", 2.0),
            stat("alternateIcd", 6.0),
        ];

        new.skills = Table::new(skills);
        new.branches = Table::new(branches);
        new.passives = Table::new(passives);
        new
    })
}

#[test]
fn trap_reserve_caps_at_four_and_springs_for_resource() {
    let db = fixture();
    let mut h = Hero::on(db, "snaretrap", &[], false);
    set_slot(&mut h, db, 2, "caltrops");
    set_branch(&mut h, db, "bramble");

    let base_max = h.w.effective_max_resource(h.slot());
    assert!((base_max - 100.0).abs() < 0.1);
    h.set(base_max);

    // Lay 2 snaretraps and 2 caltrops (laid: 1) => 4 * 12 = 48 reserved, max = 52.
    h.cast_at(1, 4.0, 0.0);
    h.cast_at(1, 6.0, 0.0);
    h.cast_at(2, -4.0, 0.0);
    h.cast_at(2, -8.0, 0.0);
    step(&mut h, 0.1);

    assert_eq!(h.w.skills().traps().len(), 2);
    assert!((h.w.effective_max_resource(h.slot()) - 52.0).abs() < 0.1);
    assert!((h.res() - 52.0).abs() < 0.1);

    // Laying a 5th removes the oldest, keeping 4 laid and 52 max.
    h.cast_at(1, 9.0, 0.0);
    assert!((h.w.effective_max_resource(h.slot()) - 52.0).abs() < 0.1);

    // Spawn a monster on the trap at (+9, 0) to spring it.
    let _m = h.foe(9.0, 0.0);
    h.set(0.0);
    let alloc = measure(|| step(&mut h, 0.2));
    assert_eq!(alloc.count_total, 0, "trap spring must not allocate");

    // 1 trap sprung => reserve drops to 36 (max 64) and +20 resource returned.
    assert!((h.w.effective_max_resource(h.slot()) - 64.0).abs() < 0.1);
    assert!((h.res() - 20.0).abs() < 0.1);

    // Let remaining traps expire without springing: reserve frees, no spring_gen.
    let res_before = h.res();
    step(&mut h, 5.5);
    assert!((h.w.effective_max_resource(h.slot()) - 100.0).abs() < 0.1);
    assert!(h.res() <= res_before + 1.0);
}

#[test]
fn soldier_reserve_holds_decay() {
    let db = fixture();
    let mut h = Hero::on(db, "draft_sword", &[], false);
    set_branch(&mut h, db, "sketch_guard");
    h.set(100.0);

    // Summon 2 soldiers => 20 reserved, max = 80, resource clamped to 80.
    h.cast_at(1, 0.0, 0.0);
    h.cast_at(1, 0.0, 0.0);
    assert!((h.w.effective_max_resource(h.slot()) - 80.0).abs() < 0.1);
    assert!((h.res() - 80.0).abs() < 0.1);

    // Wait 3 s: decay is held while soldiers stand (resource does not drop below 80).
    step(&mut h, 3.0);
    assert!((h.res() - 80.0).abs() < 0.1);
}

#[test]
fn fork_hooks_hot_cast_min_open_left_and_alt_element_cd_loss() {
    let db = fixture();

    // 1) hotCastMin + openLeft on OverheatHold:
    let mut h = Hero::on(db, "emberbolt", &[], false);
    set_slot(&mut h, db, 2, "vent");
    set_branch(&mut h, db, "kiln");
    let i = h.i();
    let m = h.foe(2.0, 0.0);

    // With hotCastMin = 5 and only 2 overheated casts, vent gives 0 hot_cast bonus,
    // and openLeft = 60 leaves 60 resource after opening.
    let vent_id = SkillId(db.skills.find("vent").unwrap() as u16);
    let mut vent_with_hooks = db.skills.get(vent_id.index()).unwrap().clone();
    set(
        db,
        &mut vent_with_hooks,
        &[("hotCastMin", 5.0), ("openLeft", 60.0)],
    );
    let mut custom_db = db.clone();
    let mut skills = db.skills.rows().to_vec();
    skills[vent_id.index()] = vent_with_hooks;
    custom_db.skills = Table::new(skills);
    let custom_db: &'static ContentDb = Box::leak(Box::new(custom_db));

    let mut h_fork = Hero::on(custom_db, "emberbolt", &[], false);
    set_slot(&mut h_fork, custom_db, 2, "vent");
    set_branch(&mut h_fork, custom_db, "kiln");
    let m2 = h_fork.foe(2.0, 0.0);

    combat::gain(&mut h.w, i, 100.0, false);
    assert!(h.cast_at(1, -4.0, 0.0));
    assert!(h.cast_at(1, -4.0, 0.0));
    assert!(h.cast_at(2, 0.0, 0.0));
    let dmg_no_min = damage_to(&h, m);
    assert!(dmg_no_min > 0, "events: {:?}", h.w.events());

    let i2 = h_fork.i();
    combat::gain(&mut h_fork.w, i2, 100.0, false);
    assert!(h_fork.cast_at(1, -4.0, 0.0));
    assert!(h_fork.cast_at(1, -4.0, 0.0));
    assert!(h_fork.cast_at(2, 0.0, 0.0));
    let dmg_below_min = damage_to(&h_fork, m2);
    assert!(
        dmg_below_min < dmg_no_min,
        "below hotCastMin ({dmg_below_min}) should deal less than without min ({dmg_no_min})"
    );
    assert!(
        (h_fork.res() - 60.0).abs() < 0.1,
        "openLeft=60 should leave 60 resource, got {}",
        h_fork.res()
    );

    // 2) altCd + sameElementLess:
    let icelance_id = SkillId(db.skills.find("icelance").unwrap() as u16);
    let emberbolt_id = SkillId(db.skills.find("emberbolt").unwrap() as u16);
    let mut custom_db2 = db.clone();
    let mut skills2 = db.skills.rows().to_vec();
    set(
        db,
        &mut skills2[icelance_id.index()],
        &[("altCd", 1.5), ("sameElementLess", 0.30)],
    );
    set(db, &mut skills2[emberbolt_id.index()], &[("cooldown", 4.0)]);
    custom_db2.skills = Table::new(skills2);
    let custom_db2: &'static ContentDb = Box::leak(Box::new(custom_db2));

    let mut h3 = Hero::on(custom_db2, "emberbolt", &[], false);
    set_slot(&mut h3, custom_db2, 2, "icelance");
    set_branch(&mut h3, custom_db2, "frost_ink");
    let m3 = h3.foe(4.0, 0.0);

    // Cast Ember Bolt (Fire, 4s CD = 80 ticks) away from m3, then Ice Lance (Frost, changes element -> -1.5s = -30 ticks).
    h3.cast_at(1, -4.0, 0.0);
    let cd_before = h3.w.cooldown_ticks(h3.slot(), emberbolt_id);
    assert!(cd_before >= 75);
    h3.w.rng_combat = Pcg32::new(42, 1);
    h3.cast_at(2, 4.0, 0.0);
    let cd_after = h3.w.cooldown_ticks(h3.slot(), emberbolt_id);
    assert!(
        cd_before - cd_after >= 29,
        "expected >= 1.5s (30 ticks) off emberbolt CD: {cd_before} -> {cd_after}"
    );
    let dmg_changed = step_damage(&mut h3, m3, 0.3);

    // Cast Ice Lance again (Frost after Frost -> sameElementLess 30%).
    let (mx, mz) = h3.foe_at(m3);
    let (hx, hz) = h3.at();
    h3.set(100.0);
    h3.w.rng_combat = Pcg32::new(42, 1);
    assert!(h3.cast_at(2, mx - hx, mz - hz));
    let dmg_same = step_damage(&mut h3, m3, 0.3);
    assert!(
        dmg_same > 0 && dmg_same < dmg_changed,
        "same element again ({dmg_same}) should deal less than changed ({dmg_changed})"
    );
}

#[test]
fn overheat_hold_grows_burn_halves_healing_and_ends_at_30_pct_or_vent() {
    let db = fixture();
    let mut h = Hero::on(db, "emberbolt", &[], false);
    set_slot(&mut h, db, 2, "vent");
    set_branch(&mut h, db, "kiln");

    let i = h.i();
    let max_hp = h.max_hp();
    // Fill resource to trigger OverheatHold.
    combat::gain(&mut h.w, i, 100.0, false);
    assert!(h.w.avatars.life[i].overflow > 0.0);

    // Holds past 4 s!
    step(&mut h, 6.0);
    assert!(h.w.avatars.life[i].overflow > 0.0);

    // Healing is halved while Overheated.
    h.w.avatars.life[i].hp = max_hp * 0.5;
    let before_heal = h.hp();
    combat::heal_avatar(&mut h.w, i, 100.0, false);
    let healed = h.hp() - before_heal;
    assert!(
        (healed - 50.0).abs() < 2.0,
        "expected halved heal ~50, got {healed}"
    );

    // Casts while Overheated burn 3%, then 4% of max_hp and increment counter.
    h.at_full_life();
    h.cast_at(1, 4.0, 0.0);
    let burn1 = max_hp - h.hp();
    assert!((burn1 - max_hp * 0.03).abs() < 2.0, "burn1={burn1}");

    h.at_full_life();
    h.cast_at(1, 4.0, 0.0);
    let burn2 = max_hp - h.hp();
    assert!((burn2 - max_hp * 0.04).abs() < 2.0, "burn2={burn2}");

    // Vent opens the door, spends 2 casts (+20%), and ends Overheat.
    let m = h.foe(2.0, 0.0);
    h.cast_at(2, 0.0, 0.0);
    assert_eq!(h.w.avatars.life[i].overflow, 0.0);
    assert!(damage_to(&h, m) > 0);

    // Re-enter Overheat and drop HP to <= 30%: ends Overheat with 0 resource.
    combat::gain(&mut h.w, i, 100.0, false);
    assert!(h.w.avatars.life[i].overflow > 0.0);
    h.w.avatars.life[i].hp = max_hp * 0.29;
    step(&mut h, 0.1);
    assert_eq!(h.w.avatars.life[i].overflow, 0.0);
    assert_eq!(h.res(), 0.0);
}

#[test]
fn never_overheat_and_alternating_element_and_vent_boost() {
    let db = fixture();
    let mut h = Hero::on(db, "emberbolt", &["rimereader"], false);
    set_slot(&mut h, db, 2, "icelance");
    set_slot(&mut h, db, 3, "frostshard");
    set_branch(&mut h, db, "frost_ink");

    let i = h.i();
    // NeverOverheat: filling to 100 does not enter overflow.
    combat::gain(&mut h.w, i, 100.0, false);
    assert_eq!(h.w.avatars.life[i].overflow, 0.0);

    // Alternating element: Fire -> Frost (1) -> Frost (same, stays 1) -> frostshard (noBeat, stays 1)
    // -> Fire (2) -> Frost (3: Freezes!).
    let m = h.foe(4.0, 0.0);
    let freeze_id = rb_sim_content::ids::StatusId(db.statuses.find("freeze").unwrap() as u16);

    h.cast_at(1, 4.0, 0.0); // Fire (initial)
    h.cast_at(2, 4.0, 0.0); // Frost (change 1, also vents 30)
    h.cast_at(2, 4.0, 0.0); // Frost again (stays 1)
    h.cast_at(3, 4.0, 0.0); // frostshard noBeat (stays 1)
    assert!(!h.foe_has(m, "freeze"));

    h.cast_at(1, 4.0, 0.0); // Fire (change 2, also consumes VentBoost +30%)
    step(&mut h, 0.3);
    assert!(!h.foe_has(m, "freeze"));

    h.cast_at(2, 4.0, 0.0); // Frost (change 3 -> Freeze!)
    step(&mut h, 0.3);
    assert!(h.foe_has(m, "freeze"));

    // Within 6 s ICD, another 3 changes do not Freeze.
    h.w.monsters.statuses[usize::from(m.slot)].remove(freeze_id);
    h.cast_at(1, 4.0, 0.0); // 1
    h.cast_at(2, 4.0, 0.0); // 2
    h.cast_at(1, 4.0, 0.0); // 3 (on ICD)
    step(&mut h, 0.3);
    assert!(!h.foe_has(m, "freeze"));

    // After 6 s ICD, 3 changes Freeze again.
    step(&mut h, 6.5);
    h.cast_at(1, 4.0, 0.0); // initial
    h.cast_at(2, 4.0, 0.0); // 1
    h.cast_at(1, 4.0, 0.0); // 2
    h.cast_at(2, 4.0, 0.0); // 3 -> Freeze!
    step(&mut h, 0.3);
    assert!(h.foe_has(m, "freeze"));
}

#[test]
fn vent_boost_increases_next_different_element_cast() {
    let db = fixture();
    let mut h = Hero::on(db, "emberbolt", &[], false);
    set_slot(&mut h, db, 2, "icelance");
    set_branch(&mut h, db, "frost_ink");
    h.w.rng_combat = Pcg32::new(42, 1);

    let m = h.foe(4.0, 0.0);

    // Baseline Fire cast without vent boost.
    h.cast_at(1, 4.0, 0.0);
    let base_dmg = damage_to(&h, m);

    // Vent 30 via Frost cast, then Fire cast gains +30%.
    h.set(30.0);
    h.cast_at(2, 4.0, 0.0);
    h.w.rng_combat = Pcg32::new(42, 1);
    h.cast_at(1, 4.0, 0.0);
    let boosted_dmg = damage_to(&h, m);

    assert!(
        boosted_dmg > base_dmg,
        "expected boosted_dmg ({boosted_dmg}) > base_dmg ({base_dmg})"
    );
}
