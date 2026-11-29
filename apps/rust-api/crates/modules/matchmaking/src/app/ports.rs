//! What the use cases need from the outside; `infra` implements them.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rb_game_ticket::directory::MatchSpecDto;
use rb_kernel_core::AppError;
use rb_kernel_db::{Conn, DbError, Tx};
use uuid::Uuid;

use crate::domain::RequestStatus;

/// A request as its owner sees it, with its match when matched.
#[derive(Debug, Clone)]
pub struct RequestView {
    pub id: Uuid,
    pub status: RequestStatus,
    pub mode: String,
    pub region: String,
    pub created_at: DateTime<Utc>,
    pub matched: Option<MatchedSlot>,
}

/// A member's place in a match.
#[derive(Debug, Clone)]
pub struct MatchedSlot {
    pub match_id: Uuid,
    pub slot: u8,
    pub server_id: String,
    pub server_url: String,
    /// `live`, `ended` or `aborted`.
    pub match_status: String,
}

/// A locked queued request.
#[derive(Debug, Clone, Copy)]
pub struct Queued {
    pub id: Uuid,
    pub user_id: Uuid,
    pub created_at: DateTime<Utc>,
}

/// The row of a new request.
#[derive(Debug, Clone)]
pub struct NewRequest<'a> {
    pub id: Uuid,
    pub user_id: Uuid,
    pub mode: &'a str,
    pub region: &'a str,
    /// From the application clock, which also measures the queue expiry: no skew with the database.
    pub created_at: DateTime<Utc>,
}

/// The row of a new match.
#[derive(Debug, Clone)]
pub struct NewMatch<'a> {
    pub id: Uuid,
    pub mode: &'a str,
    pub region: &'a str,
    pub server_id: &'a str,
    pub server_url: &'a str,
    pub seed: u64,
}

#[async_trait]
pub trait RequestStore: Send + Sync {
    /// A unique violation means a queued request already exists.
    async fn insert(&self, conn: Conn<'_>, r: &NewRequest<'_>) -> Result<(), DbError>;
    async fn get(
        &self,
        conn: Conn<'_>,
        id: Uuid,
        user: Uuid,
    ) -> Result<Option<RequestView>, DbError>;
    /// Queued → cancelled; false when the request is not queued.
    async fn cancel(&self, conn: Conn<'_>, id: Uuid, user: Uuid) -> Result<bool, DbError>;
    /// The member's slot in a match.
    async fn slot_in(
        &self,
        conn: Conn<'_>,
        match_id: Uuid,
        user: Uuid,
    ) -> Result<Option<MatchedSlot>, DbError>;
    /// The (mode, region) pairs with queued requests.
    async fn queues(&self, conn: Conn<'_>) -> Result<Vec<(String, String)>, DbError>;
    /// Oldest first, `FOR UPDATE SKIP LOCKED`.
    async fn lock_queue(
        &self,
        tx: &mut Tx<'_>,
        mode: &str,
        region: &str,
        limit: u8,
    ) -> Result<Vec<Queued>, DbError>;
    async fn insert_match(&self, tx: &mut Tx<'_>, m: &NewMatch<'_>) -> Result<(), DbError>;
    /// `ids[i]` gets slot `i`.
    async fn mark_matched(
        &self,
        tx: &mut Tx<'_>,
        match_id: Uuid,
        ids: &[Uuid],
    ) -> Result<(), DbError>;
    /// Queued before `before` → expired; the count.
    async fn expire(&self, conn: Conn<'_>, before: DateTime<Utc>) -> Result<u64, DbError>;
}

/// A game server that can take one more room.
#[derive(Debug, Clone)]
pub struct PickedServer {
    pub server_id: String,
    pub public_url: String,
}

#[async_trait]
pub trait ServerPicker: Send + Sync {
    /// Same region, same proto, not draining, the lowest load; `None` when none fits.
    async fn pick(&self, region: &str) -> Result<Option<PickedServer>, AppError>;
}

#[async_trait]
pub trait MatchSpecWriter: Send + Sync {
    async fn write(&self, spec: &MatchSpecDto) -> Result<(), AppError>;
}

/// Mints a join ticket.
pub trait TicketMinter: Send + Sync {
    /// The ticket, base64url without padding.
    fn mint(
        &self,
        match_id: Uuid,
        user: Uuid,
        slot: u8,
        server_id: &str,
        exp_unix_ms: u64,
    ) -> String;
}
