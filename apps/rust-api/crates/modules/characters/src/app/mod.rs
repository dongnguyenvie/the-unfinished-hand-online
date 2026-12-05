//! The use cases, one per file, on the ports of [`ports`].

mod apply_save;
mod arena;
mod create;
#[cfg(feature = "debug-tools")]
pub mod debug_unlock;
mod delete;
mod economy;
mod export;
mod gm;
mod ladder;
mod lease;
mod market;
pub mod ports;
mod purge;
mod reads;
mod review;
mod season;
mod staff;
mod wanderers;

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use rb_kernel_core::{AppError, Clock};
use rb_kernel_db::Db;
use rb_kernel_http::{GuardState, Guards};
use uuid::Uuid;

pub use self::apply_save::SaveOutcome;
pub use self::create::CreateCharacter;
pub use self::ladder::LadderCache;
pub use self::lease::Leased;
pub use self::market::{BrowseCache, ExpiryRun};
pub use self::ports::{
    Audit, CharacterRow, CharacterStore, EconomyStore, Expired, FlagRow, FlaggedRow, GmBus,
    HourRow, KillRow, LadderRow, LadderStore, LadderWrite, Lease, ListingRow, ListingView, MailBus,
    MarketQuery, MarketSort, MarketStore, NewCharacter, NewListing, NewMail, NewSeasonReward,
    NoGmBus, NoMailBus, NoopSocialMembership, OpsStore, OwnedItem, Presence, Purged,
    RealmCharacter, RecentPlayer, SeasonRow, SeasonStore, SocialMembership, StaffAction,
    TradeAbort, UidSource, WornPiece,
};
pub use self::review::ReviewRun;
pub use self::season::{GoalView, MergeRun, SeasonInfo, SeasonJourney};
pub use self::staff::{ENTITY_CHARACTER, Staff};
pub use self::wanderers::{WandererDemand, WandererSetup};
use crate::domain::CharactersError;

/// Save counters of this process (mmo.md §18.2 `characters_save_*`); also logged per save.
#[derive(Debug, Default)]
pub struct SaveCounters {
    pub applied: AtomicU64,
    pub stale: AtomicU64,
    pub rejected: AtomicU64,
    /// Saves retried because the earlier save they require was not applied yet (P20, M17).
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
    /// `mmo:mail:<character_id>` notices after a commit (P21).
    pub(crate) mail_bus: Arc<dyn MailBus>,
    /// Market pages of the last 5 s (P21).
    pub(crate) browse: BrowseCache,
    /// Ladders of the last 60 s (P25).
    pub(crate) ladders: LadderCache,
    /// `mmo:gm:<id>` and `mmo:kick:<id>` (P31).
    pub(crate) gm_bus: Arc<dyn GmBus>,
    /// The audit log; without one the staff writes are refused (P31).
    pub(crate) audit: Option<Arc<dyn Audit>>,
    pub counters: SaveCounters,
    /// `WANDERERS_KEY` (issue 116); empty turns the `/internal/wanderers/*` routes off.
    pub(crate) wanderers_key: String,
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
            mail_bus: Arc::new(NoMailBus),
            browse: BrowseCache::default(),
            ladders: LadderCache::default(),
            gm_bus: Arc::new(NoGmBus),
            audit: None,
            counters: SaveCounters::default(),
            wanderers_key: String::new(),
        }
    }

    /// With the key of the wanderers service's routes (issue 116).
    pub fn with_wanderers_key(mut self, key: String) -> Self {
        self.wanderers_key = key;
        self
    }

    /// With the mail notices of P21 (`mmo:mail:<character_id>`).
    pub fn with_mail_bus(mut self, bus: Arc<dyn MailBus>) -> Self {
        self.mail_bus = bus;
        self
    }

    /// With the GM commands of P31.
    pub fn with_gm_bus(mut self, bus: Arc<dyn GmBus>) -> Self {
        self.gm_bus = bus;
        self
    }

    /// With the audit log of P31.
    pub fn with_audit(mut self, audit: Arc<dyn Audit>) -> Self {
        self.audit = Some(audit);
        self
    }

    pub fn with_social(mut self, social: Arc<dyn SocialMembership>) -> Self {
        self.social = social;
        self
    }
}
