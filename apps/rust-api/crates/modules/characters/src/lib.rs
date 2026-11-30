//! `rb_mod_characters` (`docs/specs/mmo.md` §4, §16): characters (create, list, delete, names,
//! starter kit), the save path (`apply_save` with lease-epoch fencing and the ledger, job
//! `characters.save`; `apply_save_pair` for trade commits, job `characters.save-pair`), the lease at zone entry for `rb_mod_zones`, the data export
//! (`characters.json`), the account purge (`users.purged`), and the marketplace and mail (P21:
//! settled by `apply_save`, browse REST, job `characters.market-expiry` every minute on the
//! worker, `mmo:mail:<character_id>` notices), the economy rollup (P22: job
//! `characters.economy-daily` hourly on the worker, `economy_daily`), and anti-cheat and ops
//! (P31: job `characters.flag` from zone nodes, the hourly sums of `apply_save` and job
//! `characters.hourly-review`, the admin's flagged list and the GM commands, all audited), and
//! the ladders (P25: job `rift.result`, the level race and mastery rows of `apply_save`, and
//! the ladder reads; #198: the weekly rift's board per week and job `rift.weekly-rewards`).
//!
//! Layout as every module: [`domain`] (no IO), [`app`] (one use case per file, ports),
//! [`infra`] (sqlx, cache), [`http`] (one file per operation).

pub mod app;
#[cfg(feature = "debug-tools")]
pub use app::debug_unlock::unlock as debug_unlock_class;
pub mod domain;
pub mod http;
pub mod infra;

use std::sync::Arc;
use std::time::Duration;

use rb_game_ticket::mmo::{
    ARENA_RESULT_JOB, ArenaResultDto, CharacterFlagDto, CharacterSaveDto, CharacterSavePairDto,
    FLAG_JOB, RIFT_RESULT_JOB, RiftResultDto, SAVE_JOB, SAVE_PAIR_JOB,
};
use rb_infra_queue::{HandlerOptions, JobError};
use rb_kernel_platform::{Deps, EventRouter, JobRegistry, Module, ModuleRouter, QueueError};
use rb_mod_users_port::{PURGED, Purged};

use crate::app::{SaveOutcome, UseCases};

/// The module name: the tag of its operations and its job lane.
pub const NAME: &str = "characters";

/// Job and schedule of the market expiry (listings past 48 h, mail past 30 days).
pub const MARKET_EXPIRY_JOB: &str = "characters.market-expiry";
/// Job and schedule of the anti-cheat review (§16.4, P31).
pub const HOURLY_REVIEW_JOB: &str = "characters.hourly-review";

/// Job and schedule of the season end (§14.5, P26): ladder freeze and rewards, the merge into
/// the eternal realm, the house cup close.
pub const SEASON_MERGE_JOB: &str = "season.merge";

/// Job and schedule of the weekly rift's titles (#198): the top of each closed week, once.
pub const WEEKLY_REWARDS_JOB: &str = "rift.weekly-rewards";

/// Job and schedule of the economy rollup (`economy_daily`, hourly).
pub const ECONOMY_DAILY_JOB: &str = "characters.economy-daily";

/// Saves retry fast and long: a save that waits for an earlier one (`SaveOutcome::Waiting`)
/// normally runs again within a second (0.5 s, 1 s, 2 s, … about 8 minutes in all).
fn save_options() -> HandlerOptions {
    HandlerOptions::default()
        .attempts(10)
        .backoff(Duration::from_millis(500))
}

/// A job's answer to a save outcome.
fn job_result(out: Result<SaveOutcome, rb_kernel_core::AppError>) -> Result<(), JobError> {
    match out {
        // A rejected save is flagged for review; running it again changes nothing.
        Ok(
            SaveOutcome::Applied
            | SaveOutcome::Stale
            | SaveOutcome::Rejected(_)
            | SaveOutcome::Aborted(_),
        ) => Ok(()),
        Ok(SaveOutcome::Waiting) => Err(JobError::retry("waiting for an earlier save")),
        Err(e) => Err(JobError::retry(e.to_string())),
    }
}

/// The use cases on the shared components; no query, no dial.
pub fn use_cases(deps: &Deps) -> UseCases {
    UseCases::new(
        Arc::new(infra::PgStore),
        Arc::new(infra::PgUids::new(deps.db.clone(), deps.cache.clone())),
        Arc::new(infra::CachePresence(deps.cache.clone())),
        deps.events.clone(),
        deps.db.clone(),
        deps.clock.clone(),
        deps.guards.clone(),
    )
    .with_mail_bus(Arc::new(infra::PubSubMailBus(deps.pubsub.clone())))
    .with_gm_bus(Arc::new(infra::PubSubGmBus(deps.pubsub.clone())))
    .with_wanderers_key(
        deps.config
            .auth
            .wanderers_key
            .as_ref()
            .map(|s| s.expose().trim().to_owned())
            .unwrap_or_default(),
    )
}

/// What other modules get from this one through `rb_app` adapters: the data export and the
/// lease (P9).
#[derive(Clone)]
pub struct CharactersProvider {
    pub cases: Arc<UseCases>,
}

impl CharactersProvider {
    pub fn new(deps: &Deps) -> Self {
        Self {
            cases: Arc::new(use_cases(deps)),
        }
    }

    /// With party and guild membership: the lease of a zone entry needs them (P9). A lease
    /// applies the handoff save, which writes the audit log (P31).
    pub fn with_social(
        deps: &Deps,
        social: Arc<dyn app::SocialMembership>,
        audit: Arc<dyn app::Audit>,
    ) -> Self {
        Self {
            cases: Arc::new(use_cases(deps).with_social(social).with_audit(audit)),
        }
    }
}

pub struct CharactersModule {
    cases: Arc<UseCases>,
}

impl CharactersModule {
    pub fn new(deps: &Deps) -> Self {
        Self {
            cases: Arc::new(use_cases(deps)),
        }
    }

    pub fn with_social(
        deps: &Deps,
        social: Arc<dyn app::SocialMembership>,
        audit: Arc<dyn app::Audit>,
    ) -> Self {
        Self {
            cases: Arc::new(use_cases(deps).with_social(social).with_audit(audit)),
        }
    }
}

impl Module for CharactersModule {
    fn name(&self) -> &'static str {
        NAME
    }

    fn router(&self) -> ModuleRouter {
        http::router(self.cases.clone())
    }

    fn jobs(&self, jobs: &mut JobRegistry, outbox: &dyn EventRouter) -> Result<(), QueueError> {
        let cases = self.cases.clone();
        jobs.register_typed(
            SAVE_JOB,
            save_options(),
            move |save: CharacterSaveDto, _job| {
                let cases = cases.clone();
                async move { job_result(cases.apply_save(&save).await) }
            },
        )?;
        let cases = self.cases.clone();
        jobs.register_typed(
            SAVE_PAIR_JOB,
            save_options(),
            move |pair: CharacterSavePairDto, _job| {
                let cases = cases.clone();
                async move { job_result(cases.apply_save_pair(&pair).await) }
            },
        )?;
        let cases = self.cases.clone();
        jobs.register_typed(
            MARKET_EXPIRY_JOB,
            HandlerOptions::default(),
            move |_payload: serde_json::Value, _job| {
                let cases = cases.clone();
                async move {
                    cases
                        .expire_market()
                        .await
                        .map(|_| ())
                        .map_err(|e| JobError::retry(e.to_string()))
                }
            },
        )?;
        jobs.schedule(
            MARKET_EXPIRY_JOB,
            "* * * * *",
            MARKET_EXPIRY_JOB,
            &serde_json::json!({}),
        )?;
        let cases = self.cases.clone();
        jobs.register_typed(
            ARENA_RESULT_JOB,
            save_options(),
            move |result: ArenaResultDto, _job| {
                let cases = cases.clone();
                async move {
                    cases
                        .apply_arena_result(&result)
                        .await
                        .map(|_| ())
                        .map_err(|e| JobError::retry(e.to_string()))
                }
            },
        )?;
        let cases = self.cases.clone();
        jobs.register_typed(
            RIFT_RESULT_JOB,
            save_options(),
            move |result: RiftResultDto, _job| {
                let cases = cases.clone();
                async move {
                    cases
                        .apply_rift_result(&result)
                        .await
                        .map(|_| ())
                        .map_err(|e| JobError::retry(e.to_string()))
                }
            },
        )?;
        let cases = self.cases.clone();
        jobs.register_typed(
            ECONOMY_DAILY_JOB,
            HandlerOptions::default(),
            move |_payload: serde_json::Value, _job| {
                let cases = cases.clone();
                async move {
                    cases
                        .roll_up_economy()
                        .await
                        .map_err(|e| JobError::retry(e.to_string()))
                }
            },
        )?;
        jobs.schedule(
            ECONOMY_DAILY_JOB,
            "10 * * * *",
            ECONOMY_DAILY_JOB,
            &serde_json::json!({}),
        )?;
        let cases = self.cases.clone();
        jobs.register_typed(
            FLAG_JOB,
            HandlerOptions::default(),
            move |flag: CharacterFlagDto, _job| {
                let cases = cases.clone();
                async move {
                    cases
                        .flag_from_node(&flag)
                        .await
                        .map_err(|e| JobError::retry(e.to_string()))
                }
            },
        )?;
        let cases = self.cases.clone();
        jobs.register_typed(
            HOURLY_REVIEW_JOB,
            HandlerOptions::default(),
            move |_payload: serde_json::Value, _job| {
                let cases = cases.clone();
                async move {
                    cases
                        .hourly_review()
                        .await
                        .map(|run| {
                            tracing::info!(
                                hours = run.hours,
                                flags = run.flags,
                                "characters_hourly_review"
                            );
                        })
                        .map_err(|e| JobError::retry(e.to_string()))
                }
            },
        )?;
        jobs.schedule(
            HOURLY_REVIEW_JOB,
            "10 * * * *",
            HOURLY_REVIEW_JOB,
            &serde_json::json!({}),
        )?;
        let cases = self.cases.clone();
        jobs.register_typed(
            SEASON_MERGE_JOB,
            HandlerOptions::default(),
            move |_payload: serde_json::Value, _job| {
                let cases = cases.clone();
                async move {
                    cases
                        .merge_seasons()
                        .await
                        .map(|_| ())
                        .map_err(|e| JobError::retry(e.to_string()))
                }
            },
        )?;
        jobs.schedule(
            SEASON_MERGE_JOB,
            "*/5 * * * *",
            SEASON_MERGE_JOB,
            &serde_json::json!({}),
        )?;
        let cases = self.cases.clone();
        jobs.register_typed(
            WEEKLY_REWARDS_JOB,
            HandlerOptions::default(),
            move |_payload: serde_json::Value, _job| {
                let cases = cases.clone();
                async move {
                    cases
                        .weekly_rewards()
                        .await
                        .map(|_| ())
                        .map_err(|e| JobError::retry(e.to_string()))
                }
            },
        )?;
        jobs.schedule(
            WEEKLY_REWARDS_JOB,
            "*/5 * * * *",
            WEEKLY_REWARDS_JOB,
            &serde_json::json!({}),
        )?;
        let cases = self.cases.clone();
        rb_infra_events::listen(jobs, outbox, NAME, PURGED, move |p: Purged, _delivery| {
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
    use chrono::Utc;
    use rb_infra_cache::memory::MemoryCache;
    use rb_infra_events::MemoryOutbox;
    use rb_kernel_core::FixedClock;
    use rb_kernel_db::{Db, DbOptions};
    use rb_kernel_http::Guards;

    /// The save job and the purge listener register under valid names (boot would refuse).
    #[tokio::test]
    async fn jobs_register() {
        let db = Db::connect_lazy(&DbOptions::new("postgres://rb@127.0.0.1:1/rb")).unwrap();
        let cache: Arc<dyn rb_infra_cache::Cache> = Arc::new(MemoryCache::new(10));
        let cases = UseCases::new(
            Arc::new(infra::PgStore),
            Arc::new(infra::PgUids::new(db.clone(), cache.clone())),
            Arc::new(infra::CachePresence(cache)),
            Arc::new(MemoryOutbox::new(None)),
            db,
            Arc::new(FixedClock::new(Utc::now())),
            Arc::new(Guards::new()),
        );
        let m = CharactersModule {
            cases: Arc::new(cases),
        };
        let mut reg = JobRegistry::new();
        m.jobs(&mut reg, &MemoryOutbox::new(None)).unwrap();
        let names = format!("{reg:?}");
        assert!(names.contains(SAVE_JOB), "{names}");
        assert!(names.contains(SAVE_PAIR_JOB), "{names}");
        assert!(names.contains(MARKET_EXPIRY_JOB), "{names}");
        assert!(names.contains(ECONOMY_DAILY_JOB), "{names}");
        assert!(names.contains(FLAG_JOB), "{names}");
        assert!(names.contains(RIFT_RESULT_JOB), "{names}");
        assert!(names.contains(HOURLY_REVIEW_JOB), "{names}");
        assert!(names.contains(SEASON_MERGE_JOB), "{names}");
        assert!(names.contains(WEEKLY_REWARDS_JOB), "{names}");
        assert!(names.contains("characters.on-users-purged"), "{names}");
    }
}
