//! House wars (mmo.md §15.7, P28). Every channel of a territory reports its own totals
//! (`zones.war-score`); a scheduled job sums them once the war is over, gives the territory to
//! the winner (`zone_state` key `territory`), awards the house cup and tells the game nodes on
//! `mmo:world`.

use chrono::{DateTime, TimeDelta};
use rb_game_ticket::mmo::{TerritoryDto, WarScoreDto, ZoneKey};
use rb_kernel_core::AppError;
use uuid::Uuid;

use super::UseCases;
use crate::domain::{SCORE_MAX, SETTLE_GRACE_S, cup_winner, winner};

/// Wars settled by one run of the job.
const SETTLE_BATCH: i64 = 64;

impl UseCases {
    /// Records one room's totals. False when the report is not newer than the room's last, the
    /// war is settled already, or it is no war score.
    pub async fn apply_war_score(&self, s: &WarScoreDto) -> Result<bool, AppError> {
        let overworld = matches!(ZoneKey::parse(&s.zone_key), Some(ZoneKey::Overworld { .. }));
        let (Ok(instance), Some(ends)) = (
            Uuid::parse_str(&s.instance),
            i64::try_from(s.ends_unix_ms)
                .ok()
                .and_then(DateTime::from_timestamp_millis),
        ) else {
            return Ok(false);
        };
        if !overworld || s.seq == 0 || s.war == 0 || s.score.iter().any(|v| *v > SCORE_MAX) {
            return Ok(false);
        }
        let mut tx = self.db.begin().await?;
        let applied = self
            .territories
            .record_score(&mut tx, s, instance, ends)
            .await?;
        tx.commit().await?;
        Ok(applied)
    }

    /// Settles every war that ended [`SETTLE_GRACE_S`] ago: the count settled. Each war is its
    /// own transaction, and one already settled (or being settled) is passed over.
    pub async fn settle_wars(&self) -> Result<u32, AppError> {
        let before = self.clock.now() - TimeDelta::seconds(SETTLE_GRACE_S);
        let due = self
            .territories
            .due(self.db.conn(), before, SETTLE_BATCH)
            .await?;
        let mut settled = 0;
        for war in due {
            let now = self.clock.now();
            let mut tx = self.db.begin().await?;
            let Some(row) = self.territories.lock_due(&mut tx, &war).await? else {
                continue;
            };
            let holder = self
                .territories
                .territory(tx.conn(), &war.zone_key, war.realm)
                .await?
                .and_then(|t| t.owner);
            let owner = winner(row.score, holder);
            let territory = TerritoryDto {
                zone_key: war.zone_key.clone(),
                realm: war.realm,
                owner,
                war: war.war,
                score: row.score,
            };
            self.territories.put_territory(&mut tx, &territory).await?;
            if let Some(house) = cup_winner(row.score, owner) {
                let source = format!("war:{}:{}:{}", war.zone_key, war.realm, war.war);
                self.cup
                    .award(&mut tx, house, i64::from(row.cup_points), &source, now)
                    .await?;
            }
            self.territories
                .mark_settled(&mut tx, &war, owner, now)
                .await?;
            tx.commit().await?;
            settled += 1;
            tracing::info!(zone = %war.zone_key, realm = war.realm, war = war.war,
                owner = ?owner, score = ?row.score, "territory war settled");
            // After the commit: the row is the truth; the cache and the notice carry it.
            self.announce(&territory).await;
        }
        Ok(settled)
    }

    /// Puts the owner in the cache and tells the nodes. A failure is logged: the next placement
    /// writes the cache again.
    async fn announce(&self, t: &TerritoryDto) {
        if let Err(e) = self.directory.put_territory(t).await {
            tracing::warn!(error = %e, zone = %t.zone_key, "territory not cached");
        }
        if let Err(e) = self.directory.publish_territory(t).await {
            tracing::warn!(error = %e, zone = %t.zone_key, "territory not announced");
        }
    }

    /// Every territory of `realm` a war has decided.
    pub async fn territories(&self, realm: u16) -> Result<Vec<TerritoryDto>, AppError> {
        Ok(self.territories.territories(self.db.conn(), realm).await?)
    }
}
