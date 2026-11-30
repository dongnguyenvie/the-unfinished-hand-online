//! The `perf.prune` job: reports are kept 30 days.

use chrono::Duration;
use rb_kernel_core::AppError;

use super::UseCases;
use crate::domain::RETENTION_DAYS;

impl UseCases {
    /// Deletes the reports older than the retention; the number deleted.
    pub async fn prune(&self) -> Result<u64, AppError> {
        let before = self.clock.now() - Duration::days(RETENTION_DAYS);
        let n = self.repo.prune(self.db.conn(), before).await?;
        if n > 0 {
            tracing::info!(deleted = n, "perf: old reports pruned");
        }
        Ok(n)
    }
}
