//! Social use cases, one concern per file, on the ports of [`ports`].

mod chat;
mod guild;
mod house;
mod overview;
mod party;
pub mod ports;
mod purge;
mod reports;
mod sanctions;

use std::sync::Arc;

use rb_kernel_core::{AppError, Clock};
use rb_kernel_db::Db;
use rb_kernel_http::{GuardState, Guards};
use uuid::Uuid;

pub use self::guild::GuildDetails;
pub use self::overview::{
    InviteSummary, PartyMemberSummary, SocialGuild, SocialInviteKind, SocialOverview, SocialParty,
};
pub use self::party::PartyDetails;
pub use self::ports::{
    Audit, CharacterDirectory, CharacterHouseRow, CharacterSummary, CupClose, GuildInviteRow,
    GuildMemberRow, GuildRow, HouseCupRow, MuteCache, PartyInviteRow, PartyMemberRow, PartyRow,
    ReportRow, SanctionRow, SessionRevoker, SocialBus, SocialStore, StaffAction,
};
use crate::domain::SocialError;

/// Shared components for all social use cases.
pub struct UseCases {
    pub(crate) store: Arc<dyn SocialStore>,
    pub(crate) chars: Arc<dyn CharacterDirectory>,
    pub(crate) auth: Arc<dyn SessionRevoker>,
    pub(crate) mutes: Arc<dyn MuteCache>,
    pub(crate) bus: Arc<dyn SocialBus>,
    pub(crate) db: Db,
    pub(crate) clock: Arc<dyn Clock>,
    pub(crate) guards: Arc<Guards>,
    /// The audit log; without one sanctions are refused (§16.4).
    pub(crate) audit: Option<Arc<dyn Audit>>,
}

impl GuardState for UseCases {
    fn guards(&self) -> &Guards {
        &self.guards
    }
}

pub(crate) fn uuid_of(s: &str, what: &'static str) -> Result<Uuid, AppError> {
    Uuid::parse_str(s).map_err(|_| SocialError::NotFound(what).into())
}

impl UseCases {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        store: Arc<dyn SocialStore>,
        chars: Arc<dyn CharacterDirectory>,
        auth: Arc<dyn SessionRevoker>,
        mutes: Arc<dyn MuteCache>,
        bus: Arc<dyn SocialBus>,
        db: Db,
        clock: Arc<dyn Clock>,
        guards: Arc<Guards>,
    ) -> Self {
        Self {
            store,
            chars,
            auth,
            mutes,
            bus,
            db,
            clock,
            guards,
            audit: None,
        }
    }

    /// With the audit log of staff sanctions.
    pub fn with_audit(mut self, audit: Arc<dyn Audit>) -> Self {
        self.audit = Some(audit);
        self
    }
}
