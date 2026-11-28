//! The use cases, one per file, on the ports of [`ports`].

mod apply_save;
mod create;
mod delete;
mod export;
mod lease;
pub mod ports;
mod purge;
mod reads;

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use rb_kernel_core::{AppError, Clock};
use rb_kernel_db::Db;
use rb_kernel_http::{GuardState, Guards};
use uuid::Uuid;

pub use self::apply_save::SaveOutcome;
pub use self::create::CreateCharacter;
pub use self::ports::{
    CharacterRow, CharacterStore, Lease, NewCharacter, NoopSocialMembership, OwnedItem, Presence,
    Purged, SocialMembership, TradeAbort, UidSource,
};
use crate::domain::CharactersError;

/// Save counters of this process (mmo.md §18.2 `characters_save_*`); also logged per save.
#[derive(Debug, Default)]
pub struct SaveCounters {
    pub applied: AtomicU64,
    pub stale: AtomicU64,
    pub rejected: AtomicU64,
    /// Saves retried because their trade save was not applied yet (P20).
    pub waiting: AtomicU64,
}

impl SaveCounters {
    /// `(applied, stale, rejected)`.
    pub fn read(&self) -> (u64, u64, u64) {
        (
            self.applied.load(Ordering::Relaxed),
            self.stale.load(Ordering::Relaxed),
            self.rejected.load(Ordering::Relaxed),
        )
    }
}

/// The components every use case shares.
pub struct UseCases {
    pub(crate) store: Arc<dyn CharacterStore>,
    pub(crate) uids: Arc<dyn UidSource>,
    pub(crate) presence: Arc<dyn Presence>,
    pub(crate) social: Arc<dyn SocialMembership>,
    pub(crate) events: Arc<dyn rb_infra_events::Publisher>,
    pub(crate) db: Db,
    pub(crate) clock: Arc<dyn Clock>,
    pub(crate) guards: Arc<Guards>,
    pub counters: SaveCounters,
}

impl GuardState for UseCases {
    fn guards(&self) -> &Guards {
        &self.guards
    }
}

pub(crate) fn uuid_of(s: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(s).map_err(|_| CharactersError::NotFound.into())
}

impl UseCases {
    pub fn new(
        store: Arc<dyn CharacterStore>,
        uids: Arc<dyn UidSource>,
        presence: Arc<dyn Presence>,
        events: Arc<dyn rb_infra_events::Publisher>,
        db: Db,
        clock: Arc<dyn Clock>,
        guards: Arc<Guards>,
    ) -> Self {
        Self {
            store,
            uids,
            presence,
            social: Arc::new(NoopSocialMembership),
            events,
            db,
            clock,
            guards,
            counters: SaveCounters::default(),
        }
    }

    pub fn with_social(mut self, social: Arc<dyn SocialMembership>) -> Self {
        self.social = social;
        self
    }
}
