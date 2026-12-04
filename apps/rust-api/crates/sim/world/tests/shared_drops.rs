//! Public drops (`docs/specs/mmo.md` M9, owner's change of 2026-12-04): what a monster drops and
//! what a player throws out is anybody's, the first to ask has it, and it keeps its uid. Bound
//! items stay the thrower's, and bots take nothing.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::LazyLock;

use rb_sim_content::common::Rarity;
use rb_sim_content::ids::ClassId;
use rb_sim_content::{Content, ContentDb};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::items::ItemInstance;
use rb_sim_world::zone::systems::loot::{
    self, DropPayload, LootTakes, MAX_DROPS, MAX_LOOT_TAKES, OWNER_DROPS,
};
use rb_sim_world::zone::systems::pvp::PvpRestore;
use rb_sim_world::zone::systems::vendors::InvOp;
use rb_sim_world::zone::terrain::{DungeonTheme, ZoneTerrain};
use rb_sim_world::zone::{
    NONE, ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneEventKind, ZoneWorld,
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

fn key(a: u16) -> u64 {
    1000 + u64::from(a)
}

/// A dungeon without monsters and `n` wardens side by side, their bags empty.
fn world(n: usize) -> (ZoneWorld, Vec<u16>) {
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
    let mut ids = Vec::new();
    for i in 0..n {
        let mut uid = 1;
        let mut s = CharacterSheet::new_starter(db(), cid, &mut Pcg32::new(5, i as u64), &mut uid);
        s.inventory.bag.fill(None);
        let a = w.join_avatar(&s, 0.0, 0.0).unwrap();
        identify(&mut w, a, false);
        ids.push(a);
    }
    (w, ids)
}

fn identify(w: &mut ZoneWorld, a: u16, bot: bool) {
    w.set_pvp(
        a,
        &PvpRestore {
            key: key(a),
            wanderer: bot,
            ..PvpRestore::default()
        },
    );
}

fn item(uid: u64, bound: bool) -> ItemInstance {
    let base = db().classes.rows()[0].gear[0];
    let mut it = ItemInstance::new(uid, base, Rarity::Rare, 1);
    it.bound = bound;
    it
}

fn put(w: &mut ZoneWorld, a: u16, bag: usize, it: ItemInstance) {
    let mut s = w.avatars().sheet[usize::from(a)];
    s.inventory.bag[bag] = Some(it);
    w.set_sheet(a, &s);
}

fn bag(w: &ZoneWorld, a: u16) -> Vec<u64> {
    let inv = &w.avatars().sheet[usize::from(a)].inventory;
    inv.bag.iter().flatten().map(|i| i.uid).collect()
}

fn ticks(w: &mut ZoneWorld, n: usize) {
    for _ in 0..n {
        w.tick();
    }
}

fn throw(w: &mut ZoneWorld, a: u16, slot: u16) -> u32 {
    w.apply(&[ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::Inventory(InvOp::Discard { bag: slot }),
    }]);
    w.tick();
    w.drops().last().unwrap().id
}

fn ask(w: &mut ZoneWorld, who: &[u16], drop: u32) {
    let cmds: Vec<ZoneCommand> = who
        .iter()
        .map(|&avatar| ZoneCommand {
            avatar,
            kind: ZoneCommandKind::PickUp { drop },
        })
        .collect();
    w.apply(&cmds);
    ticks(w, 20);
}

fn takes(w: &mut ZoneWorld, a: u16) -> LootTakes {
    let mut out = LootTakes::default();
    w.drain_loot_takes(a, &mut out);
    out
}

#[test]
fn a_thrown_item_is_anybodys_and_keeps_its_uid() {
    let (mut w, p) = world(2);
    let (a, b) = (p[0], p[1]);
    put(&mut w, a, 0, item(501, false));
    let id = throw(&mut w, a, 0);
    let d = *w.drops().last().unwrap();
    assert_eq!((d.owner, d.by, d.keep), (NONE, a, false));
    assert_eq!(d.life, loot::ITEM_LIFE[2], "by its rarity, not for ever");
    ticks(&mut w, 60);
    assert!(bag(&w, a).is_empty(), "it does not fly back by itself");
    assert_eq!(w.drops().len(), 1);
    w.set_clock(1_800_000_000_000);
    ask(&mut w, &[b], id);
    assert_eq!((bag(&w, a), bag(&w, b)), (vec![], vec![501]));
    assert!(w.drops().is_empty());
    let t = takes(&mut w, b);
    assert_eq!(t.rows().len(), 1);
    assert_eq!((t.rows()[0].uid, t.rows()[0].from), (501, key(a)));
    assert_eq!(t.rows()[0].at_unix_ms, 1_800_000_000_000);
    assert!(!w.owes_loot_takes(b), "told once");
}

#[test]
fn the_thrower_can_take_it_back_and_owes_no_row() {
    let (mut w, p) = world(2);
    put(&mut w, p[0], 0, item(501, false));
    let id = throw(&mut w, p[0], 0);
    ask(&mut w, &[p[0]], id);
    assert_eq!(bag(&w, p[0]), vec![501]);
    assert!(!w.owes_loot_takes(p[0]));
}

#[test]
fn exactly_one_of_two_askers_gets_it() {
    let (mut w, p) = world(3);
    put(&mut w, p[0], 0, item(501, false));
    let id = throw(&mut w, p[0], 0);
    ask(&mut w, &p, id);
    let all: Vec<u64> = p.iter().flat_map(|&a| bag(&w, a)).collect();
    assert_eq!(all, vec![501]);
    assert!(w.drops().is_empty());
}

#[test]
fn a_bound_item_stays_its_throwers() {
    let (mut w, p) = world(2);
    put(&mut w, p[0], 0, item(501, true));
    let id = throw(&mut w, p[0], 0);
    assert_eq!(w.drops()[0].owner, p[0]);
    ask(&mut w, &[p[1]], id);
    assert!(bag(&w, p[1]).is_empty());
    ask(&mut w, &[p[0]], id);
    assert_eq!(bag(&w, p[0]), vec![501]);
}

#[test]
fn a_full_bag_says_so_and_does_not_hold_the_item_from_the_next_one() {
    let (mut w, p) = world(3);
    let (a, b, c) = (p[0], p[1], p[2]);
    let mut s = w.avatars().sheet[usize::from(b)];
    for (i, slot) in s.inventory.bag.iter_mut().enumerate() {
        *slot = Some(item(9000 + i as u64, false));
    }
    w.set_sheet(b, &s);
    put(&mut w, a, 0, item(501, false));
    let id = throw(&mut w, a, 0);
    w.apply(&[ZoneCommand {
        avatar: b,
        kind: ZoneCommandKind::PickUp { drop: id },
    }]);
    let mut told = 0;
    for _ in 0..20 {
        w.tick();
        told += w
            .events()
            .iter()
            .filter(|e| e.kind == ZoneEventKind::BagFull && e.actor == b)
            .count();
    }
    assert_eq!(told, 1, "once per request");
    ask(&mut w, &[b, c], id);
    assert_eq!(bag(&w, c), vec![501]);
}

#[test]
fn the_item_outlives_its_thrower_in_the_zone() {
    let (mut w, p) = world(2);
    put(&mut w, p[0], 0, item(501, false));
    let id = throw(&mut w, p[0], 0);
    w.leave(p[0]);
    assert_eq!(w.drops().len(), 1);
    ask(&mut w, &[p[1]], id);
    assert_eq!(bag(&w, p[1]), vec![501]);
    assert_eq!(takes(&mut w, p[1]).rows()[0].from, key(p[0]));
}

#[test]
fn what_a_monster_drops_is_public_but_gold_and_bound_items_are_not() {
    let (mut w, p) = world(2);
    let (a, b) = (p[0], p[1]);
    let v = w.avatars().mv[usize::from(b)];
    let drop = |w: &mut ZoneWorld, payload| {
        loot::scatter_loot(w, payload, a, v.x, v.z, 1.0);
        *w.drops().last().unwrap()
    };
    let gold = drop(&mut w, DropPayload::Gold(5));
    let bound = drop(&mut w, DropPayload::Item(item(502, true)));
    let free = drop(&mut w, DropPayload::Item(item(501, false)));
    assert_eq!((gold.owner, bound.owner, free.owner), (a, a, NONE));
    assert!(
        w.drops().iter().all(|d| d.by == a),
        "each counts for the roller"
    );
    ask(&mut w, &[b], free.id);
    assert_eq!(bag(&w, b), vec![501]);
    assert!(!w.owes_loot_takes(b), "nobody had it before");
}

#[test]
fn bots_take_no_public_item_and_their_kills_are_their_own() {
    let (mut w, p) = world(2);
    let (a, bot) = (p[0], p[1]);
    identify(&mut w, bot, true);
    put(&mut w, a, 0, item(501, false));
    let id = throw(&mut w, a, 0);
    ask(&mut w, &[bot], id);
    assert!(bag(&w, bot).is_empty());
    let v = w.avatars().mv[usize::from(a)];
    loot::scatter_loot(
        &mut w,
        DropPayload::Item(item(502, false)),
        bot,
        v.x,
        v.z,
        1.0,
    );
    let d = *w.drops().last().unwrap();
    assert_eq!(d.owner, bot, "or players would farm the kills of bots");
    ask(&mut w, &[a], d.id);
    assert!(bag(&w, a).is_empty());
}

#[test]
fn the_pool_survives_a_player_throwing_all_day() {
    let (mut w, p) = world(2);
    let (a, b) = (p[0], p[1]);
    let v = w.avatars().mv[usize::from(a)];
    let at = (v.x + 40.0, v.z);
    loot::scatter_loot(
        &mut w,
        DropPayload::Item(item(1, false)),
        b,
        at.0,
        at.1,
        1.0,
    );
    let mut uid = 100;
    for _ in 0..OWNER_DROPS + 20 {
        uid += 1;
        loot::scatter_loot(
            &mut w,
            DropPayload::Item(item(uid, false)),
            a,
            at.0,
            at.1,
            1.0,
        );
    }
    let of = |w: &ZoneWorld, s: u16| w.drops().iter().filter(|d| d.by == s).count();
    assert_eq!(
        (of(&w, a), of(&w, b)),
        (OWNER_DROPS, 1),
        "its own go, not b's"
    );
    // Leaving and coming back leaves them behind: those go first when the pool is full.
    let sheet = w.avatars().sheet[usize::from(a)];
    w.leave(a);
    while w.drops().len() < MAX_DROPS {
        uid += 1;
        let p = DropPayload::Item(item(uid, false));
        loot::spawn(&mut w, p, NONE, at.0, at.1, at.0, at.1, false).unwrap();
    }
    let a = w.join_avatar(&sheet, 0.0, 0.0).unwrap();
    let p = DropPayload::Item(item(7, false));
    loot::scatter_loot(&mut w, p, a, at.0, at.1, 1.0);
    assert_eq!(w.drops().len(), MAX_DROPS);
    assert_eq!(of(&w, a), 1);
    assert_eq!(of(&w, b), 1);
}

#[test]
fn untold_takes_wait_on_the_ground_past_the_list() {
    let (mut w, p) = world(2);
    let (a, b) = (p[0], p[1]);
    for i in 0..=MAX_LOOT_TAKES as u64 {
        put(&mut w, a, 0, item(600 + i, false));
        let id = throw(&mut w, a, 0);
        ask(&mut w, &[b], id);
    }
    assert_eq!(bag(&w, b).len(), MAX_LOOT_TAKES);
    assert_eq!(w.drops().len(), 1);
    assert_eq!(takes(&mut w, b).rows().len(), MAX_LOOT_TAKES);
    ticks(&mut w, 5);
    assert_eq!(bag(&w, b).len(), MAX_LOOT_TAKES + 1);
}
