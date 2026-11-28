//! `apply_save` (§4.4, M7, M17): one save, applied only when it carries the character's lease
//! epoch and a newer seq. Called by the worker for job `characters.save` and by the zone entry in
//! the transaction that bumps the epoch (M18, [`UseCases::lease`]).

use std::collections::BTreeSet;
use std::sync::atomic::Ordering;

use rb_game_ticket::mmo::{CharacterSaveDto, OwnerKind};
use rb_kernel_core::AppError;
use rb_kernel_db::Tx;
use serde_json::json;
use uuid::Uuid;

use super::{OwnedItem, UseCases};
use crate::domain::validate_save;

/// What happened to a save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveOutcome {
    Applied,
    /// An older epoch or seq, or no live character: dropped. Normal after a transfer or a crash.
    Stale,
    /// Refused whole and the character flagged (§16.3); the reason.
    Rejected(String),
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
        }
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
