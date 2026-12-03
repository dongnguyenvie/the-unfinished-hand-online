//! The Glossator's Blank Page branch (`docs/content/class-branches.md`) on the shipped content:
//! Word of Mending and its forks, Write a Word's Deep Groove and Gentle Ink, Stand By You with
//! Margin Note and Ring the Page, Palimpsest's Clean Sheet, the Scholiast key and Absorbent Page.
//! The ally rules of one Word are in `ally_effect_tests` on fixtures; these run the shipped rows.

use super::skill_rule_tests::{AT, Hero, close, near, skill_id, status_id};
use super::warden_tests::{life, post, with_key};
use crate::zone::systems::glyphs::Word;
use crate::zone::systems::{ally_effects, status};

/// Puts `skills` in bar slots 2 and after, so that they are cast from there.
fn bar(h: &mut Hero, skills: &[&str]) {
    let mut sheet = h.w.avatars.sheet[h.i()];
    for (n, s) in skills.iter().enumerate() {
        sheet.bar[2 + n] = Some(skill_id(s));
    }
    h.w.set_sheet(h.slot(), &sheet);
}

/// The hero is in party `party` (0 for none), and its regeneration is off so that a reading is
/// all that heals it.
fn in_party(h: &mut Hero, party: u16, frac: f32) {
    let me = h.i();
    h.w.avatars.build[me].derived.weapon.min = 100.0;
    h.w.avatars.build[me].derived.weapon.max = 100.0;
    h.w.set_party(h.slot(), party);
    h.w.avatars.build[me].derived.life_regen = 0.0;
    let max = h.w.avatars.life[me].max_hp;
    h.w.avatars.life[me].hp = max * frac;
}

/// A companion of the hero in `party` at `dx, dz` from the start point, at `frac` of its life.
fn ally(h: &mut Hero, party: u16, dx: f32, dz: f32, frac: f32) -> usize {
    let sheet = h.w.avatars.sheet[h.i()];
    let slot =
        h.w.join_avatar(&sheet, AT.0 + dx, AT.1 + dz)
            .expect("join avatar");
    let i = usize::from(slot);
    h.w.set_party(slot, party);
    h.w.avatars.build[i].derived.life_regen = 0.0;
    let max = h.w.avatars.life[i].max_hp;
    h.w.avatars.life[i].hp = (max * frac).max(1.0);
    i
}

fn hp(h: &Hero, i: usize) -> f32 {
    h.w.avatars.life[i].hp
}

fn barrier(h: &Hero, i: usize) -> f32 {
    h.w.avatars.life[i].barrier
}

fn words(h: &Hero) -> Vec<Word> {
    h.w.skills.glyphs().iter().map(|g| g.word).collect()
}

/// Runs `seconds` with the hero's life left as it is (`Hero::run` tops it up), so heals show.
fn raw(h: &mut Hero, seconds: f32) {
    for _ in 0..(seconds * 20.0).ceil() as u32 {
        h.w.tick();
    }
}

/// Casts `slot` at `(dx, dz)` and runs until the hero is free again.
fn cast(h: &mut Hero, slot: u8, dx: f32, dz: f32) {
    assert!(h.cast_at(slot, dx, dz), "slot {slot} was not cast");
    raw(h, 0.8);
}

#[test]
fn word_of_mending_mends_the_party_and_the_caster_but_not_a_bystander() {
    let mut h = Hero::with("word_mending", &[]);
    bar(&mut h, &["read_aloud"]);
    in_party(&mut h, 10, 0.5);
    let me = h.i();
    let mate = ally(&mut h, 10, 1.0, 0.0, 0.2);
    let bystander = ally(&mut h, 0, -1.0, 0.0, 0.2);
    let foe = post(&mut h, 0.5, 0.0);
    let (me0, mate0, by0, foe0) = (hp(&h, me), hp(&h, mate), hp(&h, bystander), life(&h, foe));

    cast(&mut h, 1, 0.0, 1.0);
    h.set(50.0);
    assert!(h.cast_at(2, 0.0, 0.0));
    raw(&mut h, 1.5);
    assert!(hp(&h, mate) > mate0, "party member mended");
    assert!(hp(&h, me) > me0, "caster mended");
    assert_eq!(hp(&h, bystander), by0, "bystander not mended");
    assert!(life(&h, foe) < foe0, "the Word strikes the foe on it");
    assert!(words(&h).is_empty());
}

#[test]
fn warm_margin_reads_the_word_as_it_is_written_and_keeps_it() {
    let mut h = Hero::with("word_mending", &["word_mending:a"]);
    in_party(&mut h, 10, 0.5);
    let mate = ally(&mut h, 10, 1.0, 0.0, 0.2);
    let mate0 = hp(&h, mate);
    cast(&mut h, 1, 0.0, 1.0);
    assert!(hp(&h, mate) > mate0, "read once at once, with no reader");
    assert_eq!(words(&h).len(), 1, "it stays on the page");
}

#[test]
fn selfish_ink_mends_only_you_and_strikes_at_120() {
    let mut h = Hero::with("word_mending", &["word_mending:b"]);
    bar(&mut h, &["read_aloud"]);
    in_party(&mut h, 10, 0.5);
    let me = h.i();
    let max = h.w.avatars.life[me].max_hp;
    let mate = ally(&mut h, 10, 1.0, 0.0, 0.2);
    let mate0 = hp(&h, mate);
    let me0 = hp(&h, me);
    let foe = post(&mut h, 0.5, 0.0);
    cast(&mut h, 1, 0.0, 1.0);
    h.set(50.0);
    assert!(h.cast_at(2, 0.0, 0.0));
    raw(&mut h, 1.5);

    assert_eq!(hp(&h, mate), mate0, "no one else is mended");
    let healed = hp(&h, me) - me0;
    assert!(healed > 0.0, "the caster is mended per foe struck");
    assert!(healed <= max * 0.06 + 1.0, "{healed} of {max}");
    assert!(life(&h, foe) < 1.0e6, "struck at 120%");
}

#[test]
fn deep_groove_deepens_a_word_within_2_m_twice_and_no_further() {
    let mut h = Hero::with("write_word", &["write_word:a"]);
    assert!(h.cast_at(1, 5.0, 0.0));
    raw(&mut h, 4.5);
    assert!(h.cast_at(1, 5.0, 1.0));
    raw(&mut h, 4.5);
    assert_eq!(h.w.skills.glyphs().len(), 1, "deepened, not added");
    assert!(close(h.w.skills.glyphs()[0].deepen_more, 0.6));
    assert!(h.cast_at(1, 5.0, 1.5));
    raw(&mut h, 4.5);
    assert_eq!(h.w.skills.glyphs().len(), 1);
    assert!(close(h.w.skills.glyphs()[0].deepen_more, 1.2));
    // Further away it is a new Word.
    assert!(h.cast_at(1, 5.0, 4.5));
    raw(&mut h, 4.5);
    assert_eq!(h.w.skills.glyphs().len(), 2);
}

#[test]
fn gentle_ink_writes_under_the_lowest_party_member_or_you_alone() {
    let mut h = Hero::with("write_word", &["write_word:b"]);
    in_party(&mut h, 10, 1.0);
    ally(&mut h, 10, 4.0, 0.0, 0.9);
    ally(&mut h, 10, 7.0, 0.0, 0.2);
    assert!(h.cast_at(1, 0.0, 6.0));
    raw(&mut h, 0.5);
    let g = h.w.skills.glyphs()[0];
    assert!(near((g.x, g.z), (AT.0 + 7.0, AT.1), 0.3), "{} {}", g.x, g.z);

    let mut h = Hero::with("write_word", &["write_word:b"]);
    assert!(h.cast_at(1, 5.0, 0.0));
    raw(&mut h, 0.5);
    let g = h.w.skills.glyphs()[0];
    assert!(near((g.x, g.z), AT, 0.3), "{} {}", g.x, g.z);
}

#[test]
fn stand_by_you_shields_the_lowest_party_member_within_12_m() {
    let mut h = Hero::with("stet_other", &[]);
    in_party(&mut h, 10, 1.0);
    let me = h.i();
    let a = ally(&mut h, 10, 3.0, 0.0, 0.5);
    let b = ally(&mut h, 10, -2.0, 0.0, 0.3);
    let far = ally(&mut h, 10, 13.0, 0.0, 0.1);
    assert!(h.cast_at(1, 0.0, 0.0));
    raw(&mut h, 0.6);
    assert!(barrier(&h, b) > 0.0, "the lowest in reach");
    assert_eq!(barrier(&h, a), 0.0);
    assert_eq!(barrier(&h, me), 0.0);
    assert_eq!(barrier(&h, far), 0.0, "out of reach");

    let mut h = Hero::with("stet_other", &[]);
    cast(&mut h, 1, 0.0, 0.0);
    let me = h.i();
    assert!(
        barrier(&h, me) > 0.1 * h.w.avatars.life[me].max_hp,
        "alone: yourself"
    );
}

#[test]
fn margin_note_writes_a_plain_word_under_the_shielded_ally() {
    let mut h = Hero::with("stet_other", &["stet_other:a"]);
    in_party(&mut h, 10, 1.0);
    ally(&mut h, 10, 3.0, 0.0, 0.5);
    assert!(h.cast_at(1, 0.0, 0.0));
    raw(&mut h, 0.6);
    let g = h.w.skills.glyphs();
    assert_eq!(g.len(), 1, "one Word of Mending");
    assert!(
        near((g[0].x, g[0].z), (AT.0 + 3.0, AT.1), 0.3),
        "{} {}",
        g[0].x,
        g[0].z
    );
    // Word 4 is the Word of Binding, which roots only when it has a root: a plain one here.
    assert_eq!(words(&h), [Word::Binding]);
}

#[test]
fn ring_the_page_shields_only_you_and_fires_your_words_at_half() {
    let mut h = Hero::with("stet_other", &["stet_other:b"]);
    bar(&mut h, &["write_word"]);
    in_party(&mut h, 10, 0.5);
    let me = h.i();
    let mate = ally(&mut h, 10, 3.0, 0.0, 0.3);
    cast(&mut h, 2, 2.0, 0.0);
    let foe = post(&mut h, 2.0, 0.0);
    let foe0 = life(&h, foe);
    assert!(h.cast_at(1, 0.0, 0.0));
    raw(&mut h, 0.6);
    assert!(barrier(&h, me) > 0.0, "shields you");
    assert_eq!(barrier(&h, mate), 0.0, "never another");
    assert_eq!(words(&h).len(), 1, "the Word stays on the page");
    assert!(life(&h, foe) < foe0, "the Word fires at once");
}

#[test]
fn palimpsest_mends_the_party_on_its_words_and_not_a_bystander() {
    let mut h = Hero::with("palimpsest", &[]);
    in_party(&mut h, 10, 0.5);
    let me = h.i();
    let mate = ally(&mut h, 10, 0.3, 0.3, 0.2);
    let bystander = ally(&mut h, 0, -0.3, -0.3, 0.2);
    let (me0, mate0, by0) = (hp(&h, me), hp(&h, mate), hp(&h, bystander));
    assert!(h.cast_at(1, 0.0, 0.0));
    raw(&mut h, 3.0);
    assert!(hp(&h, mate) > mate0, "party member on a Word is mended");
    assert!(hp(&h, me) > me0, "the caster is mended");
    assert_eq!(hp(&h, bystander), by0);
}

#[test]
fn clean_sheet_cleanses_a_party_member_on_a_word_and_strikes_at_70() {
    let mut h = Hero::with("palimpsest", &["palimpsest:b"]);
    in_party(&mut h, 10, 1.0);
    let mate = ally(&mut h, 10, 0.3, 0.3, 0.5);
    let slow = status_id("slow");
    status::apply_avatar(&mut h.w, mate, slow, 5.0, 0.3, 1);
    assert!(h.cast_at(1, 0.0, 0.0));
    let strike = h.w.avatars.build[h.i()]
        .skill(skill_id("palimpsest"))
        .and_then(|s| s.params.get(h.w.skills.keys.word_strike))
        .unwrap_or(1.0);
    assert!(close(strike, 0.7), "{strike}");
    raw(&mut h, 3.0);
    assert!(!h.w.avatars.statuses[mate].has(slow), "cleansed");
}

#[test]
fn scholiast_makes_every_word_full_value_and_reads_only_within_10_m() {
    let mut h = Hero::with("word_mending", &[]);
    bar(&mut h, &["read_aloud"]);
    with_key(&mut h, "scholiast");
    assert!(h.cast_at(1, 8.5, 0.0));
    raw(&mut h, 0.8);
    let (mend, strike) = ally_effects::word_shares(&h.w, &h.w.skills.glyphs()[0].ctx);
    assert!(close(strike, 1.0) && close(mend, 1.0), "{mend} {strike}");

    // Ten metres from the Word is the reach: beyond it the Word stays unread.
    let i = h.i();
    h.w.avatars.mv[i].x -= 3.0;
    h.set(50.0);
    let _ = h.cast_at(2, 0.0, 0.0);
    raw(&mut h, 1.5);
    assert_eq!(h.w.skills.glyphs().len(), 1, "unread beyond 10 m");

    // The same Word is read by Read Aloud without Scholiast, however far.
    let mut h = Hero::with("word_mending", &[]);
    bar(&mut h, &["read_aloud"]);
    assert!(h.cast_at(1, 8.5, 0.0));
    raw(&mut h, 0.8);
    let i = h.i();
    h.w.avatars.mv[i].x -= 3.0;
    h.set(50.0);
    assert!(h.cast_at(2, 0.0, 0.0));
    raw(&mut h, 1.5);
    assert!(h.w.skills.glyphs().is_empty(), "read without the key");
}

#[test]
fn absorbent_page_grows_the_oldest_word_faster_from_drying_ink() {
    let soaked = |node: bool| {
        let mut h = Hero::with("write_word", &[]);
        if node {
            with_key(&mut h, "blank_soak");
        }
        assert!(h.cast_at(1, 5.0, 0.0));
        raw(&mut h, 0.3);
        h.set(50.0);
        raw(&mut h, 3.0);
        h.w.skills.glyphs()[0].soak
    };
    let plain = soaked(false);
    let more = soaked(true);
    assert!(plain > 0.0, "drying ink soaks into the oldest Word");
    assert!(close(more / plain, 1.15), "{more} against {plain}");
}

#[test]
fn quiet_margin_shortens_stand_by_you_by_a_second_and_a_half() {
    let cooldown = |node: bool| {
        let mut h = Hero::with("stet_other", &[]);
        if node {
            with_key(&mut h, "blank_calm");
        }
        cast(&mut h, 1, 0.0, 0.0);
        h.w.cooldown_left(h.slot(), skill_id("stet_other"))
    };
    let (plain, calm) = (cooldown(false), cooldown(true));
    assert!((plain - calm - 1.5).abs() < 0.2, "{plain} against {calm}");
}
