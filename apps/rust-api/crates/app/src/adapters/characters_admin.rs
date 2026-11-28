//! `rb_mod_characters` records its staff actions through the admin module's audit provider.

use std::sync::Arc;

use async_trait::async_trait;
use rb_kernel_core::AppError;
use rb_kernel_db::Tx;
use rb_kernel_platform::Deps;
use rb_mod_admin::app::{AuditProvider, AuditRecorder};
use rb_mod_characters::app::{Audit, StaffAction};

/// The admin `AuditProvider` as the characters module's [`Audit`].
pub struct CharactersAdmin {
    audit: Arc<dyn AuditProvider>,
}

impl CharactersAdmin {
    pub fn new(deps: &Deps) -> Self {
        Self {
            audit: Arc::new(AuditRecorder::new(deps.audit.clone(), deps.clock.clone())),
        }
    }
}

#[async_trait]
impl Audit for CharactersAdmin {
    async fn record(&self, tx: &mut Tx<'_>, action: StaffAction) -> Result<(), AppError> {
        self.audit.record(tx, action).await
    }
}
