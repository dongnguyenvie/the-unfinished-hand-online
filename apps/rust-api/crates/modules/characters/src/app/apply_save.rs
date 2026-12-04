//! `apply_save` (§4.4, M7, M17): one save, applied only when it carries the character's lease
//! epoch and a newer seq. Called by the worker for job `characters.save` and by the zone entry in
//! the transaction that bumps the epoch (M18, [`UseCases::lease`]).
//!
//! `apply_save_pair` (§16.2, P20): the two saves of a trade commit in one transaction, both or
//! neither. A save that names a `requires_seq` (the character's last trade save, or the last
//! one with market ops, mail claims, PK kills or cup points) waits until that save is applied:
//! applied first, it would make that one stale and lose what only that one carries.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::Ordering;

use rb_game_ticket::mmo::{
    CharacterSaveDto, CharacterSavePairDto, LedgerKind, OwnerKind, loot_ref,
};
use rb_kernel_core::AppError;
use rb_kernel_db::Tx;
use serde_json::json;
use uuid::Uuid;

use super::market::Claims;
use super::{Lease, OwnedItem, TradeAbort, UseCases};
use crate::domain::{
    strip_aborted, strip_claims, trade_entries, validate_market, validate_pair, validate_save,
};

/// What happened to a save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveOutcome {
    Applied,
    /// An older epoch or seq, or no live character: dropped. Normal after a transfer or a crash.
    Stale,
    /// Refused whole and the character flagged (§16.3); the reason.
    Rejected(String),
    /// The save its `requires_seq` names is not applied yet: try again later (P20, M17).
    Waiting,
    /// A trade pair that will never commit (the other lease was replaced, or the pair was
    /// refused): recorded as aborted for each side that still holds its lease, whose later
    /// saves then apply without the trade (P20). The reason.
    Aborted(String),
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
            SaveOutcome::Aborted(reason) => {
                c.stale.fetch_add(1, Ordering::Relaxed);
                tracing::warn!(character_id = %save.character_id, epoch = save.epoch, seq = save.seq, reason = %reason, metric = "characters_trade_aborted_total", "character_trade_aborted");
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
        let (la, lb) = if ia <= ib { (l1, l2) } else { (l2, l1) };
        // A side is current while its lease is the save's and this save is not applied.
        let current = |l: &Option<Lease>, s: &CharacterSaveDto| {
            l.as_ref()
                .is_some_and(|l| l.lease_epoch == s.epoch && s.seq > l.save_seq)
        };
        let (cur_a, cur_b) = (current(&la, &pair.a), current(&lb, &pair.b));
        if !cur_a && !cur_b {
            // A replay, or both leases gone.
            return Ok(SaveOutcome::Stale);
        }
        // Before any abort too: an abort lets the saves that require this trade apply, so it
        // must not come before the save the trade itself requires.
        for (cur, lease, id, s) in [(cur_a, &la, ia, &pair.a), (cur_b, &lb, ib, &pair.b)] {
            if let Some(lease) = lease
                && cur
                && !self.requirement_met(tx, id, s, lease.save_seq).await?
            {
                return Ok(SaveOutcome::Waiting);
            }
        }
        let (Some(la), Some(lb)) = (la, lb) else {
            return self.abort_pair(tx, pair, cur_a, cur_b, "lease_gone").await;
        };
        if la.lease_epoch != pair.a.epoch || lb.lease_epoch != pair.b.epoch {
            // The other side's lease was replaced (an `/enter` elsewhere): that lease loaded
            // the state before the trade, so the trade never happened. The side still here
            // keeps its own pre-trade state and its later saves go on.
            return self
                .abort_pair(tx, pair, cur_a, cur_b, "lease_replaced")
                .await;
        }
        let mut why = None;
        if la.realm != lb.realm {
            // M16: realms never meet, so no node builds this pair (they share no instance).
            why = Some("realm_mismatch".to_owned());
        } else if cur_a != cur_b {
            // A later save of one side landed first: `requires_seq` forbids that, so this
            // pair was not built by a node.
            why = Some("pair_split".to_owned());
        } else if let Err(e) = validate_pair(pair) {
            why = Some(e.reason().to_owned());
        } else {
            // What each side gives must be its own right now (no item another trade or abort
            // left with someone else).
            for (id, giver, partner) in [(ia, &pair.a, &pair.b), (ib, &pair.b, &pair.a)] {
                let (_, out, _, _) = trade_entries(giver, &partner.character_id);
                let out: Vec<u64> = out.into_iter().collect();
                let owned = self.store.owned_of(tx, id, &out).await?;
                // Thrown out by the receiver since and picked up, and that save came first: the
                // trade still happened.
                let gone: Vec<(u64, String)> = out
                    .iter()
                    .filter(|u| giver.saved_unix_ms > 0 && !owned.contains(u))
                    .map(|u| (*u, loot_ref(giver.saved_unix_ms, None)))
                    .collect();
                let later = self.store.taken_later(tx, id, &gone).await?;
                if owned.len() + later.len() != out.len() {
                    why = Some("not_owned".to_owned());
                }
            }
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
        // A refused pair never commits either: release both sides.
        self.abort_pair(tx, pair, cur_a, cur_b, &why).await?;
        Ok(SaveOutcome::Rejected(why))
    }

    /// Records the abort of `pair` for each current side: its later saves stop waiting and
    /// apply without what it got; what it gave (still its rows, the pair never applied) comes
    /// back in a refund mail.
    async fn abort_pair(
        &self,
        tx: &mut Tx<'_>,
        pair: &CharacterSavePairDto,
        cur_a: bool,
        cur_b: bool,
        why: &str,
    ) -> Result<SaveOutcome, AppError> {
        for (cur, me, other) in [(cur_a, &pair.a, &pair.b), (cur_b, &pair.b, &pair.a)] {
            if !cur {
                continue;
            }
            let Ok(id) = Uuid::parse_str(&me.character_id) else {
                continue;
            };
            let Some(lease) = self.store.lock_lease(tx, id).await? else {
                continue;
            };
            let (got, gave, gold_in, gold_out) = trade_entries(me, &other.character_id);
            let abort = TradeAbort {
                character: id,
                epoch: me.epoch,
                trade_seq: me.seq,
                trade_id: pair.trade_id,
                strip: got.into_iter().collect(),
                gold_in: u64::try_from(gold_in).unwrap_or(0),
            };
            let gave: Vec<u64> = gave.into_iter().collect();
            let gave = self.store.owned_of(tx, id, &gave).await?;
            let refund = self
                .store
                .abort_trade(
                    tx,
                    &abort,
                    lease.realm,
                    &gave,
                    u64::try_from(gold_out).unwrap_or(0),
                    why,
                )
                .await?;
            // The refund is a mail like any other: the node of an online side puts it into
            // the mailbox, and taking it at a mailbox gives the items and gold back (P21).
            if let Some(Some(mail)) = refund {
                self.notify_after_commit(tx, vec![(id, mail)]);
            }
        }
        Ok(SaveOutcome::Aborted(why.to_owned()))
    }

    /// The save `save.requires_seq` names no longer has to come first: it is applied (or a
    /// later one is), its trade was aborted, or it was refused for review.
    async fn requirement_met(
        &self,
        tx: &mut Tx<'_>,
        id: Uuid,
        save: &CharacterSaveDto,
        save_seq: u64,
    ) -> Result<bool, AppError> {
        if save.requires_seq <= save_seq {
            return Ok(true);
        }
        let aborts = self.store.trade_aborts(tx, id, save.epoch).await?;
        if aborts.iter().any(|a| a.trade_seq == save.requires_seq) {
            return Ok(true);
        }
        Ok(self
            .store
            .save_refused(tx, id, save.epoch, save.requires_seq)
            .await?)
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
        if !self.requirement_met(tx, id, save, lease.save_seq).await? {
            // The save this one builds on is still in the queue (P20, M17).
            return Ok(SaveOutcome::Waiting);
        }
        let aborts = self.store.trade_aborts(tx, id, save.epoch).await?;
        // Trades of this lease that never committed are taken back out of the save.
        let save: Cow<'_, CharacterSaveDto> = if aborts.is_empty() {
            Cow::Borrowed(save)
        } else {
            let strip: BTreeSet<u64> = aborts
                .iter()
                .flat_map(|a| a.strip.iter().copied())
                .collect();
            let gold_in = aborts.iter().map(|a| a.gold_in).sum();
            Cow::Owned(strip_aborted(save, &strip, gold_in))
        };
        let save = save.as_ref();
        if let Err(e) = validate_save(save).and_then(|()| validate_market(save)) {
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
        // Mail claims first (§13.7, M17): the claimed rows become the character's, so the item
        // upsert below places them; a claim that cannot be settled gives nothing.
        let failed = match self.settle_claims(&mut sp, id, save).await? {
            Claims::Settled(failed) => failed,
            Claims::Mismatch(why) => {
                sp.rollback().await?;
                self.store
                    .flag(
                        tx.conn(),
                        id,
                        save.epoch,
                        save.seq,
                        &why,
                        Self::market_flag(save),
                    )
                    .await?;
                return Ok(SaveOutcome::Rejected(why));
            }
        };
        let stripped;
        let save = if failed.is_empty() {
            save
        } else {
            let ids: Vec<&str> = failed.iter().map(|c| c.mail_id.as_str()).collect();
            self.store
                .flag(
                    sp.conn(),
                    id,
                    save.epoch,
                    save.seq,
                    "mail_claim_failed",
                    json!({ "mails": ids }),
                )
                .await?;
            stripped = strip_claims(save, &failed);
            &stripped
        };
        // What the row held before this save: the hourly review sums the difference (§16.4).
        let Some(old) = self.store.get_by_id(sp.conn(), id).await? else {
            return Ok(SaveOutcome::Stale);
        };
        if !self
            .store
            .write_state(&mut sp, id, save.epoch, Some(save.seq), &save.state)
            .await?
        {
            return Ok(SaveOutcome::Stale);
        }
        // An item thrown out and picked up again and again: the queue may bring the saves out of
        // order, and the newest pick-up owns it (M9), also over a trade before it.
        let mut got: BTreeMap<u64, String> = BTreeMap::new();
        for e in &save.ledger {
            let at = match e.kind {
                LedgerKind::PkLoot => e.reference.clone().unwrap_or_default(),
                LedgerKind::Trade if e.amount > 0 && save.saved_unix_ms > 0 => {
                    loot_ref(save.saved_unix_ms, None)
                }
                _ => continue,
            };
            if let Some(uid) = e.item_uid {
                let last = got.entry(uid).or_default();
                if at > *last {
                    *last = at;
                }
            }
        }
        let got: Vec<(u64, String)> = got.into_iter().collect();
        let late = self.store.taken_later(&mut sp, id, &got).await?;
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
            .filter(|o| !late.contains(&o.item.uid))
            .collect();
        let take: Vec<u64> = save
            .ledger
            .iter()
            .filter(|e| e.kind.moves_foreign_item())
            .filter_map(|e| e.item_uid)
            .filter(|u| !late.contains(u))
            .collect();
        // Picked up and sold or listed before this save: the row may still be the one's that had it.
        let passed_on: Vec<u64> = save
            .ledger
            .iter()
            .filter(|e| e.kind == LedgerKind::PkLoot)
            .filter_map(|e| e.item_uid)
            .filter(|u| take.contains(u) && !owned.iter().any(|o| o.item.uid == *u))
            .collect();
        if !passed_on.is_empty() {
            self.store
                .adopt_items(&mut sp, id, lease.realm, &passed_on)
                .await?;
        }
        let uids: Vec<u64> = owned.iter().map(|o| o.item.uid).collect();
        let known = self.store.count_items(&mut sp, &uids).await?;
        let new_items = (uids.len() as u64).saturating_sub(known);
        let written: BTreeSet<u64> = self
            .store
            .upsert_items(&mut sp, id, lease.user_id, lease.realm, &owned, &take)
            .await?
            .into_iter()
            .collect();
        let mut foreign: Vec<u64> = owned
            .iter()
            .map(|o| o.item.uid)
            .filter(|u| !written.contains(u))
            .collect();
        if !foreign.is_empty() {
            // A save from before this character threw the item out, applied after the save of the
            // one that took it: the item stays there, and the rest of this save stands.
            let gone = self.store.looted_by_others(&mut sp, id, &foreign).await?;
            if !gone.is_empty() {
                tracing::info!(character_id = %save.character_id, epoch = save.epoch, seq = save.seq, uids = ?gone, "save_lists_items_others_picked_up");
                foreign.retain(|u| !gone.contains(u));
            }
        }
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
        // Market operations in order (§13.7): a listed item moves into escrow before the rows
        // the save no longer lists are deleted.
        let mut notices = Vec::new();
        if let Some(why) = self
            .settle_market(&mut sp, id, &lease, save, &mut notices)
            .await?
        {
            sp.rollback().await?;
            self.store
                .flag(
                    tx.conn(),
                    id,
                    save.epoch,
                    save.seq,
                    &why,
                    Self::market_flag(save),
                )
                .await?;
            return Ok(SaveOutcome::Rejected(why));
        }
        self.store
            .delete_missing_items(&mut sp, id, lease.user_id, lease.realm, &uids)
            .await?;
        self.store.upsert_quests(&mut sp, id, &save.quests).await?;
        self.store
            .append_ledger(&mut sp, id, save.epoch, save.seq, &save.ledger)
            .await?;
        self.store.insert_pk_kills(&mut sp, &save.pk_kills).await?;
        // The reputation of the house the session loaded (a session without one sends none).
        if let (Some(rep), Some(house)) = (save.reputation, save.state.faction) {
            self.social
                .set_reputation(&mut sp, id, house, rep, self.clock.now())
                .await?;
        }
        // After the reputation: both add to the character's cup points.
        if save.cup_points > 0 {
            self.social
                .add_cup_points(&mut sp, id, save.cup_points, self.clock.now())
                .await?;
        }
        self.store
            .put_vendettas(&mut sp, id, &save.vendettas)
            .await?;
        self.record_gain(&mut sp, id, lease.user_id, &old.state, save, new_items)
            .await?;
        self.record_ladders(&mut sp, id, lease.realm, &old.state, &save.state)
            .await?;
        self.notify_after_commit(&mut sp, notices);
        sp.commit().await?;
        Ok(SaveOutcome::Applied)
    }
}
