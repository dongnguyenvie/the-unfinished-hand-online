//! P21 (`docs/specs/mmo.md` §13.7, M17): the marketplace and mail settled inside the save
//! transaction, on Postgres (`TEST_DATABASE_URL`, skipped when unset).
//!
//! - two buyers racing one listing: one gets the item, the other its gold back, never both;
//! - a crash between the list and its save (the save of a fenced lease) lists nothing and
//!   loses nothing;
//! - a mail is claimed once: a replay is stale, a second claim gives nothing;
//! - cancel and the expiry job send the item back by mail;
//! - a later save that runs first waits for the one carrying a market op or a claim (T1);
//! - a transaction that dies part way settles nothing, and the redelivery settles once (T1);
//! - the notices `mmo:mail:<character_id>` go out after the commit, with the mail.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use rb_game_ticket::mmo::{
    CharacterSaveDto, ItemDto, MailClaimDto, MailDto, MailNoticeDto, MarketOpDto, PkKillDto, Place,
    SaveReason, UID_BLOCK_KEY, mail_channel, sale_proceeds,
};
use rb_infra_cache::Cache;
use rb_infra_cache::memory::MemoryCache;
use rb_infra_events::MemoryOutbox;
use rb_infra_pubsub::PubSub;
use rb_infra_pubsub::memory::MemoryPubSub;
use rb_kernel_core::FixedClock;
use rb_kernel_db::Db;
use rb_kernel_http::Guards;
use rb_mod_characters::app::{CreateCharacter, SaveOutcome, UseCases};
use rb_mod_characters::domain::listing_fee;
use rb_mod_characters::infra::{CachePresence, CacheUids, PgStore, PubSubMailBus};
use uuid::Uuid;

/// One account with its use cases; every rig of a test shares the cache, the bus and the pool.
struct Rig {
    cases: UseCases,
    user: Uuid,
}

struct World {
    db: Db,
    cache: Arc<dyn Cache>,
    bus: Arc<MemoryPubSub>,
}

impl World {
    async fn new() -> Option<Self> {
        let db = rb_kernel_testkit::migrated_db().await?;
        let cache: Arc<dyn Cache> = Arc::new(MemoryCache::new(10_000));
        let start = u64::from(Uuid::new_v4().as_u128() as u32 >> 9) + 1;
        cache
            .set(UID_BLOCK_KEY, start.to_string().as_bytes(), Duration::ZERO)
            .await
            .unwrap();
        Some(Self {
            db,
            cache,
            bus: Arc::new(MemoryPubSub::new(64)),
        })
    }

    fn rig(&self) -> Rig {
        Rig {
            cases: UseCases::new(
                Arc::new(PgStore),
                Arc::new(CacheUids::new(self.cache.clone())),
                Arc::new(CachePresence(self.cache.clone())),
                Arc::new(MemoryOutbox::new(None)),
                self.db.clone(),
                Arc::new(FixedClock::new(Utc::now())),
                Arc::new(Guards::new()),
            )
            .with_mail_bus(Arc::new(PubSubMailBus(self.bus.clone()))),
            user: Uuid::now_v7(),
        }
    }

    async fn i64(&self, sql: &str, args: &[&str]) -> i64 {
        let args: Vec<rb_kernel_testkit::Arg<'_>> = args.iter().map(|a| (*a).into()).collect();
        rb_kernel_testkit::fetch_i64(&self.db, sql, &args).await
    }

    /// Rows that hold `uid`: exactly 1 for an item that exists.
    async fn holders(&self, uid: u64) -> i64 {
        self.i64(
            "SELECT count(*) FROM items WHERE uid = $1::bigint",
            &[&uid.to_string()],
        )
        .await
    }

    async fn listing_status(&self, listing: Uuid) -> i64 {
        self.i64(
            "SELECT coalesce((SELECT status::bigint FROM market_listings WHERE id = $1::uuid), -1)",
            &[&listing.to_string()],
        )
        .await
    }
}

fn unique_name() -> String {
    let id = Uuid::new_v4();
    let letters: String = id.as_bytes()[..10]
        .iter()
        .map(|b| char::from(b'a' + b % 26))
        .collect();
    format!("T{letters}")
}

fn fresh_uid() -> u64 {
    (u64::from(Uuid::new_v4().as_u128() as u32) << 20) | 9
}

impl Rig {
    async fn warden(&self) -> Uuid {
        self.cases
            .create(
                &self.user.to_string(),
                CreateCharacter {
                    name: &unique_name(),
                    class: "warden",
                    tunic: "tunic_brick",
                    hair: "hair_ink",
                    face: "",
                    hair_style: "",
                    cloak: "",
                    seasonal: false,
                },
            )
            .await
            .unwrap()
            .id
    }

    /// The lease as `/enter` takes it: the new epoch.
    async fn lease(&self, id: Uuid) -> u64 {
        self.cases
            .lease_alone(self.user, id, None)
            .await
            .unwrap()
            .character
            .lease_epoch
    }

    /// The character as a lease loads it (items, mail, open listings).
    async fn loaded(&self, id: Uuid) -> rb_game_ticket::mmo::CharacterDto {
        self.cases
            .lease_alone(self.user, id, None)
            .await
            .unwrap()
            .character
    }

    /// A save of the character as stored, at `(epoch, seq)`.
    async fn save(&self, id: Uuid, epoch: u64, seq: u64) -> CharacterSaveDto {
        let row = self
            .cases
            .get(&self.user.to_string(), &id.to_string())
            .await
            .unwrap();
        let doc = self
            .cases
            .export_member(&self.user.to_string())
            .await
            .unwrap();
        let c = doc["characters"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == id.hyphenated().to_string())
            .unwrap()
            .clone();
        let items: Vec<ItemDto> = serde_json::from_value(c["items"].clone()).unwrap();
        CharacterSaveDto {
            character_id: id.hyphenated().to_string(),
            epoch,
            seq,
            requires_seq: 0,
            reason: SaveReason::Priority,
            state: row.state,
            items,
            stash: Vec::new(),
            quests: Vec::new(),
            ledger: Vec::new(),
            pk_kills: Vec::new(),
            cup_points: 0,
            reputation: None,
            vendettas: Vec::new(),
            saved_unix_ms: 0,
            market: Vec::new(),
            mail_claims: Vec::new(),
        }
    }

    async fn gold(&self, id: Uuid) -> u64 {
        self.cases
            .get(&self.user.to_string(), &id.to_string())
            .await
            .unwrap()
            .state
            .gold
    }

    async fn mail(&self, id: Uuid) -> Vec<MailDto> {
        self.cases
            .mail_of(&self.user.to_string(), &id.to_string())
            .await
            .unwrap()
    }

    async fn apply(&self, s: &CharacterSaveDto) -> SaveOutcome {
        self.cases.apply_save(s).await.unwrap()
    }
}

/// A seller with an unbound item `u` in its bag and 500 gold, at seq 1 of its lease.
struct Seller {
    rig: Rig,
    id: Uuid,
    epoch: u64,
    u: ItemDto,
}

impl Seller {
    async fn new(w: &World) -> Self {
        let rig = w.rig();
        let id = rig.warden().await;
        let epoch = rig.lease(id).await;
        let mut s = rig.save(id, epoch, 1).await;
        let mut u = s.items[0].clone();
        u.uid = fresh_uid();
        u.bound = false;
        u.place = Place::Bag;
        u.slot = 3;
        s.items.push(u.clone());
        s.state.gold = 500;
        assert_eq!(rig.apply(&s).await, SaveOutcome::Applied);
        Self { rig, id, epoch, u }
    }

    /// The save at `seq` that lists `u` for `price` (as the sim writes it: the item left the
    /// bag, the fee left the purse).
    async fn list_save(&self, seq: u64, listing: Uuid, price: u64) -> CharacterSaveDto {
        let mut s = self.rig.save(self.id, self.epoch, seq).await;
        s.items.retain(|i| i.uid != self.u.uid);
        s.state.gold -= listing_fee(price);
        let mut item = self.u.clone();
        item.place = Place::Escrow;
        item.slot = 0;
        s.market = vec![MarketOpDto::List {
            listing: listing.to_string(),
            item: Box::new(item),
            price,
            fee: listing_fee(price),
            slot_kind: 1,
            power: 10,
        }];
        s
    }
}

/// A buyer with `gold` at seq 1 of its lease.
async fn buyer(w: &World, gold: u64) -> (Rig, Uuid, u64) {
    let rig = w.rig();
    let id = rig.warden().await;
    let e = rig.lease(id).await;
    let mut s = rig.save(id, e, 1).await;
    s.state.gold = gold;
    assert_eq!(rig.apply(&s).await, SaveOutcome::Applied);
    (rig, id, e)
}

/// The buyer's save at seq 2: `price` went into a hold for `listing`.
async fn buy_save(rig: &Rig, id: Uuid, e: u64, listing: Uuid, price: u64) -> CharacterSaveDto {
    let mut s = rig.save(id, e, 2).await;
    s.state.gold -= price;
    s.market = vec![MarketOpDto::Buy {
        hold: fresh_uid(),
        listing: listing.to_string(),
        price,
    }];
    s
}

#[tokio::test]
async fn two_buyers_racing_one_listing_get_one_item_and_one_refund() {
    let Some(w) = World::new().await else { return };
    for round in 0..4 {
        let seller = Seller::new(&w).await;
        let listing = Uuid::now_v7();
        let price = 1_000;
        let s = seller.list_save(2, listing, price).await;
        assert_eq!(seller.rig.apply(&s).await, SaveOutcome::Applied);
        assert_eq!(w.listing_status(listing).await, 0, "open");
        assert_eq!(seller.rig.gold(seller.id).await, 500 - listing_fee(price));

        let (r1, b1, e1) = buyer(&w, 2_000).await;
        let (r2, b2, e2) = buyer(&w, 2_000).await;
        let s1 = buy_save(&r1, b1, e1, listing, price).await;
        let s2 = buy_save(&r2, b2, e2, listing, price).await;
        // Both saves settle at the same time, each in its own transaction.
        let (o1, o2) = tokio::join!(r1.cases.apply_save(&s1), r2.cases.apply_save(&s2));
        assert_eq!(o1.unwrap(), SaveOutcome::Applied, "round {round}");
        assert_eq!(o2.unwrap(), SaveOutcome::Applied, "round {round}");

        assert_eq!(w.listing_status(listing).await, 1, "sold once");
        let (m1, m2) = (r1.mail(b1).await, r2.mail(b2).await);
        let got = |m: &[MailDto]| {
            m.iter()
                .any(|m| m.items.iter().any(|i| i.uid == seller.u.uid))
        };
        let refunded = |m: &[MailDto]| m.iter().any(|m| m.kind == 3 && m.gold == price);
        assert!(
            got(&m1) ^ got(&m2),
            "exactly one buyer gets the item: {m1:?} {m2:?}"
        );
        assert!(
            (got(&m1) && refunded(&m2)) || (got(&m2) && refunded(&m1)),
            "the other gets its gold back"
        );
        assert!(!(refunded(&m1) && refunded(&m2)));
        assert_eq!(w.holders(seller.u.uid).await, 1, "the item exists once");
        // Both holds left the purses; the loser's comes back by mail.
        assert_eq!(r1.gold(b1).await + r2.gold(b2).await, 2_000);
        let sale = seller.rig.mail(seller.id).await;
        assert_eq!(sale.len(), 1);
        assert_eq!((sale[0].kind, sale[0].gold), (0, sale_proceeds(price)));
        assert_eq!(sale_proceeds(price), 920, "8 % tax");
    }
}

#[tokio::test]
async fn a_crash_between_list_and_save_lists_nothing_and_loses_nothing() {
    let Some(w) = World::new().await else { return };
    let seller = Seller::new(&w).await;
    let listing = Uuid::now_v7();
    // The sim listed the item, then the node crashed before the save landed: the next entry
    // bumps the epoch (M7) and loads the character as it was.
    let s = seller.list_save(2, listing, 700).await;
    let loaded = seller.rig.loaded(seller.id).await;
    assert!(
        loaded.items.iter().any(|i| i.uid == seller.u.uid),
        "still in the bag"
    );
    assert_eq!(loaded.state.gold, 500, "the fee was never taken");
    assert_eq!(loaded.market_open, 0);
    // The dead node's save reaches the worker afterwards: stale, nothing happens.
    assert_eq!(seller.rig.apply(&s).await, SaveOutcome::Stale);
    assert_eq!(w.listing_status(listing).await, -1, "no listing");
    assert_eq!(w.holders(seller.u.uid).await, 1);
    assert_eq!(
        w.i64(
            "SELECT owner_kind::bigint FROM items WHERE uid = $1::bigint",
            &[&seller.u.uid.to_string()]
        )
        .await,
        0,
        "still the character's"
    );
    assert_eq!(seller.rig.gold(seller.id).await, 500);

    // A crash right after the save: the listing and the escrow are there, exactly once, and
    // the next entry knows about the listing.
    let e = seller.rig.lease(seller.id).await;
    let seller = Seller { epoch: e, ..seller };
    let s = seller.list_save(1, listing, 700).await;
    assert_eq!(seller.rig.apply(&s).await, SaveOutcome::Applied);
    assert_eq!(seller.rig.apply(&s).await, SaveOutcome::Stale, "a replay");
    assert_eq!(w.listing_status(listing).await, 0);
    let loaded = seller.rig.loaded(seller.id).await;
    assert!(loaded.items.iter().all(|i| i.uid != seller.u.uid));
    assert_eq!(loaded.market_open, 1);
    assert_eq!(loaded.state.gold, 500 - listing_fee(700));
    assert_eq!(w.holders(seller.u.uid).await, 1);
}

#[tokio::test]
async fn a_bought_item_arrives_by_mail_and_is_claimed_once() {
    let Some(w) = World::new().await else { return };
    let seller = Seller::new(&w).await;
    let listing = Uuid::now_v7();
    let s = seller.list_save(2, listing, 300).await;
    assert_eq!(seller.rig.apply(&s).await, SaveOutcome::Applied);
    let (rb, b, e) = buyer(&w, 1_000).await;
    let mut notices = w
        .bus
        .subscribe(&mail_channel(&b.hyphenated().to_string()))
        .await
        .unwrap();
    assert_eq!(
        rb.apply(&buy_save(&rb, b, e, listing, 300).await).await,
        SaveOutcome::Applied
    );

    // The node of the online buyer hears about the purchase after the commit, with the item.
    let msg = tokio::time::timeout(Duration::from_secs(5), notices.recv())
        .await
        .expect("notice")
        .unwrap();
    let notice: MailNoticeDto = serde_json::from_slice(&msg.payload).unwrap();
    let mail = notice.mail.unwrap();
    assert_eq!(mail.kind, 1);
    assert_eq!(mail.items[0].uid, seller.u.uid);
    assert_eq!(rb.mail(b).await, vec![mail.clone()]);

    // Taking it at a mailbox: the item is in the bag of the claim save.
    let claim = MailClaimDto {
        mail_id: mail.id.clone(),
        gold: 0,
        items: vec![seller.u.uid],
    };
    let mut s = rb.save(b, e, 3).await;
    let mut it = mail.items[0].clone();
    it.place = Place::Bag;
    it.slot = 5;
    s.items.push(it.clone());
    s.mail_claims = vec![claim.clone()];
    assert_eq!(rb.apply(&s).await, SaveOutcome::Applied);
    assert_eq!(
        rb.apply(&s).await,
        SaveOutcome::Stale,
        "a replay changes nothing"
    );
    assert!(rb.mail(b).await.is_empty());
    let loaded = rb.loaded(b).await;
    assert!(
        loaded
            .items
            .iter()
            .any(|i| i.uid == seller.u.uid && i.slot == 5)
    );
    assert_eq!(w.holders(seller.u.uid).await, 1);

    // The same mail claimed again (a late notice in another room): the claim gives nothing.
    let e2 = loaded.lease_epoch;
    let mut s = rb.save(b, e2, 1).await;
    s.state.gold += 50;
    let mut dup = it.clone();
    dup.uid = fresh_uid();
    dup.slot = 6;
    s.items.push(dup.clone());
    s.mail_claims = vec![MailClaimDto {
        mail_id: mail.id.clone(),
        gold: 50,
        items: vec![dup.uid],
    }];
    let before = rb.gold(b).await;
    assert_eq!(rb.apply(&s).await, SaveOutcome::Applied);
    assert_eq!(rb.gold(b).await, before, "no gold from a taken mail");
    assert_eq!(w.holders(dup.uid).await, 0, "no item from a taken mail");
    assert_eq!(
        w.i64(
            "SELECT count(*) FROM character_flags WHERE character_id = $1::uuid \
             AND reason = 'mail_claim_failed'",
            &[&b.to_string()]
        )
        .await,
        1
    );

    // The seller claims its proceeds; a claim naming more gold than the mail is refused.
    let sale = seller.rig.mail(seller.id).await.remove(0);
    let mut s = seller.rig.save(seller.id, seller.epoch, 3).await;
    s.state.gold += sale.gold + 1;
    s.mail_claims = vec![MailClaimDto {
        mail_id: sale.id.clone(),
        gold: sale.gold + 1,
        items: Vec::new(),
    }];
    assert_eq!(
        seller.rig.apply(&s).await,
        SaveOutcome::Rejected("bad_mail_claim".into())
    );
    let mut s = seller.rig.save(seller.id, seller.epoch, 4).await;
    let before = s.state.gold;
    s.state.gold += sale.gold;
    s.mail_claims = vec![MailClaimDto {
        mail_id: sale.id,
        gold: sale.gold,
        items: Vec::new(),
    }];
    assert_eq!(seller.rig.apply(&s).await, SaveOutcome::Applied);
    assert_eq!(seller.rig.gold(seller.id).await, before + 276);
}

#[tokio::test]
async fn cancel_and_expiry_send_the_item_back_by_mail() {
    let Some(w) = World::new().await else { return };
    // Cancel.
    let seller = Seller::new(&w).await;
    let listing = Uuid::now_v7();
    assert_eq!(
        seller
            .rig
            .apply(&seller.list_save(2, listing, 900).await)
            .await,
        SaveOutcome::Applied
    );
    // Someone else cannot cancel it.
    let (ro, o, eo) = buyer(&w, 10).await;
    let mut s = ro.save(o, eo, 2).await;
    s.market = vec![MarketOpDto::Cancel {
        listing: listing.to_string(),
    }];
    assert_eq!(ro.apply(&s).await, SaveOutcome::Applied);
    assert_eq!(w.listing_status(listing).await, 0);
    let mut s = seller.rig.save(seller.id, seller.epoch, 3).await;
    s.market = vec![MarketOpDto::Cancel {
        listing: listing.to_string(),
    }];
    assert_eq!(seller.rig.apply(&s).await, SaveOutcome::Applied);
    assert_eq!(w.listing_status(listing).await, 2);
    let back = seller.rig.mail(seller.id).await;
    assert_eq!(back.len(), 1);
    assert_eq!((back[0].kind, back[0].items[0].uid), (2, seller.u.uid));
    assert_eq!(w.holders(seller.u.uid).await, 1);

    // Expiry: a listing past its 48 h returns by mail; a buyer after that gets a refund.
    let seller = Seller::new(&w).await;
    let listing = Uuid::now_v7();
    assert_eq!(
        seller
            .rig
            .apply(&seller.list_save(2, listing, 900).await)
            .await,
        SaveOutcome::Applied
    );
    rb_kernel_testkit::exec(
        &w.db,
        "UPDATE market_listings SET expires_at = now() - interval '1 minute' WHERE id = $1::uuid",
        &[(&*listing.to_string()).into()],
    )
    .await;
    let run = seller.rig.cases.expire_market().await.unwrap();
    assert!(run.listings >= 1);
    assert_eq!(w.listing_status(listing).await, 3);
    let back = seller.rig.mail(seller.id).await;
    assert_eq!((back[0].kind, back[0].items[0].uid), (2, seller.u.uid));
    let (rb, b, e) = buyer(&w, 1_000).await;
    assert_eq!(
        rb.apply(&buy_save(&rb, b, e, listing, 900).await).await,
        SaveOutcome::Applied
    );
    let m = rb.mail(b).await;
    assert_eq!((m[0].kind, m[0].gold), (3, 900), "refund");

    // Unclaimed mail past 30 days is deleted with its items, unless the character is online.
    rb_kernel_testkit::exec(
        &w.db,
        "UPDATE mail SET expires_at = now() - interval '1 minute' WHERE character_id = $1::uuid",
        &[(&*seller.id.to_string()).into()],
    )
    .await;
    w.cache
        .set(
            &rb_game_ticket::mmo::online_key(&seller.id.to_string()),
            b"node",
            Duration::from_secs(30),
        )
        .await
        .unwrap();
    seller.rig.cases.expire_market().await.unwrap();
    assert_eq!(
        seller.rig.mail(seller.id).await.len(),
        1,
        "kept while online"
    );
    w.cache
        .delete(&[&rb_game_ticket::mmo::online_key(&seller.id.to_string())])
        .await
        .unwrap();
    seller.rig.cases.expire_market().await.unwrap();
    assert!(seller.rig.mail(seller.id).await.is_empty());
    assert_eq!(w.holders(seller.u.uid).await, 0);
}

#[tokio::test]
async fn a_listing_over_the_limit_comes_back_with_its_fee() {
    let Some(w) = World::new().await else { return };
    let seller = Seller::new(&w).await;
    // Twenty open listings already (rows of other items).
    for _ in 0..20 {
        rb_kernel_testkit::exec(
            &w.db,
            "INSERT INTO market_listings (id, realm, seller, item_uid, price, fee, base, \
             slot_kind, rarity, ilvl, power, affix_ids, expires_at) VALUES (gen_random_uuid(), \
             0, $1::uuid, (random() * 1e15)::bigint, 10, 10, 'sword', 0, 0, 1, 1, '{}', \
             now() + interval '1 hour')",
            &[(&*seller.id.to_string()).into()],
        )
        .await;
    }
    let listing = Uuid::now_v7();
    assert_eq!(
        seller
            .rig
            .apply(&seller.list_save(2, listing, 1_000).await)
            .await,
        SaveOutcome::Applied
    );
    assert_eq!(w.listing_status(listing).await, -1);
    let back = seller.rig.mail(seller.id).await;
    assert_eq!(
        (back[0].kind, back[0].gold, back[0].items[0].uid),
        (2, listing_fee(1_000), seller.u.uid)
    );
    assert_eq!(w.holders(seller.u.uid).await, 1);
}

/// A seller whose 300-gold listing was bought: its sale mail waits (the seller is at seq 2).
async fn sold(w: &World) -> (Seller, MailDto) {
    let seller = Seller::new(w).await;
    let listing = Uuid::now_v7();
    let s = seller.list_save(2, listing, 300).await;
    assert_eq!(seller.rig.apply(&s).await, SaveOutcome::Applied);
    let (rb, b, e) = buyer(w, 1_000).await;
    assert_eq!(
        rb.apply(&buy_save(&rb, b, e, listing, 300).await).await,
        SaveOutcome::Applied
    );
    let mail = seller.rig.mail(seller.id).await.remove(0);
    assert_eq!((mail.kind, mail.gold), (0, sale_proceeds(300)));
    (seller, mail)
}

/// The save at `seq` after `prev`, as the room writes it (`order_saves`): the same state,
/// the rows sent once gone, and `requires_seq` naming `prev`.
fn following(prev: &CharacterSaveDto, seq: u64) -> CharacterSaveDto {
    let mut s = prev.clone();
    s.seq = seq;
    s.requires_seq = prev.seq;
    s.ledger.clear();
    s.market.clear();
    s.mail_claims.clear();
    s.pk_kills.clear();
    s.cup_points = 0;
    s
}

/// A save that takes the gold of `mail`.
async fn gold_claim(seller: &Seller, seq: u64, mail: &MailDto) -> CharacterSaveDto {
    let mut s = seller.rig.save(seller.id, seller.epoch, seq).await;
    s.state.gold += mail.gold;
    s.mail_claims = vec![MailClaimDto {
        mail_id: mail.id.clone(),
        gold: mail.gold,
        items: Vec::new(),
    }];
    s
}

async fn owner_kind(w: &World, uid: u64) -> i64 {
    w.i64(
        "SELECT owner_kind::bigint FROM items WHERE uid = $1::bigint",
        &[&uid.to_string()],
    )
    .await
}

/// T1: the queue may run a later save first (a retry, a backlog drained by several workers).
/// A market op travels in one save only, so the later one waits for it. Before the fix the
/// list save went stale: no listing, the item gone from every table, the fee paid.
#[tokio::test]
async fn a_list_save_overtaken_by_a_later_one_waits_and_loses_nothing() {
    let Some(w) = World::new().await else { return };
    let seller = Seller::new(&w).await;
    let listing = Uuid::now_v7();
    let list = seller.list_save(2, listing, 700).await;
    let later = following(&list, 3);

    assert_eq!(seller.rig.apply(&later).await, SaveOutcome::Waiting);
    assert_eq!(w.listing_status(listing).await, -1);
    assert_eq!(w.holders(seller.u.uid).await, 1);
    assert_eq!(owner_kind(&w, seller.u.uid).await, 0, "still in the bag");
    assert_eq!(seller.rig.gold(seller.id).await, 500);

    assert_eq!(seller.rig.apply(&list).await, SaveOutcome::Applied);
    assert_eq!(seller.rig.apply(&later).await, SaveOutcome::Applied);
    assert_eq!(w.listing_status(listing).await, 0, "listed");
    assert_eq!(w.holders(seller.u.uid).await, 1);
    assert_ne!(owner_kind(&w, seller.u.uid).await, 0, "in escrow");
    assert_eq!(seller.rig.gold(seller.id).await, 500 - listing_fee(700));
    // Both redelivered: stale, nothing doubled.
    assert_eq!(seller.rig.apply(&list).await, SaveOutcome::Stale);
    assert_eq!(seller.rig.apply(&later).await, SaveOutcome::Stale);
    assert_eq!(w.holders(seller.u.uid).await, 1);
}

/// T1: before the fix an overtaken gold claim went stale while the later save kept its gold:
/// the mail stayed open and paid a second time.
#[tokio::test]
async fn an_overtaken_gold_claim_cannot_be_claimed_again() {
    let Some(w) = World::new().await else { return };
    let (seller, mail) = sold(&w).await;
    let before = seller.rig.gold(seller.id).await;
    let claim = gold_claim(&seller, 3, &mail).await;
    let later = following(&claim, 4);

    assert_eq!(seller.rig.apply(&later).await, SaveOutcome::Waiting);
    assert_eq!(seller.rig.gold(seller.id).await, before);
    assert_eq!(seller.rig.apply(&claim).await, SaveOutcome::Applied);
    assert_eq!(seller.rig.apply(&later).await, SaveOutcome::Applied);
    assert!(seller.rig.mail(seller.id).await.is_empty(), "taken");
    assert_eq!(seller.rig.gold(seller.id).await, before + mail.gold);
    assert_eq!(seller.rig.apply(&claim).await, SaveOutcome::Stale);
}

/// T1, M18: a handoff written after a market save that is still queued cannot be applied by
/// the lease (it would make the queued one stale). `/enter` answers "in progress", the epoch
/// stays, and the retry applies it once the worker caught up.
#[tokio::test]
async fn a_handoff_behind_a_queued_market_save_waits_for_it() {
    let Some(w) = World::new().await else { return };
    let seller = Seller::new(&w).await;
    let listing = Uuid::now_v7();
    let list = seller.list_save(2, listing, 700).await;
    let mut hand = following(&list, 3);
    hand.reason = SaveReason::Handoff;

    let err = seller
        .rig
        .cases
        .lease_alone(seller.rig.user, seller.id, Some(&hand))
        .await
        .unwrap_err();
    assert_eq!(err.code(), "OPERATION_IN_PROGRESS", "{err}");
    assert_eq!(
        w.i64(
            "SELECT lease_epoch FROM characters WHERE id = $1::uuid",
            &[&seller.id.to_string()]
        )
        .await,
        i64::try_from(seller.epoch).unwrap(),
        "no new lease: the queued save can still land"
    );

    assert_eq!(seller.rig.apply(&list).await, SaveOutcome::Applied);
    let leased = seller
        .rig
        .cases
        .lease_alone(seller.rig.user, seller.id, Some(&hand))
        .await
        .unwrap();
    assert_eq!(leased.handoff, Some(SaveOutcome::Applied));
    assert_eq!(leased.character.market_open, 1);
    assert_eq!(leased.character.state.gold, 500 - listing_fee(700));
    assert_eq!(w.listing_status(listing).await, 0);
    assert_eq!(w.holders(seller.u.uid).await, 1);
}

/// T1: the API dies inside the lease transaction, after the handoff listed the item. The
/// whole settlement is that transaction: nothing of it stays, and the queued copy applies it
/// once.
#[tokio::test]
async fn a_crash_in_the_lease_transaction_settles_nothing() {
    let Some(w) = World::new().await else { return };
    let seller = Seller::new(&w).await;
    let listing = Uuid::now_v7();
    let list = seller.list_save(2, listing, 700).await;

    let mut tx = w.db.begin().await.unwrap();
    let leased = seller
        .rig
        .cases
        .lease(&mut tx, seller.rig.user, seller.id, Some(&list))
        .await
        .unwrap();
    assert_eq!(leased.handoff, Some(SaveOutcome::Applied));
    drop(tx); // no commit: the process died here

    assert_eq!(w.listing_status(listing).await, -1);
    assert_eq!(owner_kind(&w, seller.u.uid).await, 0);
    assert_eq!(seller.rig.gold(seller.id).await, 500);
    assert_eq!(seller.rig.apply(&list).await, SaveOutcome::Applied);
    assert_eq!(seller.rig.apply(&list).await, SaveOutcome::Stale);
    assert_eq!(w.listing_status(listing).await, 0);
    assert_eq!(w.holders(seller.u.uid).await, 1);
    assert_eq!(seller.rig.gold(seller.id).await, 500 - listing_fee(700));
}

/// T1: a save that buys and claims fails after both were settled (the database refuses a row
/// written after them). The transaction takes the settlement with it, and the redelivery
/// settles it once.
#[tokio::test]
async fn a_failed_apply_settles_nothing_and_the_redelivery_settles_once() {
    let Some(w) = World::new().await else { return };
    let (x, sale) = sold(&w).await;
    let other = Seller::new(&w).await;
    let listing = Uuid::now_v7();
    let list = other.list_save(2, listing, 200).await;
    assert_eq!(other.rig.apply(&list).await, SaveOutcome::Applied);

    let before = x.rig.gold(x.id).await;
    let mut s = gold_claim(&x, 3, &sale).await;
    s.state.gold -= 200;
    s.market = vec![MarketOpDto::Buy {
        hold: fresh_uid(),
        listing: listing.to_string(),
        price: 200,
    }];
    let mut broken = s.clone();
    broken.pk_kills = vec![PkKillDto {
        killer: x.id.hyphenated().to_string(),
        victim: other.id.hyphenated().to_string(),
        zone_key: "ow:1:0".into(),
        lawful: false,
        reason: 0,
        // Past any timestamp: the insert, which follows the settlement, fails.
        at_unix_ms: u64::MAX,
    }];
    assert!(x.rig.cases.apply_save(&broken).await.is_err());
    assert_eq!(w.listing_status(listing).await, 0, "not sold");
    assert_eq!(
        x.rig.mail(x.id).await,
        std::slice::from_ref(&sale),
        "not claimed"
    );
    assert!(other.rig.mail(other.id).await.is_empty(), "no proceeds");
    assert_eq!(x.rig.gold(x.id).await, before);

    for expected in [SaveOutcome::Applied, SaveOutcome::Stale] {
        assert_eq!(x.rig.apply(&s).await, expected);
        assert_eq!(w.listing_status(listing).await, 1);
        let bought = x.rig.mail(x.id).await;
        assert_eq!(bought.len(), 1, "the purchase, not the claimed sale");
        assert_eq!((bought[0].kind, bought[0].items[0].uid), (1, other.u.uid));
        let proceeds = other.rig.mail(other.id).await;
        assert_eq!(proceeds.len(), 1);
        assert_eq!(proceeds[0].gold, sale_proceeds(200));
        assert_eq!(x.rig.gold(x.id).await, before + sale.gold - 200);
        assert_eq!(w.holders(other.u.uid).await, 1);
    }
}

/// A refused save never applies, so it releases the saves that require it: one bad claim
/// does not stall the rest of the session.
#[tokio::test]
async fn a_refused_save_releases_the_saves_that_require_it() {
    let Some(w) = World::new().await else { return };
    let (seller, mail) = sold(&w).await;
    let mut bad = gold_claim(&seller, 3, &mail).await;
    bad.mail_claims[0].gold += 1;
    bad.state.gold += 1;
    let mut later = seller.rig.save(seller.id, seller.epoch, 4).await;
    later.requires_seq = 3;

    assert_eq!(seller.rig.apply(&later).await, SaveOutcome::Waiting);
    assert_eq!(
        seller.rig.apply(&bad).await,
        SaveOutcome::Rejected("bad_mail_claim".into())
    );
    assert_eq!(seller.rig.apply(&later).await, SaveOutcome::Applied);
    assert_eq!(seller.rig.mail(seller.id).await, [mail], "still claimable");
}

/// The same list save delivered to four workers at once: the row lock lets one apply.
#[tokio::test]
async fn a_list_save_delivered_four_times_at_once_lists_once() {
    let Some(w) = World::new().await else { return };
    let seller = Seller::new(&w).await;
    let listing = Uuid::now_v7();
    let s = seller.list_save(2, listing, 700).await;
    let c = &seller.rig.cases;
    let (a, b, d, e) = tokio::join!(
        c.apply_save(&s),
        c.apply_save(&s),
        c.apply_save(&s),
        c.apply_save(&s)
    );
    let out = [a.unwrap(), b.unwrap(), d.unwrap(), e.unwrap()];
    let applied = out.iter().filter(|o| **o == SaveOutcome::Applied).count();
    let stale = out.iter().filter(|o| **o == SaveOutcome::Stale).count();
    assert_eq!((applied, stale), (1, 3), "{out:?}");
    assert_eq!(w.listing_status(listing).await, 0);
    assert_eq!(w.holders(seller.u.uid).await, 1);
    assert_eq!(seller.rig.gold(seller.id).await, 500 - listing_fee(700));
}
