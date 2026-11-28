//! Job `characters.economy-daily` (§13.8, P22): `character_ledger` rolled into `economy_daily`.

use chrono::NaiveDate;
use rb_kernel_core::AppError;

use crate::app::UseCases;
use crate::domain::{RealmTotals, totals};

impl UseCases {
    /// Rebuilds the `economy_daily` rows of one UTC day; running it again changes nothing.
    pub async fn roll_up_day(&self, day: NaiveDate) -> Result<Vec<RealmTotals>, AppError> {
        let mut tx = self.db.begin().await?;
        let rows = self.store.roll_up_economy(&mut tx, day).await?;
        tx.commit().await?;
        Ok(totals(&rows))
    }

    /// The job: yesterday (complete: reported as `economy_gold_net`) and today so far.
    pub async fn roll_up_economy(&self) -> Result<(), AppError> {
        let today = self.clock.now().date_naive();
        if let Some(yesterday) = today.pred_opt() {
            for t in self.roll_up_day(yesterday).await? {
                tracing::info!(
                    metric = "economy_gold_net",
                    realm = t.realm,
                    day = %yesterday,
                    value = t.net(),
                    faucet = t.faucet,
                    sink = t.sink,
                    "economy rollup"
                );
            }
        }
        self.roll_up_day(today).await?;
        Ok(())
    }
}
