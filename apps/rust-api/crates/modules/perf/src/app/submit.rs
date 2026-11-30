//! `perfReport`: stores an anonymous performance report, rate limited per IP and per session.

use rb_infra_ratelimit::Rule;
use rb_infra_security::crypto::sha256_hex;
use rb_kernel_core::AppError;

use super::UseCases;
use crate::domain::{ReportInput, validate};

impl UseCases {
    /// One hit of `key` under `rule`; refuses with 429 and the wait when over. A limiter that
    /// fails lets the report through (a lost cache never stops play, and a report is cheap).
    async fn hit(&self, key: &str, rule: Rule) -> Result<(), AppError> {
        match self.limiter.allow(key, rule).await {
            Ok(o) if !o.allowed => Err(AppError::rate_limited_for(o.retry_after)),
            Ok(_) => Ok(()),
            Err(e) => {
                tracing::warn!(error = %e, "perf: rate limiter failed, letting the report in");
                Ok(())
            }
        }
    }

    /// Counts a report against the client IP before it is read. The IP is hashed into the
    /// limiter key and never stored.
    pub async fn admit(&self, ip: &str) -> Result<(), AppError> {
        let key = format!("rl:perf.report:ip:{}", sha256_hex(ip.as_bytes()));
        self.hit(&key, self.limits.per_ip).await
    }

    /// Validates, clamps and stores a report (the newest of a session replaces the older).
    pub async fn submit(&self, input: &ReportInput) -> Result<(), AppError> {
        let report = validate(input).map_err(AppError::validation)?;
        let key = format!("rl:perf.report:session:{}", report.session_id.simple());
        self.hit(&key, self.limits.per_session).await?;
        self.repo
            .upsert(self.db.conn(), &report, self.clock.now())
            .await?;
        Ok(())
    }
}
