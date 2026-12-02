//! `rb_mod_social` (`docs/specs/mmo.md` §11, P13): parties, guilds, academy houses (the 3 Studios
//! Sepia, Graphite, Chalk), player reports, sanctions (mute/ban), chat archive job (`chat.log`),
//! and 14-day chat retention prune.
//!
//! Layout as every module: [`domain`] (no IO), [`app`] (one use case per file, ports),
//! [`infra`] (sqlx, cache, pubsub), [`http`] (one file per operation).

pub mod app;
pub mod domain;
pub mod http;
pub mod infra;
pub use rb_mod_social_port as port;

use std::sync::Arc;

use rb_infra_queue::{HandlerOptions, JobError};
use rb_kernel_core::AppError;
use rb_kernel_db::Conn;
use rb_kernel_platform::{Deps, EventRouter, JobRegistry, Module, ModuleRouter, QueueError};
use rb_mod_characters_port::{CharacterRef, DELETED as CHARACTER_DELETED};
use rb_mod_social_port::{CHAT_LOG_JOB, CharacterSocial, ChatLogBatch};
use rb_mod_users_port::{PURGED as USER_PURGED, Purged};
use uuid::Uuid;

use crate::app::{CharacterDirectory, SessionRevoker, SocialStore, UseCases};

/// The module name: the tag of its operations and its job lane.
pub const NAME: &str = "social";

/// Job name for daily chat log pruning (14-day retention).
pub const CHAT_PRUNE_JOB: &str = "social.chat-prune";

/// Cross-module consumers required by `rb_mod_social`.
#[derive(Clone)]
pub struct Consumers {
    pub chars: Arc<dyn CharacterDirectory>,
    pub auth: Arc<dyn SessionRevoker>,
    pub audit: Arc<dyn app::Audit>,
}

/// Builds the social use cases on the shared components.
pub fn use_cases(deps: &Deps, consumers: Consumers) -> UseCases {
    UseCases::new(
        Arc::new(infra::PgStore),
        consumers.chars,
        consumers.auth,
        Arc::new(infra::CacheMute(deps.cache.clone())),
        Arc::new(infra::PubSubBus(deps.pubsub.clone())),
        deps.db.clone(),
        deps.clock.clone(),
        deps.guards.clone(),
    )
    .with_audit(consumers.audit)
    .with_history(Arc::new(infra::CacheChatHistory(deps.cache.clone())))
    .with_limiter(deps.ratelimit.clone())
}

/// Lightweight read-only provider for `rb_mod_characters` (zone lease `party_id` and `guild_id`).
#[derive(Clone)]
pub struct SocialMembershipProvider {
    store: Arc<infra::PgStore>,
}

impl SocialMembershipProvider {
    pub fn new() -> Self {
        Self {
            store: Arc::new(infra::PgStore),
        }
    }

    pub async fn membership(
        &self,
        mut conn: Conn<'_>,
        character_id: Uuid,
    ) -> Result<CharacterSocial, AppError> {
        let party_id = self
            .store
            .character_party(reborrow(&mut conn), character_id)
            .await?
            .map(|id| id.hyphenated().to_string());
        let (guild_id, guild_rank) = match self
            .store
            .character_guild_member(reborrow(&mut conn), character_id)
            .await?
        {
            Some((id, rank)) => (Some(id.hyphenated().to_string()), rank.clamp(0, 255) as u8),
            None => (None, 0),
        };
        let guild_house = match guild_id.as_deref().and_then(|g| Uuid::parse_str(g).ok()) {
            Some(g) => self
                .store
                .get_guild(reborrow(&mut conn), g)
                .await?
                .and_then(|g| g.faction)
                .and_then(|f| u8::try_from(f).ok()),
            None => None,
        };
        let row = self.store.get_house(conn, character_id).await?;
        let reputation = row.as_ref().map_or(0, |h| h.reputation);
        let house = row.and_then(|h| u8::try_from(h.house).ok());
        Ok(CharacterSocial {
            party_id,
            guild_id,
            house,
            reputation,
            guild_rank,
            guild_house,
        })
    }

    pub async fn set_reputation(
        &self,
        tx: &mut rb_kernel_db::Tx<'_>,
        character_id: Uuid,
        house: u8,
        reputation: i32,
        now: chrono::DateTime<chrono::Utc>,
    ) -> Result<(), AppError> {
        self.store
            .set_house_reputation(tx, character_id, i16::from(house), reputation, now)
            .await?;
        Ok(())
    }

    /// House cup points a character earned for its house (§11.4); nothing without a house.
    pub async fn add_cup_points(
        &self,
        tx: &mut rb_kernel_db::Tx<'_>,
        character_id: Uuid,
        points: u32,
        now: chrono::DateTime<chrono::Utc>,
    ) -> Result<(), AppError> {
        self.store
            .add_house_reputation(tx, character_id, 0, i64::from(points), now)
            .await?;
        Ok(())
    }

    /// Closes the house cup of `season` (P26): see [`app::SocialStore::close_cup`].
    pub async fn close_cup(
        &self,
        tx: &mut rb_kernel_db::Tx<'_>,
        season: u16,
        now: chrono::DateTime<chrono::Utc>,
    ) -> Result<Option<app::CupClose>, AppError> {
        let season =
            i16::try_from(season).map_err(|_| AppError::internal("season out of range"))?;
        Ok(self.store.close_cup(tx, season, now).await?)
    }

    /// House cup points no character earned (a won war, §15.7), once per `source`.
    pub async fn award_cup(
        &self,
        tx: &mut rb_kernel_db::Tx<'_>,
        house: u8,
        points: i64,
        source: &str,
        now: chrono::DateTime<chrono::Utc>,
    ) -> Result<(), AppError> {
        self.store
            .insert_cup_award(tx, i16::from(house), points, source, now)
            .await?;
        Ok(())
    }
}

impl Default for SocialMembershipProvider {
    fn default() -> Self {
        Self::new()
    }
}

fn reborrow<'a>(conn: &'a mut Conn<'_>) -> Conn<'a> {
    match conn {
        Conn::Pool(p) => Conn::Pool(p),
        Conn::Tx(c) => Conn::Tx(c),
    }
}

pub struct SocialModule {
    cases: Arc<UseCases>,
}

impl SocialModule {
    pub fn new(deps: &Deps, consumers: Consumers) -> Self {
        Self {
            cases: Arc::new(use_cases(deps, consumers)),
        }
    }
}

impl Module for SocialModule {
    fn name(&self) -> &'static str {
        NAME
    }

    fn router(&self) -> ModuleRouter {
        http::router(self.cases.clone())
    }

    fn jobs(&self, jobs: &mut JobRegistry, outbox: &dyn EventRouter) -> Result<(), QueueError> {
        let cases = self.cases.clone();
        jobs.register_typed(
            CHAT_LOG_JOB,
            HandlerOptions::default(),
            move |batch: ChatLogBatch, _job| {
                let cases = cases.clone();
                async move {
                    cases
                        .archive_chat_batch(&batch)
                        .await
                        .map(|_| ())
                        .map_err(|e| JobError::retry(e.to_string()))
                }
            },
        )?;

        let cases = self.cases.clone();
        jobs.register_typed(
            CHAT_PRUNE_JOB,
            HandlerOptions::default(),
            move |_payload: serde_json::Value, _job| {
                let cases = cases.clone();
                async move {
                    cases
                        .prune_chat_log()
                        .await
                        .map(|_| ())
                        .map_err(|e| JobError::retry(e.to_string()))
                }
            },
        )?;
        jobs.schedule(
            CHAT_PRUNE_JOB,
            "0 3 * * *",
            CHAT_PRUNE_JOB,
            &serde_json::json!({}),
        )?;

        let cases = self.cases.clone();
        rb_infra_events::listen(
            jobs,
            outbox,
            NAME,
            CHARACTER_DELETED,
            move |c: CharacterRef, _d| {
                let cases = cases.clone();
                async move {
                    cases
                        .on_character_deleted(&c.character_id)
                        .await
                        .map_err(|e| JobError::retry(e.to_string()))
                }
            },
        )?;

        let cases = self.cases.clone();
        rb_infra_events::listen(jobs, outbox, NAME, USER_PURGED, move |p: Purged, _d| {
            let cases = cases.clone();
            async move {
                cases
                    .purge_member(&p.user_id)
                    .await
                    .map(|_| ())
                    .map_err(|e| JobError::retry(e.to_string()))
            }
        })?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use async_trait::async_trait;
    use chrono::Utc;
    use rb_infra_cache::memory::MemoryCache;
    use rb_infra_events::MemoryOutbox;
    use rb_infra_pubsub::memory::MemoryPubSub;
    use rb_kernel_core::FixedClock;
    use rb_kernel_db::{Db, DbOptions, Tx};
    use rb_kernel_http::Guards;

    struct DummyChars;
    #[async_trait]
    impl CharacterDirectory for DummyChars {
        async fn find_owned(
            &self,
            _conn: Conn<'_>,
            _character_id: Uuid,
            _user_id: Uuid,
        ) -> Result<Option<app::CharacterSummary>, AppError> {
            Ok(None)
        }
        async fn find_by_id(
            &self,
            _conn: Conn<'_>,
            _character_id: Uuid,
        ) -> Result<Option<app::CharacterSummary>, AppError> {
            Ok(None)
        }
        async fn find_by_name(
            &self,
            _conn: Conn<'_>,
            _name: &str,
        ) -> Result<Option<app::CharacterSummary>, AppError> {
            Ok(None)
        }
        async fn list_user_character_ids(
            &self,
            _conn: Conn<'_>,
            _user_id: Uuid,
        ) -> Result<Vec<Uuid>, AppError> {
            Ok(Vec::new())
        }
        async fn is_online(&self, _character_id: Uuid) -> Result<bool, AppError> {
            Ok(false)
        }
        async fn cards(
            &self,
            _conn: Conn<'_>,
            _ids: &[Uuid],
        ) -> Result<Vec<app::CharacterCard>, AppError> {
            Ok(Vec::new())
        }
        async fn unclaimed_mail(&self, _conn: Conn<'_>, _id: Uuid) -> Result<i64, AppError> {
            Ok(0)
        }
        async fn set_faction(
            &self,
            _tx: &mut Tx<'_>,
            _character_id: Uuid,
            _faction: Option<i16>,
        ) -> Result<(), AppError> {
            Ok(())
        }
        async fn deduct_gold_offline(
            &self,
            _tx: &mut Tx<'_>,
            _character_id: Uuid,
            _amount: i64,
        ) -> Result<bool, AppError> {
            Ok(false)
        }
    }

    struct DummyAuth;
    #[async_trait]
    impl SessionRevoker for DummyAuth {
        async fn revoke_all_sessions(&self, _user_id: &str) -> Result<(), AppError> {
            Ok(())
        }
    }

    #[tokio::test]
    async fn jobs_register() {
        let db = Db::connect_lazy(&DbOptions::new("postgres://rb@127.0.0.1:1/rb")).unwrap();
        let cache: Arc<dyn rb_infra_cache::Cache> = Arc::new(MemoryCache::new(10));
        let pubsub: Arc<dyn rb_infra_pubsub::PubSub> = Arc::new(MemoryPubSub::new(10));
        let cases = UseCases::new(
            Arc::new(infra::PgStore),
            Arc::new(DummyChars),
            Arc::new(DummyAuth),
            Arc::new(infra::CacheMute(cache)),
            Arc::new(infra::PubSubBus(pubsub)),
            db,
            Arc::new(FixedClock::new(Utc::now())),
            Arc::new(Guards::new()),
        );
        let m = SocialModule {
            cases: Arc::new(cases),
        };
        let mut reg = JobRegistry::new();
        m.jobs(&mut reg, &MemoryOutbox::new(None)).unwrap();
        let names = format!("{reg:?}");
        assert!(names.contains(CHAT_LOG_JOB), "{names}");
        assert!(names.contains(CHAT_PRUNE_JOB), "{names}");
        assert!(names.contains("social.on-characters-deleted"), "{names}");
        assert!(names.contains("social.on-users-purged"), "{names}");
    }
}
