//! Sanctions: mute (cache TTL) and ban (auth session revoke + kick pubsub) (§11.5).

use std::time::Duration;

use rb_kernel_core::AppError;
use rb_kernel_db::Tx;
use rb_mod_social_port::KickNotice;
use serde_json::json;
use uuid::Uuid;

use super::{SanctionRow, StaffAction, UseCases, uuid_of};
use crate::domain::{SanctionKind, SocialError};

/// Default TTL for permanent mutes (365 days).
const PERM_MUTE_TTL: Duration = Duration::from_secs(365 * 24 * 60 * 60);

fn kind_name(kind: i16) -> &'static str {
    if kind == SanctionKind::Mute as i16 {
        "mute"
    } else {
        "ban"
    }
}

impl UseCases {
    /// The audit row of a sanction change, in its transaction: an error fails the change.
    async fn audit_sanction(
        &self,
        tx: &mut Tx<'_>,
        admin: Uuid,
        action: &str,
        row: &SanctionRow,
    ) -> Result<(), AppError> {
        let Some(audit) = &self.audit else {
            return Err(AppError::internal("social: no audit log"));
        };
        let state = json!({
            "kind": kind_name(row.kind),
            "until": row.until.map(|t| t.to_rfc3339()),
            "reason": row.reason,
        });
        let lifted = action.ends_with("lifted");
        audit
            .record(
                tx,
                StaffAction {
                    actor_id: admin.hyphenated().to_string(),
                    action: action.to_owned(),
                    entity_type: "SocialSanction".to_owned(),
                    entity_id: Some(row.id.hyphenated().to_string()),
                    target_user_id: Some(row.user_id.hyphenated().to_string()),
                    before: lifted.then(|| state.clone()),
                    after: (!lifted).then_some(state),
                    ..StaffAction::default()
                },
            )
            .await
    }

    pub async fn create_sanction(
        &self,
        admin_id: &str,
        target_user_id: &str,
        kind: u8,
        duration_seconds: Option<u64>,
        reason: &str,
    ) -> Result<SanctionRow, AppError> {
        let admin = uuid_of(admin_id, "admin")?;
        let user = uuid_of(target_user_id, "user")?;
        let kind_enum = SanctionKind::from_u8(kind)?;
        let reason_trimmed = reason.trim();
        if reason_trimmed.is_empty() || reason_trimmed.len() > 500 {
            return Err(
                SocialError::Validation("body.reason", "reason must be 1..500 chars").into(),
            );
        }

        let now = self.clock.now();
        let until = duration_seconds.map(|s| now + chrono::Duration::seconds(s as i64));
        let row = SanctionRow {
            id: Uuid::now_v7(),
            user_id: user,
            kind: kind_enum as i16,
            until,
            reason: reason_trimmed.to_owned(),
            by_admin: admin,
            created_at: now,
        };

        let mut tx = self.db.begin().await?;
        self.store.insert_sanction(&mut tx, &row).await?;
        self.audit_sanction(&mut tx, admin, "social.sanction_created", &row)
            .await?;
        let char_ids = if kind_enum == SanctionKind::Ban {
            self.chars.list_user_character_ids(tx.conn(), user).await?
        } else {
            Vec::new()
        };
        tx.commit().await?;

        match kind_enum {
            SanctionKind::Mute => {
                let ttl = duration_seconds
                    .map(Duration::from_secs)
                    .unwrap_or(PERM_MUTE_TTL);
                if !ttl.is_zero() {
                    self.mutes.set_mute(target_user_id, ttl).await?;
                }
            }
            SanctionKind::Ban => {
                self.auth.revoke_all_sessions(target_user_id).await?;
                for cid in char_ids {
                    let cid_str = cid.hyphenated().to_string();
                    let notice = KickNotice {
                        character_id: cid_str.clone(),
                        reason: row.reason.clone(),
                    };
                    self.publish_or_warn(
                        "kick",
                        &row.id.hyphenated().to_string(),
                        Some(&cid_str),
                        self.bus.publish_kick(&cid_str, &notice).await,
                    );
                }
            }
        }
        Ok(row)
    }

    pub async fn list_sanctions(
        &self,
        user_id: Option<&str>,
        limit: i64,
    ) -> Result<Vec<SanctionRow>, AppError> {
        let uid = user_id.map(|s| uuid_of(s, "user")).transpose()?;
        let limit = limit.clamp(1, 200);
        let rows = self
            .store
            .list_sanctions(self.db.conn(), uid, limit)
            .await?;
        Ok(rows)
    }

    pub async fn lift_sanction(&self, admin_id: &str, sanction_id: &str) -> Result<(), AppError> {
        let admin = uuid_of(admin_id, "admin")?;
        let id = uuid_of(sanction_id, "no such sanction")?;
        let mut tx = self.db.begin().await?;
        let Some(row) = self.store.delete_sanction(&mut tx, id).await? else {
            return Err(SocialError::NotFound("no such sanction").into());
        };
        self.audit_sanction(&mut tx, admin, "social.sanction_lifted", &row)
            .await?;
        tx.commit().await?;
        if row.kind == SanctionKind::Mute as i16 {
            let _ = self
                .mutes
                .clear_mute(&row.user_id.hyphenated().to_string())
                .await;
        }
        Ok(())
    }
}
