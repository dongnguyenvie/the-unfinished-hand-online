//! The Cyborg kit (issue #265, `docs/content/classes.md` §6) on the shipped content: the free
//! mastery skill at full Compute and the play-changing forks. The `throttle` slow itself is in
//! `resource_tests`.

use super::skill_rule_tests::{AT, Hero, close, near, status_id};
use super::warden_tests::{barrier, dead, give, hurt, life, post, strike_hero};
use crate::zone::state::MonsterRef;
use crate::zone::systems::skills::CastRequest;
use crate::zone::systems::{combat, resource};
use crate::zone::world::{ZoneCommand, ZoneCommandKind, ZoneEventKind};

fn max(h: &Hero) -> f32 {
    h.w.avatars.build[h.i()].derived.max_resource as f32
}

fn cooldown(h: &Hero, skill: &str) -> u16 {
    let id = super::skill_rule_tests::skill_id(skill);
    let ord = usize::from(h.w.skills.ordinal[id.index()]);
    h.w.skills.avatars[h.i()].cooldowns[ord]
}

/// Puts `skill` in bar slot 1 and leaves the cooldowns running.
fn swap_bar(h: &mut Hero, skill: &str) {
    let mut sheet = h.w.avatars.sheet[h.i()];
    sheet.bar[1] = Some(super::skill_rule_tests::skill_id(skill));
    h.w.set_sheet(h.slot(), &sheet);
    let i = h.i();
    h.w.avatars.act[i].cast = None;
}

/// A post that stands where it is.
fn dummy(h: &mut Hero, dx: f32, dz: f32) -> MonsterRef {
    let m = post(h, dx, dz);
    h.w.monsters.info[usize::from(m.slot)].speed_mul = 0.0;
    m
}

#[test]
fn compute_is_a_pool_of_four_hundred() {
    let db = super::skill_rule_tests::db();
    let class = db.classes.find("cyborg").unwrap();
    assert_eq!(db.classes.get(class).unwrap().resource.max, 400.0);
}

#[test]
fn a_mastery_skill_cast_at_full_compute_is_free() {
    for skill in ["droneswarm", "overclock", "singularity", "regularize"] {
        let mut h = Hero::new(skill);
        dummy(&mut h, 4.0, 0.0);
        let full = max(&h);
        h.set(full);
        assert!(h.cast(), "{skill}");
        assert!(h.res() >= full - 1.0e-3, "{skill} free: {}", h.res());

        let mut h = Hero::new(skill);
        dummy(&mut h, 4.0, 0.0);
        h.set(full - 100.0);
        assert!(h.cast(), "{skill}");
        // It paid 80; one tick of regen came back.
        let spent = full - 100.0 - h.res();
        assert!(spent > 70.0, "{skill} paid: {spent}");
    }
    // A core skill pays at full Compute too.
    let mut h = Hero::new("quantize");
    let full = max(&h);
    h.set(full);
    assert!(h.cast());
    assert!(h.res() < full - 20.0, "{}", h.res());
}

#[test]
fn liquid_cooling_lifts_the_throttle_while_it_lasts() {
    let mut h = Hero::with("overclock", &["overclock:b"]);
    assert!(h.cast());
    h.run(0.3);
    assert!(h.has("liquidcooled") && h.has("overclocked"));
    h.set(0.0);
    assert!(close(resource::cast_slow(&h.w, h.i()), 1.0));
    h.run(10.5);
    h.set(0.0);
    assert!(close(resource::cast_slow(&h.w, h.i()), 1.3));
}

#[test]
fn turbo_resets_the_cooldowns() {
    let mut h = Hero::with("overclock", &["overclock:a"]);
    super::strider_tests::ready(&mut h, "phaseshift");
    assert!(h.cast());
    h.run(0.5);
    assert!(cooldown(&h, "phaseshift") > 0);
    swap_bar(&mut h, "overclock");
    assert!(h.cast());
    h.run(0.1);
    assert_eq!(cooldown(&h, "phaseshift"), 0);
}

#[test]
fn packet_filter_sends_a_blow_the_wall_soaks_back() {
    let run = |nodes: &[&str]| {
        let mut h = Hero::with("firewall", nodes);
        // Out of reach of the pulse: it strikes from range.
        let m = dummy(&mut h, 12.0, 0.0);
        assert!(h.cast());
        h.run(0.4);
        assert!(!hurt(&h, m) && barrier(&h) > 100.0);
        let i = h.i();
        combat::damage_avatar(
            &mut h.w,
            i,
            100,
            m.slot,
            rb_sim_content::common::Element::Physical,
            0,
        );
        super::warden_tests::POST - life(&h, m)
    };
    assert_eq!(run(&[]), 0.0);
    assert!(close(run(&["firewall:a"]), 50.0));
}

#[test]
fn burn_in_leaves_the_ring_burning_for_four_seconds() {
    let run = |nodes: &[&str]| {
        let mut h = Hero::with("firewall", nodes);
        assert!(h.cast());
        h.run(0.5);
        // A foe that walks into the ring after the pulse.
        let m = dummy(&mut h, 2.0, 0.0);
        h.run(1.0);
        let burnt = hurt(&h, m) && h.foe_has(m, "burn");
        h.run(4.0);
        (burnt, h.w.skills().areas().len())
    };
    assert_eq!(run(&[]), (false, 0));
    assert_eq!(run(&["firewall:b"]), (true, 0));
}

#[test]
fn a_miraged_monster_strikes_its_neighbour_instead() {
    let mut h = Hero::with("hallucination", &["hallucination:a"]);
    let m = post(&mut h, 1.0, 0.0);
    let other = post(&mut h, 1.8, 0.0);
    assert!(h.cast());
    h.run(0.4);
    assert!(h.foe_has(m, "miraged") && h.foe_has(other, "miraged"));
    h.w.monsters.info[usize::from(m.slot)].atk = 40.0;
    let (hp, before) = (h.hp(), life(&h, other));
    combat::maul(&mut h.w, usize::from(m.slot));
    assert!(life(&h, other) < before && !dead(&h, other));
    assert!(close(h.hp(), hp), "the hero was spared");
    // Over after 2 s: the hero is struck again.
    h.run(2.0);
    assert!(!h.foe_has(m, "miraged"));
}

#[test]
fn a_miraged_monster_with_no_neighbour_strikes_nothing() {
    let mut h = Hero::new("hallucination");
    let m = post(&mut h, 1.0, 0.0);
    h.w.monsters.info[usize::from(m.slot)].atk = 40.0;
    give(&mut h, m, "miraged", 2.0, 0.0);
    let hp = h.hp();
    combat::maul(&mut h.w, usize::from(m.slot));
    assert!(close(h.hp(), hp));
}

#[test]
fn deep_dream_pulses_twice() {
    let hits = |nodes: &[&str]| {
        let mut h = Hero::with("hallucination", nodes);
        let m = dummy(&mut h, 3.0, 0.0);
        assert!(h.cast());
        super::warden_tests::blows(&mut h, m, 1.2).len()
    };
    assert_eq!(hits(&[]), 1);
    assert_eq!(hits(&["hallucination:b"]), 2);
}

#[test]
fn blink_chain_holds_two_charges() {
    let leaps = |nodes: &[&str]| {
        let mut h = Hero::with("phaseshift", nodes);
        let mut n = 0;
        for _ in 0..3 {
            n += u32::from(h.cast());
            h.run(0.6);
        }
        n
    };
    assert_eq!(leaps(&[]), 1);
    assert_eq!(leaps(&["phaseshift:a"]), 2);
}

#[test]
fn gradient_clip_refunds_compute_on_a_backprop_kill() {
    let left = |nodes: &[&str]| {
        let mut h = Hero::with("backprop", nodes);
        let m = dummy(&mut h, 4.0, 0.0);
        h.w.monsters.life[usize::from(m.slot)].hp = 1.0;
        h.set(0.0);
        assert!(h.cast());
        h.run(0.8);
        assert!(dead(&h, m));
        h.res()
    };
    // Regen is the same in both runs: the difference is the refund.
    let gained = left(&["backprop:b"]) - left(&[]);
    assert!(gained >= 29.0, "{gained}");
}

#[test]
fn checkpoint_restore_gives_back_the_last_two_seconds() {
    let healed = |nodes: &[&str]| {
        let mut h = Hero::with("finetune", nodes);
        let max = h.max_hp();
        let lost = (max * 0.4) as u32;
        strike_hero(&mut h, lost);
        let after = h.hp();
        assert!(h.cast());
        h.w.tick();
        h.hp() - after
    };
    let (plain, restore) = (healed(&[]), healed(&["finetune:a"]));
    assert!(restore > plain * 2.0, "{plain} {restore}");
}

#[test]
fn early_stop_takes_two_seconds_off_cooldowns() {
    let left = |nodes: &[&str]| {
        let mut h = Hero::with("finetune", nodes);
        super::strider_tests::ready(&mut h, "phaseshift");
        assert!(h.cast());
        h.run(0.5);
        swap_bar(&mut h, "finetune");
        assert!(h.cast());
        h.run(0.3);
        cooldown(&h, "phaseshift")
    };
    let saved = left(&[]) - left(&["finetune:b"]);
    assert_eq!(saved, 40);
}

#[test]
fn rollback_dashes_back_to_where_the_hero_stood_three_seconds_ago() {
    let mut h = Hero::with("rollout", &["rollout:a"]);
    h.run(3.5);
    let i = h.i();
    h.w.avatars.mv[i].x += 6.0;
    h.run(1.0);
    assert!(h.cast_at(1, 12.0, 0.0));
    h.run(0.8);
    assert!(near(h.at(), AT, 0.5), "{:?}", h.at());
}

#[test]
fn rollback_without_having_moved_dashes_ahead() {
    let mut h = Hero::with("rollout", &["rollout:a"]);
    h.run(3.5);
    assert!(h.cast_at(1, 4.0, 0.0));
    h.run(0.8);
    assert!(h.at().0 > AT.0 + 8.0, "{:?}", h.at());
}

#[test]
fn slow_zone_slows_by_sixty_percent() {
    let mut h = Hero::with("rollout", &["rollout:b"]);
    assert!(h.cast());
    h.run(0.8);
    let m = dummy(&mut h, 0.0, 0.0);
    h.run(0.6);
    let slow = h.w.monsters.statuses[usize::from(m.slot)]
        .get(status_id("slow"))
        .map_or(0.0, |s| s.potency);
    assert!(close(slow, 0.6), "{slow}");
}

/// The new paths in the tick (the burning ring, the Mirage blow, the walk back, the free cast,
/// both rewinds) with the forks that reach them.
#[test]
fn the_cyborg_forks_do_not_allocate() {
    for fork in ["a", "b"] {
        let load = [
            "firewall",
            "hallucination",
            "phaseshift",
            "overclock",
            "backprop",
            "finetune",
            "rollout",
            "droneswarm",
        ];
        let nodes: Vec<String> = load
            .iter()
            .filter(|&&s| s != "droneswarm")
            .map(|s| format!("{s}:{fork}"))
            .collect();
        let nodes: Vec<&str> = nodes.iter().map(String::as_str).collect();
        let mut h = Hero::with("firewall", &nodes);
        h.run(3.5);
        let mut cast = 0;
        for skill in load {
            swap_bar(&mut h, skill);
            // A pack close enough to strike one another, one of them about to die.
            for k in 0..3 {
                let m = h.foe(1.2 + 0.5 * k as f32, 0.3 * k as f32);
                if k == 0 {
                    h.w.monsters.life[usize::from(m.slot)].hp = 5.0;
                }
            }
            let i = h.i();
            h.w.skills.avatars[i].cooldowns = Default::default();
            let full = max(&h);
            h.set(full);
            h.at_full_life();
            h.w.tick();
            let me = h.slot();
            let command = [ZoneCommand {
                avatar: me,
                kind: ZoneCommandKind::Cast(CastRequest {
                    slot: 1,
                    target: None,
                    point: Some((h.at().0 + 3.0, h.at().1)),
                }),
            }];
            for tick in 0..100 {
                h.at_full_life();
                let info = allocation_counter::measure(|| {
                    if tick == 0 {
                        h.w.apply(&command);
                    }
                    h.w.tick();
                });
                assert_eq!(
                    info.count_total, 0,
                    "{fork}, {skill}, tick {tick}: {info:?}"
                );
                cast +=
                    h.w.events()
                        .iter()
                        .filter(|e| e.kind == ZoneEventKind::SkillCast && e.actor == me)
                        .count();
            }
        }
        assert!(cast >= load.len(), "{fork}: only {cast} casts");
    }
}

/// The walk back reads the recorded path: two equal runs end in the same state.
#[test]
fn a_rollback_replays_to_the_same_state() {
    let run = || {
        let mut h = Hero::with("rollout", &["rollout:a"]);
        post(&mut h, 3.0, 0.0);
        h.run(3.5);
        let i = h.i();
        h.w.avatars.mv[i].x += 6.0;
        h.run(1.0);
        h.cast();
        h.run(1.0);
        h.w.state_hash()
    };
    assert_eq!(run(), run());
}
