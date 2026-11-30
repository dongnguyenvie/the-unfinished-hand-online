//! `adminPerfSummary` and `rb_bin_cli perf summary`: the reports of the last days, grouped by OS,
//! browser and GPU vendor.

use chrono::Duration;
use rb_kernel_core::AppError;

use super::UseCases;
use crate::domain::{RETENTION_DAYS, Summary};

/// The most groups listed; the total row still counts every session.
const MAX_GROUPS: i64 = 200;
/// The most hitch causes listed.
const MAX_CAUSES: i64 = 12;

impl UseCases {
    /// The summary of the reports received in the last `days` (1 to the 30 kept).
    pub async fn summary(&self, days: u32) -> Result<Summary, AppError> {
        let days = days.clamp(1, RETENTION_DAYS as u32);
        let since = self.clock.now() - Duration::days(i64::from(days));
        let (groups, total) = self.repo.summary(self.db.conn(), since, MAX_GROUPS).await?;
        let causes = self.repo.causes(self.db.conn(), since, MAX_CAUSES).await?;
        Ok(Summary {
            days,
            since,
            total,
            groups,
            causes,
        })
    }
}
