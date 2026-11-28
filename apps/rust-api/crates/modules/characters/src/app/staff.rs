//! Staff calls (§16.4, P31): the permission check every admin operation runs, and the audit
//! rows of the module (GM actions, reviewed flags, legendary drops, large trades).

use rb_kernel_core::AppError;
use rb_kernel_core::enums::PermissionKey;
use rb_kernel_db::Tx;
use rb_kernel_http::AdminPrincipal;
use rb_mod_admin_port::{ACTION_PERMISSION_DENIED, ENTITY_ADMIN_ACCOUNT, require_permissions};

use super::{StaffAction, UseCases};

/// Audit entity type of a game character.
pub const ENTITY_CHARACTER: &str = "Character";

/// The admin and the client of a staff request, for the audit log.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Staff {
    pub admin_id: String,
    pub ip: String,
    pub user_agent: String,
    pub request_id: String,
}

fn non_empty(s: &str) -> Option<String> {
    (!s.is_empty()).then(|| s.to_owned())
}

impl Staff {
    /// An audit row of this admin's action.
    pub(crate) fn action(&self, action: &str, entity_type: &str, entity_id: &str) -> StaffAction {
        StaffAction {
            actor_id: self.admin_id.clone(),
            action: action.to_owned(),
            entity_type: entity_type.to_owned(),
            entity_id: Some(entity_id.to_owned()),
            request_id: non_empty(&self.request_id),
            ip: non_empty(&self.ip),
            user_agent: non_empty(&self.user_agent),
            ..StaffAction::default()
        }
    }
}

impl UseCases {
    /// Writes a row that must not be lost: without an audit log the change is refused.
    pub(crate) async fn audit_required(
        &self,
        tx: &mut Tx<'_>,
        action: StaffAction,
    ) -> Result<(), AppError> {
        let Some(audit) = &self.audit else {
            return Err(AppError::internal("characters: no audit log"));
        };
        audit.record(tx, action).await
    }

    /// Refuses with 403 `PERMISSION_REQUIRED` unless the role of `admin` grants `perm`,
    /// writing the `permission_denied` row first; a failed write never changes the answer.
    pub async fn require(
        &self,
        admin: &AdminPrincipal,
        staff: &Staff,
        operation: &str,
        perm: PermissionKey,
    ) -> Result<(), AppError> {
        let Err(denied) = require_permissions(&admin.role, operation, &[perm]) else {
            return Ok(());
        };
        let write = async {
            let mut tx = self.db.begin().await?;
            let mut row = staff.action(
                ACTION_PERMISSION_DENIED,
                ENTITY_ADMIN_ACCOUNT,
                &staff.admin_id,
            );
            row.after = Some(denied.after_state());
            self.audit_required(&mut tx, row).await?;
            tx.commit().await.map_err(AppError::from)
        };
        if let Err(e) = write.await {
            tracing::warn!(error = %e, "characters: permission_denied audit not written");
        }
        Err(denied.error())
    }
}
