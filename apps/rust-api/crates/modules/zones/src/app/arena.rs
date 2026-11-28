//! `POST /v1/mmo/arena/enter` (mmo.md §15.8, P28): a player of a formed arena match takes a
//! character into it. The character leaves its zone (that save keeps the spot it comes back
//! to), is leased as at `/enter`, and gets a v2 ticket into the match's room. The room saves
//! nothing, so after the match `/enter` finds the character where it left.

use chrono::TimeDelta;
use rb_game_ticket::TICKET_EXPIRY_MS;
use rb_game_ticket::mmo::ZoneKey;
use rb_kernel_core::AppError;
use uuid::Uuid;

use super::{Entered, UseCases};
use crate::domain::{ARENA_MIN_LEVEL, ZonesError};

/// What the member asks for.
#[derive(Debug, Clone, Default)]
pub struct ArenaEnterRequest {
    pub character_id: String,
    /// The match of the matchmaking request (`match.matchId`).
    pub match_id: String,
}

impl UseCases {
    pub async fn enter_arena(
        &self,
        user_id: &str,
        req: &ArenaEnterRequest,
    ) -> Result<Entered, AppError> {
        let user = Uuid::parse_str(user_id).map_err(|_| ZonesError::NotFound)?;
        let id = Uuid::parse_str(&req.character_id).map_err(|_| ZonesError::NotFound)?;
        let match_id = Uuid::parse_str(&req.match_id).map_err(|_| ZonesError::NoMatch)?;
        let uid = user.hyphenated().to_string();
        let spec = self
            .directory
            .spec(&match_id.hyphenated().to_string())
            .await?
            .filter(|s| s.roster.iter().any(|r| r.user_id == uid))
            .ok_or(ZonesError::NoMatch)?;
        let Some(zone) = spec.zone.clone() else {
            return Err(ZonesError::NoMatch.into());
        };
        if !matches!(ZoneKey::parse(&zone.zone_key), Some(ZoneKey::Arena { .. })) {
            return Err(ZonesError::NoMatch.into());
        }
        let Some(server_url) = self.picker.url_of(&spec.server_id).await? else {
            return Err(ZonesError::NoRoom.into());
        };
        let cid = id.hyphenated().to_string();
        // As in `enter`: the match room may not be built yet.
        self.leases.supply_uid_blocks().await?;
        self.replace_other(user_id, &cid).await?;
        let handoff = self.directory.handoff(&cid).await?;
        let mut tx = self.db.begin().await?;
        let lease = self
            .leases
            .lease(&mut tx, user, id, handoff.as_ref())
            .await?;
        let ch = lease.character;
        if ch.state.level < ARENA_MIN_LEVEL {
            // Dropping `tx` rolls the lease back.
            return Err(ZonesError::LevelGate {
                min_level: ARENA_MIN_LEVEL,
            }
            .into());
        }
        tx.commit().await?;
        self.directory.put_character(&ch).await?;
        // The spec's TTL starts again, so a slow second player still finds the room.
        self.directory.put_spec(&spec).await?;
        let now = self.clock.now();
        let exp = now + TimeDelta::milliseconds(TICKET_EXPIRY_MS as i64);
        let ticket = self.minter.mint(
            match_id,
            user,
            id,
            ch.lease_epoch,
            &spec.server_id,
            exp.timestamp_millis().max(0) as u64,
        );
        tracing::info!(character = %cid, instance = %match_id, epoch = ch.lease_epoch,
            "arena enter");
        Ok(Entered {
            instance_id: match_id,
            server_url,
            ticket,
            expires_at: exp,
            zone_name: zone.zone_key.clone(),
            zone_key: zone.zone_key,
            channel: zone.channel,
            epoch: ch.lease_epoch,
        })
    }
}
