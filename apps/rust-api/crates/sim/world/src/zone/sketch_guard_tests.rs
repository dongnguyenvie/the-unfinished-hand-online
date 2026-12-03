//! The Glossator's Sketch-Guard branch (`docs/content/class-branches.md`) on the shipped content:
//! each standing soldier lowers the maximum ink and holds it from drying, Form Up's Wall and
//! Volley and their forks, Rub Out's erasure, burst and its forks, Pentimento, and the two
//! passives. Soldiers are put on the field by hand (`Hero::soldier`), so a test reads only the
//! rule under test.

use rb_sim_content::ids::PetId;

use super::skill_rule_tests::{Hero, close, db};
use super::warden_tests::{life, post, with_key};
use crate::rpg::stats::StatId;
use crate::zone::systems::formations::Formation;
use crate::zone::systems::pets::DraftSource;
use crate::zone::systems::switches::max_resource;

/// Casts bar slot `slot` at `(dx, dz)` and runs `seconds` more.
fn cast(h: &mut Hero, slot: u8, dx: f32, dz: f32, seconds: f32) {
    assert!(h.cast_at(slot, dx, dz), "slot {slot} was not cast");
    h.run(seconds);
}

/// A soldier of the hero in sketch slot `i` that is an archer, `dx, dz` from the start point.
fn archer(h: &mut Hero, i: usize, dx: f32, dz: f32) -> usize {
    let p = h.soldier(i, dx, dz);
    h.w.pets.list[p].kind = PetId(db().pets.find("draftbow").unwrap() as u16);
    p
}

/// Sets the life of the soldier in pool slot `p`.
fn hurt_soldier(h: &mut Hero, p: usize, hp: f32) {
    h.w.pets.list[p].hp = hp;
}

/// Live soldiers of the hero that were drawn over a kill.
fn drawn_over(h: &Hero) -> usize {
    (0..h.w.pets.list.len())
        .filter(|&p| {
            let pet = &h.w.pets.list[p];
            pet.live() && pet.soldier.is_some_and(|s| s.drawn_over)
        })
        .count()
}

fn standing(h: &Hero) -> usize {
    h.w.pets
        .list
        .iter()
        .filter(|p| p.live() && p.soldier.is_some())
        .count()
}

fn formation(h: &Hero) -> Formation {
    h.w.pets.owners[h.i()].formation
}

// ---------------------------------------------------------------------------------------------
// The resource rule

#[test]
fn each_standing_soldier_lowers_the_maximum_by_ten_and_ink_does_not_dry() {
    let mut h = Hero::new("draft_sword");
    let base = max_resource(&h.w, h.i());
    assert!(base >= 40.0, "{base}");
    h.set(20.0);
    h.soldier(0, 3.0, 0.0);
    h.soldier(1, 3.0, 1.0);
    assert!(close(max_resource(&h.w, h.i()), base - 20.0));
    h.run(4.0);
    assert!(
        close(h.res(), 20.0),
        "ink dried to {} with soldiers",
        h.res()
    );

    let mut bare = Hero::new("draft_sword");
    bare.set(20.0);
    bare.run(4.0);
    assert!(
        bare.res() < 20.0,
        "ink does not dry on its own: {}",
        bare.res()
    );
}

// ---------------------------------------------------------------------------------------------
// Form Up

#[test]
fn form_up_toggles_wall_and_volley_and_the_wall_is_tougher() {
    let mut h = Hero::with("form_up", &[]);
    h.soldier(0, 1.0, 0.0);
    cast(&mut h, 1, 4.0, 0.0, 1.1);
    assert_eq!(formation(&h), Formation::Wall);
    assert!(close(h.w.pets.owners[h.i()].wall_tough, 0.3));
    assert!(close(h.w.pets.owners[h.i()].volley_every, 2.0));
    cast(&mut h, 1, 4.0, 0.0, 1.1);
    assert_eq!(formation(&h), Formation::Volley);
    cast(&mut h, 1, 4.0, 0.0, 1.1);
    assert_eq!(formation(&h), Formation::Wall);
}

#[test]
fn guard_line_taunts_the_foes_at_the_wall_and_breaks_when_you_go_14_m() {
    let mut h = Hero::with("form_up", &["form_up:a"]);
    h.soldier(0, 1.0, 0.0);
    let m = post(&mut h, 4.0, 0.0);
    cast(&mut h, 1, 4.0, 0.0, 0.2);
    assert_eq!(formation(&h), Formation::Wall);
    assert!(h.foe_has(m, "taunted"), "the foe at the line is taunted");
    assert!(close(h.w.pets.owners[h.i()].wall_tough, 0.5));
    // Anchored: the Wall stays where it was formed while the caster is near it.
    let i = h.i();
    h.w.avatars.mv[i].x += 17.0;
    h.run(0.2);
    assert_eq!(formation(&h), Formation::None, "the Wall breaks at 14 m");
}

#[test]
fn focused_volley_costs_each_archer_a_share_of_its_life() {
    let mut h = Hero::with("form_up", &["form_up:b"]);
    let p = archer(&mut h, 0, 2.0, 0.0);
    let m = post(&mut h, 5.0, 0.0);
    cast(&mut h, 1, 5.0, 0.0, 1.1);
    cast(&mut h, 1, 5.0, 0.0, 1.1);
    assert_eq!(formation(&h), Formation::Volley);
    let before = h.w.pets.list[p].hp;
    let max = h.w.pets.list[p].max_hp;
    h.run(1.3);
    let cost = before - h.w.pets.list[p].hp;
    assert!(cost > 0.0, "the volley cost the archer life");
    assert!((cost - max * 0.08).abs() < max * 0.01, "{cost} of {max}");
    assert!(life(&h, m) < 1.0e6);
}

// ---------------------------------------------------------------------------------------------
// Rub Out

#[test]
fn rub_out_erases_the_weakest_soldier_returns_ink_by_its_life_and_bursts() {
    let mut h = Hero::new("rub_out");
    let weak = h.soldier(0, 1.0, 0.0);
    let strong = h.soldier(1, -1.0, 0.0);
    hurt_soldier(&mut h, weak, 500.0);
    hurt_soldier(&mut h, strong, 1000.0);
    h.set(0.0);
    let m = post(&mut h, 1.5, 0.0);
    cast(&mut h, 1, 0.0, 0.0, 0.5);
    assert_eq!(standing(&h), 1, "one soldier erased");
    assert!(h.w.pets.list[strong].live(), "the stronger one stands");
    assert!(close(h.res(), 15.0), "30 ink at half life: {}", h.res());
    assert!(life(&h, m) < 1.0e6, "the burst hits the foe beside it");
}

#[test]
fn drawn_over_raises_a_temporary_swordsman_at_most_two_at_a_time() {
    let mut h = Hero::with("rub_out", &["rub_out:a"]);
    // Two kills, each erasing a weak soldier that draws a swordsman over the foe it burst.
    for i in 0..2 {
        let p = h.soldier(i, 1.0, 0.0);
        hurt_soldier(&mut h, p, 500.0);
        let foe = h.foe(1.5, 0.0);
        let k = usize::from(foe.slot);
        h.w.monsters.life[k].max_hp = 1.0;
        h.w.monsters.life[k].hp = 1.0;
        cast(&mut h, 1, 0.0, 0.0, 4.2);
    }
    assert_eq!(drawn_over(&h), 2);
    let drawn = (0..h.w.pets.list.len())
        .find(|&p| h.w.pets.list[p].soldier.is_some_and(|s| s.drawn_over))
        .unwrap();
    assert_eq!(
        h.w.pets.list[drawn].kind,
        PetId(db().pets.find("draftsword").unwrap() as u16)
    );
    assert!(h.w.pets.list[drawn].soldier.unwrap().no_erase_ink);
    // A third kill while two stand draws nothing more.
    let p = h.soldier(2, 1.0, 0.0);
    hurt_soldier(&mut h, p, 500.0);
    let foe = h.foe(1.5, 0.0);
    let k = usize::from(foe.slot);
    h.w.monsters.life[k].max_hp = 1.0;
    h.w.monsters.life[k].hp = 1.0;
    cast(&mut h, 1, 0.0, 0.0, 0.5);
    assert_eq!(drawn_over(&h), 2, "at most two");
    h.run(11.0);
    assert_eq!(drawn_over(&h), 0, "they stand for 10 s");
}

#[test]
fn share_the_ink_heals_the_others_and_bursts_nothing() {
    let mut h = Hero::with("rub_out", &["rub_out:b"]);
    let weak = h.soldier(0, 1.0, 0.0);
    let other = h.soldier(1, -1.0, 0.0);
    hurt_soldier(&mut h, weak, 300.0);
    hurt_soldier(&mut h, other, 400.0);
    h.set(0.0);
    post(&mut h, 1.5, 0.0);
    cast(&mut h, 1, 0.0, 0.0, 0.5);
    // Half the ink (15) at the share of life it had.
    assert!(close(h.res(), 4.5), "half the ink: {}", h.res());
    // Its life is shared among the soldiers within 12 m: the other one is the only one left.
    let o = &h.w.pets.list[other];
    assert!(o.hp / o.max_hp > 0.65, "{} of {}", o.hp, o.max_hp);
}

#[test]
fn clean_eraser_gives_ten_percent_more_ink() {
    let mut h = Hero::with("rub_out", &[]);
    with_key(&mut h, "guard_fast_erase");
    h.soldier(0, 1.0, 0.0);
    h.set(0.0);
    cast(&mut h, 1, 0.0, 0.0, 0.5);
    assert!(close(h.res(), 33.0), "{}", h.res());
}

// ---------------------------------------------------------------------------------------------
// Pentimento and the passives

#[test]
fn pentimento_keeps_soldiers_past_their_fade_but_not_the_first_draft_guests() {
    let mut h = Hero::new("draft_sword");
    with_key(&mut h, "pentimento");
    let drafted = h.soldier(0, 2.0, 0.0);
    let guest = h.soldier(1, 2.0, 1.0);
    for p in [drafted, guest] {
        h.w.pets.list[p].soldier.as_mut().unwrap().left = 40;
    }
    h.w.pets.list[guest].soldier.as_mut().unwrap().source = DraftSource::Extra;
    h.run(3.0);
    assert!(h.w.pets.list[drafted].live(), "a drafted soldier stands on");
    assert!(!h.w.pets.list[guest].live(), "a guest leaves on time");
}

#[test]
fn heavy_binding_gives_soldiers_twelve_percent_more_life() {
    let mut h = Hero::new("draft_sword");
    with_key(&mut h, "guard_thick_ink");
    let i = h.i();
    assert!(close(
        h.w.avatars.build[i].totals.add_of(StatId::PetLife),
        0.12
    ));
}
