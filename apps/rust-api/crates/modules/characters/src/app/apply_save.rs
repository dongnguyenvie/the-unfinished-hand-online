//! `apply_save` (§4.4, M7, M17): one save, applied only when it carries the character's lease
//! epoch and a newer seq. Called by the worker for job `characters.save` and by the zone entry in
//! the transaction that bumps the epoch (M18, [`UseCases::lease`]).
//!
//! `apply_save_pair` (§16.2, P20): the two saves of a trade commit in one transaction, both or
//! neither. A save that names a `requires_seq` (the character's last trade save) waits until
//! that save is applied, so no save taken after a trade can land before it.

use std::collections::BTreeSet;
use std::sync::atomic::Ordering;

use rb_game_ticket::mmo::{CharacterSaveDto, CharacterSavePairDto, OwnerKind};
use rb_kernel_core::AppError;
use rb_kernel_db::Tx;
use serde_json::json;
use uuid::Uuid;

use super::{OwnedItem, UseCases};
use crate::domain::{validate_pair, validate_save};

/// What happened to a save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveOutcome {
    Applied,
    /// An older epoch or seq, or no live character: dropped. Normal after a transfer or a crash.
    Stale,
    /// Refused whole and the character flagged (§16.3); the reason.
    Rejected(String),
    /// Its `requires_seq` (a trade save) is not applied yet: try again later (P20).
    Waiting,
}

impl UseCases {
    /// The job run: its own transaction.
    pub async fn apply_save(&self, save: &CharacterSaveDto) -> Result<SaveOutcome, AppError> {
        let mut tx = self.db.begin().await?;
        let out = self.apply_in(&mut tx, save).await?;
        tx.commit().await?;
        self.count(save, &out);
        Ok(out)
    }

    pub(crate) fn count(&self, save: &CharacterSaveDto, out: &SaveOutcome) {
        let c = &self.counters;
        match out {
            SaveOutcome::Applied => {
                c.applied.fetch_add(1, Ordering::Relaxed);
                tracing::debug!(character_id = %save.character_id, epoch = save.epoch, seq = save.seq, "character_save_applied");
            }
            SaveOutcome::Stale => {
                c.stale.fetch_add(1, Ordering::Relaxed);
                tracing::info!(character_id = %save.character_id, epoch = save.epoch, seq = save.seq, metric = "characters_save_stale_total", "character_save_stale");
            }
            SaveOutcome::Rejected(reason) => {
                c.rejected.fetch_add(1, Ordering::Relaxed);
                tracing::warn!(character_id = %save.character_id, epoch = save.epoch, seq = save.seq, reason = %reason, metric = "characters_save_rejected_total", "character_save_rejected");
            }
            SaveOutcome::Waiting => {
                c.waiting.fetch_add(1, Ordering::Relaxed);
                tracing::info!(character_id = %save.character_id, epoch = save.epoch, seq = save.seq, requires_seq = save.requires_seq, metric = "characters_save_waiting_total", "character_save_waiting");
            }
        }
    }

    /// The job run of `characters.save-pair`: its own transaction. Both rows are locked in id
    /// order (two pairs of the same two characters never deadlock), then both saves are
    /// checked: a stale epoch on either side drops the pair (the trade belonged to a lease
    /// that is gone, M7); a repeat (both seqs applied) is stale; anything else that does not
    /// apply both sides applies neither.
    pub async fn apply_save_pair(
        &self,
        pair: &CharacterSavePairDto,
    ) -> Result<SaveOutcome, AppError> {
        let mut tx = self.db.begin().await?;
        let out = self.apply_pair_in(&mut tx, pair).await?;
        tx.commit().await?;
        self.count(&pair.a, &out);
        self.count(&pair.b, &out);
        Ok(out)
    }

    async fn apply_pair_in(
        &self,
        tx: &mut Tx<'_>,
        pair: &CharacterSavePairDto,
    ) -> Result<SaveOutcome, AppError> {
        let (Ok(ia), Ok(ib)) = (
            Uuid::parse_str(&pair.a.character_id),
            Uuid::parse_str(&pair.b.character_id),
        ) else {
            return Ok(SaveOutcome::Stale);
        };
        let (first, second) = if ia <= ib { (ia, ib) } else { (ib, ia) };
        let l1 = self.store.lock_lease(tx, first).await?;
        let l2 = self.store.lock_lease(tx, second).await?;
        let (Some(l1), Some(l2)) = (l1, l2) else {
            return Ok(SaveOutcome::Stale);
        };
        let (la, lb) = if ia <= ib { (l1, l2) } else { (l2, l1) };
        if la.lease_epoch != pair.a.epoch || lb.lease_epoch != pair.b.epoch {
            return Ok(SaveOutcome::Stale);
        }
        let (fresh_a, fresh_b) = (pair.a.seq > la.save_seq, pair.b.seq > lb.save_seq);
        if !fresh_a && !fresh_b {
            return Ok(SaveOutcome::Stale);
        }
        if pair.a.requires_seq > la.save_seq || pair.b.requires_seq > lb.save_seq {
            return Ok(SaveOutcome::Waiting);
        }
        let mut why = None;
        if fresh_a != fresh_b {
            // A later save of one side landed first: `requires_seq` forbids that, so this
            // pair was not built by a node.
            why = Some("pair_split".to_owned());
        } else if let Err(e) = validate_pair(pair) {
            why = Some(e.reason().to_owned());
        }
        if why.is_none() {
            let mut sp = tx.nested().await?;
            let a = self.apply_in(&mut sp, &pair.a).await?;
            let b = if a == SaveOutcome::Applied {
                self.apply_in(&mut sp, &pair.b).await?
            } else {
                a.clone()
            };
            if a == SaveOutcome::Applied && b == SaveOutcome::Applied {
                sp.commit().await?;
                return Ok(SaveOutcome::Applied);
            }
            sp.rollback().await?;
            why = Some(match (a, b) {
                (SaveOutcome::Rejected(r), _) | (_, SaveOutcome::Rejected(r)) => r,
                _ => "pair_half".to_owned(),
            });
        }
        let why = why.unwrap_or_default();
        for (id, s) in [(ia, &pair.a), (ib, &pair.b)] {
            self.store
                .flag(
                    tx.conn(),
                    id,
                    s.epoch,
                    s.seq,
                    "trade_rejected",
                    json!({ "trade_id": pair.trade_id, "reason": why }),
                )
                .await?;
        }
        Ok(SaveOutcome::Rejected(why))
    }

    /// The save inside `tx`: a savepoint holds its writes, so a rejection leaves only its flag.
    pub(crate) async fn apply_in(
        &self,
        tx: &mut Tx<'_>,
        save: &CharacterSaveDto,
    ) -> Result<SaveOutcome, AppError> {
        let Ok(id) = Uuid::parse_str(&save.character_id) else {
            return Ok(SaveOutcome::Stale);
        };
        let Some(lease) = self.store.lock_lease(tx, id).await? else {
            return Ok(SaveOutcome::Stale);
        };
        if lease.lease_epoch != save.epoch || save.seq <= lease.save_seq {
            return Ok(SaveOutcome::Stale);
        }
        if save.requires_seq > lease.save_seq {
            // The trade save this one builds on is still in the queue (P20).
            return Ok(SaveOutcome::Waiting);
        }
        if let Err(e) = validate_save(save) {
            self.store
                .flag(
                    tx.conn(),
                    id,
                    save.epoch,
                    save.seq,
                    e.reason(),
                    json!({ "error": e.to_string() }),
                )
                .await?;
            return Ok(SaveOutcome::Rejected(e.reason().to_owned()));
        }

        let mut sp = tx.nested().await?;
        if !self
            .store
            .write_state(&mut sp, id, save.epoch, save.seq, &save.state)
            .await?
        {
            return Ok(SaveOutcome::Stale);
        }
        let owned: Vec<OwnedItem<'_>> = save
            .items
            .iter()
            .map(|item| OwnedItem {
                owner_kind: OwnerKind::Character,
                owner_id: id,
                item,
            })
            .chain(save.stash.iter().map(|item| OwnedItem {
                owner_kind: OwnerKind::Account,
                owner_id: lease.user_id,
                item,
            }))
            .collect();
        let take: Vec<u64> = save
            .ledger
            .iter()
            .filter(|e| e.kind.moves_foreign_item())
            .filter_map(|e| e.item_uid)
            .collect();
        let written: BTreeSet<u64> = self
            .store
            .upsert_items(&mut sp, id, lease.user_id, lease.realm, &owned, &take)
            .await?
            .into_iter()
            .collect();
        let foreign: Vec<u64> = owned
            .iter()
            .map(|o| o.item.uid)
            .filter(|u| !written.contains(u))
            .collect();
        if !foreign.is_empty() {
            // A uid someone else owns, without a trade or PK-loot entry: a dupe attempt or a bug.
            sp.rollback().await?;
            self.store
                .flag(
                    tx.conn(),
                    id,
                    save.epoch,
                    save.seq,
                    "foreign_item",
                    json!({ "uids": foreign }),
                )
                .await?;
            return Ok(SaveOutcome::Rejected("foreign_item".to_owned()));
        }
        let keep: Vec<u64> = owned.iter().map(|o| o.item.uid).collect();
        self.store
            .delete_missing_items(&mut sp, id, lease.user_id, lease.realm, &keep)
            .await?;
        self.store.upsert_quests(&mut sp, id, &save.quests).await?;
        self.store
            .append_ledger(&mut sp, id, save.epoch, save.seq, &save.ledger)
            .await?;
        self.store.insert_pk_kills(&mut sp, &save.pk_kills).await?;
        // Market and mail entries (market_list, market_buy, market_cancel, mail_claim) are in
        // the ledger now; settling them in this savepoint is phase P21 (§13.7).
        sp.commit().await?;
        Ok(SaveOutcome::Applied)
    }
}
