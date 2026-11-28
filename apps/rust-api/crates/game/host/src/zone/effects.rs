//! Zone effects on the side runtime: saves out of the pool (§4.4), presence (§4.5), the
//! instance book and the `game:zone:<id>` delete at close.

use std::any::Any;
use std::sync::Arc;
use std::time::Duration;

use rb_game_room::zone::{
    AvatarRecord, SaveReason, SaveTicket, ZoneEffect, ZoneJoin, ZoneJoinError,
};
use rb_game_shard::Effect;
use rb_game_ticket::mmo::{CharacterSaveDto, CharacterSavePairDto, HAND_TTL_S, ONLINE_TTL_S};
use rb_sim_netcode::{MatchId, Reject, RejectCode, encode_control};

use super::admit::ZONE_FULL;
use super::convert::save_of;
use crate::state::HostState;

/// Retry backoff of the save path, as for match results.
const RETRY_FIRST: Duration = Duration::from_millis(100);
const RETRY_MAX: Duration = Duration::from_secs(5);
/// A full room asks the client to come back after this.
const FULL_RETRY_MS: u32 = 1000;

/// The zone variants of [`Effect`]; anything else comes back.
pub(crate) fn handle(host: &Arc<HostState>, e: Effect) -> Option<Effect> {
    match e {
        Effect::ZoneStarted { shard, instance } => {
            tracing::info!(shard, instance = ?instance.0, "zone room started");
        }
        Effect::Zone {
            instance, effect, ..
        } => zone_effect(host, instance, effect),
        Effect::ZoneSave {
            instance,
            ticket,
            record,
            ..
        } => save(host, instance, ticket, record),
        Effect::DropRecord(rec) => host.return_record(rec),
        Effect::ZoneClosed { shard, room } => {
            let id = room.instance_id();
            tracing::info!(shard, instance = ?id.0, "zone room closed");
            closed(host, id);
            drop(room);
        }
        Effect::ZoneFailed {
            shard,
            instance,
            tick,
            room,
            panic,
        } => {
            tracing::error!(shard, instance = ?instance.0, tick, panic = %panic_text(&*panic), "zone room panicked");
            closed(host, instance);
            drop(room);
        }
        Effect::ZoneJoinFailed { why, join, .. } => join_failed(host, why, join),
        other => return Some(other),
    }
    None
}

fn panic_text(p: &(dyn Any + Send)) -> String {
    p.downcast_ref::<&str>()
        .map(|s| (*s).to_owned())
        .or_else(|| p.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "non-string panic".to_owned())
}

fn zone_effect(host: &Arc<HostState>, instance: MatchId, e: ZoneEffect) {
    let Some(z) = host.providers.zones.clone() else {
        return;
    };
    match e {
        ZoneEffect::Entered {
            character_id,
            epoch,
            ..
        } => {
            if let Some((c, u)) = host.zones.entered(&(character_id, epoch)) {
                // The kick channel is live before presence names this node (P14).
                let ready = host.social.entered(host, character_id, epoch, instance);
                tokio::spawn(async move {
                    ready.await;
                    let ttl = Duration::from_secs(ONLINE_TTL_S);
                    if let Err(e) = z.presence.online(&c, &u, ttl).await {
                        tracing::warn!(error = %e, "presence online failed");
                    }
                });
            }
        }
        ZoneEffect::Left {
            character_id,
            epoch,
        } => {
            host.social.left(character_id, epoch);
            if let Some((c, u)) = host.zones.left_after_handoff(&(character_id, epoch)) {
                tokio::spawn(async move {
                    if let Err(e) = z.presence.offline(&c, &u).await {
                        tracing::warn!(error = %e, "presence offline failed");
                    }
                });
            }
        }
        ZoneEffect::ZoneStateSave { seq, .. } => {
            // `mmo:zone:<key>:state` lands with world events (docs/decisions.md).
            tracing::debug!(instance = ?instance.0, seq, "zone state save dropped");
        }
        // Saves travel as `Effect::ZoneSave`; the close as `Effect::ZoneClosed`.
        ZoneEffect::Save(_) | ZoneEffect::Closed => {}
    }
}

fn save(host: &Arc<HostState>, instance: MatchId, t: SaveTicket, rec: Box<AvatarRecord>) {
    let (Some(z), Some(base)) = (
        host.providers.zones.clone(),
        host.zones.base(&(t.character_id, t.epoch)),
    ) else {
        tracing::warn!(instance = ?instance.0, seq = t.seq, "save of a character not loaded here");
        host.return_record(rec);
        return;
    };
    let zone_key = host.zones.zone_key(instance);
    let partner = t
        .trade
        .and_then(|tr| host.zones.base_in(&tr.partner, instance));
    let dto = save_of(
        &base,
        &rec,
        &t,
        z.content,
        (host.providers.unix_ms)(),
        zone_key.as_deref(),
        partner.as_deref(),
    );
    host.return_record(rec);
    if let Some(tr) = t.trade {
        // A trade commit: both halves go out as one `characters.save-pair` job (§16.2).
        let Some((a, b)) = host.zones.pair_half(tr.id, dto) else {
            return;
        };
        let pair = CharacterSavePairDto {
            trade_id: tr.id,
            a,
            b,
        };
        host.zones.save_started();
        let h = host.clone();
        tokio::spawn(async move {
            retry("save-pair", &pair.a, || z.saves.save_pair(&pair)).await;
            h.zones.save_done();
        });
        return;
    }
    let handoff = matches!(t.reason, SaveReason::Leave | SaveReason::Drain);
    let key = (t.character_id, t.epoch);
    if handoff {
        // Presence stays online until this is written (`ZoneBook::left_after_handoff`).
        host.zones.handoff_started(key);
    }
    host.zones.save_started();
    let h = host.clone();
    tokio::spawn(async move {
        if handoff {
            // The next `/enter` applies this even before the job runs (§4.3, M18).
            let ttl = Duration::from_secs(HAND_TTL_S);
            retry("handoff", &dto, || z.handoff.put(&dto, ttl)).await;
            if let Some((c, u)) = h.zones.handoff_done(&key)
                && let Err(e) = z.presence.offline(&c, &u).await
            {
                tracing::warn!(error = %e, "presence offline failed");
            }
        }
        retry("save", &dto, || z.saves.save(&dto)).await;
        h.zones.save_done();
    });
}

/// At-least-once while the process runs; the epoch and seq fence drops a stale repeat.
async fn retry<F, Fut>(what: &str, dto: &CharacterSaveDto, mut f: F)
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<(), crate::ports::PortError>>,
{
    let mut wait = RETRY_FIRST;
    loop {
        match f().await {
            Ok(()) => return,
            Err(e) => {
                tracing::warn!(error = %e, what, character = %dto.character_id, seq = dto.seq, "zone save not queued, retrying");
                tokio::time::sleep(wait).await;
                wait = (wait * 2).min(RETRY_MAX);
            }
        }
    }
}

fn closed(host: &Arc<HostState>, id: MatchId) {
    host.router.closed(id);
    let gone = host.zones.closed(id);
    host.social.closed(id);
    let directory = host.providers.directory.clone();
    let zones = host.providers.zones.clone();
    tokio::spawn(async move {
        if let Err(e) = directory.zone_instance(&id, None, Duration::ZERO).await {
            tracing::warn!(error = %e, "zone instance delete failed");
        }
        let Some(z) = zones else { return };
        for (c, u) in gone {
            if let Err(e) = z.presence.offline(&c, &u).await {
                tracing::warn!(error = %e, "presence offline failed");
            }
        }
    });
}

fn join_failed(host: &Arc<HostState>, why: ZoneJoinError, join: ZoneJoin) {
    let (code, retry_after_ms) = match why {
        ZoneJoinError::Full => (ZONE_FULL, FULL_RETRY_MS),
        ZoneJoinError::Duplicate => (RejectCode::BadTicket, 0),
        ZoneJoinError::Closed => (RejectCode::MatchEnded, 0),
    };
    host.metrics.reject(code);
    host.zones
        .join_failed(&(join.character.character_id, join.epoch));
    host.social.join_failed(join.session);
    let ZoneJoin {
        character,
        mut outbox,
        ..
    } = join;
    let mut buf = [0u8; 16];
    if let Ok(n) = encode_control(
        &Reject {
            code,
            retry_after_ms,
        },
        &mut buf,
    ) {
        let _ = outbox.try_send(bytes::Bytes::copy_from_slice(&buf[..n]));
    }
    host.return_record(character);
}
