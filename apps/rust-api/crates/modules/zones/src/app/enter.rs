//! `POST /v1/mmo/enter` (mmo.md §4.3): lease the character (applying a pending handoff save,
//! M18), write the record the node loads, place it in an instance and mint a v2 ticket.

use std::time::Duration;

use chrono::{DateTime, TimeDelta, Utc};
use rb_game_ticket::TICKET_EXPIRY_MS;
use rb_kernel_core::AppError;
use uuid::Uuid;

use rb_game_ticket::mmo::CharacterDto;

use super::UseCases;
use super::place::Target;
use crate::domain::{
    DEFAULT_REGION, KICK_WAIT_MS, KIND_EVENT, KIND_OVERWORLD, KIND_RIFT, RIFT_PLACEMENT_TIER,
    START_ZONE, ZonesError, class_of, enter_target, tier_of, valid_region,
};

/// What the member asks for.
#[derive(Debug, Clone, Default)]
pub struct EnterRequest {
    pub character_id: String,
    pub region: Option<String>,
    /// The instance whose node just answered `Reject{Full}`: placement skips it for 10 s.
    pub skip_instance: Option<String>,
}

/// A ticket into a zone instance.
#[derive(Debug, Clone)]
pub struct Entered {
    pub instance_id: Uuid,
    pub server_url: String,
    pub ticket: String,
    pub expires_at: DateTime<Utc>,
    pub zone_key: String,
    pub channel: u16,
    /// The display name; P9 answers the zone key (the client names it from content).
    pub zone_name: String,
    pub epoch: u64,
}

const KICK_POLL: Duration = Duration::from_millis(100);

impl UseCases {
    pub async fn enter(&self, user_id: &str, req: &EnterRequest) -> Result<Entered, AppError> {
        let user = Uuid::parse_str(user_id).map_err(|_| ZonesError::NotFound)?;
        let id = Uuid::parse_str(&req.character_id).map_err(|_| ZonesError::NotFound)?;
        let region = req.region.as_deref().unwrap_or(DEFAULT_REGION);
        if !valid_region(region) {
            return Err(ZonesError::BadRegion.into());
        }
        let cid = id.hyphenated().to_string();
        // Early, so an entry that cannot get uid blocks spends nothing (§8.6).
        self.leases.supply_uid_spares().await?;
        if let Some(skip) = req.skip_instance.as_deref()
            && let Ok(skip) = Uuid::parse_str(skip)
        {
            self.directory.skip(skip, &cid).await?;
        }

        // Step 2: one online character per account (M8). The same character already online
        // is a reconnect or a second tab, not a login (§11.1).
        let was_online = self.replace_other(user_id, &cid).await?;

        // Steps 1, 3, 4: lock, apply the handoff, bump the epoch, in one transaction.
        let handoff = self.directory.handoff(&cid).await?;
        let mut tx = self.db.begin().await?;
        let lease = self
            .leases
            .lease(&mut tx, user, id, handoff.as_ref())
            .await?;
        tx.commit().await?;
        let mut ch = lease.character;
        if lease.handoff_applied {
            tracing::info!(character = %cid, "handoff save applied at enter");
        }
        // Step 5: a dungeon or raid is left at its door (§7.1).
        let (zone_key, entry) = enter_target(&ch.state.zone_key);
        if entry.is_some() {
            ch.state.zone_key.clone_from(&zone_key);
            ch.entry = entry;
        }
        ch.announce_login = self.login_announce && !was_online;
        self.ticket_into(user, &ch, &zone_key, None, &[], region)
            .await
    }

    /// Writes the record the node loads and places the character in `zone_key` (owned by
    /// `owner` for a dungeon or raid, opened with the key of `key_affixes`), then mints the
    /// ticket.
    pub(crate) async fn ticket_into(
        &self,
        user: Uuid,
        ch: &CharacterDto,
        zone_key: &str,
        owner: Option<Uuid>,
        key_affixes: &[String],
        region: &str,
    ) -> Result<Entered, AppError> {
        let id = Uuid::parse_str(&ch.character_id).map_err(|_| ZonesError::NotFound)?;
        let cid = ch.character_id.as_str();
        // After the commit: a record of an epoch the database does not have is never loaded.
        self.directory.put_character(ch).await?;
        let (zone_key, class) = match class_of(zone_key) {
            Some(c) => (zone_key, c),
            None => (START_ZONE, class_of(START_ZONE).ok_or(ZonesError::NoRoom)?),
        };
        // The overworld and event instances are shared; the rest belong to a party or character.
        let owner =
            (!matches!(class.kind, KIND_OVERWORLD | KIND_EVENT)).then(|| owner.unwrap_or(id));
        let target = Target {
            zone_key,
            class,
            owner,
            realm: ch.realm,
            tier: if class.kind == KIND_RIFT {
                RIFT_PLACEMENT_TIER
            } else {
                tier_of(ch.state.world_tier)
            },
            key_affixes,
        };
        let row = self.place(cid, &target, region).await?;
        let (ticket, exp) = self
            .ticket(row.id, user, id, ch.lease_epoch, &row.server_id)
            .await?;
        tracing::info!(character = %cid, instance = %row.id, zone = %zone_key, channel = row.channel,
            epoch = ch.lease_epoch, "zone enter");
        Ok(Entered {
            instance_id: row.id,
            server_url: row.server_url,
            ticket,
            expires_at: exp,
            zone_name: zone_key.to_owned(),
            zone_key: zone_key.to_owned(),
            channel: row.channel,
            epoch: ch.lease_epoch,
        })
    }

    /// A v2 ticket into the room of `instance`, and when it expires. Every zone ticket is made
    /// here: the node it leads to may have to build the room, so the room's item uid block is
    /// there first (§8.6).
    pub(crate) async fn ticket(
        &self,
        instance: Uuid,
        user: Uuid,
        character: Uuid,
        epoch: u64,
        server_id: &str,
    ) -> Result<(String, DateTime<Utc>), AppError> {
        self.leases.supply_room_uids(instance).await?;
        let exp = self.clock.now() + TimeDelta::milliseconds(TICKET_EXPIRY_MS as i64);
        let ticket = self.minter.mint(
            instance,
            user,
            character,
            epoch,
            server_id,
            exp.timestamp_millis().max(0) as u64,
        );
        Ok((ticket, exp))
    }

    /// The account's live character is kicked (`Kick{Replaced}`), the same one too (a reconnect
    /// or a second tab): its node saves it, writes the handoff and only then clears presence
    /// (P14), so the lease below applies that handoff and no save of the old lease is left in
    /// flight (a trade pair of the old lease waits instead of being aborted, P20). Waits up to
    /// [`KICK_WAIT_MS`]; a node that never answers is fenced by the epoch (M7). Answers whether
    /// `cid` itself was the one online.
    pub(crate) async fn replace_other(&self, user_id: &str, cid: &str) -> Result<bool, AppError> {
        let Some(other) = self.directory.online_character(user_id).await? else {
            return Ok(false);
        };
        let same = other == cid;
        self.directory.kick(&other).await?;
        let polls = KICK_WAIT_MS / KICK_POLL.as_millis() as u64;
        for _ in 0..polls {
            tokio::time::sleep(KICK_POLL).await;
            if self.directory.online_character(user_id).await?.as_deref() != Some(&other) {
                return Ok(same);
            }
        }
        tracing::warn!(character = %other, "replaced character still online after the kick wait");
        Ok(same)
    }
}
