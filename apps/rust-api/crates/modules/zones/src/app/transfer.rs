//! `POST /v1/mmo/transfer` (mmo.md §7.2 steps 5–6): the client of an avatar that left zone A
//! through a gate, a dungeon door, a waystone or a drain trades the one-time token for a ticket
//! into the target zone.
//!
//! Items and gold are never lost or doubled: zone A's node wrote the handoff save
//! (`mmo:hand`, epoch `e`) before the token, the lease below applies it in the transaction that
//! bumps the epoch to `e + 1` (M18), and the queued copy of that save is then stale (M7). Every
//! refusal before the commit rolls the transaction back, so the character stays at epoch `e`
//! with that handoff waiting for the `/enter` the client falls back to.

use rb_kernel_core::AppError;
use uuid::Uuid;

use super::{Entered, UseCases};
use crate::domain::{DEFAULT_REGION, ZonesError, key_affixes_of, valid_region, valid_token};

/// What the member sends.
#[derive(Debug, Clone, Default)]
pub struct TransferRequest {
    /// The token of the netcode `ZoneTransfer` message.
    pub token: String,
    pub region: Option<String>,
}

impl UseCases {
    pub async fn transfer(
        &self,
        user_id: &str,
        req: &TransferRequest,
    ) -> Result<Entered, AppError> {
        let user = Uuid::parse_str(user_id).map_err(|_| ZonesError::NotFound)?;
        let region = req.region.as_deref().unwrap_or(DEFAULT_REGION);
        if !valid_region(region) {
            return Err(ZonesError::BadRegion.into());
        }
        if !valid_token(&req.token) {
            return Err(ZonesError::TransferGone.into());
        }
        // As in `enter`, and before the token is spent.
        self.leases.supply_uid_spares().await?;
        // Read once: a second request with the token (a replay, a double click) finds nothing.
        let Some(t) = self.directory.take_transfer(&req.token).await? else {
            return Err(ZonesError::TransferGone.into());
        };
        if Uuid::parse_str(&t.user_id).ok() != Some(user) {
            tracing::warn!(character = %t.character_id, "transfer token of another account");
            return Err(ZonesError::TransferGone.into());
        }
        let id = Uuid::parse_str(&t.character_id).map_err(|_| ZonesError::NotFound)?;
        let cid = id.hyphenated().to_string();
        if let Some(skip) = t.skip_instance.as_deref()
            && let Ok(skip) = Uuid::parse_str(skip)
        {
            self.directory.skip(skip, &cid).await?;
        }

        // Zone A cleared presence before it wrote the token; another tab may have come online.
        self.replace_other(user_id, &cid).await?;

        // The handoff the token was written with, or a newer entry already took the lease.
        let handoff = self.directory.handoff(&cid).await?;
        if !handoff
            .as_ref()
            .is_some_and(|h| h.epoch == t.epoch && h.seq >= t.seq)
        {
            tracing::info!(character = %cid, epoch = t.epoch, "transfer without its handoff");
            return Err(ZonesError::TransferStale.into());
        }
        let mut tx = self.db.begin().await?;
        let lease = match self.leases.lease(&mut tx, user, id, handoff.as_ref()).await {
            Ok(l) => l,
            Err(e) => {
                // An earlier save still queued (P20, M17) or a database error: the client may retry
                // with the same token.
                drop(tx);
                if let Err(re) = self.directory.restore_transfer(&req.token, &t).await {
                    tracing::warn!(character = %cid, error = %re, "transfer not restored");
                }
                return Err(e);
            }
        };
        let mut ch = lease.character;
        if ch.lease_epoch != t.epoch.saturating_add(1) {
            // Someone leased between the handoff and now: dropping `tx` rolls the bump back.
            tracing::info!(character = %cid, epoch = ch.lease_epoch, want = t.epoch + 1,
                "transfer lease is stale");
            return Err(ZonesError::TransferStale.into());
        }
        if ch.state.level < t.min_level {
            // The zone checks the level before it writes the token, so this is a saved level
            // behind the live one.
            tracing::warn!(character = %cid, level = ch.state.level, need = t.min_level,
                from = %t.from_zone, to = %t.zone_key, applied = lease.handoff_applied,
                "transfer refused on level");
            return Err(ZonesError::LevelGate {
                min_level: t.min_level,
            }
            .into());
        }
        tx.commit().await?;
        tracing::info!(character = %cid, from = %t.from_zone, to = %t.zone_key,
            applied = lease.handoff_applied, "zone transfer leased");

        ch.state.zone_key.clone_from(&t.zone_key);
        ch.entry = Some(t.entry);
        let owner = t.party.as_deref().and_then(|p| Uuid::parse_str(p).ok());
        let keys = key_affixes_of(&t.zone_key, &t.key_affixes);
        self.ticket_into(user, &ch, &t.zone_key, owner, keys, region)
            .await
    }
}
