//! A kill objective with an `area` counts a monster that died there, or one spawned there whose
//! fight drifted out (the Pourer chases the hero past the cairn's 8 m in `m4_11`), and a world
//! boss's event counts the boss alone, not the copies it summons. Reads
//! `content/gen/content.bin` (Tidestones).

use std::sync::OnceLock;

use rb_sim_content::common::MonsterRank;
use rb_sim_content::ids::ZoneId;
use rb_sim_content::{Content, ContentDb};

use crate::zone::systems::quests::log::Fill;
use crate::zone::systems::quests::{Ev, QuestEvent, areas, engine};
use crate::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use crate::zone::world::{ZoneConfig, ZoneWorld, rank_index};

fn db() -> &'static ContentDb {
    static CONTENT: OnceLock<Content> = OnceLock::new();
    &CONTENT
        .get_or_init(|| {
            let path = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../../../content/gen/content.bin"
            );
            Content::decode(&std::fs::read(path).unwrap()).unwrap()
        })
        .db
}

/// Whether the Pourer, dying at `(x, z)` after being spawned at `(hx, hz)` (offsets from the
/// cairn), counts for `m4_11`'s kill.
fn counts(dx: f32, dz: f32, hdx: f32, hdz: f32) -> bool {
    let t = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, -1);
    let mut w = ZoneWorld::new(ZoneConfig::overworld(11), db(), t).unwrap();
    w.set_zone(ZoneId(db().zones.find("tidestones").unwrap() as u16));
    let q = db().quests.find("m4_11_odette_on_the_step").unwrap() as u16;
    let d = db().quests.get(usize::from(q)).unwrap();
    let stage = d.stages.iter().find(|s| s.key == "tide").unwrap();
    let obj = &stage.objectives[1];
    let cairn = db().areas.find("tidestones_walk_cairn").unwrap() as u16;
    let (cx, cz) = areas::get(&w, cairn).map(|a| (a.x, a.z)).unwrap();
    let pourer = db().monsters.find("the_pourer").unwrap() as u16;
    let e = QuestEvent {
        x: cx + dx,
        z: cz + dz,
        hx: cx + hdx,
        hz: cz + hdz,
        ..QuestEvent::new(Ev::Killed, 0, pourer)
    };
    engine::matches(&w, 0, q, d, obj, &Fill::NONE, &e).is_some()
}

#[test]
fn the_pourer_counts_when_it_dies_at_the_cairn() {
    assert!(counts(2.0, 1.0, 0.0, 0.0));
}

#[test]
fn the_pourer_spawned_at_the_cairn_counts_when_it_dies_past_it() {
    assert!(
        counts(18.0, -6.0, 3.0, 2.0),
        "a chase out of the cairn lost the kill"
    );
}

#[test]
fn a_pourer_from_elsewhere_dying_elsewhere_does_not_count() {
    assert!(!counts(40.0, 0.0, 60.0, 0.0));
}

#[test]
fn a_world_boss_event_counts_the_boss_and_not_its_summons() {
    let t = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, -1);
    let mut w = ZoneWorld::new(ZoneConfig::overworld(11), db(), t).unwrap();
    w.set_zone(ZoneId(db().zones.find("larkmeadow").unwrap() as u16));
    let q = db().quests.find("the_inkwell").unwrap() as u16;
    let d = db().quests.get(usize::from(q)).unwrap();
    let obj = &d.stages[0].objectives[0];
    let basin = db().areas.find("spill_basin").unwrap() as u16;
    let (x, z) = areas::get(&w, basin).map(|a| (a.x, a.z)).unwrap();
    let inkwell = db().monsters.find("inkwell").unwrap() as u16;
    let counts = |rank| {
        let e = QuestEvent {
            b: rank_index(rank) as u16,
            x,
            z,
            hx: x,
            hz: z,
            ..QuestEvent::new(Ev::Killed, 0, inkwell)
        };
        engine::matches(&w, 0, q, d, obj, &Fill::NONE, &e).is_some()
    };
    assert!(counts(MonsterRank::Boss));
    assert!(!counts(MonsterRank::Normal));
}
