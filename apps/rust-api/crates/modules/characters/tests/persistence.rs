//! P8 (`docs/specs/mmo.md` §4, §16.3): the characters use cases on Postgres
//! (`TEST_DATABASE_URL`, a database migrated by `rb_bin_cli migrate up`; skipped when unset) with
//! the memory cache. Every test makes its own account and names, so parallel runs never meet.
//!
//! The fencing tests (M7, M18): a stale epoch, a reordered and a repeated seq, the handoff save
//! applied once by the lease and its queued copy dropped, and a node that keeps saving after the
//! lease moved on.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use rb_game_ticket::mmo::{
    CharacterSaveDto, CharacterSavePairDto, ItemDto, LedgerEntryDto, LedgerKind, OwnerKind,
    PkKillDto, Place, QuestDto, QuestState, SaveReason, UID_BLOCK_KEY, online_key,
};
use rb_infra_cache::Cache;
use rb_infra_cache::memory::MemoryCache;
use rb_infra_events::MemoryOutbox;
use rb_kernel_core::FixedClock;
use rb_kernel_db::Db;
use rb_kernel_http::Guards;
use rb_mod_characters::app::{CreateCharacter, SaveOutcome, UseCases};
use rb_mod_characters::infra::{CachePresence, CacheUids, PgStore};
use rb_mod_characters_port::{CREATED, DELETED};
use uuid::Uuid;

struct Rig {
    cases: UseCases,
    cache: Arc<dyn Cache>,
    outbox: Arc<MemoryOutbox>,
    db: Db,
    user: Uuid,
}

impl Rig {
    async fn new() -> Option<Self> {
        let db = rb_kernel_testkit::migrated_db().await?;
        let cache: Arc<dyn Cache> = Arc::new(MemoryCache::new(10_000));
        // Production shares one Redis counter; each test's memory cache starts its own, so start
        // it at a random block to keep uids apart across the tests and runs of one database.
        let start = u64::from(Uuid::new_v4().as_u128() as u32 >> 9) + 1;
        cache
            .set(UID_BLOCK_KEY, start.to_string().as_bytes(), Duration::ZERO)
            .await
            .unwrap();
        let outbox = Arc::new(MemoryOutbox::new(None));
        let cases = UseCases::new(
            Arc::new(PgStore),
            Arc::new(CacheUids::new(cache.clone())),
            Arc::new(CachePresence(cache.clone())),
            outbox.clone(),
            db.clone(),
            Arc::new(FixedClock::new(Utc::now())),
            Arc::new(Guards::new()),
        );
        Some(Self {
            cases,
            cache,
            outbox,
            db,
            user: Uuid::now_v7(),
        })
    }

    fn user(&self) -> String {
        self.user.hyphenated().to_string()
    }

    /// A fresh warden of the rig's account.
    async fn warden(&self) -> Uuid {
        self.cases
            .create(
                &self.user(),
                CreateCharacter {
                    name: &unique_name(),
                    class: "warden",
                    tunic: "tunic_brick",
                    hair: "hair_ink",
                },
            )
            .await
            .unwrap()
            .id
    }

    /// The lease, as `/enter` takes it: the new epoch.
    async fn lease(
        &self,
        id: Uuid,
        handoff: Option<&CharacterSaveDto>,
    ) -> (u64, Option<SaveOutcome>) {
        let l = self
            .cases
            .lease_alone(self.user, id, handoff)
            .await
            .unwrap();
        (l.character.lease_epoch, l.handoff)
    }

    /// A save of the character as the lease left it, at `(epoch, seq)`.
    async fn save(&self, id: Uuid, epoch: u64, seq: u64) -> CharacterSaveDto {
        let row = self.cases.get(&self.user(), &id.to_string()).await.unwrap();
        let l = self.cases.lease_view(self.user, id).await;
        CharacterSaveDto {
            character_id: id.hyphenated().to_string(),
            epoch,
            seq,
            requires_seq: 0,
            reason: SaveReason::Periodic,
            state: row.state,
            items: l.0,
            stash: l.1,
            quests: Vec::new(),
            ledger: Vec::new(),
            pk_kills: Vec::new(),
            saved_unix_ms: 0,
        }
    }

    async fn i64(&self, sql: &str, id: Uuid) -> i64 {
        rb_kernel_testkit::fetch_i64(&self.db, sql, &[(&id.to_string()).into()]).await
    }

    async fn gold(&self, id: Uuid) -> i64 {
        self.i64("SELECT gold FROM characters WHERE id = $1::uuid", id)
            .await
    }

    async fn ledger_rows(&self, id: Uuid) -> i64 {
        self.i64(
            "SELECT count(*) FROM character_ledger WHERE character_id = $1::uuid",
            id,
        )
        .await
    }

    async fn flags(&self, id: Uuid) -> i64 {
        self.i64(
            "SELECT count(*) FROM character_flags WHERE character_id = $1::uuid",
            id,
        )
        .await
    }
}

/// Items and stash of a character, read through the lease path's DTO builder.
trait LeaseView {
    async fn lease_view(&self, user: Uuid, id: Uuid) -> (Vec<ItemDto>, Vec<ItemDto>);
}

impl LeaseView for UseCases {
    async fn lease_view(&self, user: Uuid, id: Uuid) -> (Vec<ItemDto>, Vec<ItemDto>) {
        let doc = self.export_member(&user.to_string()).await.unwrap();
        let c = doc["characters"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == id.hyphenated().to_string())
            .unwrap()
            .clone();
        let items: Vec<ItemDto> = serde_json::from_value(c["items"].clone()).unwrap();
        let stash: Vec<ItemDto> = doc["stash"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|s| serde_json::from_value::<Vec<ItemDto>>(s["items"].clone()).unwrap())
            .collect();
        (items, stash)
    }
}

/// A name no other test or run uses: letters only.
fn unique_name() -> String {
    let id = Uuid::new_v4();
    let letters: String = id.as_bytes()[..10]
        .iter()
        .map(|b| char::from(b'a' + b % 26))
        .collect();
    format!("T{letters}")
}

fn gold(amount: i64) -> LedgerEntryDto {
    LedgerEntryDto {
        kind: LedgerKind::Gold,
        amount,
        item_uid: None,
        reference: Some("monster".into()),
    }
}

#[tokio::test]
async fn create_gives_the_starter_kit_and_unique_names() {
    let Some(rig) = Rig::new().await else { return };
    let name = unique_name();
    fn input(n: &str) -> CreateCharacter<'_> {
        CreateCharacter {
            name: n,
            class: "warden",
            tunic: "tunic_slate",
            hair: "hair_straw",
        }
    }
    let c = rig.cases.create(&rig.user(), input(&name)).await.unwrap();
    assert_eq!(c.class, "warden");
    assert_eq!(c.state.level, 1);
    assert_eq!(c.state.gold, 20);
    assert_eq!(c.state.potions, 4);
    assert_eq!(c.state.zone_key, "ow:0:0");
    assert_eq!(c.state.skill_ranks.get("strike"), Some(&1));
    assert_eq!((c.lease_epoch, c.save_seq), (0, 0));
    assert_eq!(rig.outbox.published(CREATED).len(), 1);

    // Starter gear: equipped, bound, uids from a cache block.
    let (items, stash) = rig.cases.lease_view(rig.user, c.id).await;
    assert!(stash.is_empty());
    let bases: Vec<(&str, Place, u16)> = items
        .iter()
        .map(|i| (i.base.as_str(), i.place, i.slot))
        .collect();
    assert_eq!(
        bases,
        [("jerkin", Place::Equip, 1), ("sword", Place::Equip, 8)]
    );
    assert!(items.iter().all(|i| i.bound && i.uid >> 40 >= 1));

    // The name is unique ignoring case; refusals map to their codes.
    let e = rig
        .cases
        .create(&rig.user(), input(&name.to_uppercase()))
        .await
        .unwrap_err();
    assert_eq!(e.code(), "NAME_TAKEN", "{e}");
    let e = rig
        .cases
        .create(&rig.user(), input("x1"))
        .await
        .unwrap_err();
    assert_eq!(e.code(), "INVALID_CHARACTER_NAME");
    let bad_name = unique_name();
    let mut bad = input(&bad_name);
    bad.class = "cyborg";
    assert_eq!(
        rig.cases.create(&rig.user(), bad).await.unwrap_err().code(),
        "UNKNOWN_CLASS"
    );
    let (stored, free) = rig
        .cases
        .name_available(&name.to_lowercase())
        .await
        .unwrap();
    assert_eq!(
        (stored.as_str(), free),
        (name.to_lowercase().as_str(), false)
    );

    // Eight per realm.
    for _ in 1..8 {
        rig.warden().await;
    }
    let e = rig
        .cases
        .create(&rig.user(), input(&unique_name()))
        .await
        .unwrap_err();
    assert_eq!(e.code(), "CHARACTER_LIMIT");
    assert_eq!(rig.cases.list(&rig.user()).await.unwrap().len(), 8);

    // Delete: refused while online, then the name is free again.
    rig.cache
        .set(
            &online_key(&c.id.to_string()),
            b"node-1",
            Duration::from_secs(30),
        )
        .await
        .unwrap();
    let e = rig
        .cases
        .delete(&rig.user(), &c.id.to_string())
        .await
        .unwrap_err();
    assert_eq!(e.code(), "CHARACTER_ONLINE");
    rig.cache
        .delete(&[&online_key(&c.id.to_string())])
        .await
        .unwrap();
    rig.cases
        .delete(&rig.user(), &c.id.to_string())
        .await
        .unwrap();
    assert!(rig.cases.name_available(&name).await.unwrap().1);
    assert_eq!(rig.outbox.published(DELETED).len(), 1);
    // Another account cannot read it.
    let other = Uuid::now_v7().to_string();
    let e = rig.cases.get(&other, &c.id.to_string()).await.unwrap_err();
    assert_eq!(e.code(), "NOT_FOUND");
}

/// M7: a save applies only under the current epoch and a newer seq; the queue may reorder and
/// repeat, and a lease bump fences off everything the old node still sends.
#[tokio::test]
async fn fencing_drops_stale_reordered_and_repeated_saves() {
    let Some(rig) = Rig::new().await else { return };
    let id = rig.warden().await;
    let (e1, none) = rig.lease(id, None).await;
    assert_eq!((e1, none), (1, None));

    // seq 2 arrives before seq 1: 2 applies, 1 is stale.
    let mut s2 = rig.save(id, e1, 2).await;
    s2.state.gold = 120;
    s2.ledger = vec![gold(100)];
    let mut s1 = rig.save(id, e1, 1).await;
    s1.state.gold = 70;
    s1.ledger = vec![gold(50)];
    assert_eq!(
        rig.cases.apply_save(&s2).await.unwrap(),
        SaveOutcome::Applied
    );
    assert_eq!(rig.cases.apply_save(&s1).await.unwrap(), SaveOutcome::Stale);
    assert_eq!(rig.gold(id).await, 120);
    assert_eq!(rig.ledger_rows(id).await, 1);

    // The same save delivered twice (at-least-once queue): the second is stale, the ledger keeps
    // one row.
    assert_eq!(rig.cases.apply_save(&s2).await.unwrap(), SaveOutcome::Stale);
    assert_eq!(rig.ledger_rows(id).await, 1);

    // An epoch from the future (never leased) is stale too.
    let future = rig.save(id, e1 + 1, 9).await;
    assert_eq!(
        rig.cases.apply_save(&future).await.unwrap(),
        SaveOutcome::Stale
    );

    // A new lease (the character entered another zone, or the node crashed): the old node's
    // later saves, even with a higher seq, never land.
    let (e2, _) = rig.lease(id, None).await;
    assert_eq!(e2, e1 + 1);
    let mut zombie = rig.save(id, e1, 50).await;
    zombie.state.gold = 9_999;
    zombie.ledger = vec![gold(9_879)];
    assert_eq!(
        rig.cases.apply_save(&zombie).await.unwrap(),
        SaveOutcome::Stale
    );
    assert_eq!(rig.gold(id).await, 120);
    assert_eq!(rig.ledger_rows(id).await, 1);

    // The new epoch starts again at seq 1.
    let mut n1 = rig.save(id, e2, 1).await;
    n1.state.gold = 130;
    assert_eq!(
        rig.cases.apply_save(&n1).await.unwrap(),
        SaveOutcome::Applied
    );
    assert_eq!(rig.gold(id).await, 130);
    assert_eq!(
        rig.i64("SELECT save_seq FROM characters WHERE id = $1::uuid", id)
            .await,
        1
    );
    let (applied, stale, rejected) = rig.cases.counters.read();
    assert_eq!((applied, stale, rejected), (2, 4, 0));
}

/// M18: the lease applies the handoff save in its own transaction, so its ledger lands once;
/// the queued copy that reaches the worker afterwards is stale.
#[tokio::test]
async fn handoff_save_is_applied_once_by_the_lease() {
    let Some(rig) = Rig::new().await else { return };
    let id = rig.warden().await;
    let (e, _) = rig.lease(id, None).await;
    let mut periodic = rig.save(id, e, 1).await;
    periodic.state.gold = 40;
    periodic.ledger = vec![gold(20)];
    assert_eq!(
        rig.cases.apply_save(&periodic).await.unwrap(),
        SaveOutcome::Applied
    );

    // The final save of zone A, still in the queue when the client asks for zone B.
    let mut hand = rig.save(id, e, 2).await;
    hand.reason = SaveReason::Handoff;
    hand.state.gold = 90;
    hand.state.zone_key = "ow:1:0".into();
    hand.ledger = vec![gold(50)];
    hand.quests = vec![QuestDto {
        quest: "first_steps".into(),
        state: QuestState::Done,
        stage: 2,
        counters: vec![3, 1],
        completions: 1,
        available_unix_ms: None,
    }];
    let (e2, out) = rig.lease(id, Some(&hand)).await;
    assert_eq!(out, Some(SaveOutcome::Applied));
    assert_eq!(e2, e + 1);
    assert_eq!(rig.gold(id).await, 90);
    assert_eq!(rig.ledger_rows(id).await, 2);

    // The record the node loads carries the handoff state and the new epoch.
    let l = rig.cases.lease_alone(rig.user, id, None).await.unwrap();
    assert_eq!(l.character.state.zone_key, "ow:1:0");
    assert_eq!(l.character.done_quests, ["first_steps"]);
    assert!(l.character.quests.is_empty());
    assert_eq!(l.character.lease_epoch, e2 + 1);

    // The queued copy reaches the worker: stale, nothing doubled.
    assert_eq!(
        rig.cases.apply_save(&hand).await.unwrap(),
        SaveOutcome::Stale
    );
    assert_eq!(rig.ledger_rows(id).await, 2);

    // A handoff record older than the last applied save (the queue was faster) is not applied.
    let (e4, out) = rig.lease(id, Some(&periodic)).await;
    assert_eq!(out, Some(SaveOutcome::Stale));
    assert_eq!(e4, e2 + 2);
    assert_eq!(rig.gold(id).await, 90);
}

/// Items follow the save: moved, swapped, stashed and dropped rows; a uid owned by someone else
/// needs a trade or PK-loot entry (§16.3), else the save is refused whole and flagged.
#[tokio::test]
async fn items_follow_the_save_and_foreign_uids_are_refused() {
    let Some(rig) = Rig::new().await else { return };
    let id = rig.warden().await;
    let (e, _) = rig.lease(id, None).await;
    let mut s = rig.save(id, e, 1).await;
    // Swap: the sword to the bag slot 0, the jerkin to bag slot 1, then swap them back in one
    // save (the slot key is deferred to the commit).
    s.items[0].place = Place::Bag;
    s.items[0].slot = 0;
    s.items[1].place = Place::Bag;
    s.items[1].slot = 1;
    assert_eq!(
        rig.cases.apply_save(&s).await.unwrap(),
        SaveOutcome::Applied
    );
    let mut s2 = rig.save(id, e, 2).await;
    let (a, b) = (s2.items[0].slot, s2.items[1].slot);
    s2.items[0].slot = b;
    s2.items[1].slot = a;
    // The jerkin goes to the stash, which belongs to the account.
    let jerkin = s2.items.iter().position(|i| i.base == "jerkin").unwrap();
    let mut j = s2.items.remove(jerkin);
    j.place = Place::Stash;
    j.slot = 51;
    s2.stash.push(j.clone());
    assert_eq!(
        rig.cases.apply_save(&s2).await.unwrap(),
        SaveOutcome::Applied
    );
    let (items, stash) = rig.cases.lease_view(rig.user, id).await;
    assert_eq!(items.len(), 1);
    assert_eq!(stash.len(), 1);
    assert_eq!((stash[0].uid, stash[0].slot), (j.uid, 51));
    assert_eq!(
        rig.i64(
            "SELECT owner_kind::bigint FROM items WHERE owner_id = \
             (SELECT user_id FROM characters WHERE id = $1::uuid)",
            id
        )
        .await,
        i64::from(OwnerKind::Account.code())
    );

    // A second character of another account owns an item; copying its uid is refused.
    let thief = Rig {
        user: Uuid::now_v7(),
        cases: UseCases::new(
            Arc::new(PgStore),
            Arc::new(CacheUids::new(rig.cache.clone())),
            Arc::new(CachePresence(rig.cache.clone())),
            rig.outbox.clone(),
            rig.db.clone(),
            Arc::new(FixedClock::new(Utc::now())),
            Arc::new(Guards::new()),
        ),
        cache: rig.cache.clone(),
        outbox: rig.outbox.clone(),
        db: rig.db.clone(),
    };
    let tid = thief.warden().await;
    let (te, _) = thief.lease(tid, None).await;
    let (victim_items, _) = rig.cases.lease_view(rig.user, id).await;
    let mut steal = thief.save(tid, te, 1).await;
    let mut copy = victim_items[0].clone();
    copy.place = Place::Bag;
    copy.slot = 5;
    steal.items.push(copy.clone());
    steal.state.gold = 1_000_000;
    let out = thief.cases.apply_save(&steal).await.unwrap();
    assert_eq!(out, SaveOutcome::Rejected("foreign_item".into()));
    assert_eq!(thief.flags(tid).await, 1);
    // Nothing of the refused save stuck: gold, seq and the victim's item are unchanged.
    assert_eq!(thief.gold(tid).await, 20);
    assert_eq!(
        thief
            .i64("SELECT save_seq FROM characters WHERE id = $1::uuid", tid)
            .await,
        0
    );
    let (still, _) = rig.cases.lease_view(rig.user, id).await;
    assert_eq!(still[0].uid, copy.uid);

    // The starter sword is bound: even a PK-loot entry cannot move it.
    let mut loot = thief.save(tid, te, 2).await;
    loot.items.push(copy.clone());
    loot.ledger = vec![LedgerEntryDto {
        kind: LedgerKind::PkLoot,
        amount: 1,
        item_uid: Some(copy.uid),
        reference: Some(id.to_string()),
    }];
    assert!(matches!(
        thief.cases.apply_save(&loot).await.unwrap(),
        SaveOutcome::Rejected(_)
    ));

    // An unbound drop of the victim, picked up from its death drop: allowed with the entry.
    rb_kernel_testkit::exec(
        &rig.db,
        "UPDATE items SET bound = false WHERE uid = $1::bigint",
        &[(&copy.uid.to_string()).into()],
    )
    .await;
    let mut loot = thief.save(tid, te, 3).await;
    loot.items.push(copy.clone());
    loot.ledger = vec![LedgerEntryDto {
        kind: LedgerKind::PkLoot,
        amount: 1,
        item_uid: Some(copy.uid),
        reference: Some(id.to_string()),
    }];
    loot.pk_kills = vec![PkKillDto {
        killer: tid.to_string(),
        victim: id.to_string(),
        zone_key: "ow:2:0".into(),
        lawful: true,
        reason: 0,
        at_unix_ms: 1_800_000_000_000,
    }];
    assert_eq!(
        thief.cases.apply_save(&loot).await.unwrap(),
        SaveOutcome::Applied
    );
    let (theirs, _) = thief.cases.lease_view(thief.user, tid).await;
    assert!(theirs.iter().any(|i| i.uid == copy.uid));
    let (mine, _) = rig.cases.lease_view(rig.user, id).await;
    assert!(mine.iter().all(|i| i.uid != copy.uid));
    assert_eq!(
        rig.i64("SELECT count(*) FROM pk_kills WHERE victim = $1::uuid", id)
            .await,
        1
    );
}

/// A save with a broken shape is refused whole, flagged, and leaves the row as it was.
#[tokio::test]
async fn malformed_save_is_flagged() {
    let Some(rig) = Rig::new().await else { return };
    let id = rig.warden().await;
    let (e, _) = rig.lease(id, None).await;
    let mut s = rig.save(id, e, 1).await;
    s.items[1].uid = s.items[0].uid;
    s.state.gold = 5_000;
    assert_eq!(
        rig.cases.apply_save(&s).await.unwrap(),
        SaveOutcome::Rejected("duplicate_uid".into())
    );
    assert_eq!(rig.flags(id).await, 1);
    assert_eq!(rig.gold(id).await, 20);
}

/// The export holds the characters, their items and PK history; the purge removes them all and
/// is idempotent.
#[tokio::test]
async fn export_then_purge() {
    let Some(rig) = Rig::new().await else { return };
    let a = rig.warden().await;
    let b = rig.warden().await;
    let (e, _) = rig.lease(a, None).await;
    let mut s = rig.save(a, e, 1).await;
    let mut j = s.items.pop().unwrap();
    j.place = Place::Stash;
    j.slot = 0;
    s.stash.push(j);
    s.ledger = vec![gold(5)];
    assert_eq!(
        rig.cases.apply_save(&s).await.unwrap(),
        SaveOutcome::Applied
    );
    rig.cases.delete(&rig.user(), &b.to_string()).await.unwrap();

    let doc = rig.cases.export_member(&rig.user()).await.unwrap();
    let chars = doc["characters"].as_array().unwrap();
    assert_eq!(
        chars.len(),
        2,
        "deleted characters stay in the export until the purge"
    );
    assert!(chars.iter().any(|c| !c["deletedAt"].is_null()));
    assert_eq!(doc["stash"][0]["items"].as_array().unwrap().len(), 1);

    let out = rig.cases.purge_member(&rig.user()).await.unwrap();
    assert_eq!(out.characters, 2);
    assert_eq!(out.items, 4);
    assert_eq!(rig.ledger_rows(a).await, 0);
    assert_eq!(
        rig.i64(
            "SELECT count(*) FROM characters WHERE user_id = $1::uuid",
            rig.user
        )
        .await,
        0
    );
    assert_eq!(
        rig.i64(
            "SELECT count(*) FROM items WHERE owner_id = $1::uuid",
            rig.user
        )
        .await,
        0
    );
    let again = rig.cases.purge_member(&rig.user()).await.unwrap();
    assert_eq!((again.characters, again.items), (0, 0));
}

/// A second rig on the same database: another account.
fn other(rig: &Rig) -> Rig {
    Rig {
        user: Uuid::now_v7(),
        cases: UseCases::new(
            Arc::new(PgStore),
            Arc::new(CacheUids::new(rig.cache.clone())),
            Arc::new(CachePresence(rig.cache.clone())),
            rig.outbox.clone(),
            rig.db.clone(),
            Arc::new(FixedClock::new(Utc::now())),
            Arc::new(Guards::new()),
        ),
        cache: rig.cache.clone(),
        outbox: rig.outbox.clone(),
        db: rig.db.clone(),
    }
}

fn trade(amount: i64, uid: Option<u64>, partner: Uuid) -> LedgerEntryDto {
    LedgerEntryDto {
        kind: LedgerKind::Trade,
        amount,
        item_uid: uid,
        reference: Some(partner.to_string()),
    }
}

fn owner_of(items: &[ItemDto], uid: u64) -> bool {
    items.iter().any(|i| i.uid == uid)
}

/// P20 (§16.2, §4.4): a trade commit is one `characters.save-pair` transaction. It moves the
/// item and the gold exactly once; a replay, a stale lease, a forged pair that keeps the item
/// on both sides and a half that fails make no change at all; and a save taken after the
/// trade waits (`requires_seq`) until the trade save is applied.
#[tokio::test]
async fn a_trade_pair_moves_items_once_and_refuses_every_dupe() {
    let Some(ra) = Rig::new().await else { return };
    let rb = other(&ra);
    let (a, b) = (ra.warden().await, rb.warden().await);
    let (ea, _) = ra.lease(a, None).await;
    let (eb, _) = rb.lease(b, None).await;

    // A loots an unbound item U; B has 500 gold.
    let u = (u64::from(Uuid::new_v4().as_u128() as u32) << 20) | 7;
    let mut s = ra.save(a, ea, 1).await;
    let mut item = s.items[0].clone();
    item.uid = u;
    item.bound = false;
    item.place = Place::Bag;
    item.slot = 3;
    item.power_roll = Some(1234);
    item.rare_name = Some([2, 5]);
    s.items.push(item.clone());
    assert_eq!(ra.cases.apply_save(&s).await.unwrap(), SaveOutcome::Applied);
    let mut s = rb.save(b, eb, 1).await;
    s.state.gold = 500;
    assert_eq!(rb.cases.apply_save(&s).await.unwrap(), SaveOutcome::Applied);
    let (mine, _) = ra.cases.lease_view(ra.user, a).await;
    let stored = mine.iter().find(|i| i.uid == u).unwrap();
    assert_eq!(
        (stored.power_roll, stored.rare_name),
        (Some(1234), Some([2, 5]))
    );

    // The trade: A gives U, B gives 100 gold.
    let build = |sa: CharacterSaveDto, sb: CharacterSaveDto| CharacterSavePairDto {
        trade_id: u,
        a: sa,
        b: sb,
    };
    let mut ha = ra.save(a, ea, 2).await;
    ha.items.retain(|i| i.uid != u);
    ha.state.gold = 120;
    ha.ledger = vec![trade(-1, Some(u), b), trade(100, None, b)];
    let mut hb = rb.save(b, eb, 2).await;
    let mut got = item.clone();
    got.slot = 0;
    hb.items.push(got);
    hb.state.gold = 400;
    hb.ledger = vec![trade(1, Some(u), a), trade(-100, None, a)];
    let pair = build(ha.clone(), hb.clone());
    assert_eq!(
        ra.cases.apply_save_pair(&pair).await.unwrap(),
        SaveOutcome::Applied
    );
    let (mine, _) = ra.cases.lease_view(ra.user, a).await;
    let (theirs, _) = rb.cases.lease_view(rb.user, b).await;
    assert!(!owner_of(&mine, u) && owner_of(&theirs, u));
    assert_eq!((ra.gold(a).await, rb.gold(b).await), (120, 400));
    let stored = theirs.iter().find(|i| i.uid == u).unwrap();
    assert_eq!(stored.power_roll, Some(1234), "the item keeps its rolls");

    // A replay of the same job changes nothing.
    assert_eq!(
        ra.cases.apply_save_pair(&pair).await.unwrap(),
        SaveOutcome::Stale
    );
    assert_eq!((ra.gold(a).await, rb.gold(b).await), (120, 400));

    // Dupe attempt 1: a later save of A that still lists U (no trade entry) is refused.
    let mut dupe = ra.save(a, ea, 3).await;
    dupe.items.push(item.clone());
    assert_eq!(
        ra.cases.apply_save(&dupe).await.unwrap(),
        SaveOutcome::Rejected("foreign_item".into())
    );
    let (theirs, _) = rb.cases.lease_view(rb.user, b).await;
    assert!(owner_of(&theirs, u));

    // Dupe attempt 2: a forged pair that gives U back while B keeps it.
    let mut fa = ra.save(a, ea, 4).await;
    fa.items.push(item.clone());
    fa.ledger = vec![trade(1, Some(u), b)];
    let mut fb = rb.save(b, eb, 3).await;
    fb.ledger = vec![trade(-1, Some(u), a)];
    let flags_before = ra.flags(a).await;
    assert_eq!(
        ra.cases.apply_save_pair(&build(fa, fb)).await.unwrap(),
        SaveOutcome::Rejected("bad_pair".into())
    );
    assert_eq!(ra.flags(a).await, flags_before + 1);
    let (mine, _) = ra.cases.lease_view(ra.user, a).await;
    let (theirs, _) = rb.cases.lease_view(rb.user, b).await;
    assert!(!owner_of(&mine, u) && owner_of(&theirs, u));

    // A half that fails (B claims a third character's item) applies neither half.
    let rc = other(&ra);
    let c = rc.warden().await;
    let (cs, _) = rc.cases.lease_view(rc.user, c).await;
    let mut ga = ra.save(a, ea, 4).await;
    ga.state.gold = 1;
    ga.ledger = vec![trade(-119, None, b)];
    let mut gb = rb.save(b, eb, 3).await;
    gb.state.gold = 519;
    gb.ledger = vec![trade(119, None, a)];
    let mut stolen = cs[0].clone();
    stolen.place = Place::Bag;
    stolen.slot = 9;
    gb.items.push(stolen);
    assert!(matches!(
        ra.cases.apply_save_pair(&build(ga, gb)).await.unwrap(),
        SaveOutcome::Rejected(_)
    ));
    assert_eq!((ra.gold(a).await, rb.gold(b).await), (120, 400));

    // A save taken after the trade waits for it: seq 5 requires the trade save (seq 4).
    let mut later = ra.save(a, ea, 5).await;
    later.requires_seq = 4;
    assert_eq!(
        ra.cases.apply_save(&later).await.unwrap(),
        SaveOutcome::Waiting
    );
    let mut t4 = ra.save(a, ea, 4).await;
    t4.state.gold = 121;
    assert_eq!(
        ra.cases.apply_save(&t4).await.unwrap(),
        SaveOutcome::Applied
    );
    assert_eq!(
        ra.cases.apply_save(&later).await.unwrap(),
        SaveOutcome::Applied
    );

    // A pair from a lease that is gone (B entered again elsewhere) is dropped whole: A keeps
    // its gold, B its item.
    let (eb2, _) = rb.lease(b, None).await;
    assert!(eb2 > eb);
    let mut za = ra.save(a, ea, 6).await;
    za.state.gold = 0;
    za.ledger = vec![trade(-120, None, b)];
    let mut zb = rb.save(b, eb, 4).await;
    zb.ledger = vec![trade(120, None, a)];
    assert_eq!(
        ra.cases.apply_save_pair(&build(za, zb)).await.unwrap(),
        SaveOutcome::Stale
    );
    assert_ne!(ra.gold(a).await, 0);
    let (theirs, _) = rb.cases.lease_view(rb.user, b).await;
    assert!(owner_of(&theirs, u));
}
