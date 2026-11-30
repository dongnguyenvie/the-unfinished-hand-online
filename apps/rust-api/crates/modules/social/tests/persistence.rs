//! P13 (`docs/specs/mmo.md` §11): `rb_mod_social` use cases on Postgres
//! (`TEST_DATABASE_URL`, a database migrated by `rb_bin_cli migrate up`; skipped when unset).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::{Duration, Utc};
use rb_infra_cache::Cache;
use rb_infra_cache::memory::MemoryCache;
use rb_infra_pubsub::PubSub;
use rb_infra_pubsub::memory::MemoryPubSub;
use rb_kernel_core::{AppError, FixedClock};
use rb_kernel_db::{Conn, Db, Tx};
use rb_kernel_http::Guards;
use rb_mod_social::app::{
    Audit, CharacterCard, CharacterDirectory, CharacterSummary, SessionRevoker, StaffAction,
    UseCases,
};
use rb_mod_social::domain::{HOUSE_CHANGE_COST, RepTier};
use rb_mod_social::infra::{CacheMute, PgStore, PubSubBus};
use rb_mod_social_port::{
    ChatLogBatch, ChatLogEntry, kick_topic, mute_cache_key, party_topic, whisper_topic,
};
use uuid::Uuid;

struct MockAuth {
    revoked: Mutex<Vec<String>>,
}

impl MockAuth {
    fn new() -> Self {
        Self {
            revoked: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait]
impl SessionRevoker for MockAuth {
    async fn revoke_all_sessions(&self, user_id: &str) -> Result<(), AppError> {
        self.revoked.lock().unwrap().push(user_id.to_owned());
        Ok(())
    }
}

struct PgCharacterDir;

#[async_trait]
impl CharacterDirectory for PgCharacterDir {
    async fn find_owned(
        &self,
        conn: Conn<'_>,
        character_id: Uuid,
        user_id: Uuid,
    ) -> Result<Option<CharacterSummary>, AppError> {
        let mut g = conn.acquire().await.map_err(AppError::internal)?;
        let row: Option<(Uuid, Uuid, String, i16, i64, i16, Option<i16>)> = sqlx::query_as(
            "SELECT id, user_id, name, level, gold, realm, faction \
             FROM characters WHERE id = $1 AND user_id = $2 AND deleted_at IS NULL",
        )
        .bind(character_id)
        .bind(user_id)
        .fetch_optional(&mut *g)
        .await
        .map_err(AppError::internal)?;
        Ok(row.map(|r| CharacterSummary {
            id: r.0,
            user_id: r.1,
            name: r.2,
            level: r.3,
            gold: r.4,
            realm: r.5,
            faction: r.6,
        }))
    }

    async fn find_by_id(
        &self,
        conn: Conn<'_>,
        character_id: Uuid,
    ) -> Result<Option<CharacterSummary>, AppError> {
        let mut g = conn.acquire().await.map_err(AppError::internal)?;
        let row: Option<(Uuid, Uuid, String, i16, i64, i16, Option<i16>)> = sqlx::query_as(
            "SELECT id, user_id, name, level, gold, realm, faction \
             FROM characters WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(character_id)
        .fetch_optional(&mut *g)
        .await
        .map_err(AppError::internal)?;
        Ok(row.map(|r| CharacterSummary {
            id: r.0,
            user_id: r.1,
            name: r.2,
            level: r.3,
            gold: r.4,
            realm: r.5,
            faction: r.6,
        }))
    }

    async fn find_by_name(
        &self,
        conn: Conn<'_>,
        name: &str,
    ) -> Result<Option<CharacterSummary>, AppError> {
        let key = name.trim().to_lowercase();
        let mut g = conn.acquire().await.map_err(AppError::internal)?;
        let row: Option<(Uuid, Uuid, String, i16, i64, i16, Option<i16>)> = sqlx::query_as(
            "SELECT id, user_id, name, level, gold, realm, faction \
             FROM characters WHERE name_key = $1 AND deleted_at IS NULL",
        )
        .bind(key)
        .fetch_optional(&mut *g)
        .await
        .map_err(AppError::internal)?;
        Ok(row.map(|r| CharacterSummary {
            id: r.0,
            user_id: r.1,
            name: r.2,
            level: r.3,
            gold: r.4,
            realm: r.5,
            faction: r.6,
        }))
    }

    async fn list_user_character_ids(
        &self,
        conn: Conn<'_>,
        user_id: Uuid,
    ) -> Result<Vec<Uuid>, AppError> {
        let mut g = conn.acquire().await.map_err(AppError::internal)?;
        let rows: Vec<(Uuid,)> =
            sqlx::query_as("SELECT id FROM characters WHERE user_id = $1 AND deleted_at IS NULL")
                .bind(user_id)
                .fetch_all(&mut *g)
                .await
                .map_err(AppError::internal)?;
        Ok(rows.into_iter().map(|r| r.0).collect())
    }

    async fn is_online(&self, _character_id: Uuid) -> Result<bool, AppError> {
        Ok(false)
    }

    async fn cards(&self, conn: Conn<'_>, ids: &[Uuid]) -> Result<Vec<CharacterCard>, AppError> {
        let mut g = conn.acquire().await.map_err(AppError::internal)?;
        let rows: Vec<(Uuid, String, i16, String, String)> = sqlx::query_as(
            "SELECT id, name, level, class, zone_key FROM characters \
             WHERE id = ANY($1) AND deleted_at IS NULL",
        )
        .bind(ids)
        .fetch_all(&mut *g)
        .await
        .map_err(AppError::internal)?;
        Ok(rows
            .into_iter()
            .map(|r| CharacterCard {
                id: r.0,
                name: r.1,
                level: r.2,
                class: r.3,
                zone_key: r.4,
            })
            .collect())
    }

    async fn unclaimed_mail(&self, conn: Conn<'_>, character_id: Uuid) -> Result<i64, AppError> {
        let mut g = conn.acquire().await.map_err(AppError::internal)?;
        let (n,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM mail WHERE character_id = $1 AND claimed_at IS NULL AND expires_at > now()",
        )
        .bind(character_id)
        .fetch_one(&mut *g)
        .await
        .map_err(AppError::internal)?;
        Ok(n)
    }

    async fn set_faction(
        &self,
        tx: &mut Tx<'_>,
        character_id: Uuid,
        faction: Option<i16>,
    ) -> Result<(), AppError> {
        sqlx::query("UPDATE characters SET faction = $2 WHERE id = $1")
            .bind(character_id)
            .bind(faction)
            .execute(tx.executor())
            .await
            .map_err(AppError::internal)?;
        Ok(())
    }

    async fn deduct_gold_offline(
        &self,
        tx: &mut Tx<'_>,
        character_id: Uuid,
        amount: i64,
    ) -> Result<bool, AppError> {
        let res =
            sqlx::query("UPDATE characters SET gold = gold - $2 WHERE id = $1 AND gold >= $2")
                .bind(character_id)
                .bind(amount)
                .execute(tx.executor())
                .await
                .map_err(AppError::internal)?;
        Ok(res.rows_affected() > 0)
    }
}

struct Rig {
    cases: UseCases,
    cache: Arc<dyn Cache>,
    pubsub: Arc<dyn PubSub>,
    auth: Arc<MockAuth>,
    db: Db,
}

struct NoAudit;

#[async_trait]
impl Audit for NoAudit {
    async fn record(&self, _tx: &mut Tx<'_>, _action: StaffAction) -> Result<(), AppError> {
        Ok(())
    }
}

impl Rig {
    async fn new() -> Option<Self> {
        let db = rb_kernel_testkit::migrated_db().await?;
        let cache: Arc<dyn Cache> = Arc::new(MemoryCache::new(10_000));
        let pubsub: Arc<dyn PubSub> = Arc::new(MemoryPubSub::new(64));
        let auth = Arc::new(MockAuth::new());
        let cases = UseCases::new(
            Arc::new(PgStore),
            Arc::new(PgCharacterDir),
            auth.clone(),
            Arc::new(CacheMute(cache.clone())),
            Arc::new(PubSubBus(pubsub.clone())),
            db.clone(),
            Arc::new(FixedClock::new(Utc::now())),
            Arc::new(Guards::new()),
        )
        .with_audit(Arc::new(NoAudit));
        Some(Self {
            cases,
            cache,
            pubsub,
            auth,
            db,
        })
    }

    async fn insert_character(&self, user_id: Uuid, level: i16, gold: i64) -> (Uuid, String) {
        let id = Uuid::now_v7();
        let suffix = &Uuid::new_v4().simple().to_string()[..12];
        let name = format!("Hero{suffix}");
        let name_key = name.to_lowercase();
        let mut g = self.db.conn().acquire().await.unwrap();
        sqlx::query(
            "INSERT INTO characters (id, user_id, name, name_key, class, look, level, gold, \
             skill_ranks, bar, potions, journey, tally, pos_x, pos_z, hp, resource) \
             VALUES ($1, $2, $3, $4, 'warden', '{}'::jsonb, $5, $6, \
             '{}'::jsonb, '[]'::jsonb, 3, '{}'::jsonb, '{}'::jsonb, 0, 0, 100, 100)",
        )
        .bind(id)
        .bind(user_id)
        .bind(&name)
        .bind(&name_key)
        .bind(level)
        .bind(gold)
        .execute(&mut *g)
        .await
        .unwrap();
        (id, name)
    }
}

#[tokio::test]
async fn party_lifecycle_and_pubsub() {
    let Some(rig) = Rig::new().await else { return };
    let u1 = Uuid::now_v7();
    let u2 = Uuid::now_v7();
    let (c1, _) = rig.insert_character(u1, 10, 0).await;
    let (c2, c2_name) = rig.insert_character(u2, 10, 0).await;

    let mut whisper_sub = rig
        .pubsub
        .subscribe(&whisper_topic(&c2.hyphenated().to_string()))
        .await
        .unwrap();

    let party = rig
        .cases
        .create_party(
            &u1.hyphenated().to_string(),
            &c1.hyphenated().to_string(),
            0,
            0,
        )
        .await
        .unwrap();
    assert_eq!(party.members.len(), 1);
    assert_eq!(party.party.version, 1);

    let mut party_sub = rig
        .pubsub
        .subscribe(&party_topic(&party.party.id.hyphenated().to_string()))
        .await
        .unwrap();

    let invite_id = rig
        .cases
        .invite_to_party(
            &u1.hyphenated().to_string(),
            &party.party.id.hyphenated().to_string(),
            &c1.hyphenated().to_string(),
            &c2_name,
        )
        .await
        .unwrap();
    let msg = whisper_sub.recv().await.unwrap();
    assert!(String::from_utf8_lossy(&msg.payload).contains(&invite_id.hyphenated().to_string()));

    let accepted = rig
        .cases
        .accept_party_invite(
            &u2.hyphenated().to_string(),
            &invite_id.hyphenated().to_string(),
        )
        .await
        .unwrap();
    assert_eq!(accepted.members.len(), 2);
    assert_eq!(accepted.party.version, 2);
    let pmsg = party_sub.recv().await.unwrap();
    assert!(String::from_utf8_lossy(&pmsg.payload).contains(&c2.hyphenated().to_string()));

    // Transfer leader and loot rule
    let updated = rig
        .cases
        .update_party(
            &u1.hyphenated().to_string(),
            &party.party.id.hyphenated().to_string(),
            &c1.hyphenated().to_string(),
            Some(&c2.hyphenated().to_string()),
            Some(1),
            None,
        )
        .await
        .unwrap();
    assert_eq!(updated.party.leader, c2);
    assert_eq!(updated.party.loot_rule, 1);

    // New leader kicks old leader
    rig.cases
        .kick_from_party(
            &u2.hyphenated().to_string(),
            &party.party.id.hyphenated().to_string(),
            &c2.hyphenated().to_string(),
            &c1.hyphenated().to_string(),
        )
        .await
        .unwrap();

    // Last member leaves -> party deleted
    rig.cases
        .leave_party(
            &u2.hyphenated().to_string(),
            &party.party.id.hyphenated().to_string(),
            &c2.hyphenated().to_string(),
        )
        .await
        .unwrap();
    assert!(
        rig.cases
            .get_party(&party.party.id.hyphenated().to_string())
            .await
            .is_err()
    );
}

/// M16 (P26): a seasonal character and an eternal one never share a party, by invite or by an
/// invite accepted after the inviter's realm changed.
#[tokio::test]
async fn a_seasonal_character_cannot_party_with_an_eternal_one() {
    let Some(rig) = Rig::new().await else { return };
    let (u1, u2, u3) = (Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7());
    let (eternal, _) = rig.insert_character(u1, 10, 0).await;
    let (seasonal, seasonal_name) = rig.insert_character(u2, 10, 0).await;
    let (other, other_name) = rig.insert_character(u3, 10, 0).await;
    let set_realm = |id: Uuid, realm: i16| {
        let db = rig.db.clone();
        async move {
            let mut g = db.conn().acquire().await.unwrap();
            sqlx::query("UPDATE characters SET realm = $2 WHERE id = $1")
                .bind(id)
                .bind(realm)
                .execute(&mut *g)
                .await
                .unwrap();
        }
    };
    set_realm(seasonal, 1).await;
    let s = |u: Uuid| u.hyphenated().to_string();
    let party = rig
        .cases
        .create_party(&s(u1), &s(eternal), 0, 0)
        .await
        .unwrap();
    let pid = s(party.party.id);
    let err = rig
        .cases
        .invite_to_party(&s(u1), &pid, &s(eternal), &seasonal_name)
        .await
        .unwrap_err();
    assert_eq!(err.code(), rb_kernel_core::codes::REALM_MISMATCH, "{err:?}");

    // An invite of the same realm, then the invited one becomes seasonal: the accept refuses.
    let invite = rig
        .cases
        .invite_to_party(&s(u1), &pid, &s(eternal), &other_name)
        .await
        .unwrap();
    set_realm(other, 1).await;
    let err = rig
        .cases
        .accept_party_invite(&s(u3), &s(invite))
        .await
        .unwrap_err();
    assert_eq!(err.code(), rb_kernel_core::codes::REALM_MISMATCH, "{err:?}");
    let members = rig.cases.get_party(&pid).await.unwrap().members;
    assert_eq!(members.len(), 1, "only the eternal leader");
}

#[tokio::test]
async fn guild_and_house_constraints() {
    let Some(rig) = Rig::new().await else { return };
    let u1 = Uuid::now_v7();
    let u2 = Uuid::now_v7();
    let (c1, _) = rig.insert_character(u1, 10, 10_000).await;
    let (c2, c2_name) = rig.insert_character(u2, 10, 10_000).await;

    rig.cases
        .sort_house(
            &u1.hyphenated().to_string(),
            &c1.hyphenated().to_string(),
            "sepia",
        )
        .await
        .unwrap();
    rig.cases
        .sort_house(
            &u2.hyphenated().to_string(),
            &c2.hyphenated().to_string(),
            "chalk",
        )
        .await
        .unwrap();

    let suffix = &Uuid::new_v4().simple().to_string()[..6];
    let guild = rig
        .cases
        .create_guild(
            &u1.hyphenated().to_string(),
            &c1.hyphenated().to_string(),
            &format!("Sepia Guild {suffix}"),
            "SEP",
            Some("sepia"),
        )
        .await
        .unwrap();
    assert_eq!(guild.guild.faction, Some(0));

    // Inviting chalk character to sepia guild is refused
    let err = rig
        .cases
        .invite_to_guild(
            &u1.hyphenated().to_string(),
            &guild.guild.id.hyphenated().to_string(),
            &c1.hyphenated().to_string(),
            &c2_name,
        )
        .await
        .unwrap_err();
    assert_eq!(err.code(), "HOUSE_MISMATCH");

    // Cleanup on character delete
    rig.cases
        .on_character_deleted(&c1.hyphenated().to_string())
        .await
        .unwrap();
    assert!(
        rig.cases
            .get_guild(&guild.guild.id.hyphenated().to_string())
            .await
            .is_err()
    );
}

#[tokio::test]
async fn academy_house_sorting_change_and_reputation() {
    let Some(rig) = Rig::new().await else { return };
    let u = Uuid::now_v7();
    let (low, _) = rig.insert_character(u, 5, 10_000).await;
    let err = rig
        .cases
        .sort_house(
            &u.hyphenated().to_string(),
            &low.hyphenated().to_string(),
            "graphite",
        )
        .await
        .unwrap_err();
    assert_eq!(err.code(), "HOUSE_LEVEL_TOO_LOW");

    let (c, _) = rig.insert_character(u, 10, HOUSE_CHANGE_COST + 100).await;
    let sorted = rig
        .cases
        .sort_house(
            &u.hyphenated().to_string(),
            &c.hyphenated().to_string(),
            "graphite",
        )
        .await
        .unwrap();
    assert_eq!(sorted.house, 1);

    let rep = rig
        .cases
        .add_house_reputation(&c.hyphenated().to_string(), 1_500, 250)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(RepTier::from_reputation(rep.reputation), RepTier::Honoured);

    let cup = rig.cases.house_cup_standings().await.unwrap();
    assert!(cup.iter().any(|r| r.house == 1 && r.points >= 250));

    // A won war and a character's own points both count for the house, the war once (P28).
    let points = |rows: &[rb_mod_social::app::HouseCupRow]| {
        rows.iter().find(|r| r.house == 1).map_or(0, |r| r.points)
    };
    let before = points(&cup);
    let provider = rb_mod_social::SocialMembershipProvider::new();
    let source = format!("war:test:{c}");
    for _ in 0..2 {
        let mut tx = rig.db.begin().await.unwrap();
        provider
            .award_cup(&mut tx, 1, 500, &source, Utc::now())
            .await
            .unwrap();
        provider
            .add_cup_points(&mut tx, c, 7, Utc::now())
            .await
            .unwrap();
        tx.commit().await.unwrap();
    }
    let cup = rig.cases.house_cup_standings().await.unwrap();
    assert!(points(&cup) >= before + 500 + 14, "{cup:?}");

    // Change house: deducts gold, resets reputation
    let changed = rig
        .cases
        .change_house(
            &u.hyphenated().to_string(),
            &c.hyphenated().to_string(),
            "chalk",
        )
        .await
        .unwrap();
    assert_eq!(changed.house, 2);
    assert_eq!(changed.reputation, 0);

    // Second change in same season refused
    let err2 = rig
        .cases
        .change_house(
            &u.hyphenated().to_string(),
            &c.hyphenated().to_string(),
            "sepia",
        )
        .await
        .unwrap_err();
    assert_eq!(err2.code(), "HOUSE_CHANGE_COOLDOWN");
}

#[tokio::test]
async fn reports_sanctions_and_chat_archive() {
    let Some(rig) = Rig::new().await else { return };
    let u1 = Uuid::now_v7();
    let u2 = Uuid::now_v7();
    let admin_id = Uuid::now_v7();
    let (c1, _) = rig.insert_character(u1, 10, 0).await;
    let (c2, _) = rig.insert_character(u2, 10, 0).await;

    // Chat archive + prune
    let now = Utc::now();
    let inserted = rig
        .cases
        .archive_chat_batch(&ChatLogBatch {
            entries: vec![
                ChatLogEntry {
                    channel: 0,
                    scope: "ow:0:0".to_owned(),
                    from_character: c2.hyphenated().to_string(),
                    text: "old message".to_owned(),
                    at: now - Duration::days(20),
                },
                ChatLogEntry {
                    channel: 0,
                    scope: "ow:0:0".to_owned(),
                    from_character: c2.hyphenated().to_string(),
                    text: "fresh message".to_owned(),
                    at: now,
                },
            ],
        })
        .await
        .unwrap();
    assert_eq!(inserted, 2);
    let pruned = rig.cases.prune_chat_log().await.unwrap();
    assert!(pruned >= 1);

    // Report
    let report = rig
        .cases
        .create_report(
            &u1.hyphenated().to_string(),
            &c1.hyphenated().to_string(),
            &c2.hyphenated().to_string(),
            0,
            vec![],
        )
        .await
        .unwrap();
    let resolved = rig
        .cases
        .resolve_report(&report.id.hyphenated().to_string(), 1)
        .await
        .unwrap();
    assert_eq!(resolved.status, 1);

    // Mute sanction -> cache key set & cleared on lift
    let mute = rig
        .cases
        .create_sanction(
            &admin_id.hyphenated().to_string(),
            &u2.hyphenated().to_string(),
            0,
            Some(600),
            "spam",
        )
        .await
        .unwrap();
    assert!(
        rig.cache
            .get(&mute_cache_key(&u2.hyphenated().to_string()))
            .await
            .unwrap()
            .is_some()
    );
    rig.cases
        .lift_sanction(
            &Uuid::now_v7().hyphenated().to_string(),
            &mute.id.hyphenated().to_string(),
        )
        .await
        .unwrap();
    assert!(
        rig.cache
            .get(&mute_cache_key(&u2.hyphenated().to_string()))
            .await
            .unwrap()
            .is_none()
    );

    // Ban sanction -> revokes sessions & publishes kick
    let mut kick_sub = rig
        .pubsub
        .subscribe(&kick_topic(&c2.hyphenated().to_string()))
        .await
        .unwrap();
    rig.cases
        .create_sanction(
            &admin_id.hyphenated().to_string(),
            &u2.hyphenated().to_string(),
            1,
            None,
            "cheating",
        )
        .await
        .unwrap();
    assert!(
        rig.auth
            .revoked
            .lock()
            .unwrap()
            .contains(&u2.hyphenated().to_string())
    );
    let kmsg = kick_sub.recv().await.unwrap();
    assert!(String::from_utf8_lossy(&kmsg.payload).contains("cheating"));

    // Purge member
    let purged = rig
        .cases
        .purge_member(&u2.hyphenated().to_string())
        .await
        .unwrap();
    assert_eq!(purged, 1);
}
