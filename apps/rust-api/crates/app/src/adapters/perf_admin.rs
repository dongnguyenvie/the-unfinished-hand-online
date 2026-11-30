//! `rb_mod_perf` records its refused staff reads through the admin module's audit provider.

use std::sync::Arc;

use async_trait::async_trait;
use rb_kernel_core::AppError;
use rb_kernel_db::Tx;
use rb_kernel_platform::Deps;
use rb_mod_admin::app::{AuditProvider, AuditRecorder};
use rb_mod_perf::app::{Audit, StaffAction};

/// The admin `AuditProvider` as perf's [`Audit`].
pub struct PerfAdmin {
    audit: Arc<dyn AuditProvider>,
}

impl PerfAdmin {
    pub fn new(deps: &Deps) -> Self {
        Self {
            audit: Arc::new(AuditRecorder::new(deps.audit.clone(), deps.clock.clone())),
        }
    }
}

#[async_trait]
impl Audit for PerfAdmin {
    async fn record(&self, tx: &mut Tx<'_>, action: StaffAction) -> Result<(), AppError> {
        self.audit.record(tx, action).await
    }
}
