//! Zone transfers in the sim (MMO P12, `docs/specs/mmo.md` §7.1, §5.1): a road gate raises a
//! `TransferOut` to the next zone at the mirrored point and freezes the avatar; an arrival in a
//! gate must step out first; a level gate and a waystone jump that cannot happen turn the avatar
//! back with a `TransferRefused` reason; an attuned waystone jumps to the other zone.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::LazyLock;

use rb_sim_content::ids::ClassId;
use rb_sim_content::{Content, ContentDb};
use rb_sim_math::len2;
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::zone::systems::movement::ATTUNE_RANGE;
use rb_sim_world::zone::systems::zones::{
    entry_point, min_level, refused, walkable_near, zone_bit,
};
use rb_sim_world::zone::terrain::{
    DEFAULT_WORLD_SEED, GateSide, ZONE_HALF, ZONE_SIZE, ZoneGate, ZoneTerrain,
};
use rb_sim_world::zone::{
    InputFrame, ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneEntry, ZoneEventKind, ZoneTarget,
    ZoneWorld,
};

static CONTENT: LazyLock<Content> = LazyLock::new(|| {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../../content/gen/content.bin"
    );
    let bytes =
        std::fs::read(path).expect("content/gen/content.bin missing; run `pnpm generate` first");
    Content::decode(&bytes).expect("valid content.bin")
});

static OW_0_0: LazyLock<ZoneTerrain> =
    LazyLock::new(|| ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, 0));
static OW_1_0: LazyLock<ZoneTerrain> =
    LazyLock::new(|| ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 1, 0));

fn db() -> &'static ContentDb {
    &CONTENT.db
}

fn sheet(level: u8) -> CharacterSheet {
    let cid = ClassId(0);
    let mut rng = Pcg32::new(3, 1);
    let mut uid = 1;
    let mut s = CharacterSheet::new_starter(db(), cid, &mut rng, &mut uid);
    s.level = level;
    s
}

fn world(t: &ZoneTerrain) -> ZoneWorld {
    ZoneWorld::new(
        ZoneConfig {
            spawning: false,
            ..ZoneConfig::overworld(7)
        },
        db(),
        t.clone(),
    )
    .unwrap()
}

/// The east gate of `t` to `(tx, 0)` with open ground `back` units west of it.
fn east_gate(t: &ZoneTerrain, tx: i32, back: f32) -> (ZoneGate, (f32, f32)) {
    for g in t.gates() {
        if g.side != GateSide::East || (g.target_zx, g.target_zz) != (tx, 0) {
            continue;
        }
        let start = g.x - back;
        let open = (0..=back as i32)
            .all(|i| (-1..=1).all(|j| t.is_walkable(start + i as f32, g.z + j as f32)));
        if open {
            return (*g, (start, g.z));
        }
    }
    panic!("no open east gate to ({tx}, 0)");
}

fn walk_east(w: &mut ZoneWorld, a: u16) {
    w.apply(&[ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::Input(InputFrame {
            move_x: 1.0,
            move_z: 0.0,
            flags: 0,
        }),
    }]);
}

/// Ticks (walking east) until the avatar leaves or `ticks` ran; the tick it left on.
fn walk_until_out(w: &mut ZoneWorld, a: u16, ticks: u32) -> Option<u32> {
    for i in 0..ticks {
        walk_east(w, a);
        w.tick();
        if !w.transfers().is_empty() {
            return Some(i);
        }
    }
    None
}

fn refusals(w: &ZoneWorld, a: u16) -> Vec<(u8, u32)> {
    w.events()
        .iter()
        .filter(|e| e.kind == ZoneEventKind::TransferRefused && e.actor == a)
        .map(|e| (e.flags, e.value))
        .collect()
}

#[test]
fn a_road_gate_leaves_for_the_next_zone_at_the_mirrored_point() {
    let mut w = world(&OW_0_0);
    let (g, (x, z)) = east_gate(&OW_0_0, 1, 14.0);
    let a = w.join_avatar(&sheet(min_level(db(), 1, 0)), x, z).unwrap();
    walk_until_out(&mut w, a, 400).expect("walked into the gate");
    let out = w.transfers()[0];
    assert_eq!(out.avatar, a);
    assert_eq!(out.target, ZoneTarget::Overworld { zx: 1, zz: 0 });
    assert_eq!(out.target.kind(), 0);
    let ZoneEntry::At { x: ex, z: ez } = out.entry else {
        panic!("a gate enters at a point: {:?}", out.entry);
    };
    let east_edge = (ZONE_SIZE as i32 - ZONE_HALF) as f32;
    assert!(ex > east_edge, "past the east edge: {ex}");
    assert_eq!(ez, g.z, "the same road");
    assert!(
        w.events()
            .iter()
            .any(|e| e.kind == ZoneEventKind::TransferOut && e.actor == a)
    );
    assert!(w.transit(a).unwrap().leaving);

    // Frozen: no walking while the room takes it out, and no second transfer.
    let at = w.avatars().mv[usize::from(a)];
    for _ in 0..10 {
        walk_east(&mut w, a);
        w.tick();
        assert!(w.transfers().is_empty(), "one transfer");
    }
    let now = w.avatars().mv[usize::from(a)];
    assert_eq!((now.x, now.z), (at.x, at.z));

    // Zone B resolves the point on its own terrain, on walkable ground near it.
    let (px, pz) = entry_point(&OW_1_0, out.entry, u16::MAX);
    assert!(OW_1_0.is_walkable(px, pz));
    assert!((px - ex).abs() < 33.0 && (pz - ez).abs() < 33.0);
}

#[test]
fn an_arrival_in_a_gate_must_step_out_first() {
    let mut w = world(&OW_0_0);
    let (g, _) = east_gate(&OW_0_0, 1, 14.0);
    let (x, z) = walkable_near(&OW_0_0, g.x - 2.0, g.z);
    assert!(len2(x - g.x, z - g.z) < g.radius * g.radius);
    let a = w.join_avatar(&sheet(1), x, z).unwrap();
    for _ in 0..20 {
        w.tick();
        assert!(w.transfers().is_empty(), "no bounce back on arrival");
    }
    assert!(!w.transit(a).unwrap().armed);
}

#[test]
fn a_level_gate_turns_the_avatar_back_once() {
    let need = min_level(db(), 2, 0);
    assert!(need > 1, "ring 2 has a level gate");
    let mut w = world(&OW_1_0);
    let (_, (x, z)) = east_gate(&OW_1_0, 2, 14.0);
    let a = w.join_avatar(&sheet(need - 1), x, z).unwrap();
    let mut seen = Vec::new();
    for _ in 0..400 {
        walk_east(&mut w, a);
        w.tick();
        assert!(w.transfers().is_empty(), "below the gate's level");
        seen.extend(refusals(&w, a));
    }
    assert_eq!(
        seen,
        vec![(refused::LEVEL, u32::from(need))],
        "one refusal while standing in it"
    );
    assert!(!w.transit(a).unwrap().leaving);

    // At the level, the same gate opens.
    let mut w = world(&OW_1_0);
    let a = w.join_avatar(&sheet(need), x, z).unwrap();
    walk_until_out(&mut w, a, 400).expect("walked through");
    assert_eq!(
        w.transfers()[0].target,
        ZoneTarget::Overworld { zx: 2, zz: 0 }
    );
}

fn travel(w: &mut ZoneWorld, a: u16, zx: i8, zz: i8) {
    w.apply(&[ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::Travel { zx, zz },
    }]);
    w.tick();
}

#[test]
fn a_waystone_jumps_to_an_attuned_zone_only() {
    let t = &*OW_0_0;
    let stone = t
        .sites()
        .iter()
        .find(|s| s.waystone)
        .expect("a waystone in ow:0:0");
    let (x, z) = walkable_near(t, stone.x + ATTUNE_RANGE - 1.0, stone.z);
    assert!(len2(x - stone.x, z - stone.z) < ATTUNE_RANGE * ATTUNE_RANGE);

    // Not attuned in ow:1:0.
    let level = min_level(db(), 1, 0);
    let mut w = world(t);
    let a = w.join_avatar(&sheet(level), x, z).unwrap();
    w.tick();
    travel(&mut w, a, 1, 0);
    assert!(w.transfers().is_empty());
    assert_eq!(refusals(&w, a), vec![(refused::NOT_ATTUNED, 0)]);

    // Off the grid.
    travel(&mut w, a, 9, 0);
    assert_eq!(refusals(&w, a), vec![(refused::EDGE, 0)]);

    // Attuned: the jump leaves for that zone's waystone.
    let bit = zone_bit(1, 0).unwrap();
    w.set_transit(a, 1 << bit);
    travel(&mut w, a, 1, 0);
    let out = *w.transfers().first().expect("a jump");
    assert_eq!(out.target, ZoneTarget::Overworld { zx: 1, zz: 0 });
    assert_eq!(out.entry, ZoneEntry::Waystone);

    // Away from any waystone.
    let mut w = world(t);
    let (fx, fz) = walkable_near(t, x + 40.0, z);
    let near_any = t
        .sites()
        .iter()
        .any(|s| s.waystone && len2(s.x - fx, s.z - fz) < ATTUNE_RANGE * ATTUNE_RANGE);
    assert!(!near_any);
    let a = w.join_avatar(&sheet(level), fx, fz).unwrap();
    w.set_transit(a, 1 << bit);
    w.tick();
    travel(&mut w, a, 1, 0);
    assert!(w.transfers().is_empty());
    assert_eq!(refusals(&w, a), vec![(refused::NO_WAYSTONE, 0)]);
}
