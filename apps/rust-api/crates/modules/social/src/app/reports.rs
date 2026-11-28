//! Player reports and admin moderation (§11.1, §11.5).

use rb_kernel_core::AppError;
use uuid::Uuid;

use super::{ReportRow, UseCases, uuid_of};
use crate::domain::{ReportReason, ReportStatus, SocialError};

impl UseCases {
    pub async fn create_report(
        &self,
        user_id: &str,
        reporter_char_id: &str,
        target_char_id: &str,
        reason: u8,
        chat_ids: Vec<i64>,
    ) -> Result<ReportRow, AppError> {
        let user = uuid_of(user_id, "user")?;
        let reporter_id = uuid_of(reporter_char_id, "reporter")?;
        let target_id = uuid_of(target_char_id, "target")?;
        let reason = ReportReason::from_u8(reason)?;
        if chat_ids.len() > 20 {
            return Err(SocialError::Validation("body.chatIds", "at most 20 chat ids").into());
        }

        let mut tx = self.db.begin().await?;
        let Some(_) = self.chars.find_owned(tx.conn(), reporter_id, user).await? else {
            return Err(SocialError::NotFound("no such reporter character").into());
        };
        let Some(_) = self.chars.find_by_id(tx.conn(), target_id).await? else {
            return Err(SocialError::NotFound("no such target character").into());
        };

        let row = ReportRow {
            id: Uuid::now_v7(),
            reporter: reporter_id,
            target_character: target_id,
            reason: reason as i16,
            chat_ids,
            status: ReportStatus::Open as i16,
            created_at: self.clock.now(),
        };
        self.store.insert_report(&mut tx, &row).await?;
        tx.commit().await?;
        Ok(row)
    }

    pub async fn list_reports(
        &self,
        status: Option<u8>,
        limit: i64,
    ) -> Result<Vec<ReportRow>, AppError> {
        let status = status
            .map(|s| ReportStatus::from_u8(s).map(|r| r as i16))
            .transpose()?;
        let limit = limit.clamp(1, 200);
        let rows = self
            .store
            .list_reports(self.db.conn(), status, limit)
            .await?;
        Ok(rows)
    }

    pub async fn resolve_report(&self, report_id: &str, status: u8) -> Result<ReportRow, AppError> {
        let id = uuid_of(report_id, "no such report")?;
        let st = ReportStatus::from_u8(status)?;
        if st == ReportStatus::Open {
            return Err(SocialError::Validation(
                "body.status",
                "status must be resolved or dismissed",
            )
            .into());
        }
        let mut tx = self.db.begin().await?;
        let Some(row) = self.store.resolve_report(&mut tx, id, st as i16).await? else {
            return Err(SocialError::NotFound("no such report").into());
        };
        tx.commit().await?;
        Ok(row)
    }
}
