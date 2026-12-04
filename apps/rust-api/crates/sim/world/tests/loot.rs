//! Loot, vendors, durability, discovery and stakes (MMO P7, `docs/specs/mmo.md` §8.3 steps 7
//! and 9, §13.4, §13.5): personal drops and pickups, bag operations, every vendor operation,
//! durability loss and repair, caches, stones, beacons, waystones, the night clock and the
//! satchel, determinism, and zero allocation per tick.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::LazyLock;

use allocation_counter::measure;
use rb_sim_content::common::MonsterRank;
use rb_sim_content::common::{BaseSlot, Element, Rarity};
use rb_sim_content::ids::{BoonId, ClassId, MaterialId, MonsterId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_math::{len2, sqrt};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::inventory::{EquipSlot, material_count};
use rb_sim_world::rpg::items::{DropRank, ItemInstance, MAX_DURABILITY, sell_value};
use rb_sim_world::zone::systems::discover::found;
use rb_sim_world::zone::systems::hazards;
use rb_sim_world::zone::systems::loot::{self, DropPayload};
use rb_sim_world::zone::systems::stakes;
use rb_sim_world::zone::systems::vendors::{self, InvOp, OpResult, VendorOp, gamble_price};
use rb_sim_world::zone::terrain::finds::FindKind;
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use rb_sim_world::zone::{
    InputFrame, MonsterRef, NONE, ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneEventKind,
    ZoneWorld,
};

/// The materials the forge spends beyond scrap, thread and inkstone: "sell materials" keeps them.
const FORGE_MATERIALS: [&str; 5] = ["soot", "oak_gall", "lampblack", "fixative", "burin_point"];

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

/// The 256 × 256 rect around Hearthmere (as `tests/zone.rs` uses).
static RECT: LazyLock<ZoneTerrain> = LazyLock::new(|| {
    ZoneTerrain::generate_overworld_rect(DEFAULT_WORLD_SEED, 0, 0, -128, -128, 256, 256)
});

/// A whole zone, with its towns and finds.
static ZONE: LazyLock<ZoneTerrain> =
    LazyLock::new(|| ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, 0));

fn monster(key: &str) -> MonsterId {
    MonsterId(db().monsters.find(key).unwrap() as u16)
}

fn sheet(class: &str, seed: u64) -> CharacterSheet {
    let cid = ClassId(db().classes.find(class).unwrap() as u16);
    let mut rng = Pcg32::new(seed, 1);
    let mut uid = 1;
    CharacterSheet::new_starter(db(), cid, &mut rng, &mut uid)
}

/// A walkable point with walkable ground in a 12-unit box, outside every safe area and at
/// least `min_r` from the origin.
fn wild_ground(t: &ZoneTerrain, min_r: f32) -> (f32, f32) {
    for r in (min_r as usize / 2)..200 {
        for k in 0..(8 * r.max(1)) {
            let ang = k as f32 / (8 * r.max(1)) as f32 * std::f32::consts::TAU;
            let (s, c) = rb_sim_math::sin_cos(ang);
            let (x, z) = (c * r as f32 * 2.0, s * r as f32 * 2.0);
            let clear = t.sites().iter().all(|st| {
                st.safe <= 0.0 || len2(st.x - x, st.z - z) > (st.safe + 8.0) * (st.safe + 8.0)
            });
            let ok = clear
                && (-6..=6).all(|i| {
                    (-6..=6).all(|j| t.is_walkable(x + i as f32 * 2.0, z + j as f32 * 2.0))
                });
            if ok {
                return (x, z);
            }
        }
    }
    panic!("no open wild ground in the test terrain")
}

/// A zone without the ambient spawner: only the monsters a test spawns exist.
fn quiet_zone(seed: u64, overworld: bool) -> (ZoneWorld, (f32, f32)) {
    let (x, z) = wild_ground(&RECT, 60.0);
    let base = if overworld {
        ZoneConfig::overworld(seed)
    } else {
        ZoneConfig::dungeon(seed)
    };
    let w = ZoneWorld::new(
        ZoneConfig {
            spawning: false,
            ..base
        },
        db(),
        RECT.clone(),
    )
    .unwrap();
    (w, (x, z))
}

/// A whole zone without the ambient spawner, for the town NPCs and the finds.
fn town_zone(seed: u64) -> ZoneWorld {
    ZoneWorld::new(
        ZoneConfig {
            spawning: false,
            ..ZoneConfig::overworld(seed)
        },
        db(),
        ZONE.clone(),
    )
    .unwrap()
}

/// Site NPC roles (`SiteNpcRole`).
const ALCHEMIST: u8 = 0;
const SMITH: u8 = 2;
const TINKER: u8 = 4;

fn npc(w: &ZoneWorld, role: u8) -> (usize, u16) {
    let i = w
        .npcs()
        .list
        .iter()
        .position(|n| n.role == role)
        .unwrap_or_else(|| panic!("no site npc with role {role}"));
    (i, i as u16)
}

/// Joins an avatar next to the site NPC with `role`.
fn join_at_npc(w: &mut ZoneWorld, class: &str, role: u8) -> (u16, u16) {
    let (n, _) = npc(w, role);
    let (x, z) = (w.npcs().list[n].x + 0.5, w.npcs().list[n].z);
    let a = w.join_avatar(&sheet(class, 1), x, z).unwrap();
    (a, n as u16)
}

fn vendor(w: &mut ZoneWorld, t: &mut Tally, a: u16, npc: u16, op: VendorOp) -> (OpResult, u32) {
    w.apply(&[ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::Vendor { npc, op },
    }]);
    step(w, t);
    let out = w.outcomes().last().copied().expect("one outcome per op");
    assert_eq!((out.avatar, out.op), (a, op.code()));
    (out.result, out.value)
}

fn inventory(w: &mut ZoneWorld, a: u16, op: InvOp) -> OpResult {
    w.apply(&[ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::Inventory(op),
    }]);
    w.tick();
    let out = w.outcomes().last().copied().expect("one outcome per op");
    assert_eq!((out.avatar, out.op), (a, op.code()));
    out.result
}

fn set_gold(w: &mut ZoneWorld, a: u16, gold: u32) {
    let mut g = *w.goods(a).unwrap();
    g.gold = gold;
    w.set_goods(a, &g);
}

fn edit_sheet(w: &mut ZoneWorld, a: u16, f: impl FnOnce(&mut CharacterSheet)) {
    let mut s = w.avatars().sheet[a as usize];
    f(&mut s);
    w.set_sheet(a, &s);
}

/// A plain common item of the class's first starter base, in bag slot 0.
fn put_starter_base_item(w: &mut ZoneWorld, a: u16) -> ItemInstance {
    let base = db()
        .classes
        .get(w.avatars().sheet[a as usize].class_id.index())
        .unwrap()
        .gear[0];
    let item = ItemInstance::new(7_777, base, Rarity::Common, 1);
    edit_sheet(w, a, |s| s.inventory.bag[0] = Some(item));
    item
}

fn bag_items(w: &ZoneWorld, a: u16) -> usize {
    w.avatars().sheet[a as usize]
        .inventory
        .bag
        .iter()
        .flatten()
        .count()
}

fn worn(w: &ZoneWorld, a: u16) -> Vec<(EquipSlot, ItemInstance)> {
    w.avatars().sheet[a as usize]
        .inventory
        .equipment
        .iter()
        .map(|(s, it)| (s, *it))
        .collect()
}

fn durability(w: &ZoneWorld, a: u16, slot: EquipSlot) -> u8 {
    w.avatars().sheet[a as usize]
        .inventory
        .equipment
        .get(slot)
        .unwrap()
        .durability
}

fn material(key: &str) -> MaterialId {
    MaterialId(db().materials.find(key).unwrap() as u16)
}

#[derive(Default, Debug)]
struct Tally {
    dropped: usize,
    pickup: usize,
    bag_full: usize,
    op_result: usize,
    found_site: usize,
    found_land: usize,
    found_cache: usize,
    found_stones: usize,
    found_beacon: usize,
    boon: usize,
    attuned: usize,
    monster_died: usize,
    avatar_died: usize,
    fallen: u32,
    recovered: u32,
    respawned: usize,
    nightfall: usize,
    daybreak: usize,
}

/// One tick, its events counted.
fn step(w: &mut ZoneWorld, t: &mut Tally) {
    w.tick();
    for e in w.events() {
        match e.kind {
            ZoneEventKind::LootDropped => t.dropped += 1,
            ZoneEventKind::Pickup => t.pickup += 1,
            ZoneEventKind::BagFull => t.bag_full += 1,
            ZoneEventKind::OpResult => t.op_result += 1,
            ZoneEventKind::Found => match e.value {
                found::SITE => t.found_site += 1,
                found::LAND => t.found_land += 1,
                found::CACHE => t.found_cache += 1,
                found::STONES => t.found_stones += 1,
                found::BEACON => t.found_beacon += 1,
                _ => {}
            },
            ZoneEventKind::Boon => t.boon += 1,
            ZoneEventKind::Attuned => t.attuned += 1,
            ZoneEventKind::MonsterDied => t.monster_died += 1,
            ZoneEventKind::AvatarDied => t.avatar_died += 1,
            ZoneEventKind::Fallen => t.fallen += e.value,
            ZoneEventKind::Recovered => t.recovered += e.value,
            ZoneEventKind::AvatarRespawned => t.respawned += 1,
            ZoneEventKind::Nightfall => t.nightfall += 1,
            ZoneEventKind::Daybreak => t.daybreak += 1,
            _ => {}
        }
    }
}

fn steps(w: &mut ZoneWorld, t: &mut Tally, n: usize) {
    for _ in 0..n {
        step(w, t);
    }
}

fn attack(w: &mut ZoneWorld, a: u16, m: MonsterRef) {
    w.apply(&[ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::Target {
            target: Some(m),
            pursue: true,
        },
    }]);
}

fn pick_up(w: &mut ZoneWorld, a: u16, t: &mut Tally, id: u32) {
    w.apply(&[ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::PickUp { drop: id },
    }]);
    step(w, t);
}

/// Walks avatar `a` next to `(x, z)` with the stick.
fn walk_to(w: &mut ZoneWorld, t: &mut Tally, a: u16, x: f32, z: f32) {
    for _ in 0..200 {
        let p = w.avatars().mv[a as usize];
        let (dx, dz) = (x - p.x, z - p.z);
        let d = sqrt(len2(dx, dz));
        if d < 0.9 {
            break;
        }
        w.apply(&[ZoneCommand {
            avatar: a,
            kind: ZoneCommandKind::Input(InputFrame {
                move_x: dx / d,
                move_z: dz / d,
                flags: 0,
            }),
        }]);
        step(w, t);
    }
    w.apply(&[ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::Stop,
    }]);
}

/// Kills avatar `a` with a ground hazard and waits until it is back on its feet.
fn kill_and_return(w: &mut ZoneWorld, t: &mut Tally, a: u16) {
    let respawns = t.respawned;
    let p = w.avatars().mv[a as usize];
    assert!(hazards::ground(
        w,
        p.x,
        p.z,
        3.0,
        0.3,
        1_000_000.0,
        0.1,
        Element::Physical,
        1
    ));
    for _ in 0..20 * 8 {
        step(w, t);
        if t.respawned > respawns && w.avatars().life[a as usize].invuln <= 0.0 {
            return;
        }
    }
    panic!("the avatar did not die and respawn: {t:?}");
}

// ---------------------------------------------------------------------------------------------
// Loot

/// An elite dies: its killer rolls personal loot. Gold flies over by itself; items wait for a
/// `PickUp` next to them.
#[test]
fn a_kill_scatters_loot_that_the_avatar_picks_up() {
    let (mut w, (x, z)) = quiet_zone(11, false);
    let a = w.join_avatar(&sheet("warden", 1), x, z).unwrap();
    let start_gold = w.goods(a).unwrap().gold;
    let m = w
        .spawn_monster(monster("sproutling"), MonsterRank::Elite, 1, x + 2.0, z)
        .unwrap();
    let mut t = Tally::default();
    for _ in 0..20 * 90 {
        attack(&mut w, a, m);
        step(&mut w, &mut t);
        if t.monster_died > 0 {
            break;
        }
    }
    assert_eq!(t.monster_died, 1, "the elite dies");
    assert_eq!(t.dropped, w.drops().len(), "each drop is announced");
    assert!(
        w.drops().iter().all(|d| {
            let public = d.payload.is_item();
            d.by == a && d.owner == if public { NONE } else { a }
        }),
        "items are anybody's, the rest is the killer's (M9)"
    );
    let items: Vec<(u32, f32, f32)> = w
        .drops()
        .iter()
        .filter(|d| d.payload.is_item())
        .map(|d| (d.id, d.x, d.z))
        .collect();
    assert!(!items.is_empty(), "an elite drops an item");
    let killed_at = w
        .events()
        .iter()
        .find(|e| e.kind == ZoneEventKind::MonsterDied)
        .unwrap();
    assert!(
        items
            .iter()
            .all(|(_, ix, iz)| len2(ix - killed_at.x, iz - killed_at.z) <= 2.2 * 2.2),
        "the drops lie around the kill"
    );

    // Gold and materials fly over on their own.
    assert!(
        w.drops()
            .iter()
            .any(|d| matches!(d.payload, DropPayload::Gold(_))),
        "a kill drops gold"
    );
    let others = w.drops().len() - items.len();
    steps(&mut w, &mut t, 20);
    assert!(
        w.goods(a).unwrap().gold > start_gold,
        "the gold drop is taken by the magnet"
    );
    assert!(
        t.pickup >= 1 && t.pickup <= others,
        "gold and tonics fly over, items do not"
    );
    assert_eq!(
        w.drops().iter().filter(|d| d.payload.is_item()).count(),
        items.len(),
        "no item was taken without a request"
    );

    // An item needs a request, and only in reach.
    let (id, ix, iz) = items[0];
    pick_up(&mut w, a, &mut t, id);
    let far = w.drops().iter().any(|d| d.id == id);
    if far {
        walk_to(&mut w, &mut t, a, ix, iz);
        pick_up(&mut w, a, &mut t, id);
    }
    assert!(w.drops().iter().all(|d| d.id != id), "the item is taken");
    assert!(
        w.avatars().sheet[a as usize]
            .inventory
            .bag
            .iter()
            .flatten()
            .any(|it| it.uid != 7_777),
        "the item is in the bag"
    );
}

/// Gold is drawn from `MAGNET` (4 m, #218). A public pile goes to the nearest avatar in range
/// (3 m beats 3.8 m), and only after the 0.45 s spill. An owner 3.5 m away gets its own gold;
/// its gold 4.5 m away waits.
#[test]
fn gold_is_drawn_from_four_metres_and_the_nearest_avatar_takes_it() {
    let (mut w, (x, z)) = quiet_zone(41, false);
    let near = w.join_avatar(&sheet("warden", 1), x + 3.0, z).unwrap();
    let far = w.join_avatar(&sheet("warden", 1), x - 3.8, z).unwrap();
    let (g_near, g_far) = (w.goods(near).unwrap().gold, w.goods(far).unwrap().gold);
    let pile = loot::spawn(&mut w, DropPayload::Gold(50), NONE, x, z, x, z, false).unwrap();
    let mut t = Tally::default();
    steps(&mut w, &mut t, 5);
    assert!(
        w.drops().iter().any(|d| d.id == pile),
        "the pile spills for 0.45 s before anyone draws it"
    );
    steps(&mut w, &mut t, 30);
    assert!(w.drops().iter().all(|d| d.id != pile), "the pile is taken");
    assert_eq!(
        w.goods(near).unwrap().gold,
        g_near + 50,
        "the nearer one takes it"
    );
    assert_eq!(
        w.goods(far).unwrap().gold,
        g_far,
        "the one at 3.8 m does not"
    );

    // An owner's gold: 3.5 m is in reach now, 4.5 m is still out of it.
    let owner = w.join_avatar(&sheet("warden", 1), x, z).unwrap();
    let start = w.goods(owner).unwrap().gold;
    let out = loot::spawn(
        &mut w,
        DropPayload::Gold(20),
        owner,
        x + 4.5,
        z,
        x + 4.5,
        z,
        false,
    )
    .unwrap();
    let mine = loot::spawn(
        &mut w,
        DropPayload::Gold(30),
        owner,
        x + 3.5,
        z,
        x + 3.5,
        z,
        false,
    )
    .unwrap();
    steps(&mut w, &mut t, 30);
    assert!(
        w.drops().iter().all(|d| d.id != mine),
        "the owner's gold at 3.5 m is taken"
    );
    assert_eq!(
        w.goods(owner).unwrap().gold,
        start + 30,
        "and it is the owner's own"
    );
    assert!(
        w.drops().iter().any(|d| d.id == out),
        "4.5 m is out of the magnet"
    );
}

/// A party shares the kill: each member near it rolls on its own drops.
#[test]
fn party_members_each_roll_their_own_drops() {
    let (mut w, (x, z)) = quiet_zone(12, false);
    let a = w.join_avatar(&sheet("warden", 1), x, z).unwrap();
    let b = w.join_avatar(&sheet("strider", 2), x + 1.0, z).unwrap();
    w.set_party(a, 3);
    w.set_party(b, 3);
    let m = w
        .spawn_monster(monster("sproutling"), MonsterRank::Boss, 1, x + 2.0, z)
        .unwrap();
    let mut t = Tally::default();
    for _ in 0..20 * 90 {
        attack(&mut w, a, m);
        step(&mut w, &mut t);
        if t.monster_died > 0 {
            break;
        }
    }
    assert_eq!(t.monster_died, 1);
    let mine = |s: u16| w.drops().iter().filter(|d| d.by == s).count();
    assert!(
        mine(a) >= 3 && mine(b) >= 3,
        "a boss drops 3–4 items per member"
    );
}

/// Chest loot needs room in the bag: a full bag warns once per item and keeps the drop.
#[test]
fn chest_loot_needs_room_in_the_bag() {
    let (mut w, (x, z)) = quiet_zone(13, false);
    let a = w.join_avatar(&sheet("warden", 1), x, z).unwrap();
    let base = put_starter_base_item(&mut w, a).base;
    edit_sheet(&mut w, a, |s| {
        for slot in s.inventory.bag.iter_mut() {
            *slot = Some(ItemInstance::new(9, base, Rarity::Common, 1));
        }
    });
    let mut t = Tally::default();
    let n = loot::chest(&mut w, a, x, z, 5, DropRank::Chest);
    assert!(n >= 2, "a chest drops 2–3 items");
    steps(&mut w, &mut t, 10);
    let items: Vec<u32> = w
        .drops()
        .iter()
        .filter(|d| d.payload.is_item())
        .map(|d| d.id)
        .collect();
    assert!(
        items.len() >= 2 && items.len() >= n - 2,
        "gold, 2–3 items, maybe a tonic"
    );
    for id in &items {
        pick_up(&mut w, a, &mut t, *id);
    }
    assert_eq!(bag_items(&w, a), 33, "the bag stays full");
    assert_eq!(
        w.drops().iter().filter(|d| d.payload.is_item()).count(),
        items.len(),
        "the items stay on the ground"
    );
    assert_eq!(t.bag_full, items.len(), "one warning per item");
    for id in &items {
        pick_up(&mut w, a, &mut t, *id);
    }
    assert_eq!(t.bag_full, items.len(), "a drop warns once");

    // A public drop goes to whoever is close enough.
    assert!(
        loot::spawn(
            &mut w,
            DropPayload::Gold(5),
            NONE,
            x + 0.5,
            z,
            x + 0.5,
            z,
            false
        )
        .is_some()
    );
    steps(&mut w, &mut t, 20);
    assert!(
        w.drops()
            .iter()
            .all(|d| !matches!(d.payload, DropPayload::Gold(_))),
        "the public gold is taken"
    );
}

/// Drops expire: gold after 120 s, an item by its rarity (`tests/drop_life.rs`); a kept drop (a
/// satchel) never.
#[test]
fn drops_despawn_unless_kept() {
    let (mut w, (x, z)) = quiet_zone(14, false);
    let a = w.join_avatar(&sheet("warden", 1), x + 60.0, z).unwrap();
    let base = db()
        .classes
        .get(w.avatars().sheet[a as usize].class_id.index())
        .unwrap()
        .gear[0];
    let keep = loot::spawn(
        &mut w,
        DropPayload::Item(ItemInstance::new(1, base, Rarity::Common, 1)),
        a,
        x,
        z,
        x,
        z,
        true,
    );
    let gold = loot::spawn(&mut w, DropPayload::Gold(1), a, x, z, x, z, false);
    assert!(keep.is_some() && gold.is_some());
    let mut t = Tally::default();
    steps(&mut w, &mut t, 130 * 20);
    assert_eq!(w.drops().len(), 1, "the gold is gone, the kept item stays");
    steps(&mut w, &mut t, 500 * 20);
    assert_eq!(w.drops().len(), 1, "a kept drop never despawns");
}

// ---------------------------------------------------------------------------------------------
// Inventory and vendors

#[test]
fn inventory_operations_move_items_and_a_discard_becomes_a_drop() {
    let (mut w, (x, z)) = quiet_zone(21, false);
    let a = w.join_avatar(&sheet("warden", 1), x, z).unwrap();
    let item = put_starter_base_item(&mut w, a);
    assert_eq!(
        inventory(&mut w, a, InvOp::Equip { bag: 0, slot: None }),
        OpResult::Ok
    );
    let slot = worn(&w, a)
        .into_iter()
        .find(|(_, it)| it.uid == item.uid)
        .map(|(s, _)| s)
        .expect("the item is worn");
    assert_eq!(
        inventory(&mut w, a, InvOp::Unequip { slot, to: None }),
        OpResult::Ok
    );
    assert!(worn(&w, a).iter().all(|(_, it)| it.uid != item.uid));
    assert_eq!(
        inventory(&mut w, a, InvOp::Move { from: 0, to: 5 }),
        OpResult::Ok
    );
    assert_eq!(inventory(&mut w, a, InvOp::Sort), OpResult::Ok);
    assert_eq!(
        inventory(
            &mut w,
            a,
            InvOp::Equip {
                bag: 33,
                slot: None
            }
        ),
        OpResult::NothingThere
    );
    assert_eq!(
        inventory(
            &mut w,
            a,
            InvOp::Unequip {
                slot: EquipSlot::Ring1,
                to: None
            }
        ),
        OpResult::NothingWorn
    );
    assert_eq!(
        inventory(&mut w, a, InvOp::Discard { bag: 33 }),
        OpResult::NothingThere
    );
    // Find where the sort put the item, then discard it.
    let idx = w.avatars().sheet[a as usize]
        .inventory
        .bag
        .iter()
        .position(|it| it.is_some_and(|i| i.uid == item.uid))
        .unwrap() as u16;
    assert_eq!(
        inventory(&mut w, a, InvOp::Discard { bag: idx }),
        OpResult::Ok
    );
    let d = &w.drops()[0];
    assert_eq!((d.owner, d.by, d.keep), (NONE, a, false));
    assert!(
        w.events()
            .iter()
            .any(|e| e.kind == ZoneEventKind::LootDropped),
        "the drop of an operation is announced by its tick"
    );
    assert!(matches!(d.payload, DropPayload::Item(it) if it.uid == item.uid));
    assert!(
        w.avatars().sheet[a as usize]
            .inventory
            .bag
            .iter()
            .flatten()
            .all(|it| it.uid != item.uid)
    );
}

/// Sell, buy back, sell junk and materials, salvage; a bound item never sells.
#[test]
fn selling_and_buying_back_at_a_vendor() {
    let mut w = town_zone(22);
    let (a, smith) = join_at_npc(&mut w, "warden", SMITH);
    let mut t = Tally::default();
    let item = put_starter_base_item(&mut w, a);
    let value = sell_value(db(), &item);
    let before = w.goods(a).unwrap().gold;
    assert_eq!(
        vendor(&mut w, &mut t, a, smith, VendorOp::Sell { bag: 0 }),
        (OpResult::Ok, value)
    );
    assert_eq!(w.goods(a).unwrap().gold, before + value);
    assert_eq!(
        w.goods(a).unwrap().buy_back(0).map(|i| i.uid),
        Some(item.uid)
    );
    assert_eq!(
        vendor(&mut w, &mut t, a, smith, VendorOp::BuyBack { item: 0 }),
        (OpResult::Ok, value)
    );
    assert_eq!(w.goods(a).unwrap().gold, before);
    assert!(w.goods(a).unwrap().buy_back(0).is_none());

    let mut bound = item;
    bound.bound = true;
    let mut junk = ItemInstance::new(8, item.base, Rarity::Common, 1);
    junk.junk = true;
    let junk_value = sell_value(db(), &junk);
    edit_sheet(&mut w, a, |s| {
        s.inventory.bag[1] = Some(bound);
        s.inventory.bag[2] = Some(junk);
        s.inventory.materials[material("sprout_leaf").index()] = 3;
        s.inventory.materials[material("thread").index()] = 3;
        for m in FORGE_MATERIALS {
            s.inventory.materials[material(m).index()] = 1;
        }
    });
    assert_eq!(
        vendor(&mut w, &mut t, a, smith, VendorOp::Sell { bag: 1 }),
        (OpResult::Bound, 0)
    );
    assert_eq!(
        vendor(&mut w, &mut t, a, smith, VendorOp::SellJunk),
        (OpResult::Ok, junk_value)
    );
    let leaf_value = db()
        .materials
        .get(material("sprout_leaf").index())
        .unwrap()
        .value
        * 3;
    assert_eq!(
        vendor(&mut w, &mut t, a, smith, VendorOp::SellMaterials),
        (OpResult::Ok, leaf_value)
    );
    let inv = &w.avatars().sheet[a as usize].inventory;
    assert_eq!(material_count(&inv.materials, material("sprout_leaf")), 0);
    assert_eq!(
        material_count(&inv.materials, material("thread")),
        3,
        "crafting materials stay"
    );
    for m in FORGE_MATERIALS {
        assert_eq!(material_count(&inv.materials, material(m)), 1, "{m} stays");
    }
    assert_eq!(w.goods(a).unwrap().gold, before + junk_value + leaf_value);

    // A rare item salvages into scrap and thread (`salvageYield`).
    let rare = ItemInstance::new(11, item.base, Rarity::Rare, 20);
    edit_sheet(&mut w, a, |s| s.inventory.bag[3] = Some(rare));
    assert_eq!(
        vendor(&mut w, &mut t, a, smith, VendorOp::Salvage { bag: 3 }),
        (OpResult::Ok, 0)
    );
    assert!(w.avatars().sheet[a as usize].inventory.bag[3].is_none());
    let inv = &w.avatars().sheet[a as usize].inventory;
    assert_eq!(material_count(&inv.materials, material("thread")), 3 + 2);
    assert!(material_count(&inv.materials, material("scrap")) >= 3);
    assert!(t.op_result >= 6, "every operation is reported: {t:?}");
}

/// A town stocks its own country's make beside the reference bases, and no other country's.
#[test]
fn vendor_stock_holds_the_zones_own_bases() {
    let mut w = town_zone(29);
    let larkmeadow = db().zones.find("larkmeadow").unwrap();
    w.set_zone(rb_sim_content::ids::ZoneId(larkmeadow as u16));
    let (a, smith) = join_at_npc(&mut w, "warden", SMITH);
    edit_sheet(&mut w, a, |s| s.level = 14);
    let mut regional = std::collections::BTreeSet::new();
    let mut goods = *w.goods(a).unwrap();
    for key in 0..60 {
        goods.stock_key = key;
        w.set_goods(a, &goods);
        for i in 0..vendors::stock_size(db(), vendors::Vendor::Smith) {
            let item =
                vendors::stock_item(&w, a as usize, smith, vendors::Vendor::Smith, i).unwrap();
            let base = db().item_bases.get(item.base.index()).unwrap();
            if !base.zones.is_empty() {
                assert!(
                    base.zones.iter().any(|z| z.index() == larkmeadow),
                    "{} is not made here",
                    base.key
                );
                regional.insert(base.key.clone());
            }
        }
    }
    // A warden's: the hatchet and the shield. The quill is an emberwright's.
    assert_eq!(
        regional.into_iter().collect::<Vec<_>>(),
        ["kindling_hatchet", "kite_board"]
    );
}

/// Stock is the same all day for one character, sells out once, and changes with the day.
#[test]
fn vendor_stock_is_rolled_per_character_and_day() {
    let mut w = town_zone(23);
    w.set_uid_block(5);
    let (a, smith) = join_at_npc(&mut w, "warden", SMITH);
    let mut t = Tally::default();
    let stock =
        |w: &ZoneWorld, i: u8| vendors::stock_item(w, a as usize, smith, vendors::Vendor::Smith, i);
    let first = stock(&w, 0).expect("the smith stocks weapons and armour");
    assert_eq!(
        stock(&w, 0),
        Some(first),
        "the stock is stable within the day"
    );
    assert!(
        matches!(first.rarity, Rarity::Common | Rarity::Magic | Rarity::Rare),
        "vendors sell common to rare only"
    );
    assert_eq!(
        stock(&w, vendors::stock_size(db(), vendors::Vendor::Smith)),
        None
    );
    let price = vendors::stock_price(&w, &first);
    set_gold(&mut w, a, price);
    let before = bag_items(&w, a);
    assert_eq!(
        vendor(&mut w, &mut t, a, smith, VendorOp::Buy { item: 0 }),
        (OpResult::Ok, price)
    );
    assert_eq!(w.goods(a).unwrap().gold, 0);
    assert_eq!(bag_items(&w, a), before + 1);
    assert!(vendors::stock_bought(&w, a as usize, smith, 0));
    assert_eq!(
        vendor(&mut w, &mut t, a, smith, VendorOp::Buy { item: 0 }),
        (OpResult::NoStock, 0)
    );
    assert!(
        !vendors::stock_bought(&w, a as usize, smith, 1),
        "other rows still sell"
    );
    assert_eq!(
        vendor(&mut w, &mut t, a, smith, VendorOp::Buy { item: 1 }),
        (OpResult::NoGold, 0)
    );

    let bought = w.avatars().sheet[a as usize]
        .inventory
        .bag
        .iter()
        .flatten()
        .find(|it| it.uid >> 40 == 5)
        .expect("a bought item takes the next uid of the zone's block");
    assert_eq!((bought.base, bought.ilvl), (first.base, first.ilvl));
    // Saved as `items.source = vendor` (P20).
    assert_eq!(bought.origin, rb_sim_world::rpg::items::ItemOrigin::Vendor);

    // The stock belongs to the character, not to the avatar slot.
    let mut g = *w.goods(a).unwrap();
    g.stock_key = 0x5eed;
    w.set_goods(a, &g);
    let other: Vec<_> = (0..8).map(|i| stock(&w, i)).collect();
    g.stock_key = u32::from(a);
    w.set_goods(a, &g);
    assert_ne!((0..8).map(|i| stock(&w, i)).collect::<Vec<_>>(), other);

    w.set_clock(86_400_000 - 1);
    assert!(
        vendors::stock_bought(&w, a as usize, smith, 0),
        "the stock holds until 00:00 UTC"
    );
    w.set_clock(86_400_000);
    assert!(
        !vendors::stock_bought(&w, a as usize, smith, 0),
        "a new day restocks"
    );
    assert_ne!(stock(&w, 0), Some(first), "a new day rolls new stock");
}

/// Vendor operations need the right NPC in reach.
#[test]
fn vendor_operations_need_the_right_npc_in_reach() {
    let (mut w, (x, z)) = quiet_zone(24, true);
    let mut t = Tally::default();
    let a = w.join_avatar(&sheet("warden", 1), x, z).unwrap();
    let (_, smith) = npc(&w, SMITH);
    assert_eq!(
        vendor(&mut w, &mut t, a, smith, VendorOp::RepairAll),
        (OpResult::NotNearVendor, 0)
    );
    assert_eq!(
        vendor(&mut w, &mut t, a, 999, VendorOp::RepairAll),
        (OpResult::UnknownVendor, 0)
    );
    let (b, smith) = join_at_npc(&mut w, "warden", SMITH);
    assert_eq!(
        vendor(
            &mut w,
            &mut t,
            b,
            smith,
            VendorOp::Gamble {
                slot: BaseSlot::Weapon
            }
        ),
        (OpResult::WrongVendor, 0)
    );
    assert_eq!(
        vendor(&mut w, &mut t, b, smith, VendorOp::Refill),
        (OpResult::WrongVendor, 0)
    );
    let (c, warden) = join_at_npc(&mut w, "warden", 1);
    assert_eq!(
        vendor(&mut w, &mut t, c, warden, VendorOp::SellJunk),
        (OpResult::UnknownVendor, 0),
        "the warden buys nothing"
    );
}

/// The tinker sells a gamble for `60 + level × 14`: one item of the slot, magic or better.
#[test]
fn the_tinker_gambles_an_item_of_the_slot() {
    let mut w = town_zone(25);
    let (a, tinker) = join_at_npc(&mut w, "warden", TINKER);
    let mut t = Tally::default();
    let price = gamble_price(db(), w.avatars().sheet[a as usize].level);
    set_gold(&mut w, a, price);
    let before = bag_items(&w, a);
    assert_eq!(
        vendor(
            &mut w,
            &mut t,
            a,
            tinker,
            VendorOp::Gamble {
                slot: BaseSlot::Weapon
            }
        ),
        (OpResult::Ok, price)
    );
    assert_eq!(w.goods(a).unwrap().gold, 0);
    assert_eq!(bag_items(&w, a), before + 1);
    let item = w.avatars().sheet[a as usize]
        .inventory
        .bag
        .iter()
        .flatten()
        .next()
        .unwrap();
    assert_eq!(
        db().item_bases.get(item.base.index()).unwrap().slot,
        BaseSlot::Weapon
    );
    assert!(item.rarity != Rarity::Common, "a gamble is never common");
    assert_eq!(
        vendor(
            &mut w,
            &mut t,
            a,
            tinker,
            VendorOp::Gamble {
                slot: BaseSlot::Weapon
            }
        ),
        (OpResult::NoGold, 0)
    );
}

/// The alchemist refills the tonics for gold, brews the next tier for materials, and sells a
/// timed boon; an avatar holds one boon at a time.
#[test]
fn the_alchemist_refills_brews_and_sells_tonics() {
    let mut w = town_zone(26);
    let (a, alch) = join_at_npc(&mut w, "warden", ALCHEMIST);
    let mut t = Tally::default();
    let charges = w.avatars().build[a as usize].derived.potion_charges.max(0) as u16;
    assert!(charges > 0);
    set_gold(&mut w, a, 1_000_000);
    w.set_potions(a, 0, 0);
    let cost = u32::from(charges) * db().vendors.refill_per_charge[0];
    assert_eq!(
        vendor(&mut w, &mut t, a, alch, VendorOp::Refill),
        (OpResult::Ok, cost)
    );
    assert_eq!(w.potions(a), charges);
    assert_eq!(
        vendor(&mut w, &mut t, a, alch, VendorOp::Refill),
        (OpResult::NothingToRefill, 0)
    );

    assert_eq!(
        vendor(&mut w, &mut t, a, alch, VendorOp::BrewTonic),
        (OpResult::MissingMaterials, 0)
    );
    edit_sheet(&mut w, a, |s| {
        s.inventory.materials[material("sprout_leaf").index()] = 6;
        s.inventory.materials[material("puff_spore").index()] = 4;
    });
    let gold = w.goods(a).unwrap().gold;
    assert_eq!(
        vendor(&mut w, &mut t, a, alch, VendorOp::BrewTonic),
        (OpResult::Ok, 120)
    );
    assert_eq!((w.potion_tier(a), w.potions(a)), (1, charges));
    assert_eq!(w.goods(a).unwrap().gold, gold - 120);
    assert_eq!(
        w.avatars().sheet[a as usize].inventory.materials[material("puff_spore").index()],
        0,
        "the brew takes its materials"
    );

    let seconds = db().boons.get(0).unwrap().seconds;
    let price = vendors::tonic_price(db(), seconds);
    assert_eq!(
        vendor(&mut w, &mut t, a, alch, VendorOp::Tonic { boon: 0 }),
        (OpResult::Ok, price)
    );
    assert!(w.journey(a).unwrap().boon.is_some());
    assert_eq!(w.avatars().sheet[a as usize].boon, Some(BoonId(0)));
    assert_eq!(
        vendor(&mut w, &mut t, a, alch, VendorOp::Tonic { boon: 1 }),
        (OpResult::BoonActive, 0)
    );
    assert!(t.op_result >= 6, "every operation is reported: {t:?}");
}

/// Durability: 40 hits cost a point on every worn item, ten deaths break it all, a broken item
/// gives no stats, and the smith repairs for `ilvl × rarity × missing / max`.
#[test]
fn gear_wears_breaks_and_is_repaired_at_the_smith() {
    let (mut w, (x, z)) = quiet_zone(27, true);
    let a = w.join_avatar(&sheet("warden", 1), x, z).unwrap();
    let mut t = Tally::default();
    let slots: Vec<EquipSlot> = worn(&w, a).into_iter().map(|(s, _)| s).collect();
    assert!(slots.len() >= 2, "a starter wears a weapon and armour");
    let stats = |w: &ZoneWorld| {
        let d = &w.avatars().build[a as usize].derived;
        d.armor + d.weapon.max
    };
    // Let the finds around the spot settle (their xp changes the build), then measure.
    steps(&mut w, &mut t, 20);
    let full = stats(&w);

    // A ground hazard ticks 45 times under the avatar: one point of wear on each slot.
    assert!(hazards::ground(
        &mut w,
        x,
        z,
        3.0,
        4.6,
        1.0,
        0.1,
        Element::Fire,
        1
    ));
    steps(&mut w, &mut t, 20 * 5);
    assert!(
        w.hazards().list.iter().all(|h| !hazards::is_ground(h)),
        "the hazard expired"
    );
    assert!(
        slots
            .iter()
            .all(|s| durability(&w, a, *s) == MAX_DURABILITY - 1),
        "{:?}",
        worn(&w, a)
    );

    // The wear is the item's: another item in the slot does not take it over.
    let slot = slots[0];
    assert_eq!(
        inventory(&mut w, a, InvOp::Unequip { slot, to: Some(0) }),
        OpResult::Ok
    );
    let worn_out = w.avatars().sheet[a as usize].inventory.bag[0].unwrap();
    assert_eq!(worn_out.durability, MAX_DURABILITY - 1);
    assert_eq!(
        inventory(
            &mut w,
            a,
            InvOp::Equip {
                bag: 0,
                slot: Some(slot)
            }
        ),
        OpResult::Ok
    );
    assert_eq!(durability(&w, a, slot), MAX_DURABILITY - 1);

    // Ten deaths break everything: the build loses the gear.
    let mut respawns = 0;
    while durability(&w, a, slot) > 0 {
        kill_and_return(&mut w, &mut t, a);
        respawns += 1;
        assert!(respawns <= 10);
    }
    assert!(
        slots.iter().all(|s| durability(&w, a, *s) == 0),
        "all gear is broken"
    );
    assert!(stats(&w) < full, "broken gear gives no stats");

    // A save keeps the wear; repair needs a smith and gold, and the stats come back.
    let saved = w.avatars().sheet[a as usize];
    w.leave(a);
    let (n, smith) = npc(&w, SMITH);
    let (sx, sz) = (w.npcs().list[n].x + 0.5, w.npcs().list[n].z);
    let b = w.join_avatar(&saved, sx, sz).unwrap();
    let cost: u32 = worn(&w, b)
        .iter()
        .map(|(_, it)| vendors::repair_cost(db(), it))
        .sum();
    assert!(cost > 0);
    set_gold(&mut w, b, 0);
    assert_eq!(
        vendor(&mut w, &mut t, b, smith, VendorOp::RepairAll),
        (OpResult::NoGold, 0)
    );
    set_gold(&mut w, b, cost);
    assert_eq!(
        vendor(&mut w, &mut t, b, smith, VendorOp::RepairAll),
        (OpResult::Ok, cost)
    );
    assert_eq!(w.goods(b).unwrap().gold, 0);
    assert!(
        worn(&w, b)
            .iter()
            .all(|(_, it)| it.durability == MAX_DURABILITY)
    );
    assert_eq!(
        vendor(&mut w, &mut t, b, smith, VendorOp::RepairAll),
        (OpResult::NothingToRepair, 0)
    );
    assert_eq!(
        vendor(
            &mut w,
            &mut t,
            b,
            smith,
            VendorOp::Repair {
                slot: EquipSlot::Ring1
            }
        ),
        (OpResult::NothingWorn, 0)
    );
    step(&mut w, &mut t);
    assert!(stats(&w) >= full, "the repaired gear is back");
}

// ---------------------------------------------------------------------------------------------
// Discover, stakes

/// Walking into a site, a cache, a standing stone, a beacon and a waystone.
#[test]
fn avatars_discover_sites_finds_and_waystones() {
    let waystone = ZONE.sites().iter().position(|s| s.waystone).unwrap();
    let cache = ZONE
        .finds()
        .iter()
        .position(|f| f.kind == FindKind::Cache)
        .unwrap();
    let stones = ZONE
        .finds()
        .iter()
        .position(|f| f.kind == FindKind::Stones)
        .unwrap();
    let beacon = ZONE
        .finds()
        .iter()
        .position(|f| f.kind == FindKind::Beacon)
        .unwrap();
    let mut w = town_zone(31);
    let mut t = Tally::default();

    // A waystone: attuned, and the tonics are refilled to half for free.
    let s = w.terrain().sites()[waystone];
    let a = w.join_avatar(&sheet("warden", 1), s.x, s.z + 1.0).unwrap();
    w.set_potions(a, 0, 0);
    steps(&mut w, &mut t, 20);
    assert_eq!(w.journey(a).unwrap().attuned, waystone as u16);
    assert_eq!(t.attuned, 1, "attuning is announced once");
    let charges = w.avatars().build[a as usize].derived.potion_charges.max(0) as u16;
    assert_eq!(
        w.potions(a),
        charges.div_ceil(2),
        "free up to half the charges"
    );

    // The land under its feet pays once, not on every scan.
    let (lands, xp, points) = (
        t.found_land,
        w.avatars().progress[a as usize].xp,
        w.avatars().sheet[a as usize].bonus_points,
    );
    steps(&mut w, &mut t, 20 * 10);
    assert_eq!(
        (
            t.found_land,
            w.avatars().progress[a as usize].xp,
            w.avatars().sheet[a as usize].bonus_points
        ),
        (lands, xp, points)
    );

    // A cache: gold, a tonic, a material and an item, for whoever opened it.
    let f = w.terrain().finds()[cache];
    let b = w.join_avatar(&sheet("emberwright", 2), f.x, f.z).unwrap();
    step(&mut w, &mut t);
    assert!(w.journey(b).unwrap().finds.has(cache), "the cache is open");
    assert_eq!(
        (t.found_cache, t.dropped),
        (1, 4),
        "gold, a tonic, a material and an item"
    );
    assert!(
        w.drops().iter().all(|d| d.owner == b),
        "the cache loot is the finder's"
    );
    steps(&mut w, &mut t, 20);
    assert!(
        t.pickup >= 2,
        "the gold and the tonic fly over by themselves"
    );
    assert!(
        w.drops()
            .iter()
            .any(|d| d.owner == b && d.payload.is_item()),
        "the item waits for a request"
    );

    // A standing stone: a boon, worn by the build.
    let f = w.terrain().finds()[stones];
    let c = w.join_avatar(&sheet("strider", 3), f.x, f.z).unwrap();
    steps(&mut w, &mut t, 20);
    assert!(
        w.journey(c).unwrap().boon.is_some(),
        "the stone grants a boon"
    );
    assert_eq!(
        w.avatars().sheet[c as usize].boon,
        w.journey(c).unwrap().boon.map(|b| b.id)
    );
    assert_eq!(t.found_stones, 1);

    // A beacon: the nearest unfound places go on the map.
    let f = w.terrain().finds()[beacon];
    let d = w.join_avatar(&sheet("cyborg", 4), f.x, f.z).unwrap();
    steps(&mut w, &mut t, 20);
    let j = *w.journey(d).unwrap();
    assert!(j.finds.has(beacon));
    assert_eq!(t.found_beacon, 1);
    assert!(
        j.known_sites.count() + j.known_finds.count() > 0,
        "the beacon revealed something"
    );
    assert!(
        j.found() == 1 + u16::from(j.sites.count() > 0),
        "only the beacon (and maybe its site) is found"
    );
}

/// The clock: noon is day and midnight is night in the overworld; a dungeon has no night.
#[test]
fn the_world_clock_sets_the_night_factor() {
    assert_eq!(stakes::night_factor(12.0), 0.0);
    assert_eq!(stakes::night_factor(0.0), 1.0);
    assert_eq!(stakes::night_factor(23.0), 1.0);
    assert_eq!(stakes::night_factor(5.5), 0.648);
    assert!(
        stakes::night_factor(6.0) < stakes::night_factor(5.5) && stakes::night_factor(6.0) > 0.0
    );
    let (mut w, (x, z)) = quiet_zone(28, true);
    let a = w.join_avatar(&sheet("warden", 1), x, z).unwrap();
    let mut t = Tally::default();
    // 12:00 is 3600 s into day 0.
    w.set_clock(3_600_000);
    assert_eq!(w.night(), 0.0);
    assert_eq!(vendors::stock_day(&w), 0);
    step(&mut w, &mut t);
    // Midnight of day 8: eight full days.
    w.set_clock(8 * stakes::DAY_SECONDS * 1000);
    assert_eq!(w.night(), 1.0);
    assert_eq!(
        vendors::stock_day(&w),
        0,
        "a game day is two hours; stock is UTC"
    );
    step(&mut w, &mut t);
    assert_eq!((t.nightfall, t.daybreak), (1, 0), "the night was announced");
    w.set_clock(3_600_000);
    step(&mut w, &mut t);
    assert_eq!((t.nightfall, t.daybreak), (1, 1), "and the day came back");
    assert!(w.journey(a).is_some());

    let (mut d, (x, z)) = quiet_zone(29, false);
    let b = d.join_avatar(&sheet("warden", 1), x, z).unwrap();
    d.set_clock(8 * stakes::DAY_SECONDS * 1000);
    assert_eq!(d.night(), 0.0, "a dungeon has no night");
    d.set_night(1.0);
    assert_eq!(
        stakes::night(&d),
        0.0,
        "the rules ignore a forced night in a dungeon"
    );
    assert!(d.goods(b).is_some());
}

/// A death in the overworld drops a fifth of the purse where the avatar fell; picking it up
/// gives it back. A dungeon death costs nothing.
#[test]
fn a_death_leaves_a_satchel_that_can_be_recovered() {
    let (mut w, (x, z)) = quiet_zone(30, true);
    let a = w.join_avatar(&sheet("warden", 1), x, z).unwrap();
    set_gold(&mut w, a, 1_000);
    let mut t = Tally::default();
    let p = w.avatars().mv[a as usize];
    assert!(hazards::ground(
        &mut w,
        p.x,
        p.z,
        3.0,
        0.3,
        1_000_000.0,
        0.1,
        Element::Physical,
        1
    ));
    for _ in 0..20 * 6 {
        step(&mut w, &mut t);
        if t.fallen > 0 {
            break;
        }
    }
    assert_eq!(t.fallen, 200);
    assert_eq!(w.goods(a).unwrap().gold, 800);
    let s = *w.satchel(a).unwrap();
    let d = w.drops().iter().find(|d| d.id == s.drop).unwrap();
    assert!(d.satchel && d.keep && d.owner == a && (d.x, d.z) == (x, z));
    let d = (d.x, d.z);
    // The avatar comes back next to its home, within reach of the satchel.
    steps(&mut w, &mut t, 20 * 6);
    assert_eq!(t.respawned, 1);
    walk_to(&mut w, &mut t, a, d.0, d.1);
    steps(&mut w, &mut t, 20);
    assert!(w.satchel(a).is_none(), "the satchel is picked back up");
    assert_eq!(t.recovered, 200);
    assert_eq!(w.goods(a).unwrap().gold, 1_000, "the gold is back");

    let (mut d2, (x, z)) = quiet_zone(32, false);
    let b = d2.join_avatar(&sheet("warden", 1), x, z).unwrap();
    set_gold(&mut d2, b, 1_000);
    let mut t2 = Tally::default();
    assert!(hazards::ground(
        &mut d2,
        x,
        z,
        3.0,
        0.3,
        1_000_000.0,
        0.1,
        Element::Physical,
        1
    ));
    for _ in 0..20 * 6 {
        step(&mut d2, &mut t2);
        if t2.fallen > 0 || t2.avatar_died > 0 {
            break;
        }
    }
    assert_eq!(t2.avatar_died, 1);
    assert_eq!(t2.fallen, 0, "no gold is lost in a dungeon");
    assert_eq!(d2.goods(b).unwrap().gold, 1_000);
    assert!(d2.satchel(b).is_none());
}

// ---------------------------------------------------------------------------------------------
// Shared-world rules

/// A public item goes only to an avatar that asked for it; a leaver's latched operations do not
/// run on the next avatar in its slot.
#[test]
fn public_items_wait_for_a_request_and_a_leaver_takes_its_operations_along() {
    let (mut w, (x, z)) = quiet_zone(33, false);
    let a = w.join_avatar(&sheet("warden", 1), x, z).unwrap();
    let base = put_starter_base_item(&mut w, a).base;
    let item = ItemInstance::new(5, base, Rarity::Rare, 1);
    let id = loot::spawn(&mut w, DropPayload::Item(item), NONE, x, z, x, z, false).unwrap();
    let mut t = Tally::default();
    steps(&mut w, &mut t, 20);
    assert!(w.drops().iter().any(|d| d.id == id), "nobody asked for it");
    pick_up(&mut w, a, &mut t, id);
    assert!(w.drops().iter().all(|d| d.id != id), "the asker takes it");

    w.apply(&[ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::Inventory(InvOp::Discard { bag: 0 }),
    }]);
    w.leave(a);
    let b = w.join_avatar(&sheet("warden", 1), x, z).unwrap();
    assert_eq!(a, b, "the slot is reused");
    step(&mut w, &mut t);
    assert!(w.outcomes().is_empty() && w.drops().is_empty());
}

/// A new avatar in a reused slot compiles its build from its own gear, and the tinker's gamble
/// picks among every usable base of the slot.
#[test]
fn gambles_roll_different_bases() {
    let mut w = town_zone(34);
    let (a, tinker) = join_at_npc(&mut w, "warden", TINKER);
    set_gold(&mut w, a, 1_000_000);
    let mut t = Tally::default();
    let op = VendorOp::Gamble {
        slot: BaseSlot::Weapon,
    };
    for _ in 0..24 {
        assert_eq!(vendor(&mut w, &mut t, a, tinker, op).0, OpResult::Ok);
    }
    let mut bases: Vec<u16> = w.avatars().sheet[a as usize]
        .inventory
        .bag
        .iter()
        .flatten()
        .map(|it| it.base.0)
        .collect();
    bases.sort_unstable();
    bases.dedup();
    assert!(bases.len() > 1, "{bases:?}");
}

/// With no room for the satchel drop the purse is kept; a saved satchel comes back.
#[test]
fn a_satchel_is_never_lost_to_a_full_pool_and_can_be_restored() {
    let (mut w, (x, z)) = quiet_zone(35, true);
    let a = w.join_avatar(&sheet("warden", 1), x, z).unwrap();
    set_gold(&mut w, a, 1_000);
    while loot::spawn(
        &mut w,
        DropPayload::Gold(1),
        a,
        x + 30.0,
        z,
        x + 30.0,
        z,
        true,
    )
    .is_some()
    {}
    let mut t = Tally::default();
    kill_and_return(&mut w, &mut t, a);
    assert_eq!((t.avatar_died, t.fallen), (1, 0));
    assert_eq!(w.goods(a).unwrap().gold, 1_000);
    assert!(w.satchel(a).is_none());

    let (mut w, (x, z)) = quiet_zone(36, true);
    let a = w.join_avatar(&sheet("warden", 1), x, z).unwrap();
    assert!(w.restore_satchel(a, x + 20.0, z, 70));
    assert!(
        w.restore_satchel(a, x + 25.0, z, 80),
        "one satchel at a time"
    );
    assert_eq!(w.drops().len(), 1);
    assert_eq!(w.satchel(a).map(|s| s.n), Some(80));
}

// ---------------------------------------------------------------------------------------------
// Determinism and allocation

fn scripted(seed: u64) -> Vec<u64> {
    let mut w = town_zone(seed);
    let (a, smith) = join_at_npc(&mut w, "warden", SMITH);
    let n = smith as usize;
    let (nx, nz) = (w.npcs().list[n].x + 0.5, w.npcs().list[n].z);
    put_starter_base_item(&mut w, a);
    set_gold(&mut w, a, 5_000);
    let mut t = Tally::default();
    let mut hashes = Vec::with_capacity(200);
    for i in 0..200 {
        match i {
            10 => {
                vendor(&mut w, &mut t, a, smith, VendorOp::Buy { item: 0 });
            }
            20 => {
                loot::chest(&mut w, a, nx, nz, 3, DropRank::Chest);
            }
            30 => {
                let id = w.drops().first().map_or(0, |d| d.id);
                pick_up(&mut w, a, &mut t, id);
            }
            40 => {
                vendor(&mut w, &mut t, a, smith, VendorOp::Sell { bag: 0 });
            }
            _ => {}
        }
        step(&mut w, &mut t);
        hashes.push(w.state_hash());
    }
    hashes
}

#[test]
fn same_seed_same_loot_and_trades() {
    let a = scripted(41);
    let b = scripted(41);
    assert_eq!(a, b);
    let c = scripted(42);
    assert_ne!(a, c, "the seed matters");
}

#[test]
fn loot_vendor_and_hazard_steps_do_not_allocate() {
    let (mut w, (x, z)) = quiet_zone(43, true);
    let a = w.join_avatar(&sheet("warden", 1), x, z).unwrap();
    put_starter_base_item(&mut w, a);
    set_gold(&mut w, a, 1_000_000);
    let (_, smith) = npc(&w, SMITH);
    let m = w
        .spawn_monster(monster("sproutling"), MonsterRank::Elite, 1, x + 2.0, z)
        .unwrap();
    attack(&mut w, a, m);
    let mut cmds = [
        ZoneCommand {
            avatar: a,
            kind: ZoneCommandKind::PickUp { drop: 0 },
        },
        ZoneCommand {
            avatar: a,
            kind: ZoneCommandKind::Inventory(InvOp::Sort),
        },
        ZoneCommand {
            avatar: a,
            kind: ZoneCommandKind::Vendor {
                npc: smith,
                op: VendorOp::RepairAll,
            },
        },
    ];
    // Warm up: the fight, the loot, the hazard and the outcome queue reach their sizes.
    assert!(hazards::ground(
        &mut w,
        x,
        z,
        3.0,
        3_600.0,
        0.5,
        0.5,
        Element::Fire,
        1
    ));
    let mut t = Tally::default();
    for _ in 0..20 * 20 {
        w.apply(&cmds);
        step(&mut w, &mut t);
        attack(&mut w, a, m);
    }
    assert!(
        t.monster_died > 0,
        "the measured ticks have loot on the ground"
    );
    let info = measure(|| {
        for i in 0..20 * 40 {
            if i % 50 == 0 {
                loot::chest(&mut w, a, x, z, 3, DropRank::Chest);
            }
            if i % 7 == 0 {
                cmds[0].kind = ZoneCommandKind::PickUp {
                    drop: w.drops().first().map_or(0, |d| d.id),
                };
            }
            w.apply(&cmds);
            w.tick();
        }
    });
    assert_eq!(info.count_total, 0, "apply + tick allocated: {info:?}");
}

/// Studio stock (mmo.md §11.4): reputation pins the last rows to rare, then legendary. In a
/// territory its house holds, a Graphite member's first row is a legendary (the ghost-shop) and a
/// Sepia member repairs for less.
#[test]
fn studio_stock_and_holding_perks() {
    use rb_sim_world::zone::systems::quests::log::QuestLog;
    let mut w = town_zone(23);
    let (a, smith) = join_at_npc(&mut w, "warden", SMITH);
    let size = vendors::stock_size(db(), vendors::Vendor::Smith);
    let rarity = |w: &ZoneWorld, i: u8| {
        vendors::stock_item(w, a as usize, smith, vendors::Vendor::Smith, i)
            .unwrap()
            .rarity
    };
    let sort = |w: &mut ZoneWorld, house: &str, rep: i32| {
        let mut log = QuestLog::new();
        log.house = db().houses.find(house).unwrap() as u16;
        log.rep = rep;
        w.set_quests(a, &log);
    };
    let plain = |r: Rarity| matches!(r, Rarity::Common | Rarity::Magic | Rarity::Rare);
    assert!(
        (0..size).all(|i| plain(rarity(&w, i))),
        "no tier before the sorting"
    );

    sort(&mut w, "chalk", 299);
    assert!(plain(rarity(&w, size - 1)));
    sort(&mut w, "chalk", 300);
    assert_eq!(rarity(&w, size - 1), Rarity::Rare, "a Fellow's last row");
    sort(&mut w, "chalk", 600);
    assert_eq!(
        rarity(&w, size - 1),
        Rarity::Legendary,
        "a Laureate's last row"
    );
    assert_eq!(rarity(&w, size - 2), Rarity::Rare);

    // The ghost-shop: only Graphite, only where Graphite holds.
    let graphite = db().houses.find("graphite").unwrap() as u8;
    sort(&mut w, "graphite", 0);
    assert!(plain(rarity(&w, 0)));
    w.set_territory_owner(Some(graphite));
    assert_eq!(rarity(&w, 0), Rarity::Legendary);
    sort(&mut w, "chalk", 0);
    assert!(plain(rarity(&w, 0)), "another house's member");

    // Sepia's cheaper repair, where Sepia holds.
    let mut broken = vendors::stock_item(&w, a as usize, smith, vendors::Vendor::Smith, 1).unwrap();
    broken.durability = 0;
    let full = vendors::repair_cost(db(), &broken);
    assert!(full > 0);
    sort(&mut w, "sepia", 0);
    assert_eq!(vendors::repair_cost_for(&w, a as usize, &broken), full);
    let sepia = db().houses.find("sepia").unwrap();
    w.set_territory_owner(Some(sepia as u8));
    let off = u32::from(db().houses.get(sepia).unwrap().holding_repair_off);
    assert!(off > 0);
    assert_eq!(
        vendors::repair_cost_for(&w, a as usize, &broken),
        full - full * off / 100
    );
}
