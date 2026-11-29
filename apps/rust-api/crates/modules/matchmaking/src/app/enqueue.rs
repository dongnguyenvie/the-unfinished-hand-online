//! `POST /v1/matchmaking/requests`: one queued request per member, then a best-effort match.

use rb_kernel_core::AppError;
use rb_kernel_core::ids;
use rb_kernel_db::{ConstraintKind, DbError};
use uuid::Uuid;

use super::{NewRequest, UseCases, uuid_of};
use crate::domain::{DEFAULT_REGION, MatchmakingError, mode};

fn valid_region(r: &str) -> bool {
    (1..=32).contains(&r.len())
        && r.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// A new queued request.
#[derive(Debug, Clone)]
pub struct Enqueued {
    pub id: Uuid,
}

impl UseCases {
    pub async fn enqueue(
        &self,
        user_id: &str,
        mode_name: &str,
        region: Option<&str>,
    ) -> Result<Enqueued, AppError> {
        let user = uuid_of(user_id)?;
        let m = mode(mode_name).ok_or(MatchmakingError::UnknownMode)?;
        let region = region.unwrap_or(DEFAULT_REGION);
        if !valid_region(region) {
            return Err(MatchmakingError::BadRegion.into());
        }
        let id = uuid_of(&ids::new_string())?;
        let request = NewRequest {
            id,
            user_id: user,
            mode: m.name,
            region,
            created_at: self.clock.now(),
        };
        match self.store.insert(self.db.conn(), &request).await {
            Ok(()) => {}
            Err(e @ DbError::Constraint { .. })
                if e.constraint_kind() == Some(ConstraintKind::Unique) =>
            {
                return Err(MatchmakingError::AlreadyQueued.into());
            }
            Err(e) => return Err(e.into()),
        }
        if let Err(e) = self.form_matches(m, region).await {
            tracing::warn!(error = %e, mode = m.name, region, "inline match forming failed");
        }
        Ok(Enqueued { id })
    }
}
