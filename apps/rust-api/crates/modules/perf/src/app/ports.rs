//! What the use cases need from storage and from the admin module. The traits speak
//! `rb_kernel_db::Conn` and `DbError`, never a sqlx type.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rb_kernel_core::AppError;
use rb_kernel_db::{Conn, DbError, Tx};
use rb_mod_admin_port::StaffAction;

use crate::domain::{CauseCount, PerfReport, SummaryRow};

#[async_trait]
pub trait Repository: Send + Sync {
    /// Stores the report of a session, replacing the session's older report (they are
    /// cumulative) and counting how many it sent.
    async fn upsert(
        &self,
        conn: Conn<'_>,
        report: &PerfReport,
        now: DateTime<Utc>,
    ) -> Result<(), DbError>;

    /// The groups (OS, browser, GPU vendor) of the reports received since `since`, most
    /// sessions first, at most `limit`, and the row of every session (`None` when none).
    async fn summary(
        &self,
        conn: Conn<'_>,
        since: DateTime<Utc>,
        limit: i64,
    ) -> Result<(Vec<SummaryRow>, Option<SummaryRow>), DbError>;

    /// The most logged hitch causes since `since`.
    async fn causes(
        &self,
        conn: Conn<'_>,
        since: DateTime<Utc>,
        limit: i64,
    ) -> Result<Vec<CauseCount>, DbError>;

    /// Deletes the reports received before `before`; the number deleted.
    async fn prune(&self, conn: Conn<'_>, before: DateTime<Utc>) -> Result<u64, DbError>;
}

/// Writes a staff audit row (the admin module's `AuditProvider`, through `rb_app`).
#[async_trait]
pub trait Audit: Send + Sync {
    async fn record(&self, tx: &mut Tx<'_>, action: StaffAction) -> Result<(), AppError>;
}
