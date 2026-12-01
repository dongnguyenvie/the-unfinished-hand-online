//! Direct trade (MMO P20, `docs/specs/mmo.md` §13.7, §16.2): open → offer → lock → confirm →
//! commit in one tick, and every way a trade must refuse to move anything: bound items, items
//! moved or sold after the offer (the dupe attempts), changes after a lock, range, death, a
//! full bag, gold that is gone. No allocation per tick.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::LazyLock;

use allocation_counter::measure;
use rb_sim_content::common::Rarity;
use rb_sim_content::ids::ClassId;
use rb_sim_content::{Content, ContentDb};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::items::ItemInstance;
use rb_sim_world::zone::systems::trade::{TRADE_RANGE, TradeOp, TradeResult, trade_event};
use rb_sim_world::zone::systems::vendors::InvOp;
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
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

fn sheet(class: &str) -> CharacterSheet {
    let cid = ClassId(db().classes.find(class).unwrap() as u16);
    let mut rng = Pcg32::new(1, 1);
    let mut uid = 1;
    CharacterSheet::new_starter(db(), cid, &mut rng, &mut uid)
}

/// Two avatars side by side, each with an unbound item in bag slot 0 (uids 1001 and 2001)
/// and 500 gold.
fn pair() -> (ZoneWorld, u16, u16) {
    let mut w = ZoneWorld::new(
        ZoneConfig {
            spawning: false,
            ..ZoneConfig::overworld(9)
        },
        db(),
        RECT.clone(),
    )
    .unwrap();
    // The town square of the rect: walkable and safe.
    let a = w.join_avatar(&sheet("warden"), 0.0, 0.0).unwrap();
    let b = w.join_avatar(&sheet("strider"), 1.0, 0.0).unwrap();
    for (s, uid) in [(a, 1001), (b, 2001)] {
        let mut sh = w.avatars().sheet[usize::from(s)];
        let base = db().classes.get(sh.class_id.index()).unwrap().gear[0];
        sh.inventory.bag = [None; 33];
        sh.inventory.bag[0] = Some(ItemInstance::new(uid, base, Rarity::Magic, 5));
        w.set_sheet(s, &sh);
        let mut g = *w.goods(s).unwrap();
        g.gold = 500;
        w.set_goods(s, &g);
    }
    (w, a, b)
}

fn op(w: &mut ZoneWorld, a: u16, op: TradeOp) {
    w.apply(&[ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::Trade(op),
    }]);
}

/// Trade events of the last tick as `(actor, value, flags)`.
fn trade_events(w: &ZoneWorld) -> Vec<(u16, u32, u8)> {
    w.events()
        .iter()
        .filter(|e| e.kind == ZoneEventKind::Trade)
        .map(|e| (e.actor, e.value, e.flags))
        .collect()
}

fn uids(w: &ZoneWorld, a: u16) -> Vec<u64> {
    w.avatars().sheet[usize::from(a)]
        .inventory
        .bag
        .iter()
        .flatten()
        .map(|i| i.uid)
        .collect()
}

fn gold(w: &ZoneWorld, a: u16) -> u32 {
    w.goods(a).unwrap().gold
}

/// Opens a table and puts item 0 and `ga`/`gb` gold on both sides, locked.
fn locked(w: &mut ZoneWorld, a: u16, b: u16, ga: u32, gb: u32) {
    op(w, a, TradeOp::Open { with: b });
    w.tick();
    op(w, b, TradeOp::Open { with: a });
    w.tick();
    assert_eq!(w.trade_table(a).unwrap().partner, b);
    for (s, g) in [(a, ga), (b, gb)] {
        op(w, s, TradeOp::Offer { bag: 0 });
        op(w, s, TradeOp::Gold { amount: g });
    }
    w.tick();
    // Locks after both offers: an offer change unlocks both sides.
    op(w, a, TradeOp::Lock);
    op(w, b, TradeOp::Lock);
    w.tick();
    assert!(w.trade_table(a).unwrap().locked && w.trade_table(b).unwrap().locked);
}

fn confirm_both(w: &mut ZoneWorld, a: u16, b: u16) {
    op(w, a, TradeOp::Confirm);
    op(w, b, TradeOp::Confirm);
    w.tick();
}

/// Every uid of both avatars, sorted: what exists before must exist after, once.
fn all_uids(w: &ZoneWorld, a: u16, b: u16) -> Vec<u64> {
    let mut v = uids(w, a);
    v.extend(uids(w, b));
    v.sort_unstable();
    v
}

#[test]
fn a_confirmed_trade_swaps_items_and_gold_in_one_tick() {
    let (mut w, a, b) = pair();
    let before = all_uids(&w, a, b);
    locked(&mut w, a, b, 100, 30);
    confirm_both(&mut w, a, b);
    assert_eq!(uids(&w, a), vec![2001]);
    assert_eq!(uids(&w, b), vec![1001]);
    assert_eq!((gold(&w, a), gold(&w, b)), (430, 570));
    assert_eq!(all_uids(&w, a, b), before, "no item made or lost");
    let c = w.trade_commits();
    assert_eq!(c.len(), 1);
    assert_eq!((c[0].a.avatar, c[0].b.avatar), (a, b));
    assert_eq!((c[0].a.items(), c[0].b.items()), (&[1001][..], &[2001][..]));
    assert_eq!((c[0].a.gold, c[0].b.gold), (100, 30));
    assert_ne!(c[0].id, 0);
    let done: Vec<_> = trade_events(&w)
        .into_iter()
        .filter(|e| e.1 == trade_event::DONE)
        .collect();
    assert_eq!(done.len(), 2);
    // The table is closed: confirming again moves nothing.
    confirm_both(&mut w, a, b);
    assert!(w.trade_commits().is_empty());
    assert_eq!(uids(&w, a), vec![2001]);
}

#[test]
fn one_confirm_or_no_lock_commits_nothing() {
    let (mut w, a, b) = pair();
    locked(&mut w, a, b, 0, 0);
    op(&mut w, a, TradeOp::Confirm);
    w.tick();
    assert!(w.trade_commits().is_empty());
    assert_eq!(uids(&w, a), vec![1001]);

    // An offer change after a confirm unlocks both: the other side must look again.
    op(&mut w, b, TradeOp::Unlock);
    w.tick();
    op(&mut w, b, TradeOp::Gold { amount: 1 });
    op(&mut w, b, TradeOp::Confirm);
    w.tick();
    assert!(!w.trade_table(a).unwrap().locked);
    assert!(!w.trade_table(a).unwrap().confirmed);
    assert!(
        trade_events(&w).iter().any(|e| e.0 == b
            && e.1 == trade_event::REFUSED
            && e.2 == TradeResult::NotLocked as u8)
    );
}

#[test]
fn bound_items_never_go_on_the_table() {
    let (mut w, a, b) = pair();
    let mut sh = w.avatars().sheet[usize::from(a)];
    sh.inventory.bag[0].as_mut().unwrap().bound = true;
    w.set_sheet(a, &sh);
    op(&mut w, a, TradeOp::Open { with: b });
    w.tick();
    op(&mut w, b, TradeOp::Open { with: a });
    w.tick();
    op(&mut w, a, TradeOp::Offer { bag: 0 });
    w.tick();
    assert!(w.trade_table(a).unwrap().offer.bags().is_empty());
    assert!(
        trade_events(&w)
            .iter()
            .any(|e| e.1 == trade_event::REFUSED && e.2 == TradeResult::Bound as u8)
    );
}

/// The dupe attempt: offer an item, then move it out of the offered slot (or swap another
/// item in) before both confirm. The commit sees the slot changed and cancels whole.
#[test]
fn an_offered_item_that_moved_cancels_the_trade() {
    let (mut w, a, b) = pair();
    let before = all_uids(&w, a, b);
    locked(&mut w, a, b, 0, 0);
    // Moves the offered item to slot 5 in the same tick as the confirms.
    w.apply(&[
        ZoneCommand {
            avatar: a,
            kind: ZoneCommandKind::Inventory(InvOp::Move { from: 0, to: 5 }),
        },
        ZoneCommand {
            avatar: a,
            kind: ZoneCommandKind::Trade(TradeOp::Confirm),
        },
        ZoneCommand {
            avatar: b,
            kind: ZoneCommandKind::Trade(TradeOp::Confirm),
        },
    ]);
    w.tick();
    assert!(w.trade_commits().is_empty());
    assert!(
        trade_events(&w)
            .iter()
            .any(|e| e.1 == trade_event::CANCELLED && e.2 == TradeResult::Changed as u8)
    );
    assert_eq!(all_uids(&w, a, b), before, "nothing moved");
    assert_eq!(uids(&w, b), vec![2001]);
    assert!(w.trade_table(a).unwrap().partner == rb_sim_world::zone::NONE);
}

/// The swap attempt: offer a +5 item, let the partner see it and confirm, then take the
/// upgrade (or a gem) off before the commit. The uid is the same, but the item is not.
#[test]
fn an_offered_item_changed_after_the_offer_cancels_the_trade() {
    let (mut w, a, b) = pair();
    let mut sh = w.avatars().sheet[usize::from(a)];
    sh.inventory.bag[0].as_mut().unwrap().upgrade = 5;
    w.set_sheet(a, &sh);
    locked(&mut w, a, b, 0, 0);
    let mut sh = w.avatars().sheet[usize::from(a)];
    sh.inventory.bag[0].as_mut().unwrap().upgrade = 0;
    w.set_sheet(a, &sh);
    confirm_both(&mut w, a, b);
    assert!(w.trade_commits().is_empty());
    assert!(
        trade_events(&w)
            .iter()
            .any(|e| e.1 == trade_event::CANCELLED && e.2 == TradeResult::Changed as u8)
    );
    assert_eq!(uids(&w, a), vec![1001]);
    assert_eq!(uids(&w, b), vec![2001]);
}

/// Only the "new" mark may change: looking at the bag does not cancel a trade.
#[test]
fn the_new_mark_alone_does_not_cancel_the_trade() {
    let (mut w, a, b) = pair();
    let mut sh = w.avatars().sheet[usize::from(a)];
    sh.inventory.bag[0].as_mut().unwrap().fresh = true;
    w.set_sheet(a, &sh);
    locked(&mut w, a, b, 0, 0);
    let mut sh = w.avatars().sheet[usize::from(a)];
    sh.inventory.bag[0].as_mut().unwrap().fresh = false;
    w.set_sheet(a, &sh);
    confirm_both(&mut w, a, b);
    assert_eq!(uids(&w, a), vec![2001]);
    assert_eq!(uids(&w, b), vec![1001]);
}

/// Another dupe attempt: a discarded offered item (it becomes a ground drop) must not also
/// reach the other bag.
#[test]
fn an_offered_item_that_was_discarded_cancels_the_trade() {
    let (mut w, a, b) = pair();
    locked(&mut w, a, b, 0, 0);
    w.apply(&[ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::Inventory(InvOp::Discard { bag: 0 }),
    }]);
    w.tick();
    confirm_both(&mut w, a, b);
    assert!(w.trade_commits().is_empty());
    assert_eq!(uids(&w, b), vec![2001], "the discarded item did not arrive");
    assert!(w.drops().iter().any(|d| matches!(
        d.payload,
        rb_sim_world::zone::systems::loot::DropPayload::Item(i) if i.uid == 1001
    )));
}

#[test]
fn gold_spent_after_the_offer_cancels_the_trade() {
    let (mut w, a, b) = pair();
    locked(&mut w, a, b, 400, 0);
    let mut g = *w.goods(a).unwrap();
    g.gold = 100;
    w.set_goods(a, &g);
    confirm_both(&mut w, a, b);
    assert!(w.trade_commits().is_empty());
    assert_eq!((gold(&w, a), gold(&w, b)), (100, 500));
    // And gold beyond the purse is refused at the offer.
    op(&mut w, a, TradeOp::Open { with: b });
    w.tick();
    op(&mut w, b, TradeOp::Open { with: a });
    op(&mut w, a, TradeOp::Gold { amount: 101 });
    w.tick();
    assert_eq!(w.trade_table(a).unwrap().offer.gold, 0);
}

#[test]
fn a_full_bag_cancels_the_trade() {
    let (mut w, a, b) = pair();
    // b gives its item but a's bag has no slot for it once a's own offer (nothing) leaves.
    let mut sh = w.avatars().sheet[usize::from(a)];
    let base = sh.inventory.bag[0].unwrap().base;
    for (k, s) in sh.inventory.bag.iter_mut().enumerate() {
        *s = Some(ItemInstance::new(5000 + k as u64, base, Rarity::Common, 1));
    }
    w.set_sheet(a, &sh);
    op(&mut w, a, TradeOp::Open { with: b });
    w.tick();
    op(&mut w, b, TradeOp::Open { with: a });
    w.tick();
    op(&mut w, b, TradeOp::Offer { bag: 0 });
    op(&mut w, a, TradeOp::Lock);
    op(&mut w, b, TradeOp::Lock);
    w.tick();
    confirm_both(&mut w, a, b);
    assert!(w.trade_commits().is_empty());
    assert_eq!(uids(&w, b), vec![2001]);
    assert!(
        trade_events(&w)
            .iter()
            .any(|e| e.1 == trade_event::CANCELLED && e.2 == TradeResult::BagFull as u8)
    );
}

#[test]
fn walking_away_or_leaving_closes_the_table() {
    let (mut w, a, b) = pair();
    op(&mut w, a, TradeOp::Open { with: b });
    w.tick();
    op(&mut w, b, TradeOp::Open { with: a });
    w.tick();
    // Too far to open in the first place.
    let (mut w2, c, d) = pair();
    let mut far = w2.avatars().sheet[usize::from(d)];
    far.level = far.level.max(1);
    w2.leave(d);
    let d = w2.join_avatar(&far, TRADE_RANGE + 4.0, 0.0).unwrap();
    op(&mut w2, c, TradeOp::Open { with: d });
    w2.tick();
    assert!(
        trade_events(&w2)
            .iter()
            .any(|e| e.1 == trade_event::REFUSED && e.2 == TradeResult::TooFar as u8)
    );
    // A leaving partner closes the open table.
    w.leave(b);
    w.tick();
    assert_eq!(w.trade_table(a).unwrap().partner, rb_sim_world::zone::NONE);
    assert_eq!(uids(&w, a), vec![1001]);
}

#[test]
fn trading_allocates_nothing_per_tick() {
    let (mut w, a, b) = pair();
    // Warm up the event and queue buffers.
    locked(&mut w, a, b, 1, 1);
    confirm_both(&mut w, a, b);
    let info = measure(|| {
        for _ in 0..20 {
            locked(&mut w, a, b, 1, 1);
            confirm_both(&mut w, a, b);
        }
    });
    assert_eq!(info.count_total, 0, "trade allocated: {info:?}");
}
