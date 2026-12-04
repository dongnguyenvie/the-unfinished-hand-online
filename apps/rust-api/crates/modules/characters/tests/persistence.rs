//! P8 (`docs/specs/mmo.md` §4, §16.3): the characters use cases on Postgres
//! (`TEST_DATABASE_URL`, a database migrated by `rb_bin_cli migrate up`; skipped when unset) with
//! the memory cache. Every test makes its own account and names, so parallel runs never meet.
//!
//! The fencing tests (M7, M18): a stale epoch, a reordered and a repeated seq, the handoff save
//! applied once by the lease and its queued copy dropped, and a node that keeps saving after the
//! lease moved on.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use chrono::Utc;
use rb_game_ticket::mmo::{
    CharacterSaveDto, CharacterSavePairDto, ItemDto, LedgerEntryDto, LedgerKind, MailClaimDto,
    MarketOpDto, OwnerKind, PkKillDto, Place, QuestDto, QuestState, SaveReason, item_uid, loot_ref,
    online_key,
};
use rb_infra_cache::Cache;
use rb_infra_cache::memory::MemoryCache;
use rb_infra_events::MemoryOutbox;
use rb_kernel_core::{AppError, FixedClock};
use rb_kernel_db::Db;
use rb_kernel_http::Guards;
use rb_mod_characters::app::{CreateCharacter, SaveOutcome, UidSource, UseCases};
use rb_mod_characters::infra::{CachePresence, PgStore, PgUids};
use rb_mod_characters_port::{CREATED, DELETED};
use uuid::Uuid;

struct Rig {
    cases: UseCases,
    cache: Arc<dyn Cache>,
    outbox: Arc<MemoryOutbox>,
    db: Db,
    user: Uuid,
}

/// Uids of one block, whatever it is, counting from the given counter.
struct OneBlock(u64, AtomicU64);

#[async_trait]
impl UidSource for OneBlock {
    async fn take(&self, n: usize) -> Result<Vec<u64>, AppError> {
        Ok((0..n)
            .map(|_| item_uid(self.0, self.1.fetch_add(1, Ordering::Relaxed)).unwrap())
            .collect())
    }

    async fn supply_room(&self, _: Uuid) -> Result<(), AppError> {
        Ok(())
    }

    async fn supply_spares(&self) -> Result<(), AppError> {
        Ok(())
    }
}

impl Rig {
    /// The use cases of a rig with another source of item uids.
    fn cases_with(&self, uids: Arc<dyn UidSource>) -> UseCases {
        UseCases::new(
            Arc::new(PgStore),
            uids,
            Arc::new(CachePresence(self.cache.clone())),
            self.outbox.clone(),
            self.db.clone(),
            Arc::new(FixedClock::new(Utc::now())),
            Arc::new(Guards::new()),
        )
    }

    async fn new() -> Option<Self> {
        let db = rb_kernel_testkit::migrated_db().await?;
        let cache: Arc<dyn Cache> = Arc::new(MemoryCache::new(10_000));
        let outbox = Arc::new(MemoryOutbox::new(None));
        let cases = UseCases::new(
            Arc::new(PgStore),
            Arc::new(PgUids::new(db.clone(), cache.clone())),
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
            cup_points: 0,
            reputation: None,
            vendettas: Vec::new(),
            saved_unix_ms: 0,
            market: Vec::new(),
            mail_claims: Vec::new(),
        }
    }

    /// Moves a new character and its starter items to another realm.
    async fn move_to_realm(&self, id: Uuid, realm: u16) {
        for sql in [
            format!("UPDATE characters SET realm = {realm} WHERE id = $1::uuid"),
            format!("UPDATE items SET realm = {realm} WHERE owner_id = $1::uuid"),
        ] {
            rb_kernel_testkit::exec(&self.db, &sql, &[(&id.to_string()).into()]).await;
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
            face: "",
            hair_style: "",
            cloak: "",
            seasonal: false,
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

/// Every creatable class and the looks a player picks come back as they were stored.
#[tokio::test]
async fn every_class_and_its_looks_round_trip() {
    let Some(rig) = Rig::new().await else { return };
    let user = rig.user();
    let picks = [
        ("warden", "sword", "", "", ""),
        ("emberwright", "staff", "face_cheerful", "style_bob", ""),
        ("strider", "shortbow", "", "style_shaved", "cloak_long_moss"),
        (
            "glossator",
            "quill",
            "face_cheerful",
            "style_classic",
            "cloak_ragged_plum",
        ),
    ];
    for (class, weapon, face, hair_style, cloak) in picks {
        let name = unique_name();
        let made = rig
            .cases
            .create(
                &user,
                CreateCharacter {
                    name: &name,
                    class,
                    tunic: "tunic_indigo",
                    hair: "hair_honey",
                    face,
                    hair_style,
                    cloak,
                    seasonal: false,
                },
            )
            .await
            .unwrap();
        let read = rig.cases.get(&user, &made.id.to_string()).await.unwrap();
        assert_eq!(read.class, class);
        assert_eq!(
            (
                read.look.tunic.as_str(),
                read.look.hair.as_str(),
                read.look.face.as_str(),
                read.look.hair_style.as_str(),
                read.look.cloak.as_str(),
            ),
            ("tunic_indigo", "hair_honey", face, hair_style, cloak)
        );
        let (items, _) = rig.cases.lease_view(rig.user, read.id).await;
        assert!(items.iter().any(|i| i.base == weapon), "{class}: {items:?}");
        assert_eq!(read.state.bar.iter().flatten().count(), 2, "{class} bar");
    }
    assert_eq!(rig.cases.list(&user).await.unwrap().len(), picks.len());

    // A look of the wrong kind, an unknown one and a house cloak are refused.
    for cloak in ["tunic_moss", "cloak_nothing", "cloak_house_sepia"] {
        let name = unique_name();
        let e = rig
            .cases
            .create(
                &user,
                CreateCharacter {
                    name: &name,
                    class: "glossator",
                    tunic: "tunic_moss",
                    hair: "hair_ink",
                    face: "",
                    hair_style: "",
                    cloak,
                    seasonal: false,
                },
            )
            .await
            .unwrap_err();
        assert_eq!(e.code(), "VALIDATION_FAILED", "{cloak}");
    }
}

/// M7: a save applies only under the current epoch and a newer seq; the queue may reorder and
/// repeat, and a lease bump fences off everything the old node still sends.
/// P19 crafting state (§13.6): the loose gems and an item's reroll lock and count survive a save
/// and the next lease (a relog or a zone transfer reads them back from the database).
#[tokio::test]
async fn gems_and_reroll_state_survive_a_save() {
    let Some(rig) = Rig::new().await else { return };
    let id = rig.warden().await;
    let (epoch, _) = rig.lease(id, None).await;
    let mut s = rig.save(id, epoch, 1).await;
    s.state.gems.insert("vermilion_grain".into(), 3);
    s.state.gems.insert("ochre_chip".into(), 1);
    s.items[0].reroll_slot = Some(1);
    s.items[0].reroll_count = 2;
    let uid = s.items[0].uid;
    assert_eq!(
        rig.cases.apply_save(&s).await.unwrap(),
        SaveOutcome::Applied
    );

    let (epoch, _) = rig.lease(id, None).await;
    let row = rig.cases.get(&rig.user(), &id.to_string()).await.unwrap();
    assert_eq!(row.state.gems, s.state.gems, "the gem pouch is kept");
    let (items, _) = rig.cases.lease_view(rig.user, id).await;
    let it = items.iter().find(|i| i.uid == uid).unwrap();
    assert_eq!((it.reroll_slot, it.reroll_count), (Some(1), 2));

    // A later save that spends a gem writes the new counts.
    let mut s = rig.save(id, epoch, 1).await;
    s.state.gems.remove("ochre_chip");
    assert_eq!(
        rig.cases.apply_save(&s).await.unwrap(),
        SaveOutcome::Applied
    );
    let row = rig.cases.get(&rig.user(), &id.to_string()).await.unwrap();
    assert_eq!(row.state.gems.get("ochre_chip"), None);
    assert_eq!(row.state.gems.get("vermilion_grain"), Some(&3));
}

/// The story companion (§13.10): `characters.companion` and its `place` 4 rows are written by a
/// save, read back by the next lease, and fenced by the epoch like everything else.
#[tokio::test]
async fn the_story_companion_survives_a_save_and_a_stale_epoch_cannot_write_it() {
    let Some(rig) = Rig::new().await else { return };
    let id = rig.warden().await;
    let (epoch, _) = rig.lease(id, None).await;
    let mut s = rig.save(id, epoch, 1).await;
    s.state.companion.role = "archer".into();
    s.state
        .companion
        .nodes
        .insert("archer".into(), vec!["sharp_nib".into()]);
    s.state.companion.down_s = 7.5;
    s.state.companion.hp = 0.25;
    s.items[0].place = Place::Companion;
    s.items[0].slot = 0;
    let uid = s.items[0].uid;
    assert_eq!(
        rig.cases.apply_save(&s).await.unwrap(),
        SaveOutcome::Applied
    );

    let (next, _) = rig.lease(id, None).await;
    let row = rig.cases.get(&rig.user(), &id.to_string()).await.unwrap();
    assert_eq!(row.state.companion, s.state.companion);
    let (items, _) = rig.cases.lease_view(rig.user, id).await;
    let it = items.iter().find(|i| i.uid == uid).unwrap();
    assert_eq!((it.place, it.slot), (Place::Companion, 0));

    // The old node's save arrives late: fenced off.
    let mut late = s.clone();
    (late.epoch, late.seq) = (epoch, 2);
    late.state.companion.role = "mender".into();
    assert_eq!(
        rig.cases.apply_save(&late).await.unwrap(),
        SaveOutcome::Stale
    );
    assert!(next > epoch);
    let row = rig.cases.get(&rig.user(), &id.to_string()).await.unwrap();
    assert_eq!(row.state.companion.role, "archer");
}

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

/// What the character has stored: gold, `save_seq`, ledger rows, quest rows, item rows and PK
/// kills.
async fn stored(rig: &Rig, id: Uuid) -> [i64; 6] {
    let mut out = [rig.gold(id).await, 0, rig.ledger_rows(id).await, 0, 0, 0];
    for (n, sql) in [
        (1, "SELECT save_seq FROM characters WHERE id = $1::uuid"),
        (
            3,
            "SELECT count(*) FROM character_quests WHERE character_id = $1::uuid",
        ),
        (4, "SELECT count(*) FROM items WHERE owner_id = $1::uuid"),
        (5, "SELECT count(*) FROM pk_kills WHERE killer = $1::uuid"),
    ] {
        out[n] = rig.i64(sql, id).await;
    }
    out
}

/// A save at `(epoch, 1)` that writes gold, a ledger row, a quest, an item and a PK kill of
/// `victim`.
async fn busy_save(rig: &Rig, id: Uuid, epoch: u64, victim: Uuid) -> CharacterSaveDto {
    let mut s = rig.save(id, epoch, 1).await;
    s.state.gold = 70;
    s.ledger = vec![gold(50)];
    s.quests = vec![QuestDto {
        quest: "first_steps".into(),
        state: QuestState::Active,
        stage: 1,
        counters: vec![1],
        completions: 0,
        available_unix_ms: None,
    }];
    let mut found = s.items[0].clone();
    found.uid = (u64::from(Uuid::new_v4().as_u128() as u32) << 20) | 11;
    found.place = Place::Bag;
    found.slot = 2;
    s.items.push(found);
    s.pk_kills = vec![PkKillDto {
        killer: id.hyphenated().to_string(),
        victim: victim.hyphenated().to_string(),
        zone_key: "ow:1:0".into(),
        lawful: false,
        reason: 0,
        at_unix_ms: 1_700_000_000_000,
    }];
    s
}

/// T1: an apply that dies part way (the database refuses a row after others were written)
/// leaves nothing behind, `save_seq` included, so the redelivery applies the save whole,
/// once.
#[tokio::test]
async fn a_crash_inside_an_apply_leaves_nothing_and_the_redelivery_applies_once() {
    let Some(rig) = Rig::new().await else { return };
    let (id, victim) = (rig.warden().await, rig.warden().await);
    let (e, _) = rig.lease(id, None).await;
    let before = stored(&rig, id).await;
    let good = busy_save(&rig, id, e, victim).await;

    let mut broken = good.clone();
    broken.pk_kills[0].at_unix_ms = u64::MAX; // past any timestamp
    assert!(rig.cases.apply_save(&broken).await.is_err());
    assert_eq!(stored(&rig, id).await, before);

    assert_eq!(
        rig.cases.apply_save(&good).await.unwrap(),
        SaveOutcome::Applied
    );
    let after = stored(&rig, id).await;
    assert_eq!(after, [70, 1, 1, 1, before[4] + 1, 1]);
    assert_eq!(
        rig.cases.apply_save(&good).await.unwrap(),
        SaveOutcome::Stale
    );
    assert_eq!(stored(&rig, id).await, after);
}

/// T1, M18: the API dies inside the lease transaction, after the handoff save was applied in
/// it. Neither the save nor the new epoch stays: the queued copy (or the client's retry)
/// still applies it, once.
#[tokio::test]
async fn a_crash_inside_the_lease_keeps_the_old_epoch_and_the_save_applies_once() {
    let Some(rig) = Rig::new().await else { return };
    let (id, victim) = (rig.warden().await, rig.warden().await);
    let (e, _) = rig.lease(id, None).await;
    let before = stored(&rig, id).await;
    let mut hand = busy_save(&rig, id, e, victim).await;
    hand.reason = SaveReason::Handoff;

    let mut tx = rig.db.begin().await.unwrap();
    let l = rig
        .cases
        .lease(&mut tx, rig.user, id, Some(&hand))
        .await
        .unwrap();
    assert_eq!(
        (l.handoff, l.character.lease_epoch),
        (Some(SaveOutcome::Applied), e + 1)
    );
    drop(tx); // no commit

    assert_eq!(stored(&rig, id).await, before);
    let (e2, out) = rig.lease(id, Some(&hand)).await;
    assert_eq!((e2, out), (e + 1, Some(SaveOutcome::Applied)));
    let after = stored(&rig, id).await;
    // The new epoch starts at seq 0 of its own; the handoff's rows are there once.
    assert_eq!(after[0], 70);
    assert_eq!(after[2..], [1, 1, before[4] + 1, 1]);
    assert_eq!(
        rig.cases.apply_save(&hand).await.unwrap(),
        SaveOutcome::Stale
    );
    assert_eq!(stored(&rig, id).await, after);
}

/// T1, M18: the lease and the worker apply the same final save at the same moment: whoever
/// locks the row first applies it, the other finds it stale.
#[tokio::test]
async fn a_handoff_racing_its_queued_copy_applies_once() {
    let Some(rig) = Rig::new().await else { return };
    let id = rig.warden().await;
    let (mut epoch, _) = rig.lease(id, None).await;
    for round in 1..=16i64 {
        let mut hand = rig.save(id, epoch, 1).await;
        hand.reason = SaveReason::Handoff;
        hand.state.gold = 100 + round as u64;
        hand.ledger = vec![gold(round)];
        let worker = async { rig.cases.apply_save(&hand).await.unwrap() };
        let enter = rig.lease(id, Some(&hand));
        // Both orders of first poll.
        let (queued, (next, handed)) = if round % 2 == 0 {
            tokio::join!(worker, enter)
        } else {
            let (l, w) = tokio::join!(enter, worker);
            (w, l)
        };
        let handed = handed.unwrap();
        let applied = [&queued, &handed]
            .into_iter()
            .filter(|o| **o == SaveOutcome::Applied)
            .count();
        assert_eq!(applied, 1, "round {round}: {queued:?} {handed:?}");
        assert_eq!(rig.gold(id).await, 100 + round, "round {round}");
        assert_eq!(rig.ledger_rows(id).await, round, "round {round}");
        assert_eq!(next, epoch + 1);
        epoch = next;
    }
}

/// M7 under load: every save of one lease delivered twice, shuffled, to four workers at once.
/// The newest always lands, no seq lands twice, and nothing lands behind a newer one.
#[tokio::test]
async fn shuffled_repeated_saves_from_four_workers_only_move_forward() {
    let Some(rig) = Rig::new().await else { return };
    let id = rig.warden().await;
    let (e, _) = rig.lease(id, None).await;
    let base = rig.save(id, e, 1).await;
    for round in 0..4u64 {
        // Seqs of this round, above the last round's, each twice.
        let first = round * 20 + 1;
        let mut jobs: Vec<CharacterSaveDto> = (first..first + 20)
            .chain(first..first + 20)
            .map(|seq| {
                let mut s = base.clone();
                s.seq = seq;
                s.state.gold = 1_000 + seq;
                s.ledger = vec![gold(seq as i64)];
                s
            })
            .collect();
        let mut x = 0x2545_F491_4F6C_DD1D_u64 ^ (round + 1);
        for i in (1..jobs.len()).rev() {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            jobs.swap(i, (x % (i as u64 + 1)) as usize);
        }
        let worker = async |n: usize| {
            for job in jobs.iter().skip(n).step_by(4) {
                let out = rig.cases.apply_save(job).await.unwrap();
                assert!(
                    matches!(out, SaveOutcome::Applied | SaveOutcome::Stale),
                    "{out:?}"
                );
            }
        };
        tokio::join!(worker(0), worker(1), worker(2), worker(3));
        let last = i64::try_from(first + 19).unwrap();
        assert_eq!(rig.gold(id).await, 1_000 + last, "round {round}");
        assert_eq!(
            rig.i64("SELECT save_seq FROM characters WHERE id = $1::uuid", id)
                .await,
            last
        );
        // In the order they were written, the ledger's seqs only grow: no repeat, nothing
        // behind a newer save.
        assert_eq!(
            rig.i64(
                "SELECT count(*) FROM (SELECT seq, lag(seq) OVER (ORDER BY id) AS prev \
                 FROM character_ledger WHERE character_id = $1::uuid) t WHERE seq <= prev",
                id
            )
            .await,
            0
        );
    }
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
            Arc::new(PgUids::new(rig.db.clone(), rig.cache.clone())),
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
            Arc::new(PgUids::new(rig.db.clone(), rig.cache.clone())),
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

/// Two fresh characters of two accounts with leases: A holds an unbound item U, B 500 gold.
struct Traders {
    ra: Rig,
    rb: Rig,
    a: Uuid,
    b: Uuid,
    ea: u64,
    eb: u64,
    u: ItemDto,
}

impl Traders {
    async fn new() -> Option<Self> {
        let ra = Rig::new().await?;
        let rb = other(&ra);
        let (a, b) = (ra.warden().await, rb.warden().await);
        let (ea, _) = ra.lease(a, None).await;
        let (eb, _) = rb.lease(b, None).await;
        let mut s = ra.save(a, ea, 1).await;
        let mut u = s.items[0].clone();
        u.uid = (u64::from(Uuid::new_v4().as_u128() as u32) << 20) | 7;
        u.bound = false;
        u.place = Place::Bag;
        u.slot = 3;
        u.power_roll = Some(1234);
        u.rare_name = Some([2, 5]);
        s.items.push(u.clone());
        assert_eq!(ra.cases.apply_save(&s).await.unwrap(), SaveOutcome::Applied);
        let mut s = rb.save(b, eb, 1).await;
        s.state.gold = 500;
        assert_eq!(rb.cases.apply_save(&s).await.unwrap(), SaveOutcome::Applied);
        Some(Self {
            ra,
            rb,
            a,
            b,
            ea,
            eb,
            u,
        })
    }

    /// The pair of a trade at seq 2 of both: A gives U, B gives 100 gold.
    async fn pair(&self) -> CharacterSavePairDto {
        let (a, b, u) = (self.a, self.b, self.u.uid);
        let mut ha = self.ra.save(a, self.ea, 2).await;
        ha.items.retain(|i| i.uid != u);
        ha.state.gold = 120;
        ha.ledger = vec![trade(-1, Some(u), b), trade(100, None, b)];
        let mut hb = self.rb.save(b, self.eb, 2).await;
        let mut got = self.u.clone();
        got.slot = 0;
        hb.items.push(got);
        hb.state.gold = 400;
        hb.ledger = vec![trade(1, Some(u), a), trade(-100, None, a)];
        CharacterSavePairDto {
            trade_id: u,
            a: ha,
            b: hb,
        }
    }

    /// Rows that hold `uid`, as `(owner_kind, owner)`: exactly one for an item that exists.
    async fn holders(&self, uid: u64) -> i64 {
        rb_kernel_testkit::fetch_i64(
            &self.ra.db,
            "SELECT count(*) FROM items WHERE uid = $1::bigint",
            &[(&uid.to_string()).into()],
        )
        .await
    }

    /// Open refund mail of `id` holding `uid`.
    async fn mailed(&self, id: Uuid, uid: u64) -> i64 {
        rb_kernel_testkit::fetch_i64(
            &self.ra.db,
            "SELECT count(*) FROM items i JOIN mail m ON m.id = i.owner_id \
             WHERE i.owner_kind = 3 AND m.character_id = $1::uuid AND m.kind = 3 \
             AND i.uid = $2::bigint",
            &[(&id.to_string()).into(), (&uid.to_string()).into()],
        )
        .await
    }
}

/// P20 (§16.2, §4.4): a trade commit is one `characters.save-pair` transaction. It moves the
/// item and the gold exactly once; a replay changes nothing; a later save that still lists the
/// item (the dupe attempt) is refused; and a save taken after the trade waits
/// (`requires_seq`) until the trade save is applied.
#[tokio::test]
async fn a_trade_pair_moves_items_once_and_refuses_every_dupe() {
    let Some(t) = Traders::new().await else {
        return;
    };
    let (a, b, u) = (t.a, t.b, t.u.uid);
    let (mine, _) = t.ra.cases.lease_view(t.ra.user, a).await;
    let stored = mine.iter().find(|i| i.uid == u).unwrap();
    assert_eq!(
        (stored.power_roll, stored.rare_name),
        (Some(1234), Some([2, 5]))
    );

    // A save of A taken after the trade waits for the trade save.
    let mut later = t.ra.save(a, t.ea, 3).await;
    later.items.retain(|i| i.uid != u);
    later.state.gold = 125;
    later.requires_seq = 2;
    assert_eq!(
        t.ra.cases.apply_save(&later).await.unwrap(),
        SaveOutcome::Waiting
    );

    let pair = t.pair().await;
    assert_eq!(
        t.ra.cases.apply_save_pair(&pair).await.unwrap(),
        SaveOutcome::Applied
    );
    let (mine, _) = t.ra.cases.lease_view(t.ra.user, a).await;
    let (theirs, _) = t.rb.cases.lease_view(t.rb.user, b).await;
    assert!(!owner_of(&mine, u) && owner_of(&theirs, u));
    assert_eq!(t.holders(u).await, 1);
    assert_eq!((t.ra.gold(a).await, t.rb.gold(b).await), (120, 400));
    let stored = theirs.iter().find(|i| i.uid == u).unwrap();
    assert_eq!(stored.power_roll, Some(1234), "the item keeps its rolls");

    // A replay of the same job changes nothing.
    assert_eq!(
        t.ra.cases.apply_save_pair(&pair).await.unwrap(),
        SaveOutcome::Stale
    );
    assert_eq!((t.ra.gold(a).await, t.rb.gold(b).await), (120, 400));

    // Now the waiting save goes through.
    assert_eq!(
        t.ra.cases.apply_save(&later).await.unwrap(),
        SaveOutcome::Applied
    );
    assert_eq!(t.ra.gold(a).await, 125);

    // The dupe attempt: a later save of A that still lists U (no trade entry) is refused.
    let mut dupe = t.ra.save(a, t.ea, 4).await;
    dupe.items.push(t.u.clone());
    assert_eq!(
        t.ra.cases.apply_save(&dupe).await.unwrap(),
        SaveOutcome::Rejected("foreign_item".into())
    );
    let (theirs, _) = t.rb.cases.lease_view(t.rb.user, b).await;
    assert!(owner_of(&theirs, u));
    assert_eq!(t.holders(u).await, 1);
}

/// The `pk-loot` row of an item picked up at `at`.
fn loot(uid: u64, at: u64, giver: Uuid) -> LedgerEntryDto {
    LedgerEntryDto {
        kind: LedgerKind::PkLoot,
        amount: 1,
        item_uid: Some(uid),
        reference: Some(loot_ref(at, Some(&giver.to_string()))),
    }
}

/// M9: A throws U out and B picks it up. B's save takes the row while A's is still stored with it;
/// an older save of A that lists U lands after that: U stays B's, the rest of the save stands and
/// nobody is flagged. A's next save and both reloads agree.
#[tokio::test]
async fn a_thrown_item_moves_once_whatever_order_the_saves_land_in() {
    let Some(t) = Traders::new().await else {
        return;
    };
    let (a, b, u) = (t.a, t.b, t.u.uid);
    let mut old = t.ra.save(a, t.ea, 2).await;
    assert!(owner_of(&old.items, u));
    old.state.gold = 33;
    let mut sb = t.rb.save(b, t.eb, 2).await;
    let mut got = t.u.clone();
    got.slot = 0;
    sb.items.push(got);
    sb.ledger = vec![loot(u, 1_800_000_000_000, a)];
    assert_eq!(
        t.rb.cases.apply_save(&sb).await.unwrap(),
        SaveOutcome::Applied
    );
    assert_eq!(
        t.ra.cases.apply_save(&old).await.unwrap(),
        SaveOutcome::Applied
    );
    assert_eq!((t.ra.gold(a).await, t.ra.flags(a).await), (33, 0));
    let mut sa = t.ra.save(a, t.ea, 3).await;
    sa.items.retain(|i| i.uid != u);
    assert_eq!(
        t.ra.cases.apply_save(&sa).await.unwrap(),
        SaveOutcome::Applied
    );
    let (mine, _) = t.ra.cases.lease_view(t.ra.user, a).await;
    let (theirs, _) = t.rb.cases.lease_view(t.rb.user, b).await;
    assert!(!owner_of(&mine, u) && owner_of(&theirs, u));
    assert_eq!(t.holders(u).await, 1);
}

/// M9: the thrower's save lands first and deletes the row: the taker's save puts it back.
#[tokio::test]
async fn a_thrown_item_saved_away_first_is_the_takers_too() {
    let Some(t) = Traders::new().await else {
        return;
    };
    let (a, b, u) = (t.a, t.b, t.u.uid);
    let mut sa = t.ra.save(a, t.ea, 2).await;
    sa.items.retain(|i| i.uid != u);
    assert_eq!(
        t.ra.cases.apply_save(&sa).await.unwrap(),
        SaveOutcome::Applied
    );
    assert_eq!(t.holders(u).await, 0, "on the ground");
    let mut sb = t.rb.save(b, t.eb, 2).await;
    let mut got = t.u.clone();
    got.slot = 0;
    sb.items.push(got);
    sb.ledger = vec![loot(u, 1_800_000_000_000, a)];
    assert_eq!(
        t.rb.cases.apply_save(&sb).await.unwrap(),
        SaveOutcome::Applied
    );
    let (theirs, _) = t.rb.cases.lease_view(t.rb.user, b).await;
    assert!(owner_of(&theirs, u));
}

/// M9: B picked U up, threw it out again and C picked it up, and C's save lands before B's: the
/// newest pick-up owns it.
#[tokio::test]
async fn the_newest_pick_up_owns_the_item() {
    let Some(t) = Traders::new().await else {
        return;
    };
    let (a, b, u) = (t.a, t.b, t.u.uid);
    let rc = other(&t.ra);
    let c = rc.warden().await;
    let (ec, _) = rc.lease(c, None).await;
    let mut got = t.u.clone();
    got.slot = 0;
    let mut sc = rc.save(c, ec, 1).await;
    sc.items.push(got.clone());
    sc.ledger = vec![loot(u, 1_800_000_005_000, b)];
    let mut sb = t.rb.save(b, t.eb, 2).await;
    sb.items.push(got);
    sb.ledger = vec![loot(u, 1_800_000_000_000, a)];
    assert_eq!(
        rc.cases.apply_save(&sc).await.unwrap(),
        SaveOutcome::Applied
    );
    assert_eq!(
        t.rb.cases.apply_save(&sb).await.unwrap(),
        SaveOutcome::Applied
    );
    assert_eq!(t.rb.flags(b).await, 0);
    let (last, _) = rc.cases.lease_view(rc.user, c).await;
    assert!(owner_of(&last, u));
    assert_eq!(t.holders(u).await, 1);
}

/// The pair of `from` (at `seq`, which waits for `seq - 1`) giving `item` to `to` for 100 gold,
/// made at `at`.
async fn give(
    (rf, from, ef, seq): (&Rig, Uuid, u64, u64),
    (rt, to, et, to_seq): (&Rig, Uuid, u64, u64),
    item: &ItemDto,
    at: u64,
) -> CharacterSavePairDto {
    let mut a = rf.save(from, ef, seq).await;
    a.requires_seq = seq - 1;
    a.saved_unix_ms = at;
    a.items.retain(|i| i.uid != item.uid);
    a.state.gold += 100;
    a.ledger = vec![trade(-1, Some(item.uid), to), trade(100, None, to)];
    let mut b = rt.save(to, et, to_seq).await;
    b.saved_unix_ms = at;
    b.items.retain(|i| i.uid != item.uid);
    b.items.push(in_bag(item));
    b.state.gold = b.state.gold.wrapping_sub(100);
    b.ledger = vec![trade(1, Some(item.uid), from), trade(-100, None, from)];
    CharacterSavePairDto {
        trade_id: item.uid ^ at,
        a,
        b,
    }
}

fn in_bag(item: &ItemDto) -> ItemDto {
    ItemDto {
        place: Place::Bag,
        slot: 0,
        ..item.clone()
    }
}

/// Another account's character with a lease and 500 gold at seq 1.
async fn third(rig: &Rig) -> (Rig, Uuid, u64) {
    let r = other(rig);
    let id = r.warden().await;
    let (e, _) = r.lease(id, None).await;
    let mut s = r.save(id, e, 1).await;
    s.state.gold = 500;
    assert_eq!(r.cases.apply_save(&s).await.unwrap(), SaveOutcome::Applied);
    (r, id, e)
}

const T: u64 = 1_800_000_000_000;

/// B's save of the pick-up of `item`, which `giver` threw out, at seq 2.
async fn pick_up(t: &Traders, item: &ItemDto, giver: Uuid) -> CharacterSaveDto {
    let mut s = t.rb.save(t.b, t.eb, 2).await;
    s.items.push(in_bag(item));
    s.ledger = vec![loot(item.uid, T, giver)];
    s
}

/// A throws U out, B picks it up and trades it to C at once. The pair waits for the pick-up's
/// save; an old save of A that still lists U leaves it with C and the rest of it stands.
#[tokio::test]
async fn an_item_traded_right_after_its_pick_up_arrives() {
    let Some(t) = Traders::new().await else {
        return;
    };
    let (rc, c, ec) = third(&t.ra).await;
    let mut old = t.ra.save(t.a, t.ea, 2).await;
    old.state.gold = 33;
    let took = pick_up(&t, &t.u, t.a).await;
    let pair = give((&t.rb, t.b, t.eb, 3), (&rc, c, ec, 2), &t.u, T + 5_000).await;
    assert_eq!(
        t.rb.cases.apply_save_pair(&pair).await.unwrap(),
        SaveOutcome::Waiting
    );
    assert_eq!(
        t.rb.cases.apply_save(&took).await.unwrap(),
        SaveOutcome::Applied
    );
    assert_eq!(
        t.rb.cases.apply_save_pair(&pair).await.unwrap(),
        SaveOutcome::Applied
    );
    assert_eq!(
        t.ra.cases.apply_save(&old).await.unwrap(),
        SaveOutcome::Applied
    );
    assert_eq!((t.ra.gold(t.a).await, t.ra.flags(t.a).await), (33, 0));
    assert_eq!((t.rb.gold(t.b).await, rc.gold(c).await), (600, 400));
    let (theirs, _) = rc.cases.lease_view(rc.user, c).await;
    assert!(owner_of(&theirs, t.u.uid));
    assert_eq!(t.holders(t.u.uid).await, 1);
}

/// The same with B giving U back to A: A's old save is older than the pair and dropped.
#[tokio::test]
async fn a_picked_up_item_traded_back_is_its_first_owners() {
    let Some(t) = Traders::new().await else {
        return;
    };
    let old = t.ra.save(t.a, t.ea, 2).await;
    let took = pick_up(&t, &t.u, t.a).await;
    let mut pair = give(
        (&t.rb, t.b, t.eb, 3),
        (&t.ra, t.a, t.ea, 3),
        &t.u,
        T + 5_000,
    )
    .await;
    // A gift: A has no 100 gold.
    pair.a.state.gold -= 100;
    pair.a.ledger.pop();
    pair.b.state.gold = pair.b.state.gold.wrapping_add(100);
    pair.b.ledger.pop();
    assert_eq!(
        t.rb.cases.apply_save(&took).await.unwrap(),
        SaveOutcome::Applied
    );
    assert_eq!(
        t.rb.cases.apply_save_pair(&pair).await.unwrap(),
        SaveOutcome::Applied
    );
    assert_eq!(
        t.ra.cases.apply_save(&old).await.unwrap(),
        SaveOutcome::Stale
    );
    let (mine, _) = t.ra.cases.lease_view(t.ra.user, t.a).await;
    assert!(owner_of(&mine, t.u.uid));
    assert_eq!(t.holders(t.u.uid).await, 1);
}

/// A monster's drop has no row until a save of its taker. A pair that comes without one is refused
/// and the item is gone, so the room saves the giver before it lets the trade commit.
#[tokio::test]
async fn a_new_item_needs_the_givers_save_before_the_pair() {
    let Some(t) = Traders::new().await else {
        return;
    };
    let (rc, c, ec) = third(&t.ra).await;
    let mut new = t.u.clone();
    new.uid += 1;
    let bare = give((&t.rb, t.b, t.eb, 2), (&rc, c, ec, 2), &new, T).await;
    assert_eq!(
        t.rb.cases.apply_save_pair(&bare).await.unwrap(),
        SaveOutcome::Rejected("not_owned".into())
    );
    assert_eq!(t.holders(new.uid).await, 0);

    new.uid += 1;
    let mut first = t.rb.save(t.b, t.eb, 3).await;
    first.items.push(in_bag(&new));
    let pair = give((&t.rb, t.b, t.eb, 4), (&rc, c, ec, 3), &new, T).await;
    assert_eq!(
        t.rb.cases.apply_save_pair(&pair).await.unwrap(),
        SaveOutcome::Waiting
    );
    assert_eq!(
        t.rb.cases.apply_save(&first).await.unwrap(),
        SaveOutcome::Applied
    );
    assert_eq!(
        t.rb.cases.apply_save_pair(&pair).await.unwrap(),
        SaveOutcome::Applied
    );
    let (theirs, _) = rc.cases.lease_view(rc.user, c).await;
    assert!(owner_of(&theirs, new.uid));
}

/// B picked U up and threw it out, C picked it up and traded it to D, and B's save comes last: it
/// does not take U from D.
#[tokio::test]
async fn a_late_pick_up_does_not_take_back_what_was_traded_on() {
    let Some(t) = Traders::new().await else {
        return;
    };
    let (rc, c, ec) = third(&t.ra).await;
    let (rd, d, ed) = third(&t.ra).await;
    let late = pick_up(&t, &t.u, t.a).await;
    let mut sc = rc.save(c, ec, 2).await;
    sc.items.push(in_bag(&t.u));
    sc.ledger = vec![loot(t.u.uid, T + 5_000, t.b)];
    assert_eq!(
        rc.cases.apply_save(&sc).await.unwrap(),
        SaveOutcome::Applied
    );
    let pair = give((&rc, c, ec, 3), (&rd, d, ed, 2), &t.u, T + 9_000).await;
    assert_eq!(
        rc.cases.apply_save_pair(&pair).await.unwrap(),
        SaveOutcome::Applied
    );
    assert_eq!(
        t.rb.cases.apply_save(&late).await.unwrap(),
        SaveOutcome::Applied
    );
    assert_eq!(t.rb.flags(t.b).await, 0);
    let (theirs, _) = rd.cases.lease_view(rd.user, d).await;
    assert!(owner_of(&theirs, t.u.uid), "U stays D's");
    assert_eq!(t.holders(t.u.uid).await, 1);
}

/// A traded U to B, who threw it out, and C's pick-up lands before the pair: U is C's and the
/// trade still pays A.
#[tokio::test]
async fn a_pair_after_a_later_pick_up_still_pays() {
    let Some(t) = Traders::new().await else {
        return;
    };
    let (rc, c, ec) = third(&t.ra).await;
    let mut pair = t.pair().await;
    pair.a.saved_unix_ms = T;
    pair.b.saved_unix_ms = T;
    let mut sc = rc.save(c, ec, 2).await;
    sc.items.push(in_bag(&t.u));
    sc.ledger = vec![loot(t.u.uid, T + 5_000, t.b)];
    assert_eq!(
        rc.cases.apply_save(&sc).await.unwrap(),
        SaveOutcome::Applied
    );
    assert_eq!(
        t.ra.cases.apply_save_pair(&pair).await.unwrap(),
        SaveOutcome::Applied
    );
    assert_eq!((t.ra.gold(t.a).await, t.rb.gold(t.b).await), (120, 400));
    let (theirs, _) = rc.cases.lease_view(rc.user, c).await;
    assert!(owner_of(&theirs, t.u.uid), "U stays C's");
    assert_eq!(t.holders(t.u.uid).await, 1);
}

/// B lists U in the save that tells of its pick-up, while the row is still A's. A's old save that
/// lists U leaves it in escrow.
#[tokio::test]
async fn an_item_listed_in_the_save_of_its_pick_up_goes_into_escrow() {
    let Some(t) = Traders::new().await else {
        return;
    };
    let old = t.ra.save(t.a, t.ea, 2).await;
    let mut s = pick_up(&t, &t.u, t.a).await;
    let mut item = Box::new(s.items.pop().unwrap());
    item.place = Place::Escrow;
    s.market = vec![MarketOpDto::List {
        listing: Uuid::from_u128(u128::from(item.uid)).to_string(),
        item,
        price: 100,
        fee: 10,
        slot_kind: 0,
        power: 1,
    }];
    assert_eq!(
        t.rb.cases.apply_save(&s).await.unwrap(),
        SaveOutcome::Applied
    );
    assert_eq!(
        t.ra.cases.apply_save(&old).await.unwrap(),
        SaveOutcome::Applied
    );
    let escrow = rb_kernel_testkit::fetch_i64(
        &t.ra.db,
        "SELECT count(*) FROM items WHERE uid = $1::bigint AND owner_kind = 2",
        &[(&t.u.uid.to_string()).into()],
    )
    .await;
    assert_eq!(escrow, 1);
}

/// A forged pair that gives U to B while A keeps it is refused whole and flagged; nothing is
/// duplicated (U still has one row).
#[tokio::test]
async fn a_forged_pair_that_would_dupe_is_refused() {
    let Some(t) = Traders::new().await else {
        return;
    };
    let (a, u) = (t.a, t.u.uid);
    let mut pair = t.pair().await;
    pair.a.items.push(t.u.clone());
    let before = t.ra.flags(a).await;
    assert_eq!(
        t.ra.cases.apply_save_pair(&pair).await.unwrap(),
        SaveOutcome::Rejected("bad_pair".into())
    );
    assert_eq!(t.ra.flags(a).await, before + 1);
    assert_eq!(t.holders(u).await, 1, "no copy of U");
    assert_eq!((t.ra.gold(a).await, t.rb.gold(t.b).await), (20, 500));
}

/// M16, P26: a seasonal character cannot trade with an eternal one. A pair across realms (no
/// node builds one: they share no instance) is refused whole and flagged; U never reaches B
/// (it comes back to A by refund mail, as for any refused pair) and neither side's gold moves.
#[tokio::test]
async fn a_seasonal_character_cannot_trade_with_an_eternal_one() {
    let Some(t) = Traders::new().await else {
        return;
    };
    let (a, b, u) = (t.a, t.b, t.u.uid);
    let season = (Uuid::new_v4().as_u128() % 15_000) as u16 + 1000;
    t.rb.move_to_realm(b, season).await;
    let pair = t.pair().await;
    let before = t.ra.flags(a).await;
    assert_eq!(
        t.ra.cases.apply_save_pair(&pair).await.unwrap(),
        SaveOutcome::Rejected("realm_mismatch".into())
    );
    assert_eq!(t.ra.flags(a).await, before + 1);
    assert_eq!(t.holders(u).await, 1);
    let (theirs, _) = t.rb.cases.lease_view(t.rb.user, b).await;
    assert!(!owner_of(&theirs, u), "U is not B's");
    assert_eq!(t.mailed(a, u).await, 1, "U comes back to A");
    assert_eq!((t.ra.gold(a).await, t.rb.gold(b).await), (20, 500));
}

/// A half that fails (B also claims a third character's item) applies neither half: both
/// keep their gold and U is not B's.
#[tokio::test]
async fn a_failing_half_applies_neither_half() {
    let Some(t) = Traders::new().await else {
        return;
    };
    let rc = other(&t.ra);
    let c = rc.warden().await;
    let (cs, _) = rc.cases.lease_view(rc.user, c).await;
    let mut pair = t.pair().await;
    let mut stolen = cs[0].clone();
    stolen.place = Place::Bag;
    stolen.slot = 9;
    pair.b.items.push(stolen);
    assert!(matches!(
        t.ra.cases.apply_save_pair(&pair).await.unwrap(),
        SaveOutcome::Rejected(_)
    ));
    assert_eq!((t.ra.gold(t.a).await, t.rb.gold(t.b).await), (20, 500));
    let (theirs, _) = t.rb.cases.lease_view(t.rb.user, t.b).await;
    assert!(!owner_of(&theirs, t.u.uid));
    assert_eq!(t.holders(t.u.uid).await, 1);
}

/// The fix of the P20 review: B's lease is replaced (an `/enter` elsewhere inside the kick
/// window) before the pair lands. The pair is aborted at once: B loads as before the trade
/// (its new lease), A's later saves stop waiting and apply without the trade (the gold it got
/// is taken back, the item it got stays B's), and the item A gave comes back to A by refund
/// mail. U and V each keep exactly one row.
#[tokio::test]
async fn a_pair_of_a_replaced_lease_aborts_and_releases_the_other_side() {
    let Some(t) = Traders::new().await else {
        return;
    };
    let (a, b, u) = (t.a, t.b, t.u.uid);
    // B also gives an item V.
    let (bs, _) = t.rb.cases.lease_view(t.rb.user, b).await;
    let mut v = bs[0].clone();
    v.uid = u + 1;
    v.bound = false;
    v.place = Place::Bag;
    v.slot = 4;
    let mut s = t.rb.save(b, t.eb, 2).await;
    s.state.gold = 500;
    s.items.push(v.clone());
    assert_eq!(
        t.rb.cases.apply_save(&s).await.unwrap(),
        SaveOutcome::Applied
    );

    let mut pair = t.pair().await;
    pair.a.seq = 2;
    pair.b.seq = 3;
    let mut got_v = v.clone();
    got_v.slot = 5;
    pair.a.items.push(got_v.clone());
    pair.a.ledger.push(trade(1, Some(v.uid), b));
    pair.b.items.retain(|i| i.uid != v.uid);
    pair.b.ledger.push(trade(-1, Some(v.uid), a));

    // A keeps playing: its next save (with V and the 100 gold) requires the trade save.
    let mut later = t.ra.save(a, t.ea, 3).await;
    later.items.retain(|i| i.uid != u);
    later.items.push(got_v);
    later.state.gold = 130;
    later.requires_seq = 2;
    assert_eq!(
        t.ra.cases.apply_save(&later).await.unwrap(),
        SaveOutcome::Waiting
    );

    // B enters elsewhere: its lease moves on with the state before the trade.
    let (eb2, _) = t.rb.lease(b, None).await;
    assert!(eb2 > t.eb);
    assert_eq!(
        t.ra.cases.apply_save_pair(&pair).await.unwrap(),
        SaveOutcome::Aborted("lease_replaced".into())
    );
    // A is released at once: its waiting save applies, without V and without B's 100 gold.
    assert_eq!(
        t.ra.cases.apply_save(&later).await.unwrap(),
        SaveOutcome::Applied
    );
    assert_eq!(t.ra.gold(a).await, 30);
    let (mine, _) = t.ra.cases.lease_view(t.ra.user, a).await;
    let (theirs, _) = t.rb.cases.lease_view(t.rb.user, b).await;
    assert!(
        !owner_of(&mine, v.uid) && owner_of(&theirs, v.uid),
        "V stays B's"
    );
    assert_eq!(t.mailed(a, u).await, 1, "U comes back to A by mail");
    assert!(!owner_of(&theirs, u));
    assert_eq!((t.holders(u).await, t.holders(v.uid).await), (1, 1));
    assert_eq!(t.rb.gold(b).await, 500, "B keeps its gold");
    assert_eq!(t.ra.flags(a).await, 0, "an abort is not a cheat");
    // Later saves of A keep applying (no wait, no rejection), still without V.
    let mut next = t.ra.save(a, t.ea, 4).await;
    let mut again = v.clone();
    again.slot = 5;
    next.items.push(again);
    next.requires_seq = 2;
    assert_eq!(
        t.ra.cases.apply_save(&next).await.unwrap(),
        SaveOutcome::Applied
    );
    let (theirs, _) = t.rb.cases.lease_view(t.rb.user, b).await;
    assert!(owner_of(&theirs, v.uid));
    // A replay of the aborted pair changes nothing.
    assert!(matches!(
        t.ra.cases.apply_save_pair(&pair).await.unwrap(),
        SaveOutcome::Stale | SaveOutcome::Aborted(_)
    ));
    assert_eq!(t.mailed(a, u).await, 1);
}

/// T1: an abort releases the saves that require the trade, so a pair that will never commit
/// still waits for the save its own trade requires: released first, A's next save would make
/// that one stale.
#[tokio::test]
async fn a_pair_that_would_abort_waits_for_the_save_it_requires() {
    let Some(t) = Traders::new().await else {
        return;
    };
    let (a, b, u) = (t.a, t.b, t.u.uid);
    // A's save at seq 2 (say, with a mail claim) is still queued; the trade is at seq 3.
    let mut earlier = t.ra.save(a, t.ea, 2).await;
    earlier.state.gold = 25;
    let mut pair = t.pair().await;
    pair.a.seq = 3;
    pair.a.requires_seq = 2;
    pair.a.state.gold = 125;
    let (eb2, _) = t.rb.lease(b, None).await;
    assert!(eb2 > t.eb);

    assert_eq!(
        t.ra.cases.apply_save_pair(&pair).await.unwrap(),
        SaveOutcome::Waiting
    );
    assert_eq!(t.mailed(a, u).await, 0, "not aborted yet");
    assert_eq!(
        t.ra.cases.apply_save(&earlier).await.unwrap(),
        SaveOutcome::Applied
    );
    assert_eq!(t.ra.gold(a).await, 25);
    assert_eq!(
        t.ra.cases.apply_save_pair(&pair).await.unwrap(),
        SaveOutcome::Aborted("lease_replaced".into())
    );
    assert_eq!(t.mailed(a, u).await, 1);
    assert_eq!(t.holders(u).await, 1);
}

/// P21 (§13.7): the refund mail of an aborted trade (P20) is a mail like any other: taking it
/// at a mailbox puts the item back in the bag, once.
#[tokio::test]
async fn the_refund_of_an_aborted_trade_is_claimable_once() {
    let Some(t) = Traders::new().await else {
        return;
    };
    let (a, b, u) = (t.a, t.b, t.u.uid);
    let pair = t.pair().await;
    // B enters elsewhere: the pair never commits and U comes back to A by mail.
    let _ = t.rb.lease(b, None).await;
    assert!(matches!(
        t.ra.cases.apply_save_pair(&pair).await.unwrap(),
        SaveOutcome::Aborted(_)
    ));
    let mail =
        t.ra.cases
            .mail_of(&t.ra.user(), &a.to_string())
            .await
            .unwrap();
    let refund = mail.iter().find(|m| m.kind == 3).unwrap().clone();
    assert_eq!(refund.items.iter().map(|i| i.uid).collect::<Vec<_>>(), [u]);

    // A's sim (which gave U and got the 100 gold) takes the refund: U is in its bag again.
    let mut s = t.ra.save(a, t.ea, 3).await;
    s.requires_seq = 2;
    s.state.gold = 120;
    let mut it = refund.items[0].clone();
    it.place = Place::Bag;
    it.slot = 7;
    s.items.push(it);
    s.mail_claims = vec![MailClaimDto {
        mail_id: refund.id.clone(),
        gold: refund.gold,
        items: vec![u],
    }];
    assert_eq!(
        t.ra.cases.apply_save(&s).await.unwrap(),
        SaveOutcome::Applied
    );
    let (mine, _) = t.ra.cases.lease_view(t.ra.user, a).await;
    assert!(mine.iter().any(|i| i.uid == u && i.slot == 7));
    assert_eq!(t.mailed(a, u).await, 0);
    assert_eq!(t.holders(u).await, 1);
    assert_eq!(
        t.ra.gold(a).await,
        20,
        "the 100 gold of the aborted trade is taken back"
    );
    assert!(
        t.ra.cases
            .mail_of(&t.ra.user(), &a.to_string())
            .await
            .unwrap()
            .is_empty()
    );
    // A second claim of it gives nothing more.
    // (The sim purse still holds the trade's 100 gold, which every save of this lease gives back.)
    let mut s = t.ra.save(a, t.ea, 4).await;
    s.state.gold = 125;
    s.mail_claims = vec![MailClaimDto {
        mail_id: refund.id,
        gold: 5,
        items: Vec::new(),
    }];
    assert_eq!(
        t.ra.cases.apply_save(&s).await.unwrap(),
        SaveOutcome::Applied
    );
    assert_eq!(t.ra.gold(a).await, 20);
    assert_eq!(t.holders(u).await, 1);
}

/// A rated arena match (mmo.md §15.8, P28) moves the ratings of its characters once, however
/// often the job runs.
#[tokio::test]
async fn an_arena_result_rates_each_character_once() {
    use rb_game_ticket::mmo::{ArenaPlayerDto, ArenaResultDto};
    let Some(rig) = Rig::new().await else { return };
    let (a, b) = (rig.warden().await, rig.warden().await);
    let player = |id: Uuid, team| ArenaPlayerDto {
        character_id: id.hyphenated().to_string(),
        team,
    };
    let result = ArenaResultDto {
        match_id: Uuid::now_v7().hyphenated().to_string(),
        bracket: 1,
        winner: Some(1),
        players: vec![player(a, 0), player(b, 1)],
    };
    assert!(rig.cases.apply_arena_result(&result).await.unwrap());
    assert!(!rig.cases.apply_arena_result(&result).await.unwrap());
    assert_eq!(
        rig.cases.arena_rating(a, 1).await.unwrap(),
        Some((1484, 0, 1))
    );
    assert_eq!(
        rig.cases.arena_rating(b, 1).await.unwrap(),
        Some((1516, 1, 0))
    );
    // Another bracket is another rating.
    assert_eq!(rig.cases.arena_rating(a, 2).await.unwrap(), None);
}

/// A rift run's result (mmo.md §14.3, §14.6, P25): a keystone cleared in time writes a ladder
/// entry once, the board keeps each character's best and lists best first, and other runs are
/// only recorded.
#[tokio::test]
async fn a_rift_run_writes_ladder_entries_best_first() {
    use rb_game_ticket::mmo::{RiftMemberDto, RiftResultDto};
    use rb_mod_characters::domain::Board;
    let Some(rig) = Rig::new().await else { return };
    // A realm of the test's own: boards are per realm and the database is shared.
    let realm = (Uuid::new_v4().as_u128() % 15_000) as u16 + 1000;
    let (a, b, c) = (rig.warden().await, rig.warden().await, rig.warden().await);
    for id in [a, b, c] {
        rig.move_to_realm(id, realm).await;
    }
    let result = |who: &[Uuid], level: u8, time_ms: u32, success: bool| RiftResultDto {
        instance: Uuid::now_v7().hyphenated().to_string(),
        realm,
        level,
        time_ms,
        success,
        members: who
            .iter()
            .map(|id| RiftMemberDto {
                character_id: id.hyphenated().to_string(),
                class: "warden".to_owned(),
            })
            .collect(),
        present: who.iter().map(|id| id.hyphenated().to_string()).collect(),
        week: 0,
    };
    let apply = async |r: &RiftResultDto| rig.cases.apply_rift_result(r).await.unwrap();
    let entries = async |id: Uuid| {
        rig.i64(
            "SELECT count(*) FROM ladder_entries WHERE character_id = $1::uuid",
            id,
        )
        .await
    };

    // A normal rift and a late keystone are recorded and rank nobody.
    assert!(apply(&result(&[a], 0, 100_000, true)).await);
    assert!(apply(&result(&[a], 9, 950_000, false)).await);
    assert_eq!(entries(a).await, 0);

    let first = result(&[a], 3, 600_000, true);
    assert!(apply(&first).await);
    assert!(!apply(&first).await, "the job may run again");
    assert_eq!(entries(a).await, 1);
    assert!(apply(&result(&[b], 5, 800_000, true)).await);
    assert!(apply(&result(&[c], 5, 500_000, true)).await);
    // Only a better run replaces a character's entry: a lower level never, a faster one does.
    assert!(apply(&result(&[a], 2, 100_000, true)).await);
    assert!(apply(&result(&[a], 3, 700_000, true)).await);
    assert!(apply(&result(&[a], 3, 400_000, true)).await);
    assert!(apply(&result(&[a, b], 7, 300_000, true)).await);

    let board = async |board, class| {
        rig.cases
            .ladder(realm, board, class)
            .await
            .unwrap()
            .iter()
            .map(|r| (r.character_id, r.score, r.time_ms))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        board(Board::RiftSolo, None).await,
        [
            (c, 5, Some(500_000)),
            (b, 5, Some(800_000)),
            (a, 3, Some(400_000)),
        ]
    );
    assert_eq!(board(Board::RiftSolo, Some("warden")).await.len(), 3);
    assert!(board(Board::RiftSolo, Some("hexer")).await.is_empty());
    let party = board(Board::RiftParty, None).await;
    assert_eq!(party.len(), 2, "{party:?}");
    assert!(party.iter().all(|r| (r.1, r.2) == (7, Some(300_000))));
    assert!(board(Board::LevelRace, None).await.is_empty());
}

/// A save that reaches the level cap enters the level race once, and a mastery level moves the
/// mastery board (mmo.md §14.6, P25).
#[tokio::test]
async fn saves_enter_the_level_race_and_the_mastery_board() {
    use rb_mod_characters::domain::Board;
    let Some(rig) = Rig::new().await else { return };
    let realm = (Uuid::new_v4().as_u128() % 15_000) as u16 + 16_000;
    let id = rig.warden().await;
    rig.move_to_realm(id, realm).await;
    let (epoch, _) = rig.lease(id, None).await;
    for (seq, level, mastery) in [(1, 98, 0), (2, 99, 0), (3, 99, 4), (4, 99, 4)] {
        let mut save = rig.save(id, epoch, seq).await;
        save.state.level = level;
        save.state.mastery_level = mastery;
        assert_eq!(
            rig.cases.apply_save(&save).await.unwrap(),
            SaveOutcome::Applied,
            "save {seq}"
        );
    }
    for (board, score) in [(Board::LevelRace, 99), (Board::Mastery, 4)] {
        let rows = rig.cases.ladder(realm, board, None).await.unwrap();
        assert_eq!(rows.len(), 1, "{board:?}");
        assert_eq!((rows[0].character_id, rows[0].score), (id, score));
    }
}

/// P26: item uids from block 2^23 on are 2^63 or more and do not fit bigint. They are stored as
/// their 64 bits and read back exactly: the starter kit of a new character at the boundary blocks
/// (2^23 and the last block, 2^24 - 1) round-trips through the insert, the export, a save that
/// moves the items and the ledger, and `item_uid_u64` reads the stored value.
#[tokio::test]
async fn item_uids_at_the_bigint_boundary_round_trip() {
    use rb_game_ticket::mmo::UID_BLOCK_MAX;
    for block in [1u64 << 23, UID_BLOCK_MAX] {
        let Some(rig) = Rig::new().await else { return };
        let want = [item_uid(block, 1).unwrap(), item_uid(block, 2).unwrap()];
        assert!(want[0] > i64::MAX as u64);
        // These uids are fixed: drop the rows of an earlier run of this test.
        for u in want {
            let sql = format!(
                "DELETE FROM items WHERE uid = {}",
                rb_mod_characters::infra::uid_db(u)
            );
            rb_kernel_testkit::exec(&rig.db, &sql, &[]).await;
        }
        // The kit's uids come from this block, wherever the database's high-water mark is.
        let rig = Rig {
            cases: rig.cases_with(Arc::new(OneBlock(block, AtomicU64::new(1)))),
            ..rig
        };
        let id = rig.warden().await;
        let (items, _) = rig.cases.lease_view(rig.user, id).await;
        let mut got: Vec<u64> = items.iter().map(|i| i.uid).collect();
        got.sort_unstable();
        assert_eq!(got, want, "block {block}");
        let stored = rb_kernel_testkit::fetch_string(
            &rig.db,
            "SELECT string_agg(item_uid_u64(uid)::text, ',' ORDER BY item_uid_u64(uid)) \
             FROM items WHERE owner_id = $1::uuid",
            &[(&id.to_string()).into()],
        )
        .await;
        assert_eq!(stored, format!("{},{}", want[0], want[1]));

        // A save that moves both items to the bag and drops one into the stash keeps the uids.
        let (e, _) = rig.lease(id, None).await;
        let mut s = rig.save(id, e, 1).await;
        for (k, it) in s.items.iter_mut().enumerate() {
            it.place = Place::Bag;
            it.slot = k as u16;
        }
        let mut j = s.items.remove(0);
        j.place = Place::Stash;
        j.slot = 3;
        s.stash.push(j.clone());
        assert_eq!(
            rig.cases.apply_save(&s).await.unwrap(),
            SaveOutcome::Applied
        );
        let (items, stash) = rig.cases.lease_view(rig.user, id).await;
        assert_eq!(stash.iter().map(|i| i.uid).collect::<Vec<_>>(), [j.uid]);
        assert_eq!(items.len(), 1);
        assert!(want.contains(&items[0].uid) && items[0].uid != j.uid);
    }
}
