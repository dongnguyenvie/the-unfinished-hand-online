//! Drop lifetimes (`docs/decisions.md`, drop lifetimes; mmo.md M9, §15.5): an item stays by its
//! rarity and warns a minute before it goes, one owner keeps at most `OWNER_DROPS` on the ground,
//! and a red name's dropped gear is its killer's for `PK_PRIORITY` seconds, then public.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::LazyLock;

use rb_sim_content::common::Rarity;
use rb_sim_content::ids::ClassId;
use rb_sim_content::{Content, ContentDb};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::items::ItemInstance;
use rb_sim_world::zone::systems::loot::{self, DropPayload, OWNER_DROPS, PK_LIFE, PK_PRIORITY};
use rb_sim_world::zone::terrain::{DungeonTheme, ZoneTerrain};
use rb_sim_world::zone::{NONE, ZoneConfig, ZoneWorld};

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

/// A dungeon with two wardens; drops go far from both, so nothing is picked up.
fn world() -> (ZoneWorld, u16, u16, (f32, f32)) {
    let terrain = ZoneTerrain::generate_dungeon(9, DungeonTheme::from_u8(0));
    let mut w = ZoneWorld::new(
        ZoneConfig {
            spawning: false,
            ..ZoneConfig::dungeon(9)
        },
        db(),
        terrain,
    )
    .unwrap();
    let cid = ClassId(db().classes.find("warden").unwrap() as u16);
    let mut ids = [0u16; 2];
    for (i, id) in ids.iter_mut().enumerate() {
        let mut uid = 1;
        let s = CharacterSheet::new_starter(db(), cid, &mut Pcg32::new(5, i as u64), &mut uid);
        *id = w.join_avatar(&s, 0.0, 0.0).unwrap();
    }
    let p = w.avatars().mv[usize::from(ids[0])];
    (w, ids[0], ids[1], (p.x + 40.0, p.z))
}

fn item(uid: u64, rarity: Rarity) -> DropPayload {
    let base = db().classes.rows()[0].gear[0];
    DropPayload::Item(ItemInstance::new(uid, base, rarity, 1))
}

fn seconds(w: &mut ZoneWorld, s: f32) {
    for _ in 0..(s * 20.0) as usize {
        w.tick();
    }
}

fn spawn(w: &mut ZoneWorld, p: DropPayload, owner: u16, (x, z): (f32, f32)) -> Option<u32> {
    loot::spawn(w, p, owner, x, z, x, z, false)
}

fn life(w: &ZoneWorld, id: u32) -> Option<f32> {
    w.drops().iter().find(|d| d.id == id).map(|d| d.life)
}

#[test]
fn an_item_lasts_by_its_rarity_and_warns_a_minute_before_it_goes() {
    let (mut w, a, _, at) = world();
    let gold = spawn(&mut w, DropPayload::Gold(3), a, at).unwrap();
    let rarities = [
        (Rarity::Common, 120.0),
        (Rarity::Magic, 300.0),
        (Rarity::Rare, 600.0),
        (Rarity::Legendary, 1200.0),
        (Rarity::Unique, 1200.0),
    ];
    let ids: Vec<u32> = rarities
        .iter()
        .enumerate()
        .map(|(i, (r, _))| spawn(&mut w, item(100 + i as u64, *r), a, at).unwrap())
        .collect();
    assert_eq!(life(&w, gold), Some(loot::LIFE));
    for (id, (_, want)) in ids.iter().zip(rarities) {
        assert_eq!(life(&w, *id), Some(want));
    }
    assert!(w.drops().iter().all(|d| !d.expiring()));
    seconds(&mut w, 61.0);
    let expiring =
        |w: &ZoneWorld, id: u32| w.drops().iter().find(|d| d.id == id).unwrap().expiring();
    assert!(expiring(&w, gold) && expiring(&w, ids[0]), "a minute left");
    assert!(!expiring(&w, ids[1]), "the magic item has four minutes");
    seconds(&mut w, 60.0);
    assert!(life(&w, gold).is_none() && life(&w, ids[0]).is_none());
    assert!(life(&w, ids[1]).is_some());
    seconds(&mut w, 180.0);
    assert!(
        life(&w, ids[1]).is_none(),
        "the magic item is gone at 5 min"
    );
    assert!(life(&w, ids[2]).is_some(), "the rare one stays 10 min");
}

#[test]
fn one_owner_keeps_the_best_drops_under_the_cap() {
    let (mut w, a, b, at) = world();
    let golds: Vec<u32> = (0..OWNER_DROPS)
        .map(|i| spawn(&mut w, DropPayload::Gold(i as u32 + 1), a, at).unwrap())
        .collect();
    let other = spawn(&mut w, DropPayload::Gold(9), b, at).unwrap();
    let mine = |w: &ZoneWorld| w.drops().iter().filter(|d| d.owner == a).count();
    // A rare item evicts the oldest gold.
    let rare = spawn(&mut w, item(1, Rarity::Rare), a, at).unwrap();
    assert_eq!(mine(&w), OWNER_DROPS);
    assert!(life(&w, golds[0]).is_none() && life(&w, golds[1]).is_some());
    // Gold for gold: the oldest goes again.
    spawn(&mut w, DropPayload::Gold(50), a, at).unwrap();
    assert!(life(&w, golds[1]).is_none() && life(&w, rare).is_some());
    // Another owner's drops are not counted.
    assert!(life(&w, other).is_some());
    // All items now: gold and a common item are refused, a legendary evicts the oldest rare.
    for i in 0..OWNER_DROPS - 1 {
        spawn(&mut w, item(10 + i as u64, Rarity::Rare), a, at).unwrap();
    }
    assert!(
        w.drops()
            .iter()
            .filter(|d| d.owner == a)
            .all(|d| d.payload.is_item())
    );
    assert!(spawn(&mut w, DropPayload::Gold(1), a, at).is_none());
    assert!(spawn(&mut w, item(500, Rarity::Common), a, at).is_none());
    assert!(spawn(&mut w, item(501, Rarity::Legendary), a, at).is_some());
    assert!(life(&w, rare).is_none(), "the oldest rare made room");
    assert_eq!(mine(&w), OWNER_DROPS);
    // A kept drop (a satchel) is never counted.
    assert!(
        loot::spawn(
            &mut w,
            DropPayload::Gold(7),
            a,
            at.0,
            at.1,
            at.0,
            at.1,
            true
        )
        .is_some()
    );
}

#[test]
fn a_red_names_gear_is_the_killers_then_public() {
    let (mut w, a, b, at) = world();
    let pk = |w: &mut ZoneWorld, uid, killer| {
        loot::scatter_pk(w, item(uid, Rarity::Common), a, killer, at.0, at.1);
        w.drops().last().unwrap().id
    };
    let id = pk(&mut w, 1, a);
    let d = *w.drops().iter().find(|d| d.id == id).unwrap();
    assert_eq!(d.owner, a);
    assert_eq!(
        d.life, PK_LIFE,
        "a common item stays as long as any pk drop"
    );
    seconds(&mut w, PK_PRIORITY - 1.0);
    assert_eq!(w.drops().iter().find(|d| d.id == id).unwrap().owner, a);
    seconds(&mut w, 2.0);
    assert_eq!(w.drops().iter().find(|d| d.id == id).unwrap().owner, NONE);

    // A killer at its cap with better drops still gets the claim, and farming on keeps it.
    for i in 0..OWNER_DROPS {
        spawn(&mut w, item(700 + i as u64, Rarity::Legendary), a, at).unwrap();
    }
    let full = pk(&mut w, 5, a);
    assert!(life(&w, full).is_some(), "the cap cannot destroy it");
    spawn(&mut w, item(900, Rarity::Legendary), a, at).unwrap();
    assert!(life(&w, full).is_some(), "nor evict it");

    // A guard's kill: public at once.
    let guard = pk(&mut w, 2, NONE);
    assert_eq!(
        w.drops().iter().find(|d| d.id == guard).unwrap().owner,
        NONE
    );

    // The killer leaves: its first claim turns public, its own loot goes with it.
    let claim = pk(&mut w, 3, b);
    let own = spawn(&mut w, item(4, Rarity::Rare), b, at).unwrap();
    w.leave(b);
    assert_eq!(
        w.drops().iter().find(|d| d.id == claim).unwrap().owner,
        NONE
    );
    assert!(life(&w, own).is_none());
}
