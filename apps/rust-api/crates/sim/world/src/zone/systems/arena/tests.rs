//! A 1v1 arena match (mmo.md §15.8): waiting, countdown, the fight, normalised gear and the
//! result.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::LazyLock;

use rb_sim_content::Content;
use rb_sim_content::common::Element;
use rb_sim_content::ids::ClassId;
use rb_sim_rng::Pcg32;

use super::{ArenaPhase, ArenaResult};
use crate::rpg::build::CharacterSheet;
use crate::zone::systems::pvp::{self, hit_avatar};
use crate::zone::terrain::{DungeonTheme, ZoneTerrain};
use crate::zone::{ZoneConfig, ZoneWorld};

static CONTENT: LazyLock<Content> = LazyLock::new(|| {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../../content/gen/content.bin"
    );
    let bytes =
        std::fs::read(path).expect("content/gen/content.bin missing; run `pnpm generate` first");
    Content::decode(&bytes).expect("valid content.bin")
});

fn world() -> ZoneWorld {
    let t = ZoneTerrain::generate_dungeon(0x4152_454E, DungeonTheme::from_u8(0));
    ZoneWorld::new(ZoneConfig::arena(7, 2), &CONTENT.db, t).unwrap()
}

fn join(w: &mut ZoneWorld, level: u8) -> usize {
    let mut rng = Pcg32::new(3, 1);
    let mut uid = 1;
    let mut sheet = CharacterSheet::new_starter(&CONTENT.db, ClassId(0), &mut rng, &mut uid);
    sheet.level = level;
    usize::from(w.join_avatar(&sheet, 0.0, 0.0).unwrap())
}

fn ticks(w: &mut ZoneWorld, seconds: f32) {
    for _ in 0..(seconds * 20.0) as u32 + 2 {
        w.tick();
    }
}

#[test]
fn a_match_counts_down_fights_with_normalised_gear_and_ends_with_a_winner() {
    let mut w = world();
    let a = join(&mut w, 25);
    w.set_arena_team(a as u16, 0);
    w.tick();
    assert_eq!(w.arena_phase(), Some(ArenaPhase::Waiting));
    let b = join(&mut w, 60);
    w.set_arena_team(b as u16, 1);
    // Every worn item fights at the arena's item level.
    let ilvl = CONTENT.db.progression.arena.ilvl;
    for s in [a, b] {
        let worn = &w.avatars.sheet[s].inventory.equipment;
        assert!(worn.iter().count() > 0);
        assert!(
            worn.iter()
                .all(|(_, it)| it.ilvl == ilvl && it.upgrade == 0)
        );
    }
    w.tick();
    assert_eq!(w.arena_phase(), Some(ArenaPhase::Countdown));
    assert!(!pvp::can_damage(&w, a, b), "not during the countdown");
    ticks(&mut w, 5.0);
    assert_eq!(w.arena_phase(), Some(ArenaPhase::Fight));
    // Opponents hit each other whatever their level and mode.
    assert!(pvp::can_damage(&w, a, b) && pvp::can_damage(&w, b, a));
    assert!(w.arena_result().is_none());
    for _ in 0..50 {
        w.pvp.clear_protection(b);
        hit_avatar(&mut w, a, b, 1.0e7, Element::Physical, &[], 1.0, 0.0);
        if w.avatars.life[b].dead {
            break;
        }
    }
    ticks(&mut w, 1.0);
    assert_eq!(
        w.arena_result(),
        Some(ArenaResult {
            winner: Some(0),
            rated: true
        })
    );
    // One life: nobody comes back.
    ticks(&mut w, 30.0);
    assert!(w.avatars.life[b].dead);
    assert_eq!(w.quests(a as u16).unwrap().pk_points, 0);
}

#[test]
fn a_side_that_never_comes_is_no_match() {
    let mut w = world();
    let a = join(&mut w, 25);
    w.set_arena_team(a as u16, 0);
    ticks(&mut w, 31.0);
    assert_eq!(
        w.arena_result(),
        Some(ArenaResult {
            winner: None,
            rated: false
        })
    );
}

#[test]
fn a_match_ticks_without_allocating() {
    let mut w = world();
    let a = join(&mut w, 25);
    let b = join(&mut w, 25);
    w.set_arena_team(a as u16, 0);
    w.set_arena_team(b as u16, 1);
    w.tick();
    let info = allocation_counter::measure(|| {
        ticks(&mut w, 8.0);
        hit_avatar(&mut w, a, b, 1.0e7, Element::Physical, &[], 1.0, 0.0);
        ticks(&mut w, 2.0);
    });
    assert_eq!(info.count_total, 0, "{info:?}");
}
