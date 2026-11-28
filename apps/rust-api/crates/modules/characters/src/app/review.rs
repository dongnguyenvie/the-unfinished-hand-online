//! Anti-cheat of the character service (§16.4, P31): the flags a zone node sends, the hourly
//! sums `apply_save` adds, job `characters.hourly-review` (thresholds and kill trading) and
//! the admin's list of flagged characters.

use std::collections::BTreeSet;

use chrono::{DateTime, Duration, Utc};
use rb_game_ticket::mmo::{CharacterFlagDto, CharacterSaveDto, CharacterStateDto, LedgerKind};
use rb_kernel_core::AppError;
use rb_kernel_db::Tx;
use serde_json::json;
use uuid::Uuid;

use super::staff::{ENTITY_CHARACTER, Staff};
use super::{FlagRow, FlaggedRow, StaffAction, UseCases, uuid_of};
use crate::domain::{
    CharactersError, HourGain, KILL_TRADE_RUN, TRADE_AUDIT_GOLD, alternating_run, over_limits,
};

/// Hours one transaction of the review checks.
const REVIEW_BATCH: i64 = 500;
/// A finished hour is checked this long after its end, so late saves are in it.
const REVIEW_LAG_MIN: i64 = 5;
const HOURS_KEPT_DAYS: i64 = 30;
/// The window of the kill-trading check.
const KILL_TRADE_HOURS: i64 = 24;
/// Flags of one character an admin reads.
const FLAGS_SHOWN: i64 = 200;

/// What one run of the review did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReviewRun {
    pub hours: u64,
    pub flags: u64,
}

fn hour_of(at: DateTime<Utc>) -> DateTime<Utc> {
    let s = at.timestamp();
    DateTime::from_timestamp(s - s.rem_euclid(3600), 0).unwrap_or(at)
}

/// Xp within one level is a difference; across a level up only the new level's xp is known,
/// so the sum is a lower bound (the levels are counted beside it).
fn xp_gain(old_level: u16, old_xp: u64, level: u16, xp: u64) -> u64 {
    match level.cmp(&old_level) {
        std::cmp::Ordering::Equal => xp.saturating_sub(old_xp),
        std::cmp::Ordering::Greater => xp,
        std::cmp::Ordering::Less => 0,
    }
}

/// What `save` added to `old`. `new_items` counts its item uids that had no row yet.
fn gain_of(old: &CharacterStateDto, save: &CharacterSaveDto, new_items: u64) -> HourGain {
    let new = &save.state;
    // Gold that only changed hands is not gained: mail claims and trades.
    let gold_of = |kind: LedgerKind| -> u64 {
        save.ledger
            .iter()
            .filter(|e| e.kind == kind && e.item_uid.is_none())
            .filter_map(|e| u64::try_from(e.amount).ok())
            .fold(0, u64::saturating_add)
    };
    let trade_gold = gold_of(LedgerKind::Trade);
    let moved = trade_gold.saturating_add(gold_of(LedgerKind::MailClaim));
    HourGain {
        xp: xp_gain(old.level, old.xp, new.level, new.xp).saturating_add(xp_gain(
            old.mastery_level,
            old.mastery_xp,
            new.mastery_level,
            new.mastery_xp,
        )),
        levels: u64::from(new.level.saturating_sub(old.level)),
        gold: new.gold.saturating_sub(old.gold).saturating_sub(moved),
        items: new_items,
        kills: new.tally.kills.saturating_sub(old.tally.kills),
        pvp_kills: new.tally.pvp_kills.saturating_sub(old.tally.pvp_kills),
        trade_gold,
    }
}

impl UseCases {
    /// Inside the save's transaction, after its checks: adds what the save gained to the
    /// character's hour, and audits legendary drops and large trades.
    pub(crate) async fn record_gain(
        &self,
        tx: &mut Tx<'_>,
        id: Uuid,
        user_id: Uuid,
        old: &CharacterStateDto,
        save: &CharacterSaveDto,
        new_items: u64,
    ) -> Result<(), AppError> {
        let gain = gain_of(old, save, new_items);
        if !gain.is_zero() {
            let at = i64::try_from(save.saved_unix_ms)
                .ok()
                .and_then(DateTime::from_timestamp_millis)
                .unwrap_or_else(|| self.clock.now());
            self.store
                .add_hourly(tx, id, hour_of(at), save.state.level, &gain)
                .await?;
        }
        let Some(audit) = &self.audit else {
            return Ok(());
        };
        // A system row: no actor.
        let row = |action: &str, after: serde_json::Value| StaffAction {
            action: action.to_owned(),
            entity_type: ENTITY_CHARACTER.to_owned(),
            entity_id: Some(id.hyphenated().to_string()),
            target_user_id: Some(user_id.hyphenated().to_string()),
            after: Some(after),
            ..StaffAction::default()
        };
        let legendaries = save
            .state
            .tally
            .legendaries
            .saturating_sub(old.tally.legendaries);
        if legendaries > 0 {
            let after = json!({ "count": legendaries, "epoch": save.epoch, "seq": save.seq });
            audit.record(tx, row("character.legendary", after)).await?;
        }
        if gain.trade_gold >= TRADE_AUDIT_GOLD {
            let partners: BTreeSet<&str> = save
                .ledger
                .iter()
                .filter(|e| e.kind == LedgerKind::Trade)
                .filter_map(|e| e.reference.as_deref())
                .collect();
            let after = json!({
                "gold": gain.trade_gold, "partners": partners,
                "epoch": save.epoch, "seq": save.seq,
            });
            audit.record(tx, row("character.trade_high", after)).await?;
        }
        Ok(())
    }

    /// Job `characters.flag`: a zone room saw a client break the rate limits.
    pub async fn flag_from_node(&self, flag: &CharacterFlagDto) -> Result<(), AppError> {
        let Ok(id) = Uuid::parse_str(&flag.character_id) else {
            return Ok(());
        };
        let detail = json!({
            "window_s": flag.window_s, "counts": flag.counts, "at_unix_ms": flag.at_unix_ms,
        });
        self.store
            .flag(self.db.conn(), id, flag.epoch, 0, &flag.reason, detail)
            .await?;
        tracing::warn!(character_id = %flag.character_id, reason = %flag.reason, metric = "characters_flagged_total", "character_flagged");
        Ok(())
    }

    /// Job `characters.hourly-review`: checks the finished hours against the thresholds of
    /// their level band and the last day's PK kills for kill trading.
    pub async fn hourly_review(&self) -> Result<ReviewRun, AppError> {
        let now = self.clock.now();
        let before = hour_of(now - Duration::minutes(REVIEW_LAG_MIN));
        let mut run = ReviewRun::default();
        loop {
            // A batch's marks and flags commit together.
            let mut tx = self.db.begin().await?;
            let hours = self
                .store
                .check_hours(&mut tx, before, REVIEW_BATCH)
                .await?;
            for h in &hours {
                for (reason, value, limit) in over_limits(h.level, &h.gain) {
                    let detail = json!({
                        "hour": h.hour.to_rfc3339(), "value": value, "limit": limit,
                        "level": h.level,
                    });
                    self.store
                        .flag(tx.conn(), h.character, 0, 0, reason, detail)
                        .await?;
                    run.flags += 1;
                }
            }
            tx.commit().await?;
            run.hours += hours.len() as u64;
            if (hours.len() as i64) < REVIEW_BATCH {
                break;
            }
        }
        let mut tx = self.db.begin().await?;
        run.flags += self.flag_kill_trading(&mut tx, now).await?;
        self.store
            .prune_hours(&mut tx, now - Duration::days(HOURS_KEPT_DAYS))
            .await?;
        tx.commit().await?;
        Ok(run)
    }

    /// Two characters that took turns killing each other [`KILL_TRADE_RUN`] times in a day:
    /// both are flagged, once a day per pair.
    async fn flag_kill_trading(
        &self,
        tx: &mut Tx<'_>,
        now: DateTime<Utc>,
    ) -> Result<u64, AppError> {
        let since = now - Duration::hours(KILL_TRADE_HOURS);
        let kills = self.store.busy_pairs(tx, since, KILL_TRADE_RUN).await?;
        let pair = |k: &super::KillRow| (k.killer.min(k.victim), k.killer.max(k.victim));
        let mut flags = 0;
        for of_pair in kills.chunk_by(|x, y| pair(x) == pair(y)) {
            let killers: Vec<Uuid> = of_pair.iter().map(|k| k.killer).collect();
            let turns = alternating_run(&killers);
            let Some(first) = of_pair.first() else {
                continue;
            };
            let (a, b) = pair(first);
            if turns < KILL_TRADE_RUN || a == b {
                continue;
            }
            for (me, other) in [(a, b), (b, a)] {
                if self
                    .store
                    .flagged_with_since(tx, me, "kill_trading", other, since)
                    .await?
                {
                    continue;
                }
                let detail = json!({
                    "other": other.hyphenated().to_string(), "kills": killers.len(),
                    "alternating": turns,
                });
                self.store
                    .flag(tx.conn(), me, 0, 0, "kill_trading", detail)
                    .await?;
                flags += 1;
            }
        }
        Ok(flags)
    }

    /// Characters with unreviewed flags, the latest first.
    pub async fn flagged_characters(
        &self,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<FlaggedRow>, AppError> {
        Ok(self.store.flagged(self.db.conn(), limit, offset).await?)
    }

    /// The newest flags of one character, reviewed ones too.
    pub async fn character_flags(&self, id: &str) -> Result<Vec<FlagRow>, AppError> {
        let id = uuid_of(id)?;
        Ok(self.store.flags_of(self.db.conn(), id, FLAGS_SHOWN).await?)
    }

    /// Marks the character's open flags up to id `up_to` reviewed (a flag raised after the
    /// admin read the list stays open); the count.
    pub async fn review_flags(&self, staff: &Staff, id: &str, up_to: i64) -> Result<u64, AppError> {
        let id = uuid_of(id)?;
        let mut tx = self.db.begin().await?;
        let n = self
            .store
            .review_flags(&mut tx, id, up_to, self.clock.now())
            .await?;
        if n == 0 {
            return Err(CharactersError::NotFound.into());
        }
        let mut audit = staff.action(
            "character.flags_reviewed",
            ENTITY_CHARACTER,
            &id.hyphenated().to_string(),
        );
        audit.after = Some(json!({ "up_to": up_to, "reviewed": n }));
        self.audit_required(&mut tx, audit).await?;
        tx.commit().await?;
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xp_across_a_level_up_is_the_new_levels() {
        assert_eq!(xp_gain(3, 100, 3, 150), 50);
        assert_eq!(xp_gain(3, 100, 4, 20), 20);
        assert_eq!(xp_gain(3, 100, 3, 90), 0);
    }
}
