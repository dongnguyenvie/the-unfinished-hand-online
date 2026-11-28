//! Monster specials, clouds and shots on companions: the real `specials` code driven from a
//! known state (the public API cannot pin a special's timing).

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::LazyLock;

use rb_sim_content::common::MonsterRank;
use rb_sim_content::ids::{ClassId, MonsterId, PetId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_rng::Pcg32;

use super::*;
use crate::rpg::build::CharacterSheet;
use crate::zone::systems::specials;
use crate::zone::terrain::{DEFAULT_WORLD_SEED, ZONE_SIZE, ZoneTerrain};
use crate::zone::world::ZoneConfig;

static CONTENT: LazyLock<Content> = LazyLock::new(|| {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../../content/gen/content.bin"
    );
    let bytes =
        std::fs::read(path).expect("content/gen/content.bin missing; run `pnpm generate` first");
    Content::decode(&bytes).expect("valid content.bin")
});

static OW_1_0: LazyLock<ZoneTerrain> =
    LazyLock::new(|| ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 1, 0));

fn db() -> &'static ContentDb {
    &CONTENT.db
}

/// Open ground of ow:1:0, far from every site.
fn open_ground() -> (f32, f32) {
    let t = &*OW_1_0;
    let cx = ZONE_SIZE as f32;
    for i in -50..=50 {
        for j in -50..=50 {
            let (x, z) = (cx + i as f32 * 8.0, j as f32 * 8.0);
            let clear = (-8..=8).all(|dx| {
                (-8..=8).all(|dz| t.is_walkable(x + dx as f32 * 2.0, z + dz as f32 * 2.0))
            });
            let far = t
                .sites()
                .iter()
                .all(|s| len2(s.x - x, s.z - z) > 60.0 * 60.0);
            if clear && far {
                return (x, z);
            }
        }
    }
    panic!("no open ground");
}

/// A level-30 tamer at `(x, z)` with a Blot Mastiff out, the world and the hound's pool slot.
fn tamer_with_hound() -> (ZoneWorld, usize, usize, (f32, f32)) {
    let mut w = ZoneWorld::new(
        ZoneConfig {
            spawning: false,
            ..ZoneConfig::overworld(5)
        },
        db(),
        OW_1_0.clone(),
    )
    .unwrap();
    let (x, z) = open_ground();
    let class = ClassId(db().classes.find("tamer").unwrap() as u16);
    let mut rng = Pcg32::new(2, 1);
    let mut uid = 1;
    let mut sheet = CharacterSheet::new_starter(db(), class, &mut rng, &mut uid);
    sheet.level = 30;
    let a = w.join_avatar(&sheet, x, z).unwrap() as usize;
    let mut save = PetSave::EMPTY;
    save.roster[0] = Some((
        PetId(db().pets.find("blotmastiff").unwrap() as u16),
        1.0,
        0.0,
    ));
    restore(&mut w, a, &save);
    let p = Pets::slot_of(a, 0);
    assert!(w.pets.list[p].live());
    (w, a, p, (x, z))
}

fn monster(w: &mut ZoneWorld, key: &str, x: f32, z: f32) -> usize {
    let id = MonsterId(db().monsters.find(key).unwrap() as u16);
    w.spawn_monster(id, MonsterRank::Normal, 30, x, z)
        .unwrap()
        .slot as usize
}

/// Places the companion at `(x, z)` and keeps it from moving or attacking for the test.
fn put(w: &mut ZoneWorld, p: usize, x: f32, z: f32) {
    let q = &mut w.pets.list[p];
    q.x = x;
    q.z = z;
}

/// Runs monster `m`'s special from its start to its end; the companion's damage events.
fn run_special(w: &mut ZoneWorld, m: usize, p: usize, a: usize) -> (u32, bool) {
    let def = w.db.monsters.get(w.monsters.info[m].def.index()).unwrap();
    let sp = &def.special;
    w.monsters.ai[m].target = a as u16;
    let mut seen = w.events.as_slice().len();
    specials::begin(w, m, sp);
    let mut hurt = 0;
    let mut quiet = false;
    for _ in 0..200 {
        let (dx, dz, done) = specials::update(w, m, sp);
        let pos = &mut w.monsters.pos[m];
        pos.x += dx;
        pos.z += dz;
        specials::run_hazards(w);
        let list = w.events.as_slice();
        for e in &list[seen.min(list.len())..] {
            if e.kind == ZoneEventKind::PetHurt && usize::from(e.other) == p {
                hurt += e.value.max(1);
                quiet |= e.flags & event_flags::QUIET != 0;
            }
        }
        seen = list.len();
        if done && w.hazards.list.is_empty() {
            break;
        }
    }
    (hurt, quiet)
}

#[test]
fn a_slam_hits_a_companion_in_its_ring() {
    let (mut w, a, p, (x, z)) = tamer_with_hound();
    let m = monster(&mut w, "cragling", x + 12.0, z);
    put(&mut w, p, x + 13.5, z);
    let (hurt, _) = run_special(&mut w, m, p, a);
    assert!(hurt > 0, "the slam hit the hound");
}

#[test]
fn a_leap_lands_on_a_companion_at_the_target() {
    let (mut w, a, p, (x, z)) = tamer_with_hound();
    let m = monster(&mut w, "sproutling", x + 5.0, z);
    put(&mut w, p, x + 0.6, z);
    let (hurt, _) = run_special(&mut w, m, p, a);
    assert!(hurt > 0, "the leap's landing hit the hound");
}

#[test]
fn a_cloud_ticks_on_a_companion_quietly() {
    let (mut w, a, p, (x, z)) = tamer_with_hound();
    let m = monster(&mut w, "puffcap", x + 2.0, z);
    put(&mut w, p, x + 0.5, z + 0.5);
    let (hurt, quiet) = run_special(&mut w, m, p, a);
    assert!(
        hurt > 0 && quiet,
        "cloud ticks on the hound ({hurt}, {quiet})"
    );
}

#[test]
fn a_charge_stops_on_a_companion_in_its_path() {
    let (mut w, a, p, (x, z)) = tamer_with_hound();
    // The owner stands 9 east of the hog, the hound in the lane at 4.
    let m = monster(&mut w, "bristlehog", x - 9.0, z);
    put(&mut w, p, x - 5.0, z);
    let hp = w.avatars.life[a].hp;
    let (hurt, _) = run_special(&mut w, m, p, a);
    assert!(hurt > 0, "the charge hit the hound");
    assert_eq!(w.avatars.life[a].hp, hp, "and stopped there");
}

#[test]
fn a_monster_shot_hits_a_companion_in_its_flight() {
    let (mut w, a, p, (x, z)) = tamer_with_hound();
    let m = monster(&mut w, "wisp", x + 8.0, z);
    put(&mut w, p, x + 4.0, z);
    let hp = w.avatars.life[a].hp;
    let (hurt, _) = run_special(&mut w, m, p, a);
    assert!(hurt > 0, "the shot hit the hound");
    assert_eq!(w.avatars.life[a].hp, hp, "the hound took it for its owner");
}

#[test]
fn a_companion_of_a_safe_owner_is_not_hit() {
    let (mut w, a, p, (x, z)) = tamer_with_hound();
    let m = monster(&mut w, "cragling", x + 12.0, z);
    put(&mut w, p, x + 13.5, z);
    w.avatars.life[a].safe = true;
    let (hurt, _) = run_special(&mut w, m, p, a);
    assert_eq!(hurt, 0);
}
