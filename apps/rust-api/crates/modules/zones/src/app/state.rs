//! Fenced persistent zone state (`zones.save`, mmo.md §5.4, P23).

use rb_game_ticket::mmo::{ZoneKey, ZoneStateDto};
use rb_kernel_core::AppError;

use super::UseCases;

impl UseCases {
    /// Applies a queued [`ZoneStateDto`] when its `(epoch, seq)` is newer than the stored row.
    pub async fn apply_zone_state(&self, state: &ZoneStateDto) -> Result<bool, AppError> {
        if state.seq == 0
            || !matches!(
                ZoneKey::parse(&state.zone_key),
                Some(ZoneKey::Overworld { .. })
            )
        {
            return Ok(false);
        }
        let applied = self
            .instances
            .save_zone_state(self.db.conn(), state)
            .await?;
        Ok(applied)
    }
}
