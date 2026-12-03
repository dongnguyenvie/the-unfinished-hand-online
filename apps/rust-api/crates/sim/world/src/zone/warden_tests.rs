//! The Warden kit (issue #260, `docs/content/classes.md` §3) on the shipped content: each rule
//! its skills, forks, key passives and aspects add.

use rb_sim_content::common::{Element, MonsterRank, Rarity};
use rb_sim_content::ids::{AspectId, ItemBaseId, SkillId};

use super::skill_rule_tests::{AT, Hero, close, db, near, skill_id, status_id};
use crate::rpg::inventory::EquipSlot;
use crate::rpg::items::{ItemInstance, ROLL_MAX, RolledAspect};
use crate::rpg::tree::build_tree;
use crate::zone::state::{MonsterRef, NONE};
use crate::zone::systems::{combat, status, tally};
use crate::zone::world::{ZoneCommand, ZoneCommandKind, ZoneEventKind, event_flags};

/// Puts key passive `key` on the hero.
pub(super) fn with_key(h: &mut Hero, key: &str) {
    let mut sheet = h.w.avatars.sheet[h.i()];
    let tree = build_tree(db(), sheet.class_id);
    assert!(sheet.tree.set_by_key(db(), &tree, key, 1), "{key}");
    h.w.set_sheet(h.slot(), &sheet);
}

/// Puts a legendary amulet with aspect `key` on the hero.
pub(super) fn with_aspect(h: &mut Hero, key: &str) {
    let mut sheet = h.w.avatars.sheet[h.i()];
    let base = ItemBaseId(db().item_bases.find("amulet").unwrap() as u16);
    let mut amulet = ItemInstance::new(900, base, Rarity::Legendary, 1);
    amulet.aspect = Some(RolledAspect {
        id: AspectId(db().aspects.find(key).unwrap() as u16),
        roll: ROLL_MAX,
    });
    sheet
        .inventory
        .equipment
        .set(EquipSlot::Amulet, Some(amulet));
    h.w.set_sheet(h.slot(), &sheet);
}

pub(super) fn life(h: &Hero, m: MonsterRef) -> f32 {
    h.w.monsters.life[usize::from(m.slot)].hp
}

pub(super) fn dead(h: &Hero, m: MonsterRef) -> bool {
    h.w.monsters.life[usize::from(m.slot)].dead
}

/// The life of a [`post`]: more than any test's blows take, small enough that an `f32` keeps
/// the smallest of them.
pub(super) const POST: f32 = 1.0e6;

/// A monster that outlives the test's blows and does the hero no harm.
pub(super) fn post(h: &mut Hero, dx: f32, dz: f32) -> MonsterRef {
    let m = h.foe(dx, dz);
    let i = usize::from(m.slot);
    h.w.monsters.life[i].max_hp = POST;
    h.w.monsters.life[i].hp = POST;
    h.w.monsters.info[i].atk = 0.0;
    m
}

pub(super) fn hurt(h: &Hero, m: MonsterRef) -> bool {
    life(h, m) < POST
}

pub(super) fn give(h: &mut Hero, m: MonsterRef, key: &str, seconds: f32, potency: f32) {
    let src = Some(h.slot());
    status::apply_monster(
        &mut h.w,
        usize::from(m.slot),
        status_id(key),
        seconds,
        potency,
        1,
        src,
    );
}

pub(super) fn barrier(h: &Hero) -> f32 {
    h.w.avatars.life[h.i()].barrier
}

/// A blow of `amount` on the hero from nobody.
pub(super) fn strike_hero(h: &mut Hero, amount: u32) {
    let i = h.i();
    combat::damage_avatar(&mut h.w, i, amount, NONE, Element::Physical, 0);
}

/// A party member beside the hero.
fn friend(h: &mut Hero, dx: f32) -> u16 {
    let sheet = h.w.avatars.sheet[h.i()];
    let b = h.w.join_avatar(&sheet, AT.0 + dx, AT.1).unwrap();
    h.w.set_party(h.slot(), 7);
    h.w.set_party(b, 7);
    b
}

fn friend_has(h: &Hero, b: u16, key: &str) -> bool {
    h.w.avatars.statuses[usize::from(b)].has(status_id(key))
}

/// Direct hits of the hero on monster `m` over `seconds`, as their damage.
pub(super) fn blows(h: &mut Hero, m: MonsterRef, seconds: f32) -> Vec<u32> {
    let mut out = Vec::new();
    for _ in 0..(seconds * 20.0).ceil() as u32 {
        h.run(0.05);
        out.extend(
            h.w.events()
                .iter()
                .filter(|e| {
                    e.kind == ZoneEventKind::Damage
                        && e.other == m.slot
                        && e.flags & event_flags::TO_MONSTER != 0
                        && e.flags & event_flags::DOT == 0
                })
                .map(|e| e.value),
        );
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Basics

#[test]
fn sweep_cuts_three_foes_and_ring_the_shield_hits_all_around() {
    let mut h = Hero::with("strike", &["strike:b"]);
    let front: Vec<_> = [-0.9, 0.0, 0.9, 0.4]
        .iter()
        .map(|&z| post(&mut h, 1.4, z))
        .collect();
    assert!(h.cast_at(1, 1.4, 0.0));
    h.run(0.5);
    assert_eq!(front.iter().filter(|&&m| hurt(&h, m)).count(), 3);

    let mut h = Hero::with("bash", &["bash:a"]);
    let around = [
        post(&mut h, 1.5, 0.0),
        post(&mut h, -1.5, 0.0),
        post(&mut h, 0.0, 1.5),
    ];
    assert!(h.cast_at(1, 1.5, 0.0));
    h.run(0.5);
    for m in around {
        assert!(hurt(&h, m));
        assert!(h.foe_has(m, "taunted"), "Bash taunts what it hits");
    }
}

#[test]
fn rebuke_gives_resolve_for_each_taunted_foe_near() {
    let gain = |nodes: &[&str]| {
        let mut h = Hero::with("bash", nodes);
        let far = [post(&mut h, -5.0, 0.0), post(&mut h, 0.0, -5.0)];
        for m in far {
            let a = h.slot();
            status::taunt(&mut h.w, usize::from(m.slot), a, None, 10.0);
        }
        post(&mut h, 1.4, 0.0);
        h.set(0.0);
        assert!(h.cast_at(1, 1.4, 0.0));
        h.run(0.4);
        h.res()
    };
    // Two foes taunted before, and the one the bash taunts: three times 4.
    let (plain, rebuke) = (gain(&[]), gain(&["bash:b"]));
    assert!((rebuke - plain - 12.0).abs() < 0.5, "{plain} → {rebuke}");
}

#[test]
fn flare_bursts_a_burning_foe_onto_its_neighbors() {
    let mut h = Hero::with("cinderstroke", &["cinderstroke:b"]);
    let m = post(&mut h, 1.4, 0.0);
    let beside = post(&mut h, 2.4, 1.0);
    assert!(h.cast_at(1, 1.4, 0.0));
    h.run(0.6);
    assert!(!hurt(&h, beside), "the first stroke only lights it");
    give(&mut h, m, "burn", 5.0, 1.0);
    assert!(h.cast_at(1, 1.4, 0.0));
    h.run(0.6);
    assert!(hurt(&h, beside), "the burning foe burst");
}

// ---------------------------------------------------------------------------------------------
// Whirl

#[test]
fn whirl_drains_resolve_into_barrier_and_follows() {
    let mut h = Hero::new("whirl");
    let m = post(&mut h, 1.5, 0.0);
    h.set(100.0);
    assert!(h.cast());
    let hits = blows(&mut h, m, 0.6).len();
    assert!(hits >= 1);
    let early = barrier(&h);
    let all = hits + blows(&mut h, m, 2.0).len();
    assert_eq!(all, 5, "five turns in two seconds");
    // 5 × 7 drained, and the Barrier grew with what the channel had taken.
    assert!((h.res() - 65.0).abs() < 0.5, "{}", h.res());
    assert!(barrier(&h) > early * 1.5, "{early} → {}", barrier(&h));
    let want = h.max_hp() * 0.001 * 35.0 * h.w.avatars.build[h.i()].derived.barrier_gen;
    // The dummy's blows soak a point or two.
    assert!(
        (barrier(&h) - want).abs() < 2.5,
        "{} vs {want}",
        barrier(&h)
    );
}

#[test]
fn whirl_moves_with_the_warden_and_refuses_the_basic_attack() {
    let mut h = Hero::new("whirl");
    h.set(100.0);
    assert!(h.cast());
    h.run(0.55);
    assert!(!h.cast_at(0, 1.4, 0.0), "no basic while spinning");
    // A foe where the Warden walks to is caught by the spin.
    let there = post(&mut h, 12.0, 0.0);
    let i = h.i();
    h.w.avatars.mv[i].x += 11.0;
    h.run(0.9);
    assert!(hurt(&h, there));
    h.run(1.5);
    assert!(h.cast_at(0, 1.4, 0.0), "the basic is back");
}

#[test]
fn whirl_ends_when_the_resolve_is_gone_and_long_spin_outlasts_two_seconds() {
    let turns = |nodes: &[&str], resolve: f32| {
        let mut h = Hero::with("whirl", nodes);
        let m = post(&mut h, 1.5, 0.0);
        h.set(resolve);
        assert!(h.cast());
        let n = blows(&mut h, m, 6.0).len();
        (n, h.res(), h.w.skills.areas.len())
    };
    assert_eq!(turns(&[], 20.0), (3, 0.0, 0), "7 + 7 + the last 6");
    let (n, left, areas) = turns(&["whirl:b"], 70.0);
    assert_eq!((n, left, areas), (10, 0.0, 0));
    let mut h = Hero::new("whirl");
    h.set(6.0);
    assert!(!h.cast(), "under one turn's drain it is not cast");
}

#[test]
fn a_second_whirl_replaces_the_first_and_undertow_pulls() {
    let mut h = Hero::with("whirl", &["whirl:a"]);
    let m = post(&mut h, 2.8, 0.0);
    h.set(100.0);
    assert!(h.cast());
    h.run(0.6);
    assert!(h.cast());
    h.run(0.4);
    assert_eq!(h.w.skills.areas.len(), 1);
    h.run(0.6);
    let at = h.foe_at(m);
    assert!(near(at, AT, 1.8), "pulled in to {at:?}");
}

#[test]
fn unending_whirl_halves_the_drain() {
    let mut h = Hero::new("whirl");
    with_aspect(&mut h, "unending");
    h.set(100.0);
    assert!(h.cast());
    h.run(2.6);
    assert!((h.res() - 82.5).abs() < 0.5, "{}", h.res());
}

// ---------------------------------------------------------------------------------------------
// Spenders and the ledger

fn owed(h: &Hero, m: MonsterRef) -> u8 {
    tally::on_monster(&h.w, h.i(), usize::from(m.slot))
}

/// Cuts `m`, beside the hero, until it owes `n`.
fn owe(h: &mut Hero, m: MonsterRef, n: u8) {
    let skill = h.w.avatars.sheet[h.i()].bar[1];
    take_up(h, Some(skill_id("debt_cut")));
    for _ in 0..40 {
        if owed(h, m) >= n {
            break;
        }
        h.cast_at(1, 1.4, 0.0);
        h.run(0.3);
    }
    assert!(owed(h, m) >= n);
    h.run(0.6);
    take_up(h, skill);
}

fn take_up(h: &mut Hero, skill: Option<SkillId>) {
    let mut sheet = h.w.avatars.sheet[h.i()];
    sheet.bar[1] = skill;
    h.w.set_sheet(h.slot(), &sheet);
}

#[test]
fn reaping_has_a_cooldown_and_a_clean_ledger_gives_half_of_it_back() {
    let left = |nodes: &[&str], debt: u8| {
        let mut h = Hero::with("reaping", nodes);
        let m = post(&mut h, 1.4, 0.0);
        h.w.monsters.statuses[usize::from(m.slot)].clear();
        owe(&mut h, m, debt);
        h.set(100.0);
        assert!(h.cast_at(1, 1.4, 0.0));
        h.run(0.3);
        assert_eq!(owed(&h, m), 0, "collected");
        h.w.cooldown_left(h.slot(), skill_id("reaping"))
    };
    let (plain, clean) = (left(&[], 8), left(&["reaping:a"], 8));
    assert!(plain > 3.0 && plain <= 4.0, "{plain}");
    assert!((plain - clean - 2.0).abs() < 0.2, "{plain} → {clean}");
    assert!(
        (left(&["reaping:a"], 2) - plain).abs() < 0.2,
        "for 8 or more"
    );
}

#[test]
fn bloodrage_takes_the_resolve_of_the_basics_and_pays_double_for_debt() {
    let run = |key: bool| {
        let mut h = Hero::new("reaping");
        if key {
            with_key(&mut h, "bloodrage");
        }
        let m = post(&mut h, 1.4, 0.0);
        h.set(0.0);
        owe(&mut h, m, 5);
        let cuts = h.res();
        let debt = f32::from(owed(&h, m));
        h.set(50.0);
        assert!(h.cast_at(1, 1.4, 0.0));
        h.run(0.3);
        // 25 is the cost.
        (cuts > 20.0, ((h.res() - 25.0) / debt).round())
    };
    assert_eq!(run(false), (true, 3.0));
    assert_eq!(run(true), (false, 6.0));
}

#[test]
fn the_oath_keeps_four_lines_burning_where_the_warden_stands() {
    let run = |key: bool| {
        let mut h = Hero::new("pyreline");
        if key {
            with_key(&mut h, "cinderoath");
        }
        for k in 0..5 {
            h.set(100.0);
            assert!(h.cast_at(1, 4.0, k as f32 - 2.0));
            h.run(0.8);
        }
        let lie = h.w.placed(h.slot()).count();
        h.run(9.0);
        (lie, h.w.placed(h.slot()).count())
    };
    assert_eq!(run(false), (3, 0));
    assert_eq!(run(true), (4, 4));
}

// ---------------------------------------------------------------------------------------------
// Defences and the shout

#[test]
fn rallying_cry_gives_resolve_and_reaches_the_party() {
    let mut h = Hero::new("rally");
    let b = friend(&mut h, 3.0);
    let stranger = {
        let sheet = h.w.avatars.sheet[h.i()];
        h.w.join_avatar(&sheet, AT.0 - 3.0, AT.1).unwrap()
    };
    h.set(0.0);
    assert!(h.cast());
    h.run(0.4);
    assert!(h.res() > 29.0, "{}", h.res());
    assert!(h.has("warcry") && friend_has(&h, b, "warcry"));
    assert!(!friend_has(&h, stranger, "warcry"));
}

#[test]
fn hearth_song_heals_the_party_and_war_drum_hastes_instead() {
    let mut h = Hero::with("rally", &["rally:a"]);
    let b = friend(&mut h, 3.0);
    let i = usize::from(b);
    h.w.avatars.life[i].hp = h.w.avatars.life[i].max_hp * 0.5;
    assert!(h.cast());
    h.run(0.4);
    let l = h.w.avatars.life[i];
    assert!(l.hp > l.max_hp * 0.59, "{}", l.hp / l.max_hp);

    let mut h = Hero::with("rally", &["rally:b"]);
    let b = friend(&mut h, 3.0);
    assert!(h.cast());
    h.run(0.4);
    assert!(h.has("wardrum") && friend_has(&h, b, "wardrum"));
    assert!(!h.has("warcry"));
}

#[test]
fn rebounding_sends_the_reflection_to_every_foe_near() {
    for aspect in [false, true] {
        let mut h = Hero::new("ironhide");
        if aspect {
            with_aspect(&mut h, "rebounding");
        }
        let striker = post(&mut h, 1.2, 0.0);
        let bystander = post(&mut h, -2.0, 0.0);
        assert!(h.cast());
        h.run(0.4);
        let i = h.i();
        // Only the striker swings.
        let mut who = combat::striker(&h.w, usize::from(striker.slot));
        who.atk = 500.0;
        h.w.avatars.life[i].invuln = 0.0;
        combat::hurt_avatar(&mut h.w, who, i, 1.0, true, Element::Physical);
        assert_eq!(hurt(&h, bystander), aspect);
    }
}

#[test]
fn unbroken_adds_barriers_up_to_forty_percent_and_halves_the_healing() {
    let run = |key: bool| {
        let mut h = Hero::new("ironhide");
        if key {
            with_key(&mut h, "unbroken");
        }
        for _ in 0..3 {
            let i = h.i();
            h.w.skills.avatars[i].cooldowns = Default::default();
            assert!(h.cast());
            h.run(0.6);
        }
        let most = barrier(&h) / h.max_hp();
        h.run(6.0);
        (most, barrier(&h) / h.max_hp())
    };
    let (one, gone) = run(false);
    assert!(
        (one - 0.25).abs() < 0.01 && close(gone, 0.0),
        "{one} {gone}"
    );
    let (all, stays) = run(true);
    assert!(
        (all - 0.4).abs() < 0.01 && (stays - 0.4).abs() < 0.01,
        "{all} {stays}"
    );
}

#[test]
fn shield_bash_weakens_the_foes_it_taunted() {
    // The same seed and blow, with and without the taunt.
    let blow = |taunted: bool| {
        let mut h = Hero::with("cleave", &["bash+"]);
        let m = post(&mut h, 30.0, 0.0);
        let i = h.i();
        h.run(0.1);
        if taunted {
            give(&mut h, m, "taunted", 10.0, 0.0);
        }
        let mut who = combat::striker(&h.w, usize::from(m.slot));
        who.atk = 100.0;
        let before = h.hp();
        combat::hurt_avatar(&mut h.w, who, i, 1.0, true, Element::Physical);
        before - h.hp()
    };
    let (plain, weak) = (blow(false), blow(true));
    assert!(
        plain > 0.0 && (weak - plain * 0.9).abs() <= 1.0,
        "{plain} → {weak}"
    );
}

#[test]
fn hearth_ward_shields_a_burning_kill_while_the_brand_burns() {
    let kill = |branded: bool| {
        let mut h = Hero::with("brand", &["brand:b"]);
        if branded {
            assert!(h.cast());
            h.run(0.4);
        }
        let m = h.foe(1.4, 0.0);
        give(&mut h, m, "burn", 4.0, 100.0);
        h.w.monsters.life[usize::from(m.slot)].hp = 1.0;
        h.run(0.8);
        assert!(dead(&h, m));
        barrier(&h) / h.max_hp()
    };
    assert!(kill(true) > 0.05);
    assert_eq!(kill(false), 0.0);
}

// ---------------------------------------------------------------------------------------------
// Mobility

#[test]
fn leap_drags_the_pack_to_where_it_lands() {
    let mut h = Hero::new("leap");
    let pack = [
        post(&mut h, 6.0, 4.0),
        post(&mut h, 6.0, -4.0),
        post(&mut h, 10.5, 0.0),
    ];
    let outside = post(&mut h, 6.0, 9.0);
    assert!(h.cast_at(1, 6.0, 0.0));
    h.run(0.8);
    let land = h.at();
    for m in pack {
        assert!(
            near(h.foe_at(m), land, 2.0),
            "{:?} vs {land:?}",
            h.foe_at(m)
        );
        assert!(hurt(&h, m), "the landing hits what it dragged in");
    }
    assert!(!near(h.foe_at(outside), land, 5.0));
}

// ---------------------------------------------------------------------------------------------
// Mastery and ultimates

#[test]
fn earthsplitter_breaks_the_barrier_for_half_again_a_tenth() {
    let cast = |shield: f32, aspect: bool| {
        let mut h = Hero::new("earthsplitter");
        if aspect {
            with_aspect(&mut h, "hearthstone");
        }
        let i = h.i();
        if shield > 0.0 {
            combat::barrier_avatar(&mut h.w, i, shield, 60.0);
        }
        let share = barrier(&h) / h.max_hp();
        assert!(h.cast_at(1, 4.0, 0.0));
        let more = h.w.skills.avatars[i].winding.unwrap().more;
        (h, share, more)
    };
    let (h, share, more) = cast(0.3, false);
    assert!(close(more, 0.5 * share * 10.0), "{more} for {share}");
    assert_eq!(barrier(&h), 0.0);
    assert!(!h.has("warded"));
    assert_eq!(cast(0.0, false).2, 0.0);

    // Hearthstone keeps it once, then breaks it until the ten seconds are over.
    let (mut h, share, more) = cast(0.3, true);
    assert!(close(more, 0.5 * share * 10.0) && barrier(&h) > 0.0);
    let i = h.i();
    h.run(1.0);
    h.w.skills.avatars[i].cooldowns = Default::default();
    combat::barrier_avatar(&mut h.w, i, 0.3, 60.0);
    assert!(h.cast_at(1, 4.0, 0.0));
    assert_eq!(barrier(&h), 0.0, "inside the ten seconds");
    h.run(10.0);
    h.w.skills.avatars[i].cooldowns = Default::default();
    combat::barrier_avatar(&mut h.w, i, 0.3, 60.0);
    assert!(h.cast_at(1, 4.0, 0.0));
    assert!(barrier(&h) > 0.0);
}

#[test]
fn last_stand_stops_life_at_one_then_heals_half_of_what_it_held() {
    let mut h = Hero::new("laststand");
    assert!(h.cast());
    h.run(0.4);
    let i = h.i();
    h.w.avatars.life[i].barrier = 0.0;
    let max = h.max_hp();
    h.w.avatars.life[i].hp = max * 0.2;
    strike_hero(&mut h, (max * 1.0) as u32);
    assert!(!h.w.avatars.life[i].dead);
    assert!(close(h.hp(), 1.0), "{}", h.hp());
    let held = h.w.skills.avatars[i].undying.held;
    assert!(
        (held - (max.floor() - (max * 0.2 - 1.0))).abs() < 1.5,
        "{held}"
    );
    // When it ends (6 s), half of that comes back; run() tops life up, so tick by hand.
    let healing = h.w.avatars.build[i].derived.healing;
    while h.w.skills.avatars[i].undying.until != 0 {
        h.w.avatars.life[i].hp = 1.0;
        h.w.tick();
    }
    let want = (1.0 + held * 0.5 * healing).min(max);
    assert!((h.hp() - want).abs() < max * 0.02, "{} vs {want}", h.hp());
    strike_hero(&mut h, 1_000_000);
    assert!(h.w.avatars.life[i].dead, "after it, life ends as before");
}

#[test]
fn avalanche_falls_in_a_line_toward_the_target() {
    let mut h = Hero::new("avalanche");
    h.w.apply(&[ZoneCommand {
        avatar: h.slot(),
        kind: ZoneCommandKind::Cast(crate::zone::systems::skills::CastRequest {
            slot: 1,
            target: None,
            point: Some((AT.0, AT.1 + 6.0)),
        }),
    }]);
    // The boulders are laid out at the hit point.
    for _ in 0..8 {
        h.w.tick();
        if !h.w.skills.blasts.is_empty() {
            break;
        }
    }
    let blasts: Vec<(f32, f32)> = h.w.skills.blasts.iter().map(|b| (b.x, b.z)).collect();
    assert_eq!(blasts.len(), 5);
    for (n, (x, z)) in blasts.iter().enumerate() {
        assert!(close(*x, AT.0), "{x}");
        assert!(close(*z, AT.1 + 2.2 * (n + 1) as f32), "{z}");
    }
}

/// The Warden's paths in the tick (the channel, the Debt and its payouts, the lines and waves, the
/// brace, the party shout, the floor of Last Stand) with the forks and keys that reach them.
#[test]
fn the_wardens_forks_and_keys_do_not_allocate() {
    for key in ["bloodrage", "cinderoath", "unbroken"] {
        let nodes = [
            "strike:a",
            "whirl:a",
            "reaping:b",
            "pyreline:b",
            "rally:a",
            "laststand:b",
            "bash:b",
            "cinderstroke:b",
            "brand:b",
        ];
        let mut h = Hero::with("whirl", &nodes);
        with_key(&mut h, key);
        with_aspect(&mut h, "rebounding");
        friend(&mut h, -1.5);
        let load = [
            "whirl",
            "reaping",
            "pyreline",
            "rally",
            "laststand",
            "leap",
            "bash",
            "cinderstroke",
            "brand",
            "avalanche",
            "earthsplitter",
            "ironhide",
            "debt_cut",
            "call_in",
            "page_ripper",
            "take_fire",
            "hauling",
            "keep_door",
        ];
        let mut cast = 0;
        for (n, skill) in load.iter().enumerate() {
            let mut sheet = h.w.avatars.sheet[h.i()];
            sheet.bar[1] = Some(skill_id(skill));
            h.w.set_sheet(h.slot(), &sheet);
            // A pack about to die of its bleed, and one that lasts.
            for k in 0..4 {
                let m = h.foe(2.0 + (n % 2) as f32, -1.5 + k as f32);
                give(&mut h, m, "bleed", 4.0, 50.0);
                give(&mut h, m, "burn", 4.0, 5.0);
                h.w.monsters.life[usize::from(m.slot)].hp = 40.0 + 400.0 * (k % 2) as f32;
            }
            let i = h.i();
            h.w.skills.avatars[i].cooldowns = Default::default();
            h.set(100.0);
            h.at_full_life();
            h.w.tick();
            let me = h.slot();
            let command = [ZoneCommand {
                avatar: me,
                kind: ZoneCommandKind::Cast(crate::zone::systems::skills::CastRequest {
                    slot: 1,
                    target: None,
                    point: Some((h.at().0 + 3.0, h.at().1)),
                }),
            }];
            for tick in 0..80 {
                h.at_full_life();
                let info = allocation_counter::measure(|| {
                    if tick == 0 {
                        h.w.apply(&command);
                    }
                    h.w.tick();
                });
                assert_eq!(info.count_total, 0, "{key}, {skill}, tick {tick}: {info:?}");
                cast +=
                    h.w.events()
                        .iter()
                        .filter(|e| e.kind == ZoneEventKind::SkillCast && e.actor == me)
                        .count();
            }
        }
        assert!(cast >= load.len(), "{key}: only {cast} casts");
    }
}

#[test]
fn the_ledger_synergy_replays_to_the_same_state() {
    let run = || {
        let mut h = Hero::with("reaping", &["reaping:b"]);
        with_key(&mut h, "bloodrage");
        for i in 0..6 {
            let m = h.spawn(MonsterRank::Normal, 1.5, -1.5 + i as f32 * 0.5);
            give(&mut h, m, "bleed", 6.0, 400.0);
        }
        h.set(100.0);
        h.cast();
        h.run(3.0);
        h.w.state_hash()
    };
    assert_eq!(run(), run());
}
