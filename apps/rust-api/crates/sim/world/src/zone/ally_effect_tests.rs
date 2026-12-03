//! Ally effects and Blank Page mechanics (`P10`, issue #403) on a fixture: the shipped
//! content with test-only skill/resource tweaks so no shipped row changes.

use std::sync::OnceLock;

use rb_sim_content::combat::{ResourceRule, SkillDef};
use rb_sim_content::ids::ParamId;
use rb_sim_content::{ContentDb, Table};

use super::skill_rule_tests::{AT, Hero, db, status_id};
use crate::rpg::stats::StatId;
use crate::zone::systems::glyphs::Word;
use crate::zone::systems::{pvp, status};

fn set(db: &ContentDb, s: &mut SkillDef, params: &[(&str, f32)]) {
    for &(key, v) in params {
        let id = ParamId(db.params.find(key).expect(key) as u16);
        s.params.0.retain(|(k, _)| *k != id);
        s.params.0.push((id, v));
    }
    s.params.0.sort_by_key(|(k, _)| *k);
}

fn fixture(halve_healing: bool, dry_soak: bool) -> &'static ContentDb {
    static PLAIN: OnceLock<ContentDb> = OnceLock::new();
    static PVP_HALF: OnceLock<ContentDb> = OnceLock::new();
    static SOAK: OnceLock<ContentDb> = OnceLock::new();
    let slot = match (halve_healing, dry_soak) {
        (true, _) => &PVP_HALF,
        (false, true) => &SOAK,
        (false, false) => &PLAIN,
    };
    slot.get_or_init(|| {
        let old = db();
        let mut new = old.clone();
        new.pvp.halve_healing = halve_healing;
        let find = |key: &str| old.skills.find(key).expect(key);
        let mut rows = old.skills.rows().to_vec();

        // `write_word` with cycling; `palimpsest` with mending + cleanse; `stet` with `leastLife`.
        let mut write = rows[find("write_word")].clone();
        write.range = 20.0;
        set(
            old,
            &mut write,
            &[("wordCycle", 1.0), ("cooldown", 0.0), ("glyphs", 8.0)],
        );
        rows[find("write_word")] = write;

        let mut mend = rows[find("write_word")].clone();
        mend.key = "palimpsest".to_owned();
        set(
            old,
            &mut mend,
            &[
                ("wordMend", 1.0),
                ("wordStrike", 0.6),
                ("cleanse", 1.0),
                ("cooldown", 0.0),
            ],
        );
        rows[find("palimpsest")] = mend;

        let mut stet = rows[find("stet")].clone();
        set(
            old,
            &mut stet,
            &[("leastLife", 12.0), ("pct", 0.25), ("cleanse", 1.0)],
        );
        rows[find("stet")] = stet;

        let mut read = rows[find("read_aloud")].clone();
        set(
            old,
            &mut read,
            &[("minUnit", 0.0), ("consume", 0.0), ("cooldown", 0.0)],
        );
        rows[find("read_aloud")] = read;

        new.skills = Table::new(rows);
        if dry_soak {
            let g = old.classes.find("glossator").expect("glossator");
            let mut classes = old.classes.rows().to_vec();
            classes[g].resource.rules.push(ResourceRule::DrySoak {
                per_point: 0.05,
                max: 0.5,
            });
            new.classes = Table::new(classes);
        }
        new
    })
}

fn blank_hero(fx: &'static ContentDb, skills: &[&str]) -> Hero {
    let mut h = Hero::on(fx, "write_word", &[], false);
    let mut sheet = h.w.avatars.sheet[h.i()];
    for (n, key) in skills.iter().enumerate() {
        let id = rb_sim_content::ids::SkillId(fx.skills.find(key).expect(key) as u16);
        sheet.bar[1 + n] = Some(id);
    }
    h.w.set_sheet(h.slot(), &sheet);
    let me = h.i();
    h.w.avatars.build[me].derived.weapon.min = 100.0;
    h.w.avatars.build[me].derived.weapon.max = 100.0;
    h
}

fn spawn_avatar(h: &mut Hero, party: u16, dx: f32, dz: f32, hp_frac: f32) -> usize {
    let sheet = h.w.avatars.sheet[h.i()];
    let slot =
        h.w.join_avatar(&sheet, AT.0 + dx, AT.1 + dz)
            .expect("join avatar");
    let i = usize::from(slot);
    h.w.set_party(slot, party);
    let max = h.w.avatars.life[i].max_hp;
    h.w.avatars.life[i].hp = (max * hp_frac).max(1.0);
    i
}

fn give_stat(h: &mut Hero, stat: StatId, value: f32) {
    let i = h.i();
    h.w.avatars.build[i].totals.add[stat.index()] = value;
}

#[test]
fn word_mends_party_up_to_two_per_reading_and_spares_bystander() {
    let fx = fixture(false, false);
    let mut h = blank_hero(fx, &["palimpsest", "read_aloud"]);
    h.w.set_party(h.slot(), 10);
    let ally = spawn_avatar(&mut h, 10, 1.0, 0.0, 0.2);
    h.w.avatars.life[ally].max_hp = 2000.0;
    h.w.avatars.life[ally].hp = 400.0;
    h.w.avatars.build[ally].derived.life_regen = 0.0;
    let bystander = spawn_avatar(&mut h, 0, 1.0, 0.0, 0.2);
    h.w.avatars.life[bystander].max_hp = 2000.0;
    h.w.avatars.life[bystander].hp = 400.0;
    h.w.avatars.build[bystander].derived.life_regen = 0.0;

    // Write 3 mending Words on the same spot, then read them once.
    for _ in 0..3 {
        h.cast_at(1, 1.0, 0.0);
        h.run(0.6);
    }
    let ally_before = h.w.avatars.life[ally].hp;
    let bystander_before = h.w.avatars.life[bystander].hp;
    h.cast_at(2, 0.0, 0.0);
    h.run(1.5);

    let healed = h.w.avatars.life[ally].hp - ally_before;
    assert!(healed > 0.0, "party member should be mended");
    assert_eq!(
        h.w.avatars.life[bystander].hp, bystander_before,
        "bystander outside party must not be healed"
    );

    // Compare against a 2-Word reading: 3 Words must not mend more than 2 Words.
    h.w.avatars.life[ally].hp = ally_before;
    for _ in 0..2 {
        h.cast_at(1, 1.0, 0.0);
        h.run(0.6);
    }
    h.cast_at(2, 0.0, 0.0);
    h.run(1.5);
    let healed_two = h.w.avatars.life[ally].hp - ally_before;
    // Each reading rolls the weapon anew: a third Word would add half again.
    assert!(
        (healed - healed_two).abs() < healed_two * 0.02,
        "3 Words ({healed}) should cap at 2 Words ({healed_two})"
    );

    // Also strikes foes on it at `wordStrike` (0.6) share of its power.
    let foe = h.foe(1.0, 0.0);
    let fi = usize::from(foe.slot);
    h.w.monsters.life[fi].max_hp = 1.0e6;
    h.w.monsters.life[fi].hp = 1.0e6;
    h.cast_at(1, 1.0, 0.0);
    h.run(0.6);
    h.cast_at(2, 0.0, 0.0);
    h.run(1.0);
    assert!(
        h.w.monsters.life[fi].hp < 1.0e6,
        "mending Word also strikes foes on it"
    );
}

#[test]
fn word_mending_halves_healing_when_engaged_in_pvp() {
    let fx = fixture(true, false);
    let mut h = blank_hero(fx, &["palimpsest", "read_aloud"]);
    h.w.set_party(h.slot(), 10);
    let ally = spawn_avatar(&mut h, 10, 1.0, 0.0, 0.2);
    h.w.avatars.life[ally].max_hp = 2000.0;
    h.w.avatars.life[ally].hp = 400.0;
    h.w.avatars.build[ally].derived.life_regen = 0.0;

    // Unengaged heal.
    h.cast_at(1, 1.0, 0.0);
    h.run(0.6);
    let before = h.w.avatars.life[ally].hp;
    h.cast_at(2, 0.0, 0.0);
    h.run(1.0);
    let full_heal = h.w.avatars.life[ally].hp - before;

    // Engaged in PvP: `pvp::heal_share` halves the heal.
    h.w.avatars.life[ally].hp = before;
    let me = h.i();
    pvp::acted(&mut h.w, ally, me);
    h.cast_at(1, 1.0, 0.0);
    h.run(0.6);
    h.cast_at(2, 0.0, 0.0);
    h.run(1.0);
    let pvp_heal = h.w.avatars.life[ally].hp - before;
    assert!(
        pvp_heal < full_heal * 0.7,
        "PvP engaged heal ({pvp_heal}) should be halved vs full ({full_heal})"
    );
}

#[test]
fn least_life_picks_lowest_party_member_in_reach_or_self() {
    let fx = fixture(false, false);
    let mut h = blank_hero(fx, &["stet"]);
    h.w.set_party(h.slot(), 5);
    let me = h.i();
    let max_me = h.w.avatars.life[me].max_hp;
    h.w.avatars.life[me].hp = max_me * 0.8;

    let near_mid = spawn_avatar(&mut h, 5, 4.0, 0.0, 0.5);
    let near_low = spawn_avatar(&mut h, 5, 8.0, 0.0, 0.3);
    let far_lower = spawn_avatar(&mut h, 5, 20.0, 0.0, 0.1);
    let bystander = spawn_avatar(&mut h, 0, 2.0, 0.0, 0.05);

    let slow = status_id("slow");
    status::apply_avatar(&mut h.w, near_low, slow, 5.0, 0.3, 1);

    assert!(h.cast_at(1, 0.0, 0.0));
    h.run(0.5);

    assert!(
        h.w.avatars.life[near_low].barrier > 0.0,
        "picks lowest in 12 m"
    );
    assert!(!h.w.avatars.statuses[near_low].has(slow), "cleanses target");
    assert_eq!(h.w.avatars.life[near_mid].barrier, 0.0);
    assert_eq!(
        h.w.avatars.life[far_lower].barrier, 0.0,
        "out of 12 m reach"
    );
    assert_eq!(
        h.w.avatars.life[bystander].barrier, 0.0,
        "never a bystander"
    );

    // Alone (no party): targets self.
    h.w.set_party(h.slot(), 0);
    h.w.skills.avatars[me].cooldowns.fill(0);
    assert!(h.cast_at(1, 0.0, 0.0));
    h.run(0.5);
    assert!(h.w.avatars.life[me].barrier > 0.0, "falls back to self");
}

#[test]
fn drying_ink_soaks_oldest_word_up_to_fifty_percent() {
    let fx = fixture(false, true);
    let mut h = blank_hero(fx, &["write_word", "read_aloud"]);
    let me = h.i();
    h.cast_at(1, 2.0, 0.0);
    h.run(0.6);
    h.cast_at(1, 5.0, 0.0);
    h.run(0.6);
    assert_eq!(h.w.skills().glyphs().len(), 2);

    // Fill ink and advance past Decay `after` (8 s) so ink dries.
    h.w.avatars.life[me].resource = 100.0;
    h.run(12.0);

    let glyphs = h.w.skills().glyphs();
    assert!(
        glyphs[0].soak > 0.49 && glyphs[0].soak <= 0.5,
        "oldest soaked to cap: {}",
        glyphs[0].soak
    );
    assert_eq!(glyphs[1].soak, 0.0, "newer word untouched");
}

#[test]
fn words_cycle_and_scholiast_reaches_ten_metres_at_full_value() {
    let fx = fixture(false, false);
    let mut h = blank_hero(fx, &["write_word", "read_aloud"]);

    // Night, Fire, Iron in turn.
    for _ in 0..3 {
        h.cast_at(1, 2.0, 0.0);
        h.run(0.6);
    }
    let words: Vec<Word> = h.w.skills().glyphs().iter().map(|g| g.word).collect();
    assert_eq!(words, [Word::Night, Word::Fire, Word::Iron]);

    // Scholiast: FullWords + ReadReach 10 m.
    give_stat(&mut h, StatId::FullWords, 1.0);
    give_stat(&mut h, StatId::ReadReach, 10.0);
    h.w.set_party(h.slot(), 7);
    let ally = spawn_avatar(&mut h, 7, 2.0, 0.0, 0.3);
    // Write a Word 15 m away (outside 10 m reach).
    h.cast_at(1, 15.0, 0.0);
    h.run(0.6);
    assert_eq!(h.w.skills().glyphs().len(), 4);

    let ally_before = h.w.avatars.life[ally].hp;
    h.cast_at(2, 0.0, 0.0);
    h.run(1.0);
    assert!(
        h.w.avatars.life[ally].hp > ally_before,
        "FullWords mends even from write_word"
    );
    assert_eq!(
        h.w.skills().glyphs().len(),
        1,
        "Word at 15 m stays unread outside 10 m ReadReach"
    );
}

#[test]
fn word_cleanse_cleanses_mended_party_member() {
    let fx = fixture(false, false);
    let mut h = blank_hero(fx, &["palimpsest", "read_aloud"]);
    h.w.set_party(h.slot(), 11);
    let ally = spawn_avatar(&mut h, 11, 1.0, 0.0, 0.5);
    let slow = status_id("slow");
    status::apply_avatar(&mut h.w, ally, slow, 5.0, 0.3, 1);

    h.cast_at(1, 1.0, 0.0);
    h.run(0.6);
    h.cast_at(2, 0.0, 0.0);
    h.run(1.0);
    assert!(!h.w.avatars.statuses[ally].has(slow));
}

#[test]
fn fork_hooks_deepen_warm_read_echo_layered_and_clean_sheet() {
    let old = db();
    let mut fx = old.clone();
    let find = |key: &str| old.skills.find(key).expect(key);
    let mut rows = old.skills.rows().to_vec();

    // Deep Groove + Warm Margin on write_word.
    let mut w = rows[find("write_word")].clone();
    set(
        old,
        &mut w,
        &[
            ("deepenReach", 2.0),
            ("deepenMore", 0.6),
            ("deepenMax", 2.0),
            ("warmRead", 0.5),
            ("wordMend", 1.0),
            ("cooldown", 0.0),
            ("glyphs", 8.0),
        ],
    );
    rows[find("write_word")] = w;

    // Layered Text on palimpsest: noWrite + speak + reads 3 + readReach 10 + readStep -0.2 + wordCleanse 1.
    let mut p = rows[find("palimpsest")].clone();
    set(
        old,
        &mut p,
        &[
            ("noWrite", 1.0),
            ("speak", 1.0),
            ("reads", 3.0),
            ("readReach", 10.0),
            ("readStep", -0.2),
            ("wordCleanse", 1.0),
            ("cooldown", 0.0),
        ],
    );
    rows[find("palimpsest")] = p;

    // Echo on stet.
    let mut s = rows[find("stet")].clone();
    set(old, &mut s, &[("echoReach", 6.0), ("echoShare", 0.5)]);
    rows[find("stet")] = s;

    fx.skills = Table::new(rows);
    let fx: &'static ContentDb = Box::leak(Box::new(fx));

    let mut h = blank_hero(fx, &["write_word", "palimpsest", "stet"]);
    h.w.set_party(h.slot(), 12);
    let ally = spawn_avatar(&mut h, 12, 2.0, 0.0, 0.3);
    h.w.avatars.build[ally].derived.life_regen = 0.0;

    // Warm Margin reads immediately on write while keeping the glyph on the page.
    let before = h.w.avatars.life[ally].hp;
    h.cast_at(1, 2.0, 0.0);
    h.run(0.6);
    assert_eq!(h.w.skills().glyphs().len(), 1);
    assert!(
        h.w.avatars.life[ally].hp > before,
        "warmRead mends on write"
    );

    // Deep Groove deepens in place instead of adding a second glyph.
    h.cast_at(1, 2.5, 0.0);
    h.run(0.6);
    assert_eq!(h.w.skills().glyphs().len(), 1, "deepened in place");
    assert_eq!(h.w.skills().glyphs()[0].deepened, 1);

    // Echo fires Words within 6 m without consuming them.
    let foe = h.foe(2.0, 0.0);
    let fi = usize::from(foe.slot);
    h.w.monsters.life[fi].max_hp = 1.0e6;
    h.w.monsters.life[fi].hp = 1.0e6;
    assert!(h.cast_at(3, 0.0, 0.0));
    h.run(0.4);
    assert_eq!(h.w.skills().glyphs().len(), 1, "echo keeps glyph");
    assert!(h.w.monsters.life[fi].hp < 1.0e6, "echo struck foe");

    // Clean Sheet removes 1 harmful effect per Word, up to 2 per reading.
    let burn = status_id("burn");
    let bleed = status_id("bleed");
    let poison = status_id("poison");
    status::apply_avatar(&mut h.w, ally, burn, 10.0, 1.0, 1);
    status::apply_avatar(&mut h.w, ally, bleed, 10.0, 1.0, 1);
    status::apply_avatar(&mut h.w, ally, poison, 10.0, 1.0, 1);
    h.cast_at(2, 0.0, 0.0);
    h.run(2.0);
    let left = [burn, bleed, poison]
        .iter()
        .filter(|&&id| h.w.avatars.statuses[ally].has(id))
        .count();
    assert_eq!(left, 1, "2 of 3 harmful effects cleansed in one reading");
    assert_eq!(h.w.skills().glyphs().len(), 0, "palimpsest consumed glyph");

    // Layered Text cannot be cast with no Word in reach.
    assert!(!h.cast_at(2, 0.0, 0.0));
}
