//! Zone admission (mmo.md §4.3, node side): load `mmo:char:<id>:<epoch>`, build the record on
//! the side runtime, create the zone room on first join, `ShardCtl::JoinZone`.

use std::sync::atomic::Ordering;
use std::sync::{Arc, PoisonError};
use std::time::Instant;

use rb_game_net::{Admitted, INPUT_RING, ZONE_OUTBOX_DEPTH};
use rb_game_room::RoomKind;
use rb_game_room::zone::{EntryPoint, SocialCtl, ZoneJoin, ZoneStateRecord};
use rb_game_shard::ShardCtl;
use rb_game_ticket::ZoneClaims;
use rb_game_ticket::mmo::{CharacterDto, ZoneEntryDto, ZoneKey};
use rb_sim_netcode::{MatchId, RejectCode, SessionId};

use super::build::{ZoneBuild, build_zone};
use super::convert::record_of;
use crate::admission::{HostAdmission, Seat};
use crate::ports::MatchSpec;
use crate::router::Route;

/// P9 has no `CharacterNotFound` or `Full` on the wire yet (they come with the zone messages
/// of P10, `docs/decisions.md`): a missing record answers `MatchNotFound` (the client asks
/// `/enter` again) and a full room `Busy`.
pub(crate) const CHARACTER_NOT_FOUND: RejectCode = RejectCode::MatchNotFound;
pub(crate) const ZONE_FULL: RejectCode = RejectCode::Busy;

/// Where the avatar appears (§7.2): the entry `/transfer` or `/enter` set for this zone, else
/// the saved position; a record saved in another zone (never placed so after P12) starts at
/// the zone's waystone or the dungeon's entrance.
fn entry_of(here: Option<&str>, dto: &CharacterDto) -> EntryPoint {
    if here == Some(dto.state.zone_key.as_str()) {
        return match dto.entry {
            None | Some(ZoneEntryDto::Saved) => EntryPoint::Saved,
            Some(ZoneEntryDto::Point { x, z }) => EntryPoint::At { x, z },
            Some(ZoneEntryDto::Waystone) => EntryPoint::Waystone,
            Some(ZoneEntryDto::Door { site }) => EntryPoint::Door { site },
            Some(ZoneEntryDto::Start) => EntryPoint::Start,
        };
    }
    match here.and_then(ZoneKey::parse) {
        Some(
            ZoneKey::Dungeon { .. }
            | ZoneKey::Event { .. }
            | ZoneKey::Jail
            | ZoneKey::Arena { .. }
            | ZoneKey::Lair { .. }
            | ZoneKey::Rift { .. },
        ) => EntryPoint::Start,
        _ => EntryPoint::Waystone,
    }
}

impl HostAdmission {
    /// First join of a zone instance on this node: uid block, terrain and room on the side
    /// runtime, adoption by the shard with the fewest rooms that has a zone place left.
    pub(crate) async fn create_zone(&self, spec: MatchSpec) -> Result<Route, RejectCode> {
        let h = self.host.clone();
        let (Some(z), Some(zone)) = (h.providers.zones.clone(), spec.zone.clone()) else {
            tracing::warn!("zone instance on a node without zone providers");
            return Err(RejectCode::Internal);
        };
        let Some(mode) = h
            .modes
            .iter()
            .find(|m| m.id == spec.mode && m.kind == RoomKind::Zone)
        else {
            tracing::warn!(mode = spec.mode, "unknown zone mode");
            return Err(RejectCode::Internal);
        };
        let (shard, ctl) = h.pick_zone_shard().ok_or(RejectCode::Busy)?;
        let uid_block = z.uids.take(spec.match_id).await.map_err(|e| {
            tracing::warn!(error = %e, "no uid block");
            RejectCode::Internal
        })?;
        let zone_key = zone.zone_key.clone();
        let realm = zone.realm;
        // Only channel 1 of tier 1 writes the zone's state back (`rb_mod_zones` bumps the
        // epoch for it): epoch 0 marks a read-only copy, as does a failed load.
        let owns_state = zone.channel == 1 && zone.tier == 1;
        let mut state = if matches!(ZoneKey::parse(&zone_key), Some(ZoneKey::Overworld { .. })) {
            match z.handoff.load_zone_state(realm, &zone_key).await {
                Ok(Some(dto)) => super::quests::zone_state_record(&dto, z.content),
                Ok(None) => ZoneStateRecord::default(),
                Err(e) => {
                    tracing::warn!(error = %e, zone = %zone_key, "zone state load failed");
                    ZoneStateRecord::default()
                }
            }
        } else {
            ZoneStateRecord::default()
        };
        if !owns_state {
            state.epoch = 0;
        }
        let b = ZoneBuild {
            instance: spec.match_id,
            mode,
            seed: spec.seed,
            zone,
            uid_block,
            afk_xp: z.afk_xp,
            state,
            roster: spec.roster.clone(),
        };
        let clock = h.clock;
        let content = z.content;
        let content_hash = z.content_hash;
        let built = h
            .side
            .spawn_blocking(move || build_zone(b, content, content_hash, clock))
            .await
            .map_err(|_| RejectCode::Internal)?;
        let (room, timeline) = built.map_err(|e| {
            tracing::error!(error = %e, "zone room build failed");
            RejectCode::Internal
        })?;
        // In the book before the shard has the room: a room that fails as it is adopted must
        // find its entry to remove, or the node goes on advertising a dead instance.
        h.zones
            .opened(spec.match_id, shard, zone_key, realm, u32::from(mode.slots));
        if let Err(e) = ctl.try_send(ShardCtl::AdoptZone(room)) {
            h.zones.closed(spec.match_id);
            let back = e.into_inner();
            h.side.spawn(async move { drop(back) });
            return Err(RejectCode::Busy);
        }
        Ok(Route {
            shard,
            timeline,
            zone: true,
        })
    }

    pub(crate) async fn admit_zone(
        &self,
        id: MatchId,
        user_id: [u8; 16],
        claims: ZoneClaims,
        started: Instant,
    ) -> Result<Admitted, RejectCode> {
        let h = self.host.clone();
        let Some(z) = h.providers.zones.clone() else {
            return Err(RejectCode::BadTicket);
        };
        let dto = match z
            .characters
            .load(&claims.character_id, claims.lease_epoch)
            .await
        {
            Ok(Some(c)) => Arc::new(c),
            Ok(None) => return Err(CHARACTER_NOT_FOUND),
            Err(e) => {
                tracing::warn!(error = %e, "character load failed");
                return Err(RejectCode::Internal);
            }
        };
        let route = self.route(id).await?;
        if !route.zone {
            return Err(RejectCode::BadTicket);
        }
        let zone_key = h.zones.zone_key(id);
        let base = dto.clone();
        let content = z.content;
        let here = zone_key.clone();
        let now_unix_ms = (h.providers.unix_ms)();
        let record =
            h.side
                .spawn(async move {
                    record_of(&base, content, now_unix_ms, here.as_deref()).map(Box::new)
                })
                .await
                .map_err(|_| RejectCode::Internal)?
                .map_err(|e| {
                    tracing::warn!(error = %e, "bad character record");
                    RejectCode::Internal
                })?;
        if record.character_id != claims.character_id
            || record.user_id != user_id
            || record.epoch != claims.lease_epoch
        {
            return Err(RejectCode::BadTicket);
        }
        let entry = entry_of(zone_key.as_deref(), &dto);
        let key = (claims.character_id, claims.lease_epoch);
        h.zones.loaded(key, dto.clone(), id);
        let (producer, consumer) = rtrb::RingBuffer::new(INPUT_RING);
        let (tx, rx) = tokio::sync::mpsc::channel(ZONE_OUTBOX_DEPTH);
        let session = SessionId(h.next_session.fetch_add(1, Ordering::Relaxed));
        let social = h.social.session(
            &h,
            session,
            &dto,
            claims.character_id,
            claims.lease_epoch,
            id,
            zone_key.as_deref().unwrap_or(""),
        );
        let join = ZoneJoin {
            session,
            character: record,
            epoch: claims.lease_epoch,
            entry,
            input: consumer,
            outbox: Box::new(crate::outbox::TokioOutbox(tx)),
        };
        let ctl = h.shard_ctl(route.shard).ok_or(RejectCode::Internal)?;
        if let Err(e) = ctl.try_send(ShardCtl::JoinZone { instance: id, join }) {
            if let ShardCtl::JoinZone { join, .. } = e.into_inner() {
                h.return_record(join.character);
            }
            h.zones.join_failed(&key);
            h.social.join_failed(session);
            return Err(RejectCode::Busy);
        }
        self.sessions
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(
                session,
                Seat::Zone {
                    instance: id,
                    shard: route.shard,
                },
            );
        h.metrics.sessions.fetch_add(1, Ordering::Relaxed);
        // The territory may have changed hands while this room ran with nobody to hear
        // `mmo:world`: each join reads the current owner (§15.7).
        if let Some(key) = zone_key.as_deref()
            && matches!(ZoneKey::parse(key), Some(ZoneKey::Overworld { .. }))
            && let Some((_, realm)) = h.zones.zone_meta(id)
        {
            match z.handoff.load_territory(realm, key).await {
                Ok(Some(t)) => {
                    let msg = SocialCtl::Territory { owner: t.owner };
                    if ctl
                        .try_send(ShardCtl::Social { instance: id, msg })
                        .is_err()
                    {
                        tracing::warn!(zone = %key, "territory owner not delivered");
                    }
                }
                Ok(None) => {}
                Err(e) => tracing::warn!(error = %e, zone = %key, "territory read failed"),
            }
        }
        tracing::debug!(
            session = session.0,
            admit_us = started.elapsed().as_micros() as u64,
            "zone admitted"
        );
        Ok(Admitted {
            session,
            input: producer,
            outbox: rx,
            timeline: route.timeline,
            social,
        })
    }
}
