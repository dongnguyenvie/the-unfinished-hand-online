//! The Glossator kit (issue #264, `docs/content/classes.md` §8) on the shipped content: the
//! written Words, the Blot a finisher leaves, each fork that adds a rule, the key passives and
//! the aspects.

use rb_sim_content::common::Rarity;
use rb_sim_content::ids::{AspectId, ItemBaseId};

use super::skill_rule_tests::{AT, Hero, close, db, near, skill_id};
use crate::rpg::inventory::EquipSlot;
use crate::rpg::items::{ItemInstance, ROLL_MAX, RolledAspect};
use crate::rpg::tree::build_tree;
use crate::zone::state::MonsterRef;
use crate::zone::systems::glyphs::Word;
use crate::zone::systems::skills::CastRequest;
use crate::zone::world::{ZoneCommand, ZoneCommandKind, ZoneEventKind, blast_flags, event_flags};

/// Casts `key` from bar slot 1, with `others` in the slots after it.
fn hero(key: &str, nodes: &[&str], others: &[&str]) -> Hero {
    let mut h = Hero::with(key, nodes);
    let mut sheet = h.w.avatars.sheet[h.i()];
    for (n, other) in others.iter().enumerate() {
        sheet.bar[2 + n] = Some(skill_id(other));
    }
    h.w.set_sheet(h.slot(), &sheet);
    h
}

/// Puts key passive `key` on the hero.
fn with_key(h: &mut Hero, key: &str) {
    let mut sheet = h.w.avatars.sheet[h.i()];
    let tree = build_tree(db(), sheet.class_id);
    assert!(sheet.tree.set_by_key(db(), &tree, key, 1), "{key}");
    h.w.set_sheet(h.slot(), &sheet);
}

/// Puts a legendary amulet with aspect `key` on the hero.
fn with_aspect(h: &mut Hero, key: &str) {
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

/// The life of a [`post`]: more than any test's blows take.
const POST: f32 = 1.0e6;

/// A monster that stays where it is, outlives the test's blows and does the hero no harm.
fn post(h: &mut Hero, dx: f32, dz: f32) -> MonsterRef {
    let m = h.foe(dx, dz);
    let i = usize::from(m.slot);
    h.w.monsters.life[i].max_hp = POST;
    h.w.monsters.life[i].hp = POST;
    h.w.monsters.info[i].atk = 0.0;
    h.w.monsters.info[i].speed_mul = 0.0;
    m
}

/// A cast from `slot` at `(dx, dz)` that must happen, run until the hero is free again.
fn cast(h: &mut Hero, slot: u8, dx: f32, dz: f32) {
    assert!(h.cast_at(slot, dx, dz), "slot {slot} was not cast");
    h.run(0.8);
}

/// Direct hits on `m` over `seconds`.
fn blows(h: &mut Hero, m: MonsterRef, seconds: f32) -> u32 {
    let mut n = 0;
    for _ in 0..(seconds * 20.0).ceil() as u32 {
        h.run(0.05);
        n +=
            h.w.events()
                .iter()
                .filter(|e| {
                    e.kind == ZoneEventKind::Damage
                        && e.other == m.slot
                        && e.flags & event_flags::TO_MONSTER != 0
                        && e.flags & event_flags::DOT == 0
                })
                .count() as u32;
    }
    n
}

fn words(h: &Hero) -> Vec<Word> {
    h.w.skills.glyphs().iter().map(|g| g.word).collect()
}

/// Wet Ink for a finisher.
fn ink(h: &mut Hero, amount: f32) {
    h.set(amount);
}

/// Casts Read Aloud from slot 2 and runs to the tick that queues its Words.
fn read(h: &mut Hero) {
    assert!(h.cast_at(2, 0.0, 0.0));
    for _ in 0..20 {
        if !h.w.skills.blasts().is_empty() {
            return;
        }
        h.run(0.05);
    }
    panic!("nothing was read");
}

// ---------------------------------------------------------------------------------------------
// Words

#[test]
fn a_word_takes_the_ink_of_the_last_basic() {
    let mut h = hero("write_word", &[], &["rubric", "nibstroke"]);
    cast(&mut h, 1, 5.0, 0.0);
    // With no basic yet, the ink is Night.
    assert_eq!(words(&h), [Word::Night]);
    cast(&mut h, 2, 5.0, 0.0);
    cast(&mut h, 1, 5.0, 2.0);
    cast(&mut h, 3, 1.5, 0.0);
    cast(&mut h, 1, 5.0, 4.0);
    assert_eq!(words(&h), [Word::Night, Word::Fire, Word::Iron]);
}

#[test]
fn a_fourth_word_takes_the_place_of_the_first() {
    let mut h = hero("write_word", &[], &[]);
    for z in 0..4 {
        h.run(4.0);
        cast(&mut h, 1, 5.0, z as f32);
    }
    let at: Vec<f32> = h.w.skills.glyphs().iter().map(|g| g.z - 90.5).collect();
    assert_eq!(at.len(), 3);
    assert!(close(at[0], 1.0) && close(at[2], 3.0), "{at:?}");
}

#[test]
fn a_word_waits_to_be_read_and_each_ink_leaves_its_own_mark() {
    for (basic, status) in [
        ("inkflick", "vulnerable"),
        ("rubric", "burn"),
        ("nibstroke", "stun"),
    ] {
        let mut h = hero("write_word", &[], &["read_aloud", basic]);
        if basic != "inkflick" {
            cast(&mut h, 3, 1.5, 0.0);
        }
        let m = post(&mut h, 5.0, 0.0);
        cast(&mut h, 1, 5.0, 0.0);
        assert_eq!(blows(&mut h, m, 2.0), 0, "{basic}: nobody read it");
        ink(&mut h, 50.0);
        assert!(h.cast_at(2, 0.0, 0.0));
        let mut seen = false;
        let mut hits = 0;
        for _ in 0..20 {
            hits += blows(&mut h, m, 0.05);
            seen |= h.foe_has(m, status);
        }
        assert_eq!(hits, 1, "{basic}");
        assert!(seen, "{basic} left no {status}");
        assert!(words(&h).is_empty());
    }
}

#[test]
fn a_fast_word_goes_off_underfoot() {
    let mut h = hero("write_word", &["write_word:b"], &[]);
    let m = post(&mut h, 5.0, 0.0);
    assert!(h.cast_at(1, 5.0, 0.0));
    assert_eq!(blows(&mut h, m, 1.0), 1);
    assert!(words(&h).is_empty());
}

#[test]
fn footnote_arms_then_roots_whoever_steps_on_it() {
    let mut h = hero("footnote", &[], &[]);
    assert!(h.cast_at(1, 0.0, 0.0));
    h.run(0.15);
    assert_eq!(words(&h), [Word::Binding]);
    let m = post(&mut h, 0.8, 0.0);
    // Still drying.
    assert_eq!(blows(&mut h, m, 0.2), 0);
    assert_eq!(blows(&mut h, m, 0.6), 1);
    assert!(h.foe_has(m, "rooted"));
    assert!(!h.foe_has(m, "vulnerable"));

    // Ibid writes two, Op. Cit. leaves the rooted Vulnerable.
    let mut h = hero("footnote", &["footnote:a"], &[]);
    cast(&mut h, 1, 0.0, 0.0);
    assert_eq!(words(&h), [Word::Binding, Word::Binding]);
    let mut h = hero("footnote", &["footnote:b"], &[]);
    cast(&mut h, 1, 0.0, 0.0);
    let m = post(&mut h, 0.8, 0.0);
    h.run(0.3);
    assert!(h.foe_has(m, "rooted") && h.foe_has(m, "vulnerable"));
}

/// The `flags` of every Blast event over `seconds`.
fn blast_flags_seen(h: &mut Hero, seconds: f32) -> Vec<u8> {
    let mut seen = Vec::new();
    for _ in 0..(seconds * 20.0).ceil() as u32 {
        h.run(0.05);
        seen.extend(
            h.w.events()
                .iter()
                .filter(|e| e.kind == ZoneEventKind::Blast)
                .map(|e| e.flags),
        );
    }
    seen
}

#[test]
fn only_a_word_going_off_says_so_on_its_blast() {
    let mut h = hero("write_word", &["write_word:b"], &[]);
    post(&mut h, 5.0, 0.0);
    assert!(h.cast_at(1, 5.0, 0.0));
    assert_eq!(blast_flags_seen(&mut h, 1.0), [blast_flags::WORD]);

    // A finisher's Blot is a blast of the same hero, and not a Word.
    let mut h = hero("strikethrough", &[], &[]);
    ink(&mut h, 85.0);
    assert!(h.cast_at(1, 4.0, 0.0));
    let seen = blast_flags_seen(&mut h, 2.0);
    assert!(!seen.is_empty());
    assert!(seen.iter().all(|&f| f == 0), "{seen:?}");
}

#[test]
fn dog_ear_leaves_a_night_word_on_the_way() {
    let mut h = hero("turnpage", &["turnpage:a"], &[]);
    cast(&mut h, 1, 7.0, 0.0);
    assert_eq!(words(&h), [Word::Night]);
    let g = h.w.skills.glyphs()[0];
    assert!(near((g.x, g.z), (94.0, 90.5), 0.3), "{} {}", g.x, g.z);
    assert!(!g.step);
}

#[test]
fn a_word_on_an_annotated_foe_goes_off_twice() {
    for (nodes, want) in [(&[] as &[&str], 1), (&["circle:b"], 2)] {
        let mut h = hero("write_word", nodes, &["read_aloud", "circle"]);
        let m = post(&mut h, 5.0, 0.0);
        // Circle is thrown at a foe.
        h.w.apply(&[ZoneCommand {
            avatar: h.slot(),
            kind: ZoneCommandKind::Cast(CastRequest {
                slot: 3,
                target: Some(m),
                point: None,
            }),
        }]);
        h.run(0.8);
        assert!(h.foe_has(m, "marked"), "{nodes:?}");
        assert_eq!(h.foe_has(m, "annotated"), want == 2, "{nodes:?}");
        cast(&mut h, 1, 5.0, 0.0);
        ink(&mut h, 50.0);
        assert!(h.cast_at(2, 0.0, 0.0));
        assert_eq!(blows(&mut h, m, 2.0), want, "{nodes:?}");
    }
}

// ---------------------------------------------------------------------------------------------
// Reading and finishers

/// A hero with three Words in a row.
fn page(nodes: &[&str]) -> Hero {
    let mut h = hero("write_word", nodes, &["read_aloud"]);
    for x in [3.0, 5.0, 7.0] {
        cast(&mut h, 1, x, 0.0);
    }
    h
}

#[test]
fn read_aloud_reads_the_words_in_order_and_spends_the_ink() {
    let mut h = page(&[]);
    ink(&mut h, 60.0);
    read(&mut h);
    assert!(h.res() < 1.0, "{}", h.res());
    let blasts = h.w.skills.blasts();
    let xs: Vec<f32> = blasts.iter().map(|b| b.x).collect();
    assert!(xs.is_sorted(), "{xs:?}");
    assert!(blasts.is_sorted_by(|a, b| a.delay < b.delay));
    // 60 ink at 1 % each.
    assert!(blasts.iter().all(|b| close(b.ctx.more, 0.6)));
    assert!(words(&h).is_empty());
}

#[test]
fn read_aloud_needs_a_word_and_20_ink() {
    let mut h = hero("read_aloud", &[], &["write_word"]);
    ink(&mut h, 60.0);
    assert!(!h.cast_at(1, 0.0, 0.0), "nothing to read");
    // Only the tick's drying.
    assert!(h.res() > 59.0, "{}", h.res());
    cast(&mut h, 2, 4.0, 0.0);
    ink(&mut h, 10.0);
    assert!(!h.cast_at(1, 0.0, 0.0), "under 20 ink");
    assert_eq!(words(&h).len(), 1);
}

#[test]
fn run_on_sentence_makes_each_word_stronger() {
    let mut h = page(&["read_aloud:a"]);
    ink(&mut h, 50.0);
    read(&mut h);
    let mults: Vec<f32> = h.w.skills.blasts().iter().map(|b| b.mult).collect();
    assert_eq!(mults.len(), 3, "{mults:?}");
    for (mult, want) in mults.iter().zip([1.0, 1.2, 1.4]) {
        assert!(close(*mult, want), "{mults:?}");
    }
}

#[test]
fn echoing_voice_reads_each_word_twice() {
    let mut h = page(&["read_aloud:b"]);
    for left in [3, 0] {
        ink(&mut h, 50.0);
        h.run(3.0);
        ink(&mut h, 50.0);
        assert!(h.cast_at(2, 0.0, 0.0));
        h.run(1.5);
        assert_eq!(words(&h).len(), left);
    }
}

#[test]
fn run_on_reads_the_last_word_once_more() {
    let mut h = page(&[]);
    with_aspect(&mut h, "run_on");
    ink(&mut h, 50.0);
    read(&mut h);
    let xs: Vec<f32> = h.w.skills.blasts().iter().map(|b| b.x).collect();
    assert_eq!(xs.len(), 4, "{xs:?}");
    assert!(close(xs[2], xs[3]), "{xs:?}");
}

#[test]
fn scholiast_inks_the_marked_deeper() {
    let mut h = page(&[]);
    with_key(&mut h, "scholiast");
    ink(&mut h, 60.0);
    read(&mut h);
    let wording = h.w.skills.blasts()[0].word.unwrap();
    // Half again the 60 % the ink adds.
    assert!(close(wording.marked_ink, 0.3), "{}", wording.marked_ink);
}

#[test]
fn a_finisher_at_80_ink_leaves_a_blot() {
    for (key, slot) in [("strikethrough", 1), ("draft_sword", 1)] {
        for (held, want) in [(79.0, 0), (85.0, 1)] {
            let mut h = hero(key, &[], &[]);
            ink(&mut h, held);
            assert!(h.cast_at(slot, 4.0, 0.0));
            let blasts = h.run(2.0);
            assert_eq!(blasts, want, "{key} at {held}");
            assert_eq!(h.w.skills.areas().len(), want as usize, "{key} at {held}");
        }
    }
    // Read Aloud's Blot falls after the last of its Words.
    for (held, want) in [(79.0, 3), (85.0, 4)] {
        let mut h = page(&[]);
        ink(&mut h, held);
        assert!(h.cast_at(2, 0.0, 0.0));
        assert_eq!(h.run(2.0), want, "at {held}");
        assert_eq!(h.w.skills.areas().len(), want as usize - 3);
    }
}

#[test]
fn overwrite_strikes_twice_at_full_ink_and_leaves_20() {
    // The Blot of 80+ ink is one more hit on the foe either way.
    for (held, want) in [(99.0, 2), (100.0, 3)] {
        let mut h = hero("strikethrough", &[], &[]);
        with_key(&mut h, "overwrite");
        let m = post(&mut h, 4.0, 0.0);
        ink(&mut h, held);
        assert!(h.cast_at(1, 4.0, 0.0));
        assert!(close(h.res(), 20.0), "{}", h.res());
        assert_eq!(blows(&mut h, m, 1.2), want, "at {held}");
    }
}

// ---------------------------------------------------------------------------------------------
// Mastery and ultimates

#[test]
fn margin_note_writes_ink_for_each_jump() {
    let held = |nodes: &[&str]| {
        let mut h = hero("redline", nodes, &[]);
        for (dx, dz) in [(5.0, 0.0), (7.0, 2.0), (9.0, -1.0)] {
            post(&mut h, dx, dz);
        }
        ink(&mut h, 0.0);
        assert!(h.cast_at(1, 5.0, 0.0));
        h.run(1.2);
        h.res()
    };
    let (plain, noted) = (held(&[]), held(&["redline:b"]));
    // Two jumps past the first foe.
    assert!(noted >= plain + 8.0, "{plain} then {noted}");
}

#[test]
fn palimpsest_writes_a_ring_and_reads_it_twice() {
    for (nodes, want) in [(&[] as &[&str], 6), (&["palimpsest:b"], 10)] {
        let mut h = hero("palimpsest", nodes, &[]);
        assert!(h.cast_at(1, 0.0, 0.0));
        assert_eq!(h.run(3.0), want, "{nodes:?}");
        assert!(words(&h).is_empty());
    }
    // Fixative: its Words freeze.
    let mut h = hero("palimpsest", &["palimpsest:a"], &[]);
    let m = post(&mut h, 2.0, 0.0);
    assert!(h.cast_at(1, 0.0, 0.0));
    let mut froze = false;
    for _ in 0..60 {
        h.run(0.05);
        froze |= h.foe_has(m, "freeze");
    }
    assert!(froze);
}

/// The Chain events of one Flick of the Nib while `h` holds nothing but its own ink.
fn flick(h: &mut Hero) -> u32 {
    assert!(h.cast_at(0, 5.0, 0.0));
    let mut chains = 0;
    for _ in 0..30 {
        chains +=
            h.w.events()
                .iter()
                .filter(|e| e.kind == ZoneEventKind::Chain)
                .count() as u32;
        h.run(0.05);
    }
    chains
}

#[test]
fn the_red_pen_throws_a_free_red_line_with_each_basic() {
    let chains = |nodes: &[&str]| {
        let mut h = hero("redpen", nodes, &["redline"]);
        for k in 0..9 {
            post(&mut h, 5.0 + k as f32 * 0.8, (k % 3) as f32 - 1.0);
        }
        assert_eq!(flick(&mut h), 0);
        cast(&mut h, 1, 0.0, 0.0);
        assert!(h.has("redpen"));
        let n = flick(&mut h);
        // Free: Red Line itself is still ready.
        assert_eq!(h.w.cooldown_left(h.slot(), skill_id("redline")), 0.0);
        n
    };
    let (plain, longer) = (chains(&[]), chains(&["redpen:a"]));
    assert!(plain >= 3, "{plain}");
    assert_eq!(longer, plain + 2);
}

#[test]
fn final_edit_pays_ink_for_a_kill_under_the_red_pen() {
    let held = |nodes: &[&str]| {
        let mut h = hero("redpen", nodes, &[]);
        cast(&mut h, 1, 0.0, 0.0);
        let m = h.foe(5.0, 0.0);
        ink(&mut h, 10.0);
        let i = h.i();
        crate::zone::systems::combat::damage_monster(
            &mut h.w,
            usize::from(m.slot),
            u32::MAX,
            Some(i as u16),
            rb_sim_content::common::Element::Physical,
            0,
        );
        h.res()
    };
    assert!(close(held(&["redpen:b"]), held(&[]) + 15.0));
}

// ---------------------------------------------------------------------------------------------
// Sketch soldiers

fn soldiers(h: &Hero) -> usize {
    h.w.pets
        .list
        .iter()
        .filter(|p| p.live() && p.soldier.is_some())
        .count()
}

fn a_soldier_at(h: &Hero) -> (f32, f32) {
    let pet =
        h.w.pets
            .list
            .iter()
            .find(|p| p.live() && p.soldier.is_some())
            .expect("a soldier");
    (pet.x, pet.z)
}

/// Kills `m` in the hero's name.
fn slay(h: &mut Hero, m: MonsterRef) {
    let by = Some(h.slot());
    crate::zone::systems::combat::damage_monster(
        &mut h.w,
        usize::from(m.slot),
        u32::MAX,
        by,
        rb_sim_content::common::Element::Physical,
        0,
    );
    h.run(0.1);
}

#[test]
fn pentimento_shows_through_where_a_foe_falls_beside_a_soldier() {
    let mut h = hero("draft_sword", &[], &[]);
    with_key(&mut h, "pentimento");
    h.soldier(0, 8.0, 0.0);
    // More than 6 from the soldier: nothing shows.
    let far = h.foe(-8.0, 0.0);
    slay(&mut h, far);
    assert_eq!(soldiers(&h), 1);
    let near_by = h.foe(9.0, 1.0);
    slay(&mut h, near_by);
    assert_eq!(soldiers(&h), 2);
    // At most two of its own, beside the hand-drawn one: a third is the oldest drawn again.
    for _ in 0..3 {
        h.run(0.6);
        // Soldiers walk: the foe falls where one stands now.
        let (x, z) = a_soldier_at(&h);
        let m = h.foe(x - AT.0 + 0.5, z - AT.1);
        slay(&mut h, m);
    }
    assert_eq!(soldiers(&h), 3);
}

#[test]
fn smudged_makes_drawn_soldiers_burst() {
    let burst = |h: &Hero| {
        h.w.avatars.build[h.i()]
            .skill(skill_id("draft_sword"))
            .and_then(|s| s.params.get(h.w.skills.keys.ink_burst))
            .unwrap_or(0.0)
    };
    let mut h = hero("draft_sword", &[], &[]);
    assert_eq!(burst(&h), 0.0);
    with_aspect(&mut h, "smudged");
    assert!(burst(&h) >= 1.19, "{}", burst(&h));
}
