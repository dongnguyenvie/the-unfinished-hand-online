//! Social use cases, one concern per file, on the ports of [`ports`].

mod chat;
mod friends;
mod guild;
mod history;
mod house;
mod overview;
mod party;
pub mod ports;
mod purge;
mod reports;
mod sanctions;

use std::sync::Arc;

use rb_infra_ratelimit::Limiter;
use rb_kernel_core::{AppError, Clock};
use rb_kernel_db::Db;
use rb_kernel_http::{GuardState, Guards};
use uuid::Uuid;

pub use self::friends::{FriendList, FriendRequestView, FriendSent, FriendView, SendFriendTo};
pub use self::guild::GuildDetails;
pub use self::history::HistoryLine;
pub use self::overview::{
    InviteSummary, PartyMemberSummary, SocialGuild, SocialInviteKind, SocialOverview, SocialParty,
};
pub use self::party::PartyDetails;
pub use self::ports::{
    Audit, CharacterCard, CharacterDirectory, CharacterHouseRow, CharacterSummary,
    ChatHistoryReader, CupClose, FriendRequestRow, FriendRow, GuildInviteRow, GuildMemberRow,
    GuildRow, HouseCupRow, MuteCache, PartyInviteRow, PartyMemberRow, PartyRow, ReportRow,
    SanctionRow, SessionRevoker, SocialBus, SocialStore, StaffAction,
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
    /// The kept chat lines; without them a history read answers none (§11.1).
    pub(crate) history: Option<Arc<dyn ChatHistoryReader>>,
    /// The request limiter of friend requests; without one they are not limited (§11.8).
    pub(crate) limiter: Option<Arc<dyn Limiter>>,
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
            history: None,
            limiter: None,
        }
    }

    /// With the audit log of staff sanctions.
    pub fn with_audit(mut self, audit: Arc<dyn Audit>) -> Self {
        self.audit = Some(audit);
        self
    }

    /// With the shared request limiter (friend requests, §11.8).
    pub fn with_limiter(mut self, limiter: Arc<dyn Limiter>) -> Self {
        self.limiter = Some(limiter);
        self
    }

    /// With the kept chat lines the game nodes write.
    pub fn with_history(mut self, history: Arc<dyn ChatHistoryReader>) -> Self {
        self.history = Some(history);
        self
    }
}
