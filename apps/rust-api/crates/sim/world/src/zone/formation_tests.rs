//! Soldier formations, soldier erasure, and standing-soldier rules (Sketch-Guard, P8) on a
//! fixture `ContentDb` so shipped `content/*.json` stays untouched.

use std::sync::OnceLock;

use allocation_counter::measure;
use rb_sim_content::combat::{Behavior, ParamDef, ResourceRule, SkillDef, Targeting};
use rb_sim_content::common::{Element, MonsterRank};
use rb_sim_content::ids::{BranchId, ClassId, ParamId, PetId};
use rb_sim_content::{ContentDb, Table};

use super::skill_rule_tests::{AT, Hero, db};
use crate::rpg::stats::StatId;
use crate::zone::state::MonsterRef;
use crate::zone::systems::formations::{self, Formation};
use crate::zone::systems::pets::{self, DraftSource, SKETCH_SLOTS, Soldier};
use crate::zone::systems::skills::CastRequest;
use crate::zone::world::{ZoneCommand, ZoneCommandKind};

fn set(db: &ContentDb, s: &mut SkillDef, params: &[(&str, f32)]) {
    for &(key, v) in params {
        let id = ParamId(db.params.find(key).expect(key) as u16);
        s.params.0.retain(|(k, _)| *k != id);
        s.params.0.push((id, v));
    }
    s.params.0.sort_by_key(|(k, _)| *k);
}

fn fixture() -> &'static ContentDb {
    static DB: OnceLock<ContentDb> = OnceLock::new();
    DB.get_or_init(|| {
        let old = db();
        let mut new = old.clone();

        let mut param_rows = old.params.rows().to_vec();
        for key in [
            "formation",
            "wallTough",
            "volleyEvery",
            "erase",
            "eraseGen",
            "eraseSketch",
        ] {
            if old.params.find(key).is_none() {
                param_rows.push(ParamDef {
                    key: key.to_owned(),
                });
            }
        }
        new.params = Table::new(param_rows);

        let gloss_class = ClassId(old.classes.find("glossator").expect("glossator") as u16);
        let mut branch_rows = old.branches.rows().to_vec();
        let mut gloss_branch = branch_rows
            .iter()
            .position(|b| b.class == gloss_class)
            .map(|i| BranchId(i as u16));
        if let Some(bid) = gloss_branch {
            let b = &mut branch_rows[bid.index()];
            let mut rules = old.resource_rules(gloss_class, None).to_vec();
            rules.push(ResourceRule::HoldWhileSoldier);
            b.resource_rules = Some(rules);
        } else {
            let mut cls_rows = old.classes.rows().to_vec();
            cls_rows[gloss_class.index()]
                .resource
                .rules
                .push(ResourceRule::HoldWhileSoldier);
            new.classes = Table::new(cls_rows);
            gloss_branch = None;
        }
        new.branches = Table::new(branch_rows);

        let mut skill_rows = old.skills.rows().to_vec();
        let base_cmd = old.skills.find("sic").expect("sic");
        let mut form_up = skill_rows[base_cmd].clone();
        form_up.key = "form_up_test".to_owned();
        form_up.class = gloss_class;
        form_up.branch = gloss_branch;
        form_up.behavior = Behavior::Command;
        form_up.targeting = Targeting::Own;
        form_up.element = Element::Shadow;
        set(
            &new,
            &mut form_up,
            &[
                ("formation", 1.0),
                ("wallTough", 0.3),
                ("volleyEvery", 2.0),
                ("castTime", 0.0),
                ("cooldown", 0.0),
                ("cost", 0.0),
            ],
        );
        skill_rows.push(form_up);

        let mut rub_out = skill_rows[base_cmd].clone();
        rub_out.key = "rub_out_test".to_owned();
        rub_out.class = gloss_class;
        rub_out.branch = gloss_branch;
        rub_out.behavior = Behavior::Command;
        rub_out.targeting = Targeting::Own;
        rub_out.element = Element::Shadow;
        set(
            &new,
            &mut rub_out,
            &[
                ("erase", 1.0),
                ("eraseGen", 40.0),
                ("radius", 4.0),
                ("coef", 1.5),
                ("castTime", 0.0),
                ("cooldown", 0.5),
                ("cost", 0.0),
            ],
        );
        skill_rows.push(rub_out);

        let mut rub_out_fork = skill_rows[base_cmd].clone();
        rub_out_fork.key = "rub_out_fork_test".to_owned();
        rub_out_fork.class = gloss_class;
        rub_out_fork.branch = gloss_branch;
        rub_out_fork.behavior = Behavior::Command;
        rub_out_fork.targeting = Targeting::Own;
        rub_out_fork.element = Element::Shadow;
        set(
            &new,
            &mut rub_out_fork,
            &[
                ("erase", 1.0),
                ("eraseGen", 40.0),
                ("eraseSketch", 1.0),
                ("duration", 10.0),
                ("radius", 4.0),
                ("coef", 2.0),
                ("castTime", 0.0),
                ("cooldown", 0.5),
                ("cost", 0.0),
            ],
        );
        skill_rows.push(rub_out_fork);

        new.skills = Table::new(skill_rows);
        new
    })
}

fn give_stat(h: &mut Hero, stat: StatId, v: f32) {
    let a = h.i();
    h.w.avatars.build[a].totals.add[stat.index()] = v;
}

fn slot_of_soldier(h: &Hero, j: usize) -> usize {
    h.w.pets.sketch_slot(h.i(), j)
}

fn put_soldier(h: &mut Hero, db: &ContentDb, pet_key: &str, dx: f32, dz: f32) -> usize {
    let a = h.i();
    let kind = PetId(db.pets.find(pet_key).expect(pet_key) as u16);
    let soldier = Soldier::plain(DraftSource::Skill);
    pets::draft(
        &mut h.w,
        a,
        kind,
        1,
        SKETCH_SLOTS,
        30.0,
        soldier,
        Some((AT.0 + dx, AT.1 + dz)),
    );
    (0..SKETCH_SLOTS)
        .rev()
        .map(|j| h.w.pets.sketch_slot(a, j))
        .find(|&p| h.w.pets.list[p].live())
        .expect("drafted soldier")
}

fn step_ticks(h: &mut Hero, n: usize) {
    for _ in 0..n {
        h.w.tick();
    }
}

fn cast_target(h: &mut Hero, target: Option<MonsterRef>) {
    h.w.apply(&[ZoneCommand {
        avatar: h.i() as u16,
        kind: ZoneCommandKind::Cast(CastRequest {
            slot: 1,
            target,
            point: Some((AT.0 + 1.0, AT.1)),
        }),
    }]);
    h.w.tick();
}

#[test]
fn wall_formation_lines_swordsmen_between_caster_and_target_and_adds_thirty_percent_life() {
    let db = fixture();
    let mut h = Hero::on(db, "form_up_test", &[], false);
    let p0 = put_soldier(&mut h, db, "draftsword", -2.0, -2.0);
    let p1 = put_soldier(&mut h, db, "draftsword", -2.0, 2.0);
    let target = h.foe(10.0, 0.0);

    let base_max_hp = h.w.pets.list[p0].max_hp;

    // Toggle 1 -> Wall.
    cast_target(&mut h, Some(target));
    assert_eq!(h.w.pets.owners[h.i()].formation, Formation::Wall);

    step_ticks(&mut h, 60);
    let wall_max_hp = h.w.pets.list[p0].max_hp;
    assert!(
        (wall_max_hp - base_max_hp * 1.3).abs() < 0.5,
        "expected +30% max_hp in Wall: base={base_max_hp}, got={wall_max_hp}"
    );

    // Swordsmen should stand between caster (AT.0) and target, separated along z.
    let s0 = h.w.pets.list[p0];
    let s1 = h.w.pets.list[p1];
    let tx = h.w.monsters.pos[target.slot as usize].x;
    assert!(
        s0.x > AT.0 && s0.x < tx,
        "swordsman 0 x={} not between caster ({}) and target ({tx})",
        s0.x,
        AT.0
    );
    assert!(
        s1.x > AT.0 && s1.x < tx,
        "swordsman 1 x={} not between caster ({}) and target ({tx})",
        s1.x,
        AT.0
    );
    assert!(
        (s0.z - s1.z).abs() > 0.5,
        "swordsmen should spread in a line perpendicular to target: z0={}, z1={}",
        s0.z,
        s1.z
    );

    // Toggle 2 -> Volley: Wall toughness is removed.
    cast_target(&mut h, None);
    assert_eq!(h.w.pets.owners[h.i()].formation, Formation::Volley);
    step_ticks(&mut h, 1);
    assert!(
        (h.w.pets.list[p0].max_hp - base_max_hp).abs() < 0.5,
        "Wall toughness should revert outside Wall"
    );
}

#[test]
fn volley_formation_fires_archers_together_every_two_seconds() {
    let db = fixture();
    let mut h = Hero::on(db, "form_up_test", &[], false);
    give_stat(&mut h, StatId::PetLife, 100.0);
    put_soldier(&mut h, db, "draftbow", -1.0, -1.0);
    put_soldier(&mut h, db, "draftbow", -1.0, 1.0);
    let m = h.spawn(MonsterRank::Boss, 5.0, 0.0);
    let ms = m.slot as usize;
    h.w.monsters.life[ms].max_hp = 50_000.0;
    h.w.monsters.life[ms].hp = 50_000.0;

    // Toggle 1 -> Wall, Toggle 2 -> Volley (2.0s interval).
    cast_target(&mut h, Some(m));
    cast_target(&mut h, Some(m));
    assert_eq!(h.w.pets.owners[h.i()].formation, Formation::Volley);

    // For 1.9s (38 ticks at 20 Hz), archers must NOT fire individually.
    let hp_start = h.w.monsters.life[ms].hp;
    step_ticks(&mut h, 38);
    assert_eq!(
        h.w.monsters.life[ms].hp, hp_start,
        "archers must wait for the 2s volley"
    );

    // At 2.0s (2 more ticks), both archers fire together in the same tick.
    step_ticks(&mut h, 2);
    let hp_after_first = h.w.monsters.life[ms].hp;
    assert!(
        hp_after_first < hp_start,
        "both archers should fire on the 2s volley"
    );

    // Next 1.9s: no shots.
    step_ticks(&mut h, 38);
    assert_eq!(h.w.monsters.life[ms].hp, hp_after_first);

    // At 4.0s: second volley fires.
    step_ticks(&mut h, 2);
    let hp_after_second = h.w.monsters.life[ms].hp;
    assert!(
        hp_after_second < hp_after_first,
        "second volley should fire at 4.0s"
    );
}

#[test]
fn erase_weakest_soldier_grants_life_scaled_resource_and_bursts() {
    let db = fixture();
    let mut h = Hero::on(db, "rub_out_test", &[], false);
    let p0 = put_soldier(&mut h, db, "draftsword", 0.0, 0.0);
    let p1 = put_soldier(&mut h, db, "draftsword", 2.0, 0.0);

    // Make soldier 1 the weakest at 50% life.
    h.w.pets.list[p1].hp = h.w.pets.list[p1].max_hp * 0.5;
    let m = h.foe(2.5, 0.0);
    let ms = m.slot as usize;
    let m_hp_before = h.w.monsters.life[ms].hp;

    let a = h.i();
    h.w.avatars.life[a].resource = 0.0;
    cast_target(&mut h, None);

    // Soldier 1 is erased; soldier 0 remains.
    assert!(
        !h.w.pets.list[p1].live(),
        "weakest soldier should be erased"
    );
    assert!(h.w.pets.list[p0].live(), "stronger soldier should remain");

    // Resource gained = 0.5 * 40.0 = 20.0.
    let res = h.w.avatars.life[h.i()].resource;
    assert!((res - 20.0).abs() < 0.5, "expected ~20 resource, got {res}");

    // Burst hit the monster near soldier 1.
    assert!(
        h.w.monsters.life[ms].hp < m_hp_before,
        "burst should damage nearby monster"
    );
}

#[test]
fn erase_fork_drafts_soldier_from_burst_kills() {
    let db = fixture();
    let mut h = Hero::on(db, "rub_out_fork_test", &[], false);
    let p0 = put_soldier(&mut h, db, "draftsword", 1.0, 0.0);
    let gen_before = h.w.pets.list[p0].generation;

    let m = h.foe(1.5, 0.0);
    let ms = m.slot as usize;
    h.w.monsters.life[ms].hp = 1.0;

    cast_target(&mut h, None);

    assert!(h.w.monsters.life[ms].dead, "burst should kill low-HP foe");
    assert!(
        h.w.pets.list[p0].generation > gen_before,
        "erased soldier should be replaced by a newly drafted soldier"
    );
    assert_eq!(
        formations::standing_soldiers(&h.w, h.i()),
        1,
        "killed foe should become a new soldier"
    );
}

#[test]
fn soldiers_hold_prevents_fade_and_clears_on_rule_loss_death_and_leave() {
    let db = fixture();
    let mut h = Hero::on(db, "form_up_test", &[], false);
    give_stat(&mut h, StatId::SoldiersHold, 1.0);
    let p0 = put_soldier(&mut h, db, "draftsword", 1.0, 0.0);
    h.w.pets.list[p0].soldier.as_mut().unwrap().left = 5;

    // 20 ticks (> 5 ticks) pass: soldier does not fade while SoldiersHold > 0.
    step_ticks(&mut h, 20);
    assert!(
        h.w.pets.list[p0].live(),
        "soldier must not fade while SoldiersHold is active"
    );

    // Losing the rule dismisses the held soldier.
    give_stat(&mut h, StatId::SoldiersHold, 0.0);
    step_ticks(&mut h, 1);
    assert!(
        !h.w.pets.list[p0].live(),
        "soldier must go away when SoldiersHold rule is lost"
    );

    // Re-enable rule, draw soldier, and test avatar death.
    give_stat(&mut h, StatId::SoldiersHold, 1.0);
    let p0 = put_soldier(&mut h, db, "draftsword", 1.0, 0.0);
    step_ticks(&mut h, 2);
    assert!(h.w.pets.list[p0].live());
    let a = h.i();
    pets::owner_fell(&mut h.w, a);
    assert!(
        !h.w.pets.list[p0].live(),
        "soldier must go away on avatar death"
    );

    // Draw soldier again and test zone leave / disconnect.
    let p0 = slot_of_soldier(&h, 0);
    let drafted = put_soldier(&mut h, db, "draftsword", 1.0, 0.0);
    step_ticks(&mut h, 2);
    assert!(h.w.pets.list[drafted].live());
    let slot = h.i() as u16;
    h.w.leave(slot);
    assert!(
        !h.w.pets.list[p0].used && !h.w.pets.list[drafted].used,
        "soldier must go away on zone leave / disconnect"
    );
}

#[test]
fn ink_does_not_dry_while_soldier_stands_and_standing_count_updates() {
    let db = fixture();
    let mut h = Hero::on(db, "rub_out_test", &[], false);
    let a = h.i();
    h.w.avatars.life[a].resource = 60.0;
    // Push past decay idle threshold so drying would normally run.
    h.w.avatars.life[a].cast_t = 30.0;
    h.w.avatars.life[a].calm = 30.0;

    put_soldier(&mut h, db, "draftsword", 1.0, 0.0);
    assert_eq!(formations::standing_soldiers(&h.w, a), 1);

    step_ticks(&mut h, 20);
    assert!(
        (h.w.avatars.life[a].resource - 60.0).abs() < 0.01,
        "ink must not dry while a soldier stands, got {}",
        h.w.avatars.life[a].resource
    );

    // Erase the soldier; now standing_soldiers is 0 and ink resumes drying.
    cast_target(&mut h, None);
    assert_eq!(formations::standing_soldiers(&h.w, a), 0);
    let after_erase = h.w.avatars.life[a].resource;
    h.w.avatars.life[a].cast_t = 30.0;
    h.w.avatars.life[a].calm = 30.0;
    step_ticks(&mut h, 40);
    assert!(
        h.w.avatars.life[a].resource < after_erase,
        "ink must dry once no soldiers stand (before={after_erase}, after={})",
        h.w.avatars.life[a].resource
    );
}

#[test]
fn formation_and_volley_ticks_allocate_nothing() {
    let db = fixture();
    let mut h = Hero::on(db, "form_up_test", &[], false);
    let a = h.i();
    let kind = PetId(db.pets.find("draftbow").unwrap() as u16);
    let soldier = Soldier::plain(DraftSource::Skill);
    pets::draft(&mut h.w, a, kind, 2, SKETCH_SLOTS, 10.0, soldier, None);
    let m = h.spawn(MonsterRank::Boss, 5.0, 0.0);
    cast_target(&mut h, Some(m));
    step_ticks(&mut h, 10);
    cast_target(&mut h, Some(m));
    // Warm up one tick.
    step_ticks(&mut h, 1);

    let info = measure(|| {
        step_ticks(&mut h, 45);
    });
    assert_eq!(
        info.count_current, 0,
        "formation tick allocated {} bytes",
        info.bytes_current
    );
}
