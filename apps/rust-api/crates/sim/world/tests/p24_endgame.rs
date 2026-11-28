//! MMO P24 (`docs/specs/mmo.md` §14.1, §14.4) on the shipped content: entering a world tier at
//! the town statue, what a tier does to monsters, summoning a lair boss from it, and that a
//! keyed dungeon ticks without allocating. The tier's own drops are tested in `zone/systems/endgame/keys.rs`, the channels per tier in
//! `rb_mod_zones`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::LazyLock;

use rb_sim_content::common::MonsterRank;
use rb_sim_content::ids::{ClassId, MonsterId, ZoneId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::items::WorldTier;
use rb_sim_world::zone::systems::endgame::EndgameOp;
use rb_sim_world::zone::systems::zones::{ZoneTarget, entry_point, refused};
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, DungeonTheme, ZoneTerrain};
use rb_sim_world::zone::{
    ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneEntry, ZoneEventKind, ZoneWorld,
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

static HEARTHMERE: LazyLock<ZoneTerrain> =
    LazyLock::new(|| ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, 0));

/// A point of Hearthmere's town safe area, and one far outside it.
const TOWN: (f32, f32) = (10.0, -6.0);
const WILDS: (f32, f32) = (90.0, 90.0);

fn db() -> &'static ContentDb {
    &CONTENT.db
}

fn world(tier: u8) -> ZoneWorld {
    let cfg = ZoneConfig {
        spawning: false,
        world_tier: tier,
        ..ZoneConfig::overworld(11)
    };
    let mut w = ZoneWorld::new(cfg, db(), HEARTHMERE.clone()).unwrap();
    w.set_zone(ZoneId(db().zones.find("hearthmere").unwrap() as u16));
    w
}

fn join(w: &mut ZoneWorld, at: (f32, f32), level: u8, flags: &[&str]) -> u16 {
    let class = ClassId(db().classes.find("warden").unwrap() as u16);
    let mut uid = 1;
    let mut s = CharacterSheet::new_starter(db(), class, &mut Pcg32::new(5, 1), &mut uid);
    s.level = level;
    let a = w.join_avatar(&s, at.0, at.1).unwrap();
    let mut log = *w.quests(a).unwrap();
    for f in flags {
        log.flags.set(db().flags.find(f).expect(f));
    }
    w.set_quests(a, &log);
    w.tick();
    a
}

/// Runs `op` and gives the refusals of the tick, `(why, value)`.
fn run(w: &mut ZoneWorld, a: u16, op: EndgameOp) -> Vec<(u8, u32)> {
    w.apply(&[ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::Endgame(op),
    }]);
    w.tick();
    w.events()
        .iter()
        .filter(|e| e.kind == ZoneEventKind::TransferRefused && e.actor == a)
        .map(|e| (e.flags, e.value))
        .collect()
}

#[test]
fn the_statue_stands_in_town_and_opens_tiers_in_order() {
    let mut w = world(1);
    let out_there = join(&mut w, WILDS, 99, &["chapter_3"]);
    assert_eq!(
        run(&mut w, out_there, EndgameOp::Tier(2)),
        vec![(refused::NO_STATUE, 0)]
    );

    // No chapter 3: only tier I.
    let fresh = join(&mut w, TOWN, 99, &[]);
    assert_eq!(w.tier_allowed(fresh), 1);
    assert_eq!(
        run(&mut w, fresh, EndgameOp::Tier(2)),
        vec![(refused::TIER_LOCKED, 2)]
    );
    // The tier the instance already runs is nothing to do.
    assert!(run(&mut w, fresh, EndgameOp::Tier(1)).is_empty());
    assert!(w.transfers().is_empty());

    // Tier III needs level 70 besides its flags.
    let young = join(&mut w, TOWN, 69, &["chapter_3", "chapter_5"]);
    assert_eq!(w.tier_allowed(young), 2);
    assert_eq!(
        run(&mut w, young, EndgameOp::Tier(3)),
        vec![(refused::TIER_LOCKED, 3)]
    );
    // The campaign is done with the capstone's flag: the term before it is not enough.
    let before_capstone = join(&mut w, TOWN, 99, &["chapter_3", "chapter_4"]);
    assert_eq!(w.tier_allowed(before_capstone), 2);
    // A later tier's flag alone opens nothing: tiers unlock in order.
    let skipping = join(&mut w, TOWN, 99, &["chapter_5"]);
    assert_eq!(w.tier_allowed(skipping), 1);
    let master = join(&mut w, TOWN, 99, &["chapter_3", "chapter_5"]);
    assert_eq!(w.tier_allowed(master), 4);
}

#[test]
fn picking_a_tier_leaves_for_the_same_spot_on_it() {
    let mut w = world(1);
    let a = join(&mut w, TOWN, 70, &["chapter_3", "chapter_5"]);
    assert_eq!(w.tier_allowed(a), 3);
    let at = w.avatars().mv[usize::from(a)];
    assert!(run(&mut w, a, EndgameOp::Tier(3)).is_empty());
    let out = *w.transfers().first().expect("a transfer");
    assert_eq!(out.target, ZoneTarget::Tier { tier: 3 });
    assert_eq!(out.entry, ZoneEntry::At { x: at.x, z: at.z });
    let log = w.quests(a).unwrap();
    assert_eq!((log.world_tier, log.tier_unlocked), (3, 3));
}

/// `(max hp, attack, xp, level)` of a bristlehog of `level` spawned on `tier`.
fn spawned(tier: u8, level: u8) -> (f32, f32, u32, u8) {
    let mut w = world(tier);
    let hog = MonsterId(db().monsters.find("bristlehog").unwrap() as u16);
    let r = w
        .spawn_monster(hog, MonsterRank::Normal, level, WILDS.0, WILDS.1)
        .unwrap();
    let m = usize::from(r.slot);
    let ms = w.monsters();
    let info = ms.info[m];
    (ms.life[m].max_hp, info.atk, info.xp, info.level)
}

fn near(got: f32, want: f32) -> bool {
    (got / want - 1.0).abs() < 0.01
}

/// XP is rounded after every factor, so `mul` times the plain xp is within one rounding of it.
fn xp_near(got: u32, plain: u32, mul: f32) -> bool {
    (got as f32 - plain as f32 * mul).abs() <= 0.5 * mul + 0.5
}

#[test]
fn a_tier_scales_monsters_their_xp_and_their_level_floor() {
    let base = spawned(1, 20);
    let veteran = spawned(2, 20);
    assert_eq!(veteran.3, 20, "tier II keeps the zone's levels");
    assert!(near(veteran.0, base.0 * 1.2), "{veteran:?} {base:?}");
    assert!(near(veteran.1, base.1 * 1.2), "{veteran:?} {base:?}");
    assert!(xp_near(veteran.2, base.2, 1.2), "{veteran:?} {base:?}");

    // Tier III and IV raise a low band to their floor, then multiply.
    for (tier, floor, hp, atk, xp) in [(3, 75, 2.8, 2.1, 2.0), (4, 99, 4.0, 2.8, 3.0)] {
        let plain = spawned(1, floor);
        let hard = spawned(tier, 20);
        assert_eq!(hard.3, floor);
        assert!(near(hard.0, plain.0 * hp), "{hard:?} {plain:?}");
        assert!(near(hard.1, plain.1 * atk), "{hard:?} {plain:?}");
        assert!(xp_near(hard.2, plain.2, xp), "{hard:?} {plain:?}");
    }

    // The loot rules of a tier come with its number (§13.4, §14.1).
    assert!(WorldTier::III.allows_greater_affixes() && !WorldTier::II.allows_greater_affixes());
    assert!(WorldTier::II.rarity_weight_mul() > WorldTier::I.rarity_weight_mul());
    assert!(WorldTier::III.legendary_weight_mul() > WorldTier::II.legendary_weight_mul());
    assert!(WorldTier::IV.unique_weight_mul() > WorldTier::III.unique_weight_mul());
}

#[test]
fn a_lair_is_summoned_from_tier_three_with_its_materials() {
    let boss = db().bosses.find("study_of_a_flood").unwrap() as u16;
    let scrap = db().materials.find("study_scrap").unwrap();
    let give = |w: &mut ZoneWorld, a: u16, n: u32| {
        let mut s = w.avatars().sheet[usize::from(a)];
        s.inventory.materials[scrap] = n;
        w.set_sheet(a, &s);
    };
    let held = |w: &ZoneWorld, a: u16| w.avatars().sheet[usize::from(a)].inventory.materials[scrap];

    let mut low = world(1);
    let a = join(&mut low, TOWN, 80, &[]);
    give(&mut low, a, 3);
    assert_eq!(
        run(&mut low, a, EndgameOp::Summon(boss)),
        vec![(refused::TIER_LOCKED, 3)]
    );
    assert_eq!(held(&low, a), 3, "a refusal spends nothing");

    let mut w = world(3);
    let a = join(&mut w, TOWN, 80, &[]);
    give(&mut w, a, 2);
    let why = run(&mut w, a, EndgameOp::Summon(boss));
    assert_eq!(why.first().map(|r| r.0), Some(refused::NO_MATERIAL));
    assert_eq!(held(&w, a), 2);
    give(&mut w, a, 5);
    assert!(run(&mut w, a, EndgameOp::Summon(boss)).is_empty());
    assert_eq!(held(&w, a), 2);
    let out = w.transfers().first().expect("into the lair");
    assert!(matches!(out.target, ZoneTarget::Lair { boss: b, .. } if b == boss));
    assert_eq!(out.entry, ZoneEntry::Start);
}

/// The zone tick stays heap-free with every key affix running on tier IV: floor bursts open
/// and burst, elites and a boss fight, and monsters die into their patches.
#[test]
fn a_keyed_tier_four_dungeon_ticks_without_allocating() {
    let mask = (1_u16 << db().key_affixes.len()) - 1;
    let cfg = ZoneConfig {
        world_tier: 4,
        key_affixes: mask,
        ..ZoneConfig::dungeon(9)
    };
    let terrain = ZoneTerrain::generate_dungeon(9, DungeonTheme::from_u8(0));
    let start = entry_point(&terrain, ZoneEntry::Start, u16::MAX);
    let mut w = ZoneWorld::new(cfg, db(), terrain).unwrap();
    let a = join(&mut w, start, 99, &[]);
    for (i, key) in ["bristlehog", "puffcap", "inkblot"].iter().enumerate() {
        let def = MonsterId(db().monsters.find(key).unwrap() as u16);
        let rank = [MonsterRank::Elite, MonsterRank::Normal, MonsterRank::Boss][i];
        w.spawn_monster(def, rank, 99, start.0 + 2.0 + i as f32, start.1)
            .unwrap();
    }
    for _ in 0..40 {
        w.tick();
    }
    // Past the slowest burst timer (60 s at 20 Hz).
    let (mut hurt, mut warned) = (0_u32, 0_u32);
    let info = allocation_counter::measure(|| {
        for _ in 0..1400 {
            w.tick();
            hurt += w
                .events()
                .iter()
                .filter(|e| e.kind == ZoneEventKind::Damage && e.other == a)
                .count() as u32;
            warned += w
                .events()
                .iter()
                .filter(|e| e.kind == ZoneEventKind::Telegraph)
                .count() as u32;
        }
    });
    assert_eq!(info.count_total, 0, "the tick allocated: {info:?}");
    // The run did what it is meant to measure.
    assert!(hurt > 0 && warned > 0, "hurt {hurt}, telegraphs {warned}");
}
