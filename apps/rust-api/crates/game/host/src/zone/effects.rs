//! Zone effects on the side runtime: saves out of the pool (§4.4), presence (§4.5), the
//! instance book and the `game:zone:<id>` delete at close.

use std::any::Any;
use std::sync::Arc;
use std::time::Duration;

use rb_game_room::zone::{
    AvatarRecord, EntryPoint, FLAG_WINDOW_S, FlagKind, Reject as ActionReject, RejectCounts,
    SaveReason, SaveTicket, TransferCtl, TransferTicket, TransferTo, ZoneEffect, ZoneJoin,
    ZoneJoinError, ZoneRoom,
};
use rb_game_shard::{Effect, ShardCtl};
use rb_game_ticket::mmo::{
    ArenaPlayerDto, ArenaResultDto, CharacterDto, CharacterFlagDto, CharacterSaveDto,
    CharacterSavePairDto, HAND_TTL_S, ONLINE_TTL_S, RiftMemberDto, RiftResultDto,
    TRANSFER_TOKEN_BYTES, TRANSFER_TTL_S, TransferDto, WarScoreDto, ZONE_STATE_TTL_S, ZoneEntryDto,
    ZoneKey,
};
use rb_sim_content::ContentDb;
use rb_sim_content::endgame::KEY_AFFIX_ROWS;
use rb_sim_netcode::{MatchId, Reject, RejectCode, encode_control};
use rb_sim_world::zone::ZoneTarget;
use rb_sim_world::zone::systems::zones::min_level;

use super::admit::ZONE_FULL;
use super::convert::{id_string, save_of};
use crate::state::HostState;

/// Retry backoff of the save path (100 ms → 5 s).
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
        Effect::ZoneClosed { shard, mut room } => {
            let id = room.instance_id();
            tracing::info!(shard, instance = ?id.0, "zone room closed");
            // Before `closed`, which forgets the characters the saves are built from.
            finish(host, id, &mut room);
            closed(host, id);
            drop(room);
        }
        Effect::ZoneFailed {
            shard,
            instance,
            tick,
            mut room,
            panic,
        } => {
            let room_id = uuid::Uuid::from_bytes(instance.0);
            tracing::error!(shard, room = %room_id, tick, panic = %panic_text(&*panic), "zone room panicked");
            // Its world may be half changed: only what completed steps queued is written.
            let mut record = Box::new(AvatarRecord::blank());
            let (saved, dropped) = room.drain_committed(&mut record, |effect, record| {
                owed(host, instance, effect, record);
            });
            tracing::warn!(room = %room_id, tick, saved, dropped, "panicked room flushed: its characters keep their last save");
            closed(host, instance);
            drop(room);
        }
        Effect::ZoneJoinFailed { why, join, .. } => join_failed(host, why, join),
        other => return Some(other),
    }
    None
}

/// What a healthy room its shard handed back still owes: saves queued but not sent (a shard
/// that stopped with no pooled record) and the avatars it could not all take out. They are
/// written here, where allocating is fine.
fn finish(host: &Arc<HostState>, instance: MatchId, room: &mut ZoneRoom) {
    let mut record = Box::new(AvatarRecord::blank());
    let clean = room.drain_final(&mut record, |effect, record| {
        owed(host, instance, effect, record);
    });
    if !clean {
        let (room_id, tick) = (uuid::Uuid::from_bytes(instance.0), room.failed_tick());
        tracing::error!(room = %room_id, tick, "zone room panicked in its last drain");
    }
}

/// One effect of a room that is no longer on a shard.
fn owed(
    host: &Arc<HostState>,
    instance: MatchId,
    effect: ZoneEffect,
    record: Option<&AvatarRecord>,
) {
    match (effect, record) {
        (ZoneEffect::Save(ticket), Some(record)) => {
            save(host, instance, ticket, Box::new(*record));
        }
        // Presence would only have to be taken back by `closed`.
        (ZoneEffect::Entered { .. }, _) => {}
        (other, _) => zone_effect(host, instance, other),
    }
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
        ZoneEffect::ZoneStateSave { state, seq } => {
            // A read-only copy (see `admit`).
            if state.epoch == 0 {
                return;
            }
            let Some((zone_key, realm)) = host.zones.zone_meta(instance) else {
                return;
            };
            if !matches!(ZoneKey::parse(&zone_key), Some(ZoneKey::Overworld { .. })) {
                return;
            }
            let dto = super::quests::zone_state_dto(&zone_key, realm, &state, seq, z.content);
            host.zones.save_started();
            let h = host.clone();
            tokio::spawn(async move {
                let ttl = Duration::from_secs(ZONE_STATE_TTL_S);
                if let Err(e) = z.handoff.put_zone_state(&dto, ttl).await {
                    tracing::warn!(error = %e, zone = %dto.zone_key, "zone state cache write failed");
                }
                let mut wait = RETRY_FIRST;
                for _ in 0..TRANSFER_TRIES {
                    match z.saves.save_zone_state(&dto).await {
                        Ok(()) => break,
                        Err(e) => {
                            tracing::warn!(error = %e, zone = %dto.zone_key, seq = dto.seq, "zone state save not queued");
                            tokio::time::sleep(wait).await;
                            wait = (wait * 2).min(RETRY_MAX);
                        }
                    }
                }
                h.zones.save_done();
            });
        }
        ZoneEffect::WarScore { war, seq } => {
            let Some((zone_key, realm)) = host.zones.zone_meta(instance) else {
                return;
            };
            let Some(event) = z.content.events.get(usize::from(war.event)) else {
                return;
            };
            let dto = WarScoreDto {
                zone_key,
                realm,
                event: event.key.clone(),
                war: war.key,
                ends_unix_ms: war.ends_ms,
                instance: uuid::Uuid::from_bytes(instance.0).hyphenated().to_string(),
                seq,
                score: war.score,
                cup_points: event.war.map_or(0, |w| w.cup_points),
            };
            host.zones.save_started();
            let h = host.clone();
            tokio::spawn(async move {
                let mut wait = RETRY_FIRST;
                for _ in 0..TRANSFER_TRIES {
                    match z.saves.save_war_score(&dto).await {
                        Ok(()) => break,
                        Err(e) => {
                            tracing::warn!(error = %e, zone = %dto.zone_key, war = dto.war, "war score not queued");
                            tokio::time::sleep(wait).await;
                            wait = (wait * 2).min(RETRY_MAX);
                        }
                    }
                }
                h.zones.save_done();
            });
        }
        ZoneEffect::ArenaResult(r) => {
            let dto = ArenaResultDto {
                match_id: uuid::Uuid::from_bytes(instance.0).hyphenated().to_string(),
                bracket: r.team_size,
                winner: r.winner,
                players: r.players[..usize::from(r.len).min(r.players.len())]
                    .iter()
                    .map(|(c, team)| ArenaPlayerDto {
                        character_id: uuid::Uuid::from_bytes(*c).hyphenated().to_string(),
                        team: *team,
                    })
                    .collect(),
            };
            host.zones.save_started();
            let h = host.clone();
            tokio::spawn(async move {
                let mut wait = RETRY_FIRST;
                loop {
                    match z.saves.save_arena_result(&dto).await {
                        Ok(()) => break,
                        Err(e) => {
                            tracing::warn!(error = %e, match_id = %dto.match_id, "arena result not queued");
                            tokio::time::sleep(wait).await;
                            wait = (wait * 2).min(RETRY_MAX);
                        }
                    }
                }
                h.zones.save_done();
            });
        }
        ZoneEffect::RiftResult(r) => {
            let Some((_, realm)) = host.zones.zone_meta(instance) else {
                tracing::warn!(instance = ?instance.0, "rift result of an unknown instance");
                return;
            };
            let id = |c: &[u8; 16]| uuid::Uuid::from_bytes(*c).hyphenated().to_string();
            let dto = RiftResultDto {
                instance: uuid::Uuid::from_bytes(instance.0).hyphenated().to_string(),
                realm,
                level: r.level,
                week: r.week,
                time_ms: r.time_ms,
                success: r.success,
                members: r
                    .members()
                    .iter()
                    .filter_map(|(c, class)| {
                        Some(RiftMemberDto {
                            character_id: id(c),
                            class: z.content.classes.get(class.index())?.key.clone(),
                        })
                    })
                    .collect(),
                present: r
                    .members()
                    .iter()
                    .enumerate()
                    .filter(|(k, _)| r.present & (1 << k) != 0)
                    .map(|(_, (c, _))| id(c))
                    .collect(),
            };
            host.zones.save_started();
            let h = host.clone();
            tokio::spawn(async move {
                let mut wait = RETRY_FIRST;
                loop {
                    match z.saves.save_rift_result(&dto).await {
                        Ok(()) => break,
                        Err(e) => {
                            tracing::warn!(error = %e, instance = %dto.instance, "rift result not queued");
                            tokio::time::sleep(wait).await;
                            wait = (wait * 2).min(RETRY_MAX);
                        }
                    }
                }
                h.zones.save_done();
            });
        }
        ZoneEffect::Flag {
            character_id,
            epoch,
            kind,
            counts,
        } => flag(host, &character_id, epoch, kind, counts),
        ZoneEffect::Seen {
            character_id,
            epoch,
            x,
            z,
            level,
        } => host.zones.seen(&(character_id, epoch), x, z, level),
        ZoneEffect::News(notice) => host.social.on_news(host, &z.content, notice),
        // Saves travel as `Effect::ZoneSave`; the close as `Effect::ZoneClosed`.
        ZoneEffect::Save(_) | ZoneEffect::Closed => {}
    }
}

/// One `characters.flag` job (§16.3). A few tries: a lost flag costs nothing a later window
/// does not raise again.
fn flag(
    host: &Arc<HostState>,
    character_id: &[u8; 16],
    epoch: u64,
    kind: FlagKind,
    counts: RejectCounts,
) {
    let Some(z) = host.providers.zones.clone() else {
        return;
    };
    let dto = CharacterFlagDto {
        character_id: id_string(character_id),
        epoch,
        reason: kind.name().to_owned(),
        window_s: FLAG_WINDOW_S,
        counts: ActionReject::ALL
            .iter()
            .zip(counts)
            .filter(|(_, n)| *n > 0)
            .map(|(r, n)| (r.name().to_owned(), n))
            .collect(),
        at_unix_ms: (host.providers.unix_ms)(),
    };
    tracing::warn!(character = %dto.character_id, epoch, reason = %dto.reason, "character flagged");
    host.zones.save_started();
    let h = host.clone();
    tokio::spawn(async move {
        let mut wait = RETRY_FIRST;
        for _ in 0..TRANSFER_TRIES {
            match z.saves.flag(&dto).await {
                Ok(()) => break,
                Err(e) => {
                    tracing::warn!(error = %e, character = %dto.character_id, "character flag not queued");
                    tokio::time::sleep(wait).await;
                    wait = (wait * 2).min(RETRY_MAX);
                }
            }
        }
        h.zones.save_done();
    });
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
    let handoff = matches!(
        t.reason,
        SaveReason::Leave | SaveReason::Drain | SaveReason::Handoff
    );
    let key = (t.character_id, t.epoch);
    // A zone transfer (§7.2): the token names the target; `None` for a save that is no
    // transfer, `Some(None)` for one this node cannot name (the room kicks, `/enter` follows).
    let transfer = t.transfer.map(|tr| {
        let party = host.social.party_of(&t.character_id);
        transfer_of(
            &base,
            &dto,
            instance,
            zone_key.as_deref(),
            tr,
            party,
            z.content,
        )
    });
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
        if let Some(transfer) = transfer {
            // The handoff is written: only now may the client hear of the transfer.
            let msg = put_transfer(&z, key, transfer).await;
            answer_room(&h, instance, msg).await;
        }
        retry("save", &dto, || z.saves.save(&dto)).await;
        h.zones.save_done();
    });
}

/// Tries of the `mmo:transfer` write before the transfer fails over to `/enter`.
const TRANSFER_TRIES: u32 = 3;
/// Tries of handing the answer to a full shard queue.
const ANSWER_TRIES: u32 = 20;

/// The token record of a transfer (§7.2), `None` when the target cannot be named here.
fn transfer_of(
    base: &CharacterDto,
    save: &CharacterSaveDto,
    instance: MatchId,
    here: Option<&str>,
    tr: TransferTicket,
    party: Option<String>,
    db: &ContentDb,
) -> Option<TransferDto> {
    let here_key = here?;
    let here = ZoneKey::parse(here_key)?;
    let (zx, zz) = here.overworld();
    let entry = match tr.entry {
        EntryPoint::Saved => ZoneEntryDto::Saved,
        EntryPoint::At { x, z } => ZoneEntryDto::Point { x, z },
        EntryPoint::Waystone => ZoneEntryDto::Waystone,
        EntryPoint::Door { site } => ZoneEntryDto::Door { site },
        EntryPoint::Start => ZoneEntryDto::Start,
    };
    let from_instance = uuid::Uuid::from_bytes(instance.0).hyphenated().to_string();
    let mut key_affixes = Vec::new();
    let (target, entry, min, skip, party) = match tr.to {
        TransferTo::Channel => (
            here,
            ZoneEntryDto::Saved,
            1,
            Some(from_instance.clone()),
            party,
        ),
        TransferTo::Zone(ZoneTarget::Overworld { zx, zz }) => {
            let (zx, zz) = (i32::from(zx), i32::from(zz));
            (
                ZoneKey::Overworld { zx, zz },
                entry,
                min_level(db, zx, zz),
                None,
                party,
            )
        }
        TransferTo::Zone(ZoneTarget::Dungeon {
            site,
            theme,
            raid,
            affixes,
        }) => {
            let ZoneKey::Overworld { .. } = here else {
                return None;
            };
            let key = ZoneKey::Dungeon {
                zx,
                zz,
                site,
                theme,
                raid,
            };
            key_affixes = (db.key_affixes.rows().iter().enumerate())
                .filter(|(i, _)| *i < KEY_AFFIX_ROWS && affixes & (1 << i) != 0)
                .map(|(_, a)| a.key.clone())
                .collect();
            (key, entry, min_level(db, zx, zz), None, party)
        }
        // The town statue (§14.1): the same zone, where the avatar stood. The handoff save
        // carries the new tier, which placement reads.
        TransferTo::Zone(ZoneTarget::Tier { .. }) => (here, entry, 1, None, party),
        TransferTo::Zone(ZoneTarget::Lair { boss, nonce }) => {
            let ZoneKey::Overworld { .. } = here else {
                return None;
            };
            let need = db.bosses.get(usize::from(boss))?.level;
            let key = ZoneKey::Lair {
                zx,
                zz,
                boss,
                nonce,
            };
            (key, ZoneEntryDto::Start, need, None, party)
        }
        // A rift opened at the obelisk (P25, §14.3): the party's own instance.
        TransferTo::Zone(ZoneTarget::Rift { level, nonce, week }) => {
            let ZoneKey::Overworld { .. } = here else {
                return None;
            };
            let key = ZoneKey::Rift {
                zx,
                zz,
                level,
                nonce,
                week,
            };
            (key, ZoneEntryDto::Start, min_level(db, zx, zz), None, party)
        }
        TransferTo::Zone(ZoneTarget::Event {
            event,
            bucket,
            theme,
            max_players,
        }) => {
            let ZoneKey::Overworld { .. } = here else {
                return None;
            };
            let need = db
                .events
                .get(usize::from(event))
                .and_then(|ev| db.quests.get(ev.quest.index()))
                .map_or(1, |q| q.level.max(1));
            let key = ZoneKey::Event {
                zx,
                zz,
                event,
                bucket,
                theme,
                max_players,
            };
            // Event instances fill shared channels across solo and party entrants (`party: None`).
            (key, ZoneEntryDto::Start, need, None, None)
        }
        TransferTo::Zone(ZoneTarget::Exit) => {
            let entry = match here {
                ZoneKey::Dungeon { site, .. } => ZoneEntryDto::Door { site },
                // An event instance, a boss lair, a rift, an arena, and the jail's way out (P27:
                // Hearthmere's waystone).
                ZoneKey::Event { .. }
                | ZoneKey::Lair { .. }
                | ZoneKey::Rift { .. }
                | ZoneKey::Jail
                | ZoneKey::Arena { .. } => ZoneEntryDto::Waystone,
                ZoneKey::Overworld { .. } => return None,
            };
            (ZoneKey::Overworld { zx, zz }, entry, 1, None, party)
        }
        // A guard's kill at five points or more (mmo.md §15.6), from any zone.
        TransferTo::Zone(ZoneTarget::Jail) => (ZoneKey::Jail, ZoneEntryDto::Start, 1, None, party),
    };
    Some(TransferDto {
        character_id: base.character_id.clone(),
        user_id: base.user_id.clone(),
        epoch: save.epoch,
        seq: save.seq,
        from_instance,
        from_zone: here_key.to_owned(),
        zone_key: target.to_string(),
        kind: target.kind(),
        entry,
        min_level: u16::from(min),
        party,
        skip_instance: skip,
        key_affixes,
    })
}

/// Writes `mmo:transfer:<token>`; the room's answer.
async fn put_transfer(
    z: &crate::ports::ZoneProviders,
    (character_id, epoch): ([u8; 16], u64),
    transfer: Option<TransferDto>,
) -> TransferCtl {
    let failed = TransferCtl::Failed {
        character_id,
        epoch,
    };
    let Some(t) = transfer else {
        tracing::warn!(epoch, "zone transfer to a target this node cannot name");
        return failed;
    };
    let mut zone = [0u8; 32];
    let key = t.zone_key.as_bytes();
    if key.len() > zone.len() {
        return failed;
    }
    zone[..key.len()].copy_from_slice(key);
    let token = new_token();
    let Ok(text) = std::str::from_utf8(&token) else {
        return failed;
    };
    let ttl = Duration::from_secs(TRANSFER_TTL_S);
    let mut wait = RETRY_FIRST;
    for _ in 0..TRANSFER_TRIES {
        match z.handoff.put_transfer(text, &t, ttl).await {
            Ok(()) => {
                tracing::info!(character = %t.character_id, epoch, zone = %t.zone_key, "zone transfer token written");
                return TransferCtl::Ready {
                    character_id,
                    epoch,
                    token,
                    zone,
                    zone_len: key.len() as u8,
                    kind: t.kind,
                };
            }
            Err(e) => {
                tracing::warn!(error = %e, character = %t.character_id, "zone transfer token not written");
                tokio::time::sleep(wait).await;
                wait = (wait * 2).min(RETRY_MAX);
            }
        }
    }
    failed
}

/// A single-use token: 32 lowercase hex chars of 16 random bytes.
fn new_token() -> [u8; TRANSFER_TOKEN_BYTES] {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let raw: [u8; TRANSFER_TOKEN_BYTES / 2] = rand::random();
    let mut out = [0u8; TRANSFER_TOKEN_BYTES];
    for (i, b) in raw.iter().enumerate() {
        out[2 * i] = HEX[usize::from(b >> 4)];
        out[2 * i + 1] = HEX[usize::from(b & 15)];
    }
    out
}

/// Hands the answer to the room's shard. A room that never hears kicks the session after
/// `TRANSFER_WAIT_S` (the client enters again, which applies the handoff).
async fn answer_room(h: &Arc<HostState>, instance: MatchId, msg: TransferCtl) {
    let Some(ctl) = h.zones.shard_of(instance).and_then(|s| h.shard_ctl(s)) else {
        return;
    };
    let mut cmd = ShardCtl::Transfer { instance, msg };
    for _ in 0..ANSWER_TRIES {
        match ctl.try_send(cmd) {
            Ok(()) => return,
            Err(crossbeam_channel::TrySendError::Full(back)) => {
                cmd = back;
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
            Err(crossbeam_channel::TrySendError::Disconnected(_)) => return,
        }
    }
    tracing::warn!(instance = ?instance.0, "zone transfer answer not delivered");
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
        ZoneJoinError::Closed | ZoneJoinError::NotInMatch => (RejectCode::MatchEnded, 0),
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
