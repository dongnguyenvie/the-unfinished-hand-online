//! P31 (`docs/specs/mmo.md` §16.4): anti-cheat and ops on Postgres (`TEST_DATABASE_URL`,
//! skipped when unset).
//!
//! - a GM give arrives by mail, with its audit row; without an audit log nothing is given;
//! - the flag a zone node raises shows in the admin list until it is reviewed;
//! - the hourly review flags an hour over its thresholds, and kill trading.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use chrono::Utc;
use rb_game_ticket::mmo::{
    CharacterFlagDto, CharacterSaveDto, ItemDto, MailKind, MailNoticeDto, SaveReason,
    UID_BLOCK_KEY, mail_channel,
};
use rb_infra_cache::Cache;
use rb_infra_cache::memory::MemoryCache;
use rb_infra_events::MemoryOutbox;
use rb_infra_pubsub::PubSub;
use rb_infra_pubsub::memory::MemoryPubSub;
use rb_kernel_core::{AppError, FixedClock};
use rb_kernel_db::{Db, Tx};
use rb_kernel_http::Guards;
use rb_kernel_testkit::{Arg, exec, fetch_i64};
use rb_mod_characters::app::{Audit, CreateCharacter, SaveOutcome, Staff, StaffAction, UseCases};
use rb_mod_characters::domain::GiftItem;
use rb_mod_characters::infra::{CachePresence, CacheUids, PgStore, PubSubMailBus};
use uuid::Uuid;

/// The audit log of the test: keeps the rows, or fails as a broken one would.
#[derive(Default)]
struct Log {
    rows: Mutex<Vec<StaffAction>>,
    broken: AtomicBool,
}

#[async_trait]
impl Audit for Log {
    async fn record(&self, _tx: &mut Tx<'_>, action: StaffAction) -> Result<(), AppError> {
        if self.broken.load(Ordering::Relaxed) {
            return Err(AppError::internal("audit down"));
        }
        self.rows.lock().unwrap().push(action);
        Ok(())
    }
}

impl Log {
    /// The rows about one character.
    fn about(&self, id: Uuid) -> Vec<StaffAction> {
        let id = id.hyphenated().to_string();
        self.rows
            .lock()
            .unwrap()
            .iter()
            .filter(|r| r.entity_id.as_deref() == Some(id.as_str()))
            .cloned()
            .collect()
    }
}

struct Rig {
    cases: UseCases,
    user: Uuid,
    log: Arc<Log>,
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
        let log = Arc::new(Log::default());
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
            .with_mail_bus(Arc::new(PubSubMailBus(self.bus.clone())))
            .with_audit(log.clone()),
            user: Uuid::now_v7(),
            log,
        }
    }

    async fn count(&self, sql: &str, id: Uuid) -> i64 {
        let id = id.to_string();
        fetch_i64(&self.db, sql, &[Arg::Str(&id)]).await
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
            cup_points: 0,
            pk_kills: Vec::new(),
            reputation: None,
            vendettas: Vec::new(),
            saved_unix_ms: 0,
            market: Vec::new(),
            mail_claims: Vec::new(),
        }
    }
}

fn staff() -> Staff {
    Staff {
        admin_id: Uuid::now_v7().to_string(),
        ip: "203.0.113.7".into(),
        ..Staff::default()
    }
}

#[tokio::test]
async fn a_gm_give_arrives_by_mail_and_is_audited() {
    let Some(w) = World::new().await else { return };
    let rig = w.rig();
    let id = rig.warden().await;
    let mut notices = w
        .bus
        .subscribe(&mail_channel(&id.to_string()))
        .await
        .unwrap();
    let gm = staff();
    let gift = [GiftItem {
        base: "sword".into(),
        ilvl: 5,
    }];
    let mail_id = rig
        .cases
        .gm_give(&gm, &id.to_string(), 250, &gift, "lost in a crash")
        .await
        .unwrap();

    let mail = rig
        .cases
        .mail_of(&rig.user.to_string(), &id.to_string())
        .await
        .unwrap();
    assert_eq!(mail.len(), 1);
    assert_eq!(mail[0].id, mail_id.to_string());
    assert_eq!((mail[0].kind, mail[0].gold), (MailKind::Gm as u8, 250));
    assert_eq!(mail[0].items.len(), 1);
    assert_eq!(
        (mail[0].items[0].base.as_str(), mail[0].items[0].ilvl),
        ("sword", 5)
    );
    // The node of the character is told after the commit.
    let bytes = tokio::time::timeout(Duration::from_secs(2), notices.recv())
        .await
        .expect("a mail notice")
        .expect("open bus");
    let notice: MailNoticeDto = serde_json::from_slice(&bytes.payload).unwrap();
    assert_eq!(notice.mail.unwrap().id, mail_id.to_string());

    let rows = rig.log.about(id);
    assert_eq!(rows.len(), 1, "{rows:?}");
    let row = &rows[0];
    assert_eq!(row.action, "character.gm_give");
    assert_eq!(row.actor_id, gm.admin_id);
    assert_eq!(row.target_user_id, Some(rig.user.to_string()));
    assert_eq!(row.ip.as_deref(), Some("203.0.113.7"));
    let after = row.after.as_ref().unwrap();
    assert_eq!(after["mail_id"], mail_id.to_string());
    assert_eq!(after["gold"], 250);
    assert_eq!(after["items"][0]["uid"], mail[0].items[0].uid);
    assert_eq!(after["reason"], "lost in a crash");

    // No audit row, no gift.
    rig.log.broken.store(true, Ordering::Relaxed);
    assert!(
        rig.cases
            .gm_give(&gm, &id.to_string(), 250, &gift, "again")
            .await
            .is_err()
    );
    let mails = w
        .count(
            "SELECT count(*) FROM mail WHERE character_id = $1::uuid",
            id,
        )
        .await;
    assert_eq!(mails, 1);
    // An offline character is not teleported or kicked.
    rig.log.broken.store(false, Ordering::Relaxed);
    assert!(
        rig.cases
            .gm_teleport(&gm, &id.to_string(), 1, 2, "stuck")
            .await
            .is_err()
    );
    assert!(
        rig.cases
            .gm_kick(&gm, &id.to_string(), "afk")
            .await
            .is_err()
    );
    assert_eq!(rig.log.about(id).len(), 1);
}

#[tokio::test]
async fn a_node_flag_is_listed_until_it_is_reviewed() {
    let Some(w) = World::new().await else { return };
    let rig = w.rig();
    let id = rig.warden().await;
    let epoch = rig.lease(id).await;
    rig.cases
        .flag_from_node(&CharacterFlagDto {
            character_id: id.to_string(),
            epoch,
            reason: "action_spam".into(),
            window_s: 60,
            counts: BTreeMap::from([("rate_evade".into(), 30)]),
            at_unix_ms: 1,
        })
        .await
        .unwrap();
    // Other tests share the database: page through the whole list.
    let listed = async || {
        let all = rig.cases.flagged_characters(10_000, 0).await.unwrap();
        all.into_iter().find(|f| f.character == id)
    };
    let row = listed().await.expect("flagged");
    assert_eq!((row.user_id, row.open), (rig.user, 1));
    assert_eq!(row.reasons, ["action_spam"]);
    let flags = rig.cases.character_flags(&id.to_string()).await.unwrap();
    assert_eq!(flags.len(), 1);
    assert_eq!(flags[0].epoch, epoch);
    assert_eq!(flags[0].detail["counts"]["rate_evade"], 30);
    assert!(flags[0].reviewed_at.is_none());

    let n = rig
        .cases
        .review_flags(&staff(), &id.to_string(), flags[0].id)
        .await
        .unwrap();
    assert_eq!(n, 1);
    assert!(listed().await.is_none());
    assert_eq!(rig.log.about(id)[0].action, "character.flags_reviewed");
}

#[tokio::test]
async fn the_hourly_review_flags_a_gold_rush_and_kill_trading() {
    let Some(w) = World::new().await else { return };
    let rig = w.rig();
    let id = rig.warden().await;
    let epoch = rig.lease(id).await;
    let mut s = rig.save(id, epoch, 1).await;
    s.state.gold = 100_000;
    // Two hours ago: a finished hour.
    s.saved_unix_ms = u64::try_from(Utc::now().timestamp_millis()).unwrap() - 7_200_000;
    assert_eq!(
        rig.cases.apply_save(&s).await.unwrap(),
        SaveOutcome::Applied
    );

    // `id` and a partner take turns, five kills.
    let other = w.rig().warden().await;
    for k in 0..5 {
        let (killer, victim) = if k % 2 == 0 { (id, other) } else { (other, id) };
        let (killer, victim) = (killer.to_string(), victim.to_string());
        exec(
            &w.db,
            "INSERT INTO pk_kills (killer, victim, zone_key, lawful, reason, at) \
             VALUES ($1::uuid, $2::uuid, 'ow:0:0', false, 0, $3)",
            &[
                Arg::Str(&killer),
                Arg::Str(&victim),
                Arg::Time(Utc::now() - chrono::Duration::minutes(10 - k)),
            ],
        )
        .await;
    }
    rig.cases.hourly_review().await.unwrap();
    rig.cases.hourly_review().await.unwrap();

    let reasons = async |who: Uuid| {
        let mut r: Vec<String> = rig
            .cases
            .character_flags(&who.to_string())
            .await
            .unwrap()
            .into_iter()
            .map(|f| f.reason)
            .collect();
        r.sort();
        r
    };
    // Once each, though the review ran twice.
    assert_eq!(reasons(id).await, ["hourly_gold", "kill_trading"]);
    assert_eq!(reasons(other).await, ["kill_trading"]);
}

/// A GM edit lands after the node has cleared presence and before the queue has applied the
/// leave save: that save still applies (progress and once-only rows), and the edit after it
/// holds.
#[tokio::test]
async fn a_gm_edit_does_not_drop_the_leave_save_still_in_the_queue() {
    let Some(w) = World::new().await else { return };
    let rig = w.rig();
    let id = rig.warden().await;
    let epoch = rig.lease(id).await;
    let mut leave = rig.save(id, epoch, 1).await;
    leave.reason = SaveReason::Leave;
    leave.state.gold += 40;
    let gold = leave.state.gold as i64;

    let gm = staff();
    rig.cases
        .gm_set_level(&gm, &id.to_string(), 20, "playtest")
        .await
        .unwrap();
    assert_eq!(
        rig.cases.apply_save(&leave).await.unwrap(),
        SaveOutcome::Applied,
        "the queued leave save is newer than the row"
    );
    let stored = w
        .count("SELECT gold FROM characters WHERE id = $1::uuid", id)
        .await;
    assert_eq!(stored, gold);

    // Nothing is queued now: the edit holds, and the next entry loads it.
    rig.cases
        .gm_set_level(&gm, &id.to_string(), 20, "playtest")
        .await
        .unwrap();
    let l = rig
        .cases
        .lease_alone(rig.user, id, Some(&leave))
        .await
        .unwrap();
    assert_eq!(l.character.state.level, 20);
    assert_eq!(l.character.state.gold as i64, gold);
}
