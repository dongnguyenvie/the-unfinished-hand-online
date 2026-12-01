//! Mounts (issue 211, `docs/specs/mmo.md` §13.3): the worn mount's speed bonus applies only out of
//! combat and outside instances; a cast, an attack or a hit dismounts at once; the mount comes back
//! by itself after five seconds; it never adds damage; the Hearthmere smith sells a bound common one;
//! every boss has a mount of its own, a look and no more speed.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::LazyLock;

use rb_sim_content::common::{MonsterRank, Rarity};
use rb_sim_content::ids::{ClassId, ItemBaseId, MonsterId, ZoneId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::inventory::EquipSlot;
use rb_sim_world::rpg::items::{ItemInstance, item_effects, mount_bonus, mount_item};
use rb_sim_world::zone::systems::progression::OUT_OF_COMBAT_S;
use rb_sim_world::zone::systems::vendors::{self, OpResult, Vendor, VendorOp};
use rb_sim_world::zone::systems::zones::entry_point;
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

fn db() -> &'static ContentDb {
    &CONTENT.db
}

/// The 256 × 256 rect around Hearthmere.
static RECT: LazyLock<ZoneTerrain> = LazyLock::new(|| {
    ZoneTerrain::generate_overworld_rect(DEFAULT_WORLD_SEED, 0, 0, -128, -128, 256, 256)
});

static CRYPT: LazyLock<ZoneTerrain> =
    LazyLock::new(|| ZoneTerrain::generate_dungeon(77, DungeonTheme::from_u8(0)));

const SMITH: u8 = 2;
const HZ: u64 = 20;

fn zone() -> ZoneWorld {
    let cfg = ZoneConfig {
        spawning: false,
        ..ZoneConfig::overworld(7)
    };
    ZoneWorld::new(cfg, db(), RECT.clone()).unwrap()
}

fn sheet(level: u8) -> CharacterSheet {
    let cid = ClassId(db().classes.find("warden").unwrap() as u16);
    let mut rng = Pcg32::new(3, 1);
    let mut uid = 1;
    let mut s = CharacterSheet::new_starter(db(), cid, &mut rng, &mut uid);
    s.level = level;
    s
}

fn base(key: &str) -> ItemBaseId {
    ItemBaseId(db().item_bases.find(key).unwrap() as u16)
}

fn steed(rarity: Rarity) -> ItemInstance {
    mount_item(900, base("paper_steed"), rarity, 30)
}

fn mounted(level: u8, rarity: Rarity) -> CharacterSheet {
    let mut s = sheet(level);
    s.inventory
        .equipment
        .set(EquipSlot::Mount, Some(steed(rarity)));
    s
}

fn speed(w: &ZoneWorld, a: u16) -> f32 {
    w.avatars().mv[a as usize].speed
}

/// Open ground far from the town's safe area.
fn wild(w: &ZoneWorld) -> (f32, f32) {
    let t = w.terrain();
    for r in 40..60 {
        for k in 0..64 {
            let (s, c) = rb_sim_math::sin_cos(k as f32 / 64.0 * std::f32::consts::TAU);
            let (x, z) = (c * r as f32 * 2.0, s * r as f32 * 2.0);
            let clear = t.sites().iter().all(|st| {
                st.safe <= 0.0
                    || (st.x - x) * (st.x - x) + (st.z - z) * (st.z - z)
                        > (st.safe + 8.0) * (st.safe + 8.0)
            });
            if clear
                && (-4..=4).all(|i| {
                    (-4..=4).all(|j| t.is_walkable(x + i as f32 * 2.0, z + j as f32 * 2.0))
                })
            {
                return (x, z);
            }
        }
    }
    panic!("no wild ground")
}

/// The move speed of `sheet` joined in the wild after a couple of ticks, and whether it rides.
fn wild_speed(sheet: &CharacterSheet) -> (f32, bool) {
    let mut w = zone();
    let (x, z) = wild(&w);
    let a = w.join_avatar(sheet, x, z).unwrap();
    w.tick();
    w.tick();
    (speed(&w, a), w.riding(a))
}

#[test]
fn the_bonus_follows_the_rarity_table() {
    let want = [
        (Rarity::Common, 0.20),
        (Rarity::Magic, 0.25),
        (Rarity::Rare, 0.30),
        (Rarity::Legendary, 0.35),
        (Rarity::Unique, 0.40),
    ];
    for (rarity, bonus) in want {
        assert!((mount_bonus(db(), &steed(rarity)) - bonus).abs() < 1e-6);
    }
}

#[test]
fn a_worn_mount_speeds_up_an_avatar_out_of_combat() {
    let (foot, rides) = wild_speed(&sheet(30));
    assert!(!rides, "no mount, no ride");
    let (rare, rides) = wild_speed(&mounted(30, Rarity::Rare));
    assert!(rides, "a fresh join out of combat rides");
    assert!(
        (rare - foot * 1.30).abs() < 1e-4,
        "rare is +30 %: {rare} vs {foot}"
    );
}

#[test]
fn a_mount_never_adds_damage() {
    let mount = steed(Rarity::Unique);
    assert!(item_effects(db(), &mount).as_slice().is_empty());
    assert!(mount.affixes().is_empty());
    let mut w = zone();
    let (x, z) = wild(&w);
    let a = w.join_avatar(&sheet(30), x, z).unwrap();
    let b = w
        .join_avatar(&mounted(30, Rarity::Unique), x + 2.0, z)
        .unwrap();
    w.tick();
    assert!(w.riding(b) && !w.riding(a));
    assert_eq!(
        w.avatars().build[a as usize].derived,
        w.avatars().build[b as usize].derived,
        "the mount changes no derived stat (the speed is the movement's)"
    );
}

#[test]
fn a_hit_dismounts_at_once() {
    let mut w = zone();
    let (x, z) = wild(&w);
    let a = w.join_avatar(&mounted(30, Rarity::Common), x, z).unwrap();
    w.tick();
    assert!(w.riding(a));
    let ridden = speed(&w, a);
    // A bristlehog does not wait to be hit.
    let def = MonsterId(db().monsters.find("bristlehog").unwrap() as u16);
    w.spawn_monster(def, MonsterRank::Normal, 30, x + 1.2, z)
        .unwrap();
    let hit = (0..HZ * 30).any(|_| {
        w.tick();
        w.events()
            .iter()
            .any(|e| e.kind == ZoneEventKind::Damage && e.other == a)
    });
    assert!(hit, "the monster never hit");
    assert!(!w.riding(a), "the hit dismounts on its tick");
    w.tick();
    assert!(!w.riding(a));
    assert!(speed(&w, a) < ridden / 1.1, "back on foot");
}

#[test]
fn an_attack_dismounts_and_the_mount_returns_after_five_seconds() {
    let mut w = zone();
    let (x, z) = wild(&w);
    let a = w.join_avatar(&mounted(30, Rarity::Common), x, z).unwrap();
    w.tick();
    assert!(w.riding(a));
    let ridden = speed(&w, a);
    // A sproutling waits to be hit: the avatar attacks first.
    let def = MonsterId(db().monsters.find("sproutling").unwrap() as u16);
    let m = w
        .spawn_monster(def, MonsterRank::Normal, 1, x + 1.2, z)
        .unwrap();
    w.apply(&[ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::Target {
            target: Some(m),
            pursue: true,
        },
    }]);
    let mut dismounted = false;
    let mut killed = None;
    for _ in 0..HZ * 60 {
        w.tick();
        dismounted |= !w.riding(a);
        if w.events().iter().any(|e| e.kind == ZoneEventKind::Kill) {
            killed = Some(w.tick_count());
            break;
        }
    }
    let killed = killed.expect("the sproutling died");
    assert!(dismounted, "the attack dismounted");
    assert!(!w.riding(a), "still off right after the fight");
    let window = OUT_OF_COMBAT_S * HZ;
    let mut back = None;
    while w.tick_count() < killed + window + 4 {
        w.tick();
        if w.riding(a) {
            back = Some(w.tick_count());
            break;
        }
    }
    let back = back.expect("the mount came back");
    assert!(
        back > killed + window - 2 * HZ && back <= killed + window + 2,
        "the mount returns five seconds after the last blow ({back} vs {killed})"
    );
    w.tick();
    assert!((speed(&w, a) - ridden).abs() < 1e-4, "full speed again");
}

#[test]
fn no_one_rides_in_a_dungeon() {
    let mut d = ZoneWorld::new(ZoneConfig::dungeon(9), db(), CRYPT.clone()).unwrap();
    let (ex, ez) = entry_point(d.terrain(), ZoneEntry::Start, 0);
    let a = d.join_avatar(&sheet(30), ex, ez).unwrap();
    let b = d.join_avatar(&mounted(30, Rarity::Unique), ex, ez).unwrap();
    d.tick();
    d.tick();
    assert!(!d.riding(b), "an instance dismounts");
    assert_eq!(speed(&d, a), speed(&d, b), "and gives no bonus");
}

#[test]
fn the_hearthmere_smith_sells_a_bound_common_mount() {
    let mut w = zone();
    let hearthmere = ZoneId(db().zones.find("hearthmere").unwrap() as u16);
    w.set_zone(hearthmere);
    let smith = w
        .npcs()
        .list
        .iter()
        .position(|n| n.role == SMITH)
        .expect("a smith") as u16;
    let (x, z) = (
        w.npcs().list[smith as usize].x,
        w.npcs().list[smith as usize].z,
    );
    let a = w.join_avatar(&sheet(10), x + 0.5, z).unwrap();
    w.tick();
    let size = vendors::stock_size(db(), Vendor::Smith);
    // Two mounts after the rolled stock: the paper steed, then the ink stag.
    assert_eq!(vendors::shop_size(&w, Vendor::Smith), size + 2);
    let mount = vendors::stock_item(&w, a as usize, smith, Vendor::Smith, size).unwrap();
    assert_eq!(mount.base, base("paper_steed"));
    assert_eq!(mount.rarity, Rarity::Common);
    assert_eq!(vendors::stock_price(&w, &mount), 2000);
    let stag = vendors::stock_item(&w, a as usize, smith, Vendor::Smith, size + 1).unwrap();
    assert_eq!(stag.base, base("ink_stag"));
    assert_eq!(vendors::stock_price(&w, &stag), 8000);
    assert!(vendors::stock_item(&w, a as usize, smith, Vendor::Smith, size + 2).is_none());

    let mut g = *w.goods(a).unwrap();
    g.gold = 4000;
    w.set_goods(a, &g);
    for left in [2000, 0] {
        w.apply(&[ZoneCommand {
            avatar: a,
            kind: ZoneCommandKind::Vendor {
                npc: smith,
                op: VendorOp::Buy { item: size },
            },
        }]);
        w.tick();
        let out = w.outcomes().last().copied().unwrap();
        assert_eq!((out.result, out.value), (OpResult::Ok, 2000));
        assert_eq!(w.goods(a).unwrap().gold, left, "it never sells out");
    }
    let bought: Vec<_> = w.avatars().sheet[a as usize]
        .inventory
        .bag
        .iter()
        .flatten()
        .filter(|i| i.base == base("paper_steed"))
        .collect();
    assert_eq!(bought.len(), 2);
    assert!(bought.iter().all(|i| i.bound), "vendor mounts are bound");

    // Below level 10 the smith refuses.
    let b = w.join_avatar(&sheet(9), x + 0.5, z + 0.5).unwrap();
    w.tick();
    let mut g = *w.goods(b).unwrap();
    g.gold = 4000;
    w.set_goods(b, &g);
    w.apply(&[ZoneCommand {
        avatar: b,
        kind: ZoneCommandKind::Vendor {
            npc: smith,
            op: VendorOp::Buy { item: size },
        },
    }]);
    w.tick();
    assert_eq!(
        w.outcomes().last().copied().unwrap().result,
        OpResult::CannotEquip
    );
    assert_eq!(w.goods(b).unwrap().gold, 4000);
}

#[test]
fn every_boss_has_its_own_special_mount_that_is_no_faster() {
    let db = db();
    let mut seen = std::collections::BTreeSet::new();
    for b in db.bosses.rows() {
        let mount = b.mount.expect("every boss names its own mount");
        assert!(seen.insert(mount), "{}: a mount of its own", b.key);
        let def = db.item_bases.get(mount.index()).unwrap();
        assert!(def.special, "{}: kept out of drops and stock", b.key);
        assert!(def.trim.is_some(), "{}: in the boss's colours", b.key);
        // Its speed is the rarity's, as any other mount's.
        let own = mount_item(1, mount, Rarity::Rare, 60);
        let other = mount_item(2, base("paper_steed"), Rarity::Rare, 60);
        assert!((mount_bonus(db, &own) - mount_bonus(db, &other)).abs() < 1e-6);
    }
    let own = db.item_rules.mount.own_chance;
    assert!(own > 0.0 && own <= 0.02, "a rare look, 1–2 %");
}
