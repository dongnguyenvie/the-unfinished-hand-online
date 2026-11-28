//! The market clerk and the mailbox in the zone sim (MMO P21, `docs/specs/mmo.md` §13.7):
//! what leaves the avatar, what the save gets, the checks, the mailbox dedupe, and no
//! allocation in the tick.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::LazyLock;

use allocation_counter::measure;
use rb_sim_content::common::Rarity;
use rb_sim_content::ids::{ClassId, ItemBaseId, NpcId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::items::ItemInstance;
use rb_sim_world::zone::systems::mail::{MAIL_ITEMS, OP_MAIL_ARRIVED, OP_MAIL_TAKE};
use rb_sim_world::zone::systems::market::{MAX_LISTINGS, listing_fee};
use rb_sim_world::zone::systems::vendors::{Goods, OpResult};
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use rb_sim_world::zone::world::{
    MailClaim, MailDelivery, MailOp, MarketEntry, MarketKind, MarketOp,
};
use rb_sim_world::zone::{ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneEventKind, ZoneWorld};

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

static RECT: LazyLock<ZoneTerrain> = LazyLock::new(|| {
    ZoneTerrain::generate_overworld_rect(DEFAULT_WORLD_SEED, 0, 0, -128, -128, 256, 256)
});

fn item(uid: u64) -> ItemInstance {
    ItemInstance::new(
        uid,
        ItemBaseId(db().item_bases.find("sword").unwrap() as u16),
        Rarity::Rare,
        12,
    )
}

struct Rig {
    w: ZoneWorld,
    a: u16,
    clerk: u16,
    smith: u16,
}

fn setup(gold: u32) -> Rig {
    let mut cfg = ZoneConfig::overworld(DEFAULT_WORLD_SEED as u64);
    cfg.spawning = false;
    let mut w = ZoneWorld::new(cfg, db(), RECT.clone()).unwrap();
    let cid = ClassId(db().classes.find("warden").unwrap() as u16);
    let mut rng = Pcg32::new(7, 1);
    let mut uid = 1;
    let sheet = CharacterSheet::new_starter(db(), cid, &mut rng, &mut uid);
    let a = w.join_avatar(&sheet, 0.0, 0.0).unwrap();
    let mut g = Goods::new();
    g.gold = gold;
    w.set_goods(a, &g);
    let clerk = w
        .spawn_npc(NpcId(db().npcs.find("rowan").unwrap() as u16), 1.0, 0.0)
        .unwrap();
    let smith = w
        .spawn_npc(NpcId(db().npcs.find("tamsin").unwrap() as u16), -1.0, 0.0)
        .unwrap();
    let mut s = w.avatars().sheet[a as usize];
    s.inventory.bag[0] = Some(item(500));
    w.set_sheet(a, &s);
    Rig { w, a, clerk, smith }
}

fn result_of(w: &ZoneWorld, a: u16, code: u16) -> (u8, u32) {
    w.events()
        .iter()
        .find(|e| e.kind == ZoneEventKind::OpResult && e.actor == a && e.value as u16 == code)
        .map(|e| (e.flags, e.a as u32))
        .expect("an OpResult event")
}

fn run(w: &mut ZoneWorld, a: u16, kind: ZoneCommandKind, code: u16) -> (u8, u32) {
    w.apply(&[ZoneCommand { avatar: a, kind }]);
    w.tick();
    result_of(w, a, code)
}

fn market(r: &mut Rig, op: MarketOp) -> (u8, u32) {
    let code = op.code();
    run(&mut r.w, r.a, ZoneCommandKind::Market(op), code)
}

fn gold(r: &Rig) -> u32 {
    r.w.goods(r.a).unwrap().gold
}

fn drain(r: &mut Rig) -> Vec<MarketEntry> {
    let mut out = [MarketEntry::default(); 8];
    let n = r.w.drain_market(r.a, &mut out);
    out[..n].to_vec()
}

#[test]
fn listing_takes_the_item_and_the_fee_and_writes_the_save_entry() {
    let mut r = setup(100);
    let clerk = r.clerk;
    let (res, fee) = market(
        &mut r,
        MarketOp::List {
            npc: clerk,
            bag: 0,
            price: 1_000,
        },
    );
    assert_eq!((res, fee), (OpResult::Ok as u8, listing_fee(1_000)));
    assert_eq!(gold(&r), 100 - 20);
    assert!(r.w.avatars().sheet[r.a as usize].inventory.bag[0].is_none());
    assert_eq!(r.w.market_open(r.a), 1);
    let e = drain(&mut r);
    assert_eq!(e.len(), 1);
    assert_eq!(
        (e[0].kind, e[0].price, e[0].fee),
        (MarketKind::List, 1_000, 20)
    );
    assert_eq!(e[0].item.map(|i| i.uid), Some(500));
    assert_eq!(&e[0].listing[..8], b"rbmarket");
    assert!(drain(&mut r).is_empty(), "drained once");
}

#[test]
fn a_refused_op_changes_nothing() {
    // Wrong NPC, a bad price, a bound item, no gold for the fee, the limit, a red name.
    let mut r = setup(5);
    let smith = r.smith;
    let list = |npc, price| MarketOp::List { npc, bag: 0, price };
    assert_eq!(
        market(&mut r, list(smith, 100)).0,
        OpResult::WrongVendor as u8
    );
    let clerk = r.clerk;
    assert_eq!(market(&mut r, list(clerk, 0)).0, OpResult::BadPrice as u8);
    assert_eq!(
        market(&mut r, list(clerk, 2_000_000_000)).0,
        OpResult::BadPrice as u8
    );
    assert_eq!(market(&mut r, list(clerk, 100)).0, OpResult::NoGold as u8);
    let mut s = r.w.avatars().sheet[r.a as usize];
    s.inventory.bag[0].as_mut().unwrap().bound = true;
    r.w.set_sheet(r.a, &s);
    let mut g = Goods::new();
    g.gold = 1_000;
    r.w.set_goods(r.a, &g);
    assert_eq!(market(&mut r, list(clerk, 100)).0, OpResult::Bound as u8);
    s.inventory.bag[0].as_mut().unwrap().bound = false;
    r.w.set_sheet(r.a, &s);
    r.w.set_market_open(r.a, MAX_LISTINGS);
    assert_eq!(
        market(&mut r, list(clerk, 100)).0,
        OpResult::TooManyListings as u8
    );
    r.w.set_market_open(r.a, 0);
    let mut q = *r.w.quests(r.a).unwrap();
    q.pk_points = 3;
    r.w.set_quests(r.a, &q);
    assert_eq!(market(&mut r, list(clerk, 100)).0, OpResult::Outlaw as u8);
    assert_eq!(gold(&r), 1_000);
    assert!(r.w.avatars().sheet[r.a as usize].inventory.bag[0].is_some());
    assert!(drain(&mut r).is_empty());
}

#[test]
fn a_buy_holds_the_gold_and_a_cancel_asks_for_the_item() {
    let mut r = setup(1_000);
    let clerk = r.clerk;
    let listing = [7; 16];
    let (res, held) = market(
        &mut r,
        MarketOp::Buy {
            npc: clerk,
            listing,
            price: 600,
        },
    );
    assert_eq!((res, held), (OpResult::Ok as u8, 600));
    assert_eq!(gold(&r), 400);
    let (res, _) = market(
        &mut r,
        MarketOp::Buy {
            npc: clerk,
            listing,
            price: 600,
        },
    );
    assert_eq!(res, OpResult::NoGold as u8, "the purse never goes below 0");
    assert_eq!(
        market(
            &mut r,
            MarketOp::Cancel {
                npc: clerk,
                listing
            }
        )
        .0,
        OpResult::Ok as u8
    );
    let e = drain(&mut r);
    assert_eq!(e.len(), 2);
    assert_eq!(
        (e[0].kind, e[0].price, e[0].listing),
        (MarketKind::Buy, 600, listing)
    );
    assert_ne!(e[0].hold, 0);
    assert_eq!(e[1].kind, MarketKind::Cancel);
}

#[test]
fn mail_is_delivered_once_and_taken_into_the_bag() {
    let mut r = setup(10);
    let mut m = MailDelivery {
        id: [9; 16],
        kind: 1,
        gold: 40,
        ..MailDelivery::EMPTY
    };
    m.items[0] = Some(item(900));
    m.items[1] = Some(item(901));
    assert!(r.w.deliver_mail(r.a, &m));
    assert!(!r.w.deliver_mail(r.a, &m), "deduplicated by id");
    r.w.tick();
    let take = MailOp::Take {
        npc: r.clerk,
        mail: [9; 16],
    };
    // A full bag refuses it and keeps the mail.
    let full = r.w.avatars().sheet[r.a as usize];
    let mut s = full;
    for (k, slot) in s.inventory.bag.iter_mut().enumerate() {
        *slot = Some(item(2_000 + k as u64));
    }
    r.w.set_sheet(r.a, &s);
    let (res, _) = run(&mut r.w, r.a, ZoneCommandKind::Mail(take), OP_MAIL_TAKE);
    assert_eq!(res, OpResult::BagFull as u8);
    r.w.set_sheet(r.a, &full);
    let (res, got) = run(&mut r.w, r.a, ZoneCommandKind::Mail(take), OP_MAIL_TAKE);
    assert_eq!((res, got), (OpResult::Ok as u8, 40));
    assert_eq!(gold(&r), 50);
    let bag = &r.w.avatars().sheet[r.a as usize].inventory.bag;
    assert!(bag.iter().flatten().any(|i| i.uid == 900));
    assert!(bag.iter().flatten().any(|i| i.uid == 901));
    let mut out = [MailClaim::default(); 8];
    let n = r.w.drain_mail_claims(r.a, &mut out);
    assert_eq!(n, 1);
    assert_eq!((out[0].id, out[0].gold), ([9; 16], 40));
    assert_eq!(out[0].uids(), [900, 901]);
    // Taken: a second take finds nothing, and a late notice of it is ignored.
    let (res, _) = run(&mut r.w, r.a, ZoneCommandKind::Mail(take), OP_MAIL_TAKE);
    assert_eq!(res, OpResult::NoMail as u8);
    assert!(!r.w.deliver_mail(r.a, &m));
    assert_eq!(gold(&r), 50);
    assert_eq!(MAIL_ITEMS, 8);
}

#[test]
fn an_arriving_mail_tells_the_client() {
    let mut r = setup(0);
    let m = MailDelivery {
        id: [3; 16],
        kind: 0,
        gold: 920,
        ..MailDelivery::EMPTY
    };
    r.w.tick();
    assert!(r.w.deliver_mail(r.a, &m));
    assert!(
        r.w.events()
            .iter()
            .any(|e| e.kind == ZoneEventKind::OpResult && e.value as u16 == OP_MAIL_ARRIVED)
    );
    assert_eq!(r.w.mailbox(r.a).unwrap().len(), 1);
}

#[test]
fn market_and_mail_ticks_do_not_allocate() {
    let mut r = setup(1_000_000);
    let mut m = MailDelivery {
        id: [5; 16],
        gold: 1,
        ..MailDelivery::EMPTY
    };
    m.items[0] = Some(item(700));
    r.w.deliver_mail(r.a, &m);
    let cmds = [
        ZoneCommand {
            avatar: r.a,
            kind: ZoneCommandKind::Market(MarketOp::List {
                npc: r.clerk,
                bag: 0,
                price: 50,
            }),
        },
        ZoneCommand {
            avatar: r.a,
            kind: ZoneCommandKind::Market(MarketOp::Buy {
                npc: r.clerk,
                listing: [1; 16],
                price: 50,
            }),
        },
        ZoneCommand {
            avatar: r.a,
            kind: ZoneCommandKind::Mail(MailOp::Take {
                npc: r.clerk,
                mail: [5; 16],
            }),
        },
    ];
    r.w.tick();
    let info = measure(|| {
        r.w.apply(&cmds);
        r.w.tick();
    });
    assert_eq!(info.count_total, 0, "market tick allocated: {info:?}");
    assert_eq!(result_of(&r.w, r.a, OP_MAIL_TAKE).0, OpResult::Ok as u8);
}

/// A season reward mail (P26) grants its title when taken, once.
#[test]
fn a_title_mail_grants_its_title_when_taken() {
    let mut r = setup(10);
    let title = db().titles.find("walker").unwrap();
    let m = MailDelivery {
        id: [7; 16],
        kind: 4,
        title: title as u16,
        ..MailDelivery::EMPTY
    };
    assert!(!r.w.quests(r.a).unwrap().titles.has(title));
    assert!(r.w.deliver_mail(r.a, &m));
    r.w.tick();
    let take = MailOp::Take {
        npc: r.clerk,
        mail: [7; 16],
    };
    let (res, got) = run(&mut r.w, r.a, ZoneCommandKind::Mail(take), OP_MAIL_TAKE);
    assert_eq!((res, got), (OpResult::Ok as u8, 0));
    assert!(r.w.quests(r.a).unwrap().titles.has(title));
    let mut out = [MailClaim::default(); 8];
    assert_eq!(r.w.drain_mail_claims(r.a, &mut out), 1);
    assert_eq!(out[0].id, [7; 16]);
}
