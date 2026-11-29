//! `rb_mod_zones` (`docs/specs/mmo.md` §4.3, §6.4; P9): entering a zone. It leases the
//! character through `rb_mod_characters` (an `rb_app` adapter), places it in a zone instance,
//! writes the records a game node loads to the shared cache and mints a v2 ticket. It never
//! calls a game node.
//!
//! Layout as every module: [`domain`] (no IO), [`app`] (one use case per file, ports),
//! [`infra`] (sqlx, cache, ticket key), [`http`] (one file per operation).

pub mod app;
pub mod domain;
pub mod http;
pub mod infra;

use std::sync::Arc;

use rb_game_ticket::mmo::{WAR_SCORE_JOB, WarScoreDto, ZONE_STATE_JOB, ZoneStateDto};
use rb_infra_queue::{HandlerOptions, JobError};
use rb_kernel_platform::{Deps, EventRouter, JobRegistry, Module, ModuleRouter, QueueError};

use crate::app::{CharacterLeases, HouseCup, Ports, UseCases};

/// The module name: the tag of its operations.
pub const NAME: &str = "zones";
/// The schedule that sums finished wars and hands out their territories (§15.7).
pub const WAR_SETTLE_JOB: &str = "zones.war-settle";

/// The seed of the dev pair in `.env.example` (DEV ONLY, public; the same as matchmaking's):
/// used when no key is set, which production refuses at boot.
const DEV_SEED: [u8; 32] = [
    85, 144, 240, 167, 114, 50, 239, 7, 141, 190, 41, 250, 209, 108, 8, 10, 232, 129, 80, 62, 29,
    85, 107, 97, 120, 121, 64, 115, 213, 59, 225, 170,
];

/// What this module consumes from other modules, adapted in `rb_app`.
pub struct Consumers {
    pub leases: Arc<dyn CharacterLeases>,
    pub cup: Arc<dyn HouseCup>,
}

pub struct ZonesModule {
    cases: Arc<UseCases>,
}

impl ZonesModule {
    /// Wires the adapters on the shared components; no query, no dial. The ticket key, the
    /// game servers and their proto are matchmaking's (`MATCHMAKING_*`).
    pub fn new(deps: &Deps, c: Consumers) -> Self {
        let mm = &deps.config.matchmaking;
        let kid = mm.ticket_kid;
        let minter = mm
            .ticket_key
            .as_ref()
            .and_then(|k| match infra::Ed25519ZoneMinter::from_base64_seed(kid, k.expose()) {
                Ok(m) => Some(m),
                Err(e) => {
                    tracing::error!(error = %e, "bad MATCHMAKING_TICKET_KEY; using the dev key");
                    None
                }
            })
            .unwrap_or_else(|| infra::Ed25519ZoneMinter::from_seed(kid, &DEV_SEED));
        let cases = UseCases::new(
            Ports {
                leases: c.leases,
                instances: Arc::new(infra::PgInstances),
                territories: Arc::new(infra::PgTerritories),
                cup: c.cup,
                directory: Arc::new(infra::CacheZoneDirectory::new(
                    deps.cache.clone(),
                    deps.pubsub.clone(),
                )),
                picker: Arc::new(infra::CacheServerPicker::new(
                    deps.cache.clone(),
                    mm.game_servers.clone(),
                    mm.game_proto,
                )),
                minter: Arc::new(minter),
            },
            deps.db.clone(),
            deps.clock.clone(),
            deps.guards.clone(),
        )
        .with_login_announce(mm.login_announce);
        Self {
            cases: Arc::new(cases),
        }
    }
}

impl Module for ZonesModule {
    fn name(&self) -> &'static str {
        NAME
    }

    fn router(&self) -> ModuleRouter {
        http::router(self.cases.clone())
    }

    fn jobs(&self, jobs: &mut JobRegistry, _outbox: &dyn EventRouter) -> Result<(), QueueError> {
        let cases = self.cases.clone();
        jobs.register_typed(
            ZONE_STATE_JOB,
            HandlerOptions::default(),
            move |state: ZoneStateDto, _job| {
                let cases = cases.clone();
                async move {
                    cases
                        .apply_zone_state(&state)
                        .await
                        .map(|_| ())
                        .map_err(|e| JobError::retry(e.to_string()))
                }
            },
        )?;
        let cases = self.cases.clone();
        jobs.register_typed(
            WAR_SCORE_JOB,
            HandlerOptions::default(),
            move |score: WarScoreDto, _job| {
                let cases = cases.clone();
                async move {
                    cases
                        .apply_war_score(&score)
                        .await
                        .map(|_| ())
                        .map_err(|e| JobError::retry(e.to_string()))
                }
            },
        )?;
        let cases = self.cases.clone();
        jobs.register_typed(
            WAR_SETTLE_JOB,
            HandlerOptions::default(),
            move |_payload: serde_json::Value, _job| {
                let cases = cases.clone();
                async move {
                    cases
                        .settle_wars()
                        .await
                        .map(|_| ())
                        .map_err(|e| JobError::retry(e.to_string()))
                }
            },
        )?;
        // Six fields: every 30 s.
        jobs.schedule(
            WAR_SETTLE_JOB,
            "*/30 * * * * *",
            WAR_SETTLE_JOB,
            &serde_json::Value::Null,
        )?;
        Ok(())
    }
}
