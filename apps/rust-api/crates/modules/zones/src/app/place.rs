//! Placement (mmo.md §6.4): the live instances of `(zone_key, realm, tier)`, a claim under the
//! soft cap, or a new instance behind the create lock.

use std::time::Duration;

use chrono::TimeDelta;
use rb_game_ticket::directory::{MatchSpecDto, WORLD_SEED, ZoneSpecDto};
use rb_kernel_core::AppError;
use uuid::Uuid;

use super::{InstanceRow, NewInstance, UseCases};
use crate::domain::{
    Candidate, DEFAULT_SOFT_CAP, KIND_OVERWORLD, UNSEEN_GONE_S, ZONE_MODE, ZonesError, pick,
};

/// Rounds of "every instance full, another request is making a new one".
const TRIES: u32 = 30;
const RETRY_EVERY: Duration = Duration::from_millis(100);

impl UseCases {
    pub(crate) async fn place(
        &self,
        character_id: &str,
        zone_key: &str,
        realm: u16,
        tier: u8,
        region: &str,
    ) -> Result<InstanceRow, AppError> {
        for _ in 0..TRIES {
            if let Some(row) = self.claim_live(character_id, zone_key, realm, tier).await? {
                self.write_spec(&row, zone_key, realm, tier).await?;
                return Ok(row);
            }
            if self.directory.create_lock(zone_key, realm, tier).await? {
                let made = self.new_instance(zone_key, realm, tier, region).await;
                if let Err(e) = self
                    .directory
                    .release_create_lock(zone_key, realm, tier)
                    .await
                {
                    tracing::warn!(error = %e, "zone create lock not released");
                }
                return made;
            }
            tokio::time::sleep(RETRY_EVERY).await;
        }
        Err(ZonesError::NoRoom.into())
    }

    /// The best live instance with room, claimed (point 2 and 3).
    async fn claim_live(
        &self,
        character_id: &str,
        zone_key: &str,
        realm: u16,
        tier: u8,
    ) -> Result<Option<InstanceRow>, AppError> {
        let now = self.clock.now();
        let rows = self
            .instances
            .live(self.db.conn(), zone_key, realm, tier)
            .await?;
        let mut keep = Vec::with_capacity(rows.len());
        let mut cands = Vec::with_capacity(rows.len());
        for row in rows {
            let (load, soft_cap) = match self.directory.load(row.id).await? {
                Some(d) if !d.accepting => continue,
                Some(d) => (d.players, d.soft_cap),
                None if now - row.created_at > TimeDelta::seconds(UNSEEN_GONE_S) => {
                    self.instances.close(self.db.conn(), row.id).await?;
                    tracing::info!(instance = %row.id, zone = zone_key, "zone instance gone");
                    continue;
                }
                // Not on the node yet.
                None => (0, DEFAULT_SOFT_CAP),
            };
            if self.directory.skipped(row.id, character_id).await? {
                continue;
            }
            // Party and guild counts per instance need member presence per instance (P13/P14):
            // until then placement fills the fullest channel.
            cands.push(Candidate {
                channel: row.channel,
                load,
                soft_cap,
                party: 0,
                guild: 0,
            });
            keep.push(row);
        }
        let mut order = Vec::with_capacity(cands.len());
        pick(&cands, &mut order);
        for i in order {
            let c = cands[i];
            let pending = self.directory.claim(keep[i].id).await?;
            if c.load.saturating_add(pending) <= c.soft_cap {
                return Ok(Some(keep.swap_remove(i)));
            }
        }
        Ok(None)
    }

    /// A new instance on the least loaded server of the region (point 4).
    async fn new_instance(
        &self,
        zone_key: &str,
        realm: u16,
        tier: u8,
        region: &str,
    ) -> Result<InstanceRow, AppError> {
        let Some(server) = self.picker.pick(region).await? else {
            tracing::warn!(
                zone = zone_key,
                region,
                "no game server for a zone instance"
            );
            return Err(ZonesError::NoRoom.into());
        };
        let live = self
            .instances
            .live(self.db.conn(), zone_key, realm, tier)
            .await?;
        // The lowest free channel number.
        let mut channel = 1u16;
        while live.iter().any(|r| r.channel == channel) {
            channel = channel.saturating_add(1);
        }
        let row = InstanceRow {
            id: Uuid::now_v7(),
            channel,
            kind: KIND_OVERWORLD,
            server_id: server.server_id,
            server_url: server.public_url,
            // Postgres bigint: kept in i64 range.
            seed: rand::random::<u64>() >> 1,
            created_at: self.clock.now(),
        };
        self.write_spec(&row, zone_key, realm, tier).await?;
        self.instances
            .insert(
                self.db.conn(),
                &NewInstance {
                    id: row.id,
                    zone_key,
                    realm,
                    tier,
                    channel,
                    kind: row.kind,
                    server_id: &row.server_id,
                    server_url: &row.server_url,
                    seed: row.seed,
                },
            )
            .await?;
        // A fresh instance: the first claim is ours.
        self.directory.claim(row.id).await?;
        tracing::info!(instance = %row.id, zone = zone_key, realm, tier, channel,
            server = %row.server_id, "zone instance made");
        Ok(row)
    }

    /// `game:match:<instance>`, written on every placement: the TTL stays ahead of the room, so
    /// a node that closed the empty room builds it again from the spec when the ticket comes.
    async fn write_spec(
        &self,
        row: &InstanceRow,
        zone_key: &str,
        realm: u16,
        tier: u8,
    ) -> Result<(), AppError> {
        self.directory
            .put_spec(&MatchSpecDto {
                match_id: row.id.hyphenated().to_string(),
                mode: ZONE_MODE,
                seed: row.seed,
                server_id: row.server_id.clone(),
                roster: Vec::new(),
                bots: 0,
                created_unix_ms: row.created_at.timestamp_millis().max(0) as u64,
                zone: Some(ZoneSpecDto {
                    zone_key: zone_key.to_owned(),
                    realm,
                    tier,
                    channel: row.channel,
                    kind: row.kind,
                    world_seed: WORLD_SEED,
                }),
            })
            .await
    }
}
