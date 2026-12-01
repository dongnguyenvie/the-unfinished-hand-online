//! Zone transfers in the sim (MMO P12, `docs/specs/mmo.md` §7.1, §5.1): a road gate raises a
//! `TransferOut` to the next zone at the mirrored point and freezes the avatar; an arrival in a
//! gate must step out first; a level gate and a waystone jump that cannot happen turn the avatar
//! back with a `TransferRefused` reason; an attuned waystone jumps to the other zone, free from a
//! waystone and, from anywhere else, for a gold fare after a channel that moving breaks (a fight
//! breaking or refusing it is in `zones.rs`, which can deal damage).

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
use rb_sim_world::zone::systems::zones::{recall, waystone_fare};
use rb_sim_world::zone::terrain::{
    DEFAULT_WORLD_SEED, DungeonTheme, GateSide, ZONE_HALF, ZONE_SIZE, ZoneGate, ZoneTerrain,
};
use rb_sim_world::zone::{
    GoldReason, InputFrame, ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneEntry, ZoneEventKind,
    ZoneTarget, ZoneWorld,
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
}

/// Open ground of `t` far from every waystone.
fn away_from_stones(t: &ZoneTerrain) -> (f32, f32) {
    let stone = t.sites().iter().find(|s| s.waystone).expect("a waystone");
    for k in 4..20 {
        let (x, z) = walkable_near(t, stone.x + 10.0 * k as f32, stone.z);
        let near = t
            .sites()
            .iter()
            .any(|s| s.waystone && len2(s.x - x, s.z - z) < 16.0 * ATTUNE_RANGE * ATTUNE_RANGE);
        if !near {
            return (x, z);
        }
    }
    panic!("no open ground away from the waystones");
}

fn set_gold(w: &mut ZoneWorld, a: u16, gold: u32) {
    let mut goods = *w.goods(a).unwrap();
    goods.gold = gold;
    w.set_goods(a, &goods);
}

fn gold(w: &ZoneWorld, a: u16) -> u32 {
    w.goods(a).unwrap().gold
}

/// The channel steps of avatar `a` in the last tick: `(step, fare)`.
fn recalls(w: &ZoneWorld, a: u16) -> Vec<(u8, u32)> {
    w.events()
        .iter()
        .filter(|e| e.kind == ZoneEventKind::Recall && e.actor == a)
        .map(|e| (e.flags, e.value))
        .collect()
}

/// A world with one avatar away from every waystone, attuned to `(0, 0)` and `(1, 0)`.
fn afield(level: u8, purse: u32) -> (ZoneWorld, u16) {
    let t = &*OW_0_0;
    let (x, z) = away_from_stones(t);
    let mut w = world(t);
    let a = w.join_avatar(&sheet(level), x, z).unwrap();
    set_gold(&mut w, a, purse);
    w.set_transit(
        a,
        1 << zone_bit(0, 0).unwrap() | 1 << zone_bit(1, 0).unwrap(),
    );
    w.tick();
    (w, a)
}

/// The ticks of the whole channel after the one that started it.
fn cast_ticks() -> u32 {
    db().progression.waystone.cast_s * u32::from(ZoneConfig::overworld(7).tick_hz)
}

#[test]
fn the_fare_is_five_gold_a_zone_and_level() {
    assert_eq!(waystone_fare(db(), (0, 0), (1, 0), 10), 50);
    assert_eq!(waystone_fare(db(), (0, 0), (0, 0), 10), 50, "never free");
    assert_eq!(waystone_fare(db(), (-3, 0), (3, 2), 80), 5 * 6 * 80);
}

#[test]
fn a_jump_from_afield_is_paid_after_a_channel() {
    let level = min_level(db(), 1, 0);
    let fare = waystone_fare(db(), (0, 0), (1, 0), level);
    let (mut w, a) = afield(level, fare + 7);

    travel(&mut w, a, 1, 0);
    assert_eq!(recalls(&w, a), vec![(recall::STARTED, fare)]);
    assert_eq!(refusals(&w, a), vec![]);
    for _ in 1..cast_ticks() {
        w.tick();
        assert!(w.transfers().is_empty(), "still channelling");
        assert_eq!(gold(&w, a), fare + 7, "nothing paid yet");
    }
    w.tick();
    let out = *w.transfers().first().expect("the jump");
    assert_eq!(out.target, ZoneTarget::Overworld { zx: 1, zz: 0 });
    assert_eq!(out.entry, ZoneEntry::Waystone);
    assert_eq!(recalls(&w, a), vec![(recall::DONE, fare)]);
    assert_eq!(gold(&w, a), 7);
    let flows: Vec<_> = w.take_gold_flows(a).moved().collect();
    assert_eq!(flows, vec![(GoldReason::WaystoneFare, -i64::from(fare))]);
}

#[test]
fn a_jump_from_a_waystone_stays_free_and_instant() {
    let t = &*OW_0_0;
    let stone = t.sites().iter().find(|s| s.waystone).unwrap();
    let (x, z) = walkable_near(t, stone.x + ATTUNE_RANGE - 1.0, stone.z);
    let mut w = world(t);
    let a = w.join_avatar(&sheet(min_level(db(), 1, 0)), x, z).unwrap();
    set_gold(&mut w, a, 0);
    w.set_transit(a, 1 << zone_bit(1, 0).unwrap());
    w.tick();
    travel(&mut w, a, 1, 0);
    assert_eq!(w.transfers().len(), 1);
    assert_eq!(recalls(&w, a), vec![]);
    assert_eq!(gold(&w, a), 0);
}

#[test]
fn a_jump_inside_the_zone_lands_at_its_waystone() {
    let level = 10;
    let fare = waystone_fare(db(), (0, 0), (0, 0), level);
    let (mut w, a) = afield(level, fare);
    travel(&mut w, a, 0, 0);
    for _ in 0..cast_ticks() {
        w.tick();
        assert!(w.transfers().is_empty(), "the avatar stays in the zone");
    }
    assert_eq!(recalls(&w, a), vec![(recall::DONE, fare)]);
    assert_eq!(gold(&w, a), 0);
    let mv = w.avatars().mv[usize::from(a)];
    let nearest = OW_0_0
        .sites()
        .iter()
        .filter(|s| s.waystone)
        .map(|s| len2(s.x - mv.x, s.z - mv.z).sqrt())
        .fold(f32::MAX, f32::min);
    assert!(nearest < ATTUNE_RANGE + 6.0, "beside a waystone: {nearest}");
}

#[test]
fn a_jump_from_afield_needs_the_gold() {
    let level = min_level(db(), 1, 0);
    let fare = waystone_fare(db(), (0, 0), (1, 0), level);
    let (mut w, a) = afield(level, fare - 1);
    travel(&mut w, a, 1, 0);
    assert_eq!(refusals(&w, a), vec![(refused::NO_GOLD, fare)]);
    assert_eq!(recalls(&w, a), vec![]);
    for _ in 0..=cast_ticks() {
        w.tick();
        assert!(w.transfers().is_empty());
    }
    assert_eq!(gold(&w, a), fare - 1);

    // Spent during the channel: refused at its end, and nothing is taken.
    set_gold(&mut w, a, fare);
    travel(&mut w, a, 1, 0);
    set_gold(&mut w, a, 1);
    let mut seen = Vec::new();
    for _ in 0..cast_ticks() {
        w.tick();
        assert!(w.transfers().is_empty());
        seen.extend(refusals(&w, a));
    }
    assert_eq!(seen, vec![(refused::NO_GOLD, fare)]);
    assert_eq!(gold(&w, a), 1);
}

#[test]
fn moving_cancels_the_channel() {
    let level = min_level(db(), 1, 0);
    let (mut w, a) = afield(level, 10_000);
    travel(&mut w, a, 1, 0);
    for _ in 0..10 {
        w.tick();
    }
    walk_east(&mut w, a);
    w.tick();
    assert_eq!(recalls(&w, a), vec![(recall::CANCELLED, 0)]);
    // Standing still again does not resume it.
    w.apply(&[ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::Input(InputFrame::default()),
    }]);
    for _ in 0..=cast_ticks() {
        w.tick();
        assert!(w.transfers().is_empty());
        assert_eq!(recalls(&w, a), vec![]);
    }
    assert_eq!(gold(&w, a), 10_000);
}

#[test]
fn no_jump_out_of_an_instance() {
    let t = ZoneTerrain::generate_dungeon(DEFAULT_WORLD_SEED, DungeonTheme::from_u8(0));
    let mut w = ZoneWorld::new(
        ZoneConfig {
            spawning: false,
            ..ZoneConfig::dungeon(7)
        },
        db(),
        t,
    )
    .unwrap();
    let (x, z) = entry_point(w.terrain(), ZoneEntry::Start, u16::MAX);
    let a = w.join_avatar(&sheet(20), x, z).unwrap();
    set_gold(&mut w, a, 10_000);
    w.set_transit(a, 1 << zone_bit(0, 0).unwrap());
    travel(&mut w, a, 0, 0);
    assert_eq!(refusals(&w, a), vec![(refused::INSTANCE, 0)]);
    assert_eq!(recalls(&w, a), vec![]);
}
