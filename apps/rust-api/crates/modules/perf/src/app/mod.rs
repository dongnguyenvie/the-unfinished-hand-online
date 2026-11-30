//! The use cases, one per file. [`UseCases`] holds what they share: the repository, the pool, the
//! clock, the rate limiter, the audit of the staff reads and the guards of `AdminAuth`.

mod audit;
pub mod ports;
mod prune;
mod submit;
mod summary;

use std::sync::Arc;
use std::time::Duration;

use rb_infra_ratelimit::{Limiter, Rule};
use rb_kernel_core::Clock;
use rb_kernel_db::Db;
use rb_kernel_http::{GuardState, Guards};

pub use audit::Meta;
pub use ports::{Audit, Repository};
pub use rb_mod_admin_port::StaffAction;

/// The limits of `perfReport`: per client IP (hashed, never stored) and per session.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub per_ip: Rule,
    pub per_session: Rule,
}

impl Default for Limits {
    /// 30 reports per IP in 10 minutes (a school or a café shares one IP), 12 per session an
    /// hour (a client sends one at 3 minutes, then one per leave or tab hide, at most one a minute).
    fn default() -> Self {
        Self {
            per_ip: Rule {
                limit: 30,
                window: Duration::from_secs(600),
            },
            per_session: Rule {
                limit: 12,
                window: Duration::from_secs(3_600),
            },
        }
    }
}

/// The use cases of the module on their shared components.
pub struct UseCases {
    repo: Arc<dyn Repository>,
    db: Db,
    clock: Arc<dyn Clock>,
    limiter: Arc<dyn Limiter>,
    limits: Limits,
    audit: Arc<dyn Audit>,
    guards: Arc<Guards>,
}

impl UseCases {
    /// Binds the use cases to their components, with the default [`Limits`].
    pub fn new(
        repo: Arc<dyn Repository>,
        db: Db,
        clock: Arc<dyn Clock>,
        limiter: Arc<dyn Limiter>,
        audit: Arc<dyn Audit>,
        guards: Arc<Guards>,
    ) -> Self {
        Self {
            repo,
            db,
            clock,
            limiter,
            limits: Limits::default(),
            audit,
            guards,
        }
    }

    /// Other limits (the tests).
    pub fn with_limits(mut self, limits: Limits) -> Self {
        self.limits = limits;
        self
    }
}

/// Gives the `AdminAuth` extractor the guards of `Deps`.
impl GuardState for UseCases {
    fn guards(&self) -> &Guards {
        &self.guards
    }
}
