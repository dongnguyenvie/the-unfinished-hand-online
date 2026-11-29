//! Placement (mmo.md §6.4): the live instances of `(zone_key, realm, tier, owner)`, a claim
//! under the soft cap, or a new instance behind the create lock. Overworld instances are
//! shared (`owner` none); a dungeon or raid instance belongs to one party (§7.1).

use std::time::Duration;

use chrono::TimeDelta;
use rb_game_ticket::directory::{MatchSpecDto, WORLD_SEED, ZoneSpecDto};
use rb_kernel_core::AppError;
use uuid::Uuid;

use super::{InstanceRow, NewInstance, UseCases};
use crate::domain::{
    Candidate, KIND_OVERWORLD, UNSEEN_GONE_S, ZoneClass, ZonesError, owns_zone_state, pick,
};

/// The zone a character is placed in.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Target<'a> {
    pub zone_key: &'a str,
    pub class: ZoneClass,
    /// The party (or the solo character) owning a dungeon or raid instance.
    pub owner: Option<Uuid>,
    pub realm: u16,
    pub tier: u8,
    /// The dungeon key spent at the door (§14.2). Empty: none, and any instance will do (a
    /// party member walking in joins the keyed one).
    pub key_affixes: &'a [String],
}

impl Target<'_> {
    /// The create lock's name: one per owner for dungeons.
    fn lock_key(&self) -> String {
        match self.owner {
            Some(o) => format!("{}@{}", self.zone_key, o.simple()),
            None => self.zone_key.to_owned(),
        }
    }
}

/// Rounds of "every instance full, another request is making a new one".
const TRIES: u32 = 30;
const RETRY_EVERY: Duration = Duration::from_millis(100);

impl UseCases {
    pub(crate) async fn place(
        &self,
        character_id: &str,
        t: &Target<'_>,
        region: &str,
    ) -> Result<InstanceRow, AppError> {
        let lock = t.lock_key();
        for _ in 0..TRIES {
            if let Some(row) = self.claim_live(character_id, t).await? {
                self.write_spec(&row, t).await?;
                return Ok(row);
            }
            if self.directory.create_lock(&lock, t.realm, t.tier).await? {
                let made = self.new_instance(t, region).await;
                if let Err(e) = self
                    .directory
                    .release_create_lock(&lock, t.realm, t.tier)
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
        t: &Target<'_>,
    ) -> Result<Option<InstanceRow>, AppError> {
        let now = self.clock.now();
        let zone_key = t.zone_key;
        let rows = self
            .instances
            .live(self.db.conn(), zone_key, t.realm, t.tier, t.owner)
            .await?;
        let mut keep = Vec::with_capacity(rows.len());
        let mut cands = Vec::with_capacity(rows.len());
        for row in rows {
            // A spent key never opens an instance of another key.
            if !t.key_affixes.is_empty() && row.key_affixes != t.key_affixes {
                continue;
            }
            let (load, soft_cap) = match self.directory.load(row.id).await? {
                Some(d) if !d.accepting => continue,
                Some(d) => (d.players, d.soft_cap),
                None if now - row.created_at > TimeDelta::seconds(UNSEEN_GONE_S) => {
                    self.instances.close(self.db.conn(), row.id).await?;
                    tracing::info!(instance = %row.id, zone = zone_key, "zone instance gone");
                    continue;
                }
                // Not on the node yet.
                None => (0, t.class.soft_cap),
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
    async fn new_instance(&self, t: &Target<'_>, region: &str) -> Result<InstanceRow, AppError> {
        let (zone_key, realm, tier) = (t.zone_key, t.realm, t.tier);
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
            .live(self.db.conn(), zone_key, realm, tier, t.owner)
            .await?;
        // The lowest free channel number.
        let mut channel = 1u16;
        while live.iter().any(|r| r.channel == channel) {
            channel = channel.saturating_add(1);
        }
        if t.class.kind == KIND_OVERWORLD {
            // The room's players read the territory's holder from the cache (§15.7).
            if let Some(held) = self
                .territories
                .territory(self.db.conn(), zone_key, realm)
                .await?
            {
                self.directory.put_territory(&held).await?;
            }
            // One instance owns the zone's state (`owns_zone_state`): its new epoch fences
            // the saves of an older one. The others read it.
            if owns_zone_state(channel, tier) {
                let st = self
                    .instances
                    .bump_zone_state_epoch(self.db.conn(), zone_key, realm)
                    .await?;
                self.directory.put_zone_state(&st).await?;
            } else if let Some(st) = self
                .instances
                .load_zone_state(self.db.conn(), zone_key, realm)
                .await?
            {
                self.directory.put_zone_state(&st).await?;
            }
        }
        let row = InstanceRow {
            id: Uuid::now_v7(),
            channel,
            kind: t.class.kind,
            server_id: server.server_id,
            server_url: server.public_url,
            // Postgres bigint: kept in i64 range.
            seed: rand::random::<u64>() >> 1,
            created_at: self.clock.now(),
            key_affixes: t.key_affixes.to_vec(),
        };
        self.write_spec(&row, t).await?;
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
                    owner: t.owner,
                    key_affixes: &row.key_affixes,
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
    async fn write_spec(&self, row: &InstanceRow, t: &Target<'_>) -> Result<(), AppError> {
        self.directory
            .put_spec(&MatchSpecDto {
                match_id: row.id.hyphenated().to_string(),
                mode: t.class.mode,
                seed: row.seed,
                server_id: row.server_id.clone(),
                roster: Vec::new(),
                bots: 0,
                created_unix_ms: row.created_at.timestamp_millis().max(0) as u64,
                zone: Some(ZoneSpecDto {
                    zone_key: t.zone_key.to_owned(),
                    realm: t.realm,
                    tier: t.tier,
                    channel: row.channel,
                    kind: row.kind,
                    world_seed: WORLD_SEED,
                    // The row's: a member without a key joins a keyed instance.
                    key_affixes: row.key_affixes.clone(),
                }),
            })
            .await
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::sync::{Arc, Mutex};

    use async_trait::async_trait;
    use chrono::{DateTime, Utc};
    use rb_game_ticket::mmo::{
        CharacterSaveDto, TerritoryDto, UID_POOL_SLOTS, WarScoreDto, ZoneStateDto,
    };
    use rb_infra_cache::memory::MemoryCache;
    use rb_infra_pubsub::memory::MemoryPubSub;
    use rb_kernel_core::FixedClock;
    use rb_kernel_db::{Conn, Db, DbError, DbOptions, Tx};
    use rb_kernel_http::Guards;

    use super::*;
    use crate::app::{
        CharacterLeases, DueWar, HouseCup, InstanceStore, Lease, LockedWar, PickedServer, Ports,
        ServerPicker, TerritoryStore, ZoneTicketMinter,
    };
    use crate::domain::class_of;
    use crate::infra::CacheZoneDirectory;

    /// What `live` filters on: zone key, realm, tier and owner.
    type Placed = (String, u16, u8, Option<Uuid>);

    /// `zone_instances` in memory.
    #[derive(Default)]
    struct Table(Mutex<Vec<(Placed, InstanceRow)>>);

    #[async_trait]
    impl InstanceStore for Table {
        async fn live(
            &self,
            _: Conn<'_>,
            zone_key: &str,
            realm: u16,
            tier: u8,
            owner: Option<Uuid>,
        ) -> Result<Vec<InstanceRow>, DbError> {
            let rows = self.0.lock().unwrap();
            Ok(rows
                .iter()
                .filter(|(p, _)| (p.0.as_str(), p.1, p.2, p.3) == (zone_key, realm, tier, owner))
                .map(|(_, row)| row.clone())
                .collect())
        }

        async fn insert(&self, _: Conn<'_>, i: &NewInstance<'_>) -> Result<(), DbError> {
            let row = InstanceRow {
                id: i.id,
                channel: i.channel,
                kind: i.kind,
                server_id: i.server_id.to_owned(),
                server_url: i.server_url.to_owned(),
                seed: i.seed,
                created_at: Utc::now(),
                key_affixes: i.key_affixes.to_vec(),
            };
            let placed = (i.zone_key.to_owned(), i.realm, i.tier, i.owner);
            self.0.lock().unwrap().push((placed, row));
            Ok(())
        }

        async fn close(&self, _: Conn<'_>, id: Uuid) -> Result<(), DbError> {
            self.0.lock().unwrap().retain(|(_, row)| row.id != id);
            Ok(())
        }

        async fn bump_zone_state_epoch(
            &self,
            _: Conn<'_>,
            zone_key: &str,
            realm: u16,
        ) -> Result<ZoneStateDto, DbError> {
            Ok(ZoneStateDto {
                zone_key: zone_key.to_owned(),
                realm,
                epoch: 1,
                ..ZoneStateDto::default()
            })
        }

        async fn load_zone_state(
            &self,
            _: Conn<'_>,
            _: &str,
            _: u16,
        ) -> Result<Option<ZoneStateDto>, DbError> {
            Ok(None)
        }

        async fn save_zone_state(&self, _: Conn<'_>, _: &ZoneStateDto) -> Result<bool, DbError> {
            Ok(true)
        }
    }

    /// Placement needs a server and reads the territory's holder (none here); it never leases or
    /// settles a war.
    struct Outside;

    #[async_trait]
    impl TerritoryStore for Outside {
        async fn record_score(
            &self,
            _: &mut Tx<'_>,
            _: &WarScoreDto,
            _: Uuid,
            _: DateTime<Utc>,
        ) -> Result<bool, DbError> {
            Ok(false)
        }

        async fn due(&self, _: Conn<'_>, _: DateTime<Utc>, _: i64) -> Result<Vec<DueWar>, DbError> {
            Ok(Vec::new())
        }

        async fn lock_due(&self, _: &mut Tx<'_>, _: &DueWar) -> Result<Option<LockedWar>, DbError> {
            Ok(None)
        }

        async fn territory(
            &self,
            _: Conn<'_>,
            _: &str,
            _: u16,
        ) -> Result<Option<TerritoryDto>, DbError> {
            Ok(None)
        }

        async fn put_territory(&self, _: &mut Tx<'_>, _: &TerritoryDto) -> Result<(), DbError> {
            Ok(())
        }

        async fn mark_settled(
            &self,
            _: &mut Tx<'_>,
            _: &DueWar,
            _: Option<u8>,
            _: DateTime<Utc>,
        ) -> Result<(), DbError> {
            Ok(())
        }

        async fn territories(&self, _: Conn<'_>, _: u16) -> Result<Vec<TerritoryDto>, DbError> {
            Ok(Vec::new())
        }
    }

    #[async_trait]
    impl HouseCup for Outside {
        async fn award(
            &self,
            _: &mut Tx<'_>,
            _: u8,
            _: i64,
            _: &str,
            _: DateTime<Utc>,
        ) -> Result<(), AppError> {
            Ok(())
        }
    }

    #[async_trait]
    impl ServerPicker for Outside {
        async fn pick(&self, _: &str) -> Result<Option<PickedServer>, AppError> {
            Ok(Some(PickedServer {
                server_id: "g1".into(),
                public_url: "ws://g1".into(),
            }))
        }

        async fn url_of(&self, _: &str) -> Result<Option<String>, AppError> {
            Ok(Some("ws://g1".into()))
        }
    }

    #[async_trait]
    impl CharacterLeases for Outside {
        async fn supply_uid_spares(&self) -> Result<(), AppError> {
            Ok(())
        }

        async fn supply_room_uids(&self, _: Uuid) -> Result<(), AppError> {
            Ok(())
        }

        async fn lease(
            &self,
            _: &mut Tx<'_>,
            _: Uuid,
            _: Uuid,
            _: Option<&CharacterSaveDto>,
        ) -> Result<Lease, AppError> {
            Err(ZonesError::NotFound.into())
        }
    }

    impl ZoneTicketMinter for Outside {
        fn mint(&self, _: Uuid, _: Uuid, _: Uuid, _: u64, _: &str, _: u64) -> String {
            String::new()
        }
    }

    /// What the ticket side asked for, in order: a room's uid block, or a ticket into it.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Asked {
        Block(Uuid),
        Ticket(Uuid),
    }

    #[derive(Default)]
    struct Tickets(Mutex<Vec<Asked>>);

    #[async_trait]
    impl CharacterLeases for Tickets {
        async fn supply_uid_spares(&self) -> Result<(), AppError> {
            Ok(())
        }

        async fn supply_room_uids(&self, instance: Uuid) -> Result<(), AppError> {
            self.0.lock().unwrap().push(Asked::Block(instance));
            Ok(())
        }

        async fn lease(
            &self,
            _: &mut Tx<'_>,
            _: Uuid,
            _: Uuid,
            _: Option<&CharacterSaveDto>,
        ) -> Result<Lease, AppError> {
            Err(ZonesError::NotFound.into())
        }
    }

    impl ZoneTicketMinter for Tickets {
        fn mint(&self, instance: Uuid, _: Uuid, _: Uuid, _: u64, _: &str, _: u64) -> String {
            self.0.lock().unwrap().push(Asked::Ticket(instance));
            String::new()
        }
    }

    fn cases() -> UseCases {
        cases_with(Arc::new(Outside), Arc::new(Outside))
    }

    fn cases_with(leases: Arc<dyn CharacterLeases>, minter: Arc<dyn ZoneTicketMinter>) -> UseCases {
        // Lazy: the in-memory table never opens a connection.
        let db = Db::connect_lazy(&DbOptions::new("postgres://u:p@127.0.0.1:1/none")).unwrap();
        UseCases::new(
            Ports {
                leases,
                instances: Arc::new(Table::default()),
                territories: Arc::new(Outside),
                cup: Arc::new(Outside),
                directory: Arc::new(CacheZoneDirectory::new(
                    Arc::new(MemoryCache::new(1024)),
                    Arc::new(MemoryPubSub::new(16)),
                )),
                picker: Arc::new(Outside),
                minter,
            },
            db,
            Arc::new(FixedClock::new(Utc::now())),
            Arc::new(Guards::new()),
        )
    }

    fn target<'a>(
        zone_key: &'a str,
        tier: u8,
        owner: Option<Uuid>,
        key_affixes: &'a [String],
    ) -> Target<'a> {
        Target {
            zone_key,
            class: class_of(zone_key).unwrap(),
            owner,
            realm: 1,
            tier,
            key_affixes,
        }
    }

    /// §8.6: every zone ticket is minted after its room got an item uid block, however many new
    /// rooms are ticketed before the first of them is built.
    #[tokio::test]
    async fn a_ticket_is_minted_after_its_room_has_a_uid_block() {
        let log = Arc::new(Tickets::default());
        let c = cases_with(log.clone(), log.clone());
        let mut want = Vec::new();
        // A dungeon per party, more than the spare blocks of the pool.
        for party in 0..=UID_POOL_SLOTS as u128 * 2 {
            let owner = Some(Uuid::from_u128(party + 1));
            let room = c
                .place("c1", &target("dg:0:0:3:1", 1, owner, &[]), "local")
                .await
                .unwrap();
            c.ticket(room.id, Uuid::nil(), Uuid::nil(), 1, &room.server_id)
                .await
                .unwrap();
            want.extend([Asked::Block(room.id), Asked::Ticket(room.id)]);
        }
        assert_eq!(*log.0.lock().unwrap(), want);
    }

    /// §14.1: channels are per world tier. Two tiers of one zone never share an instance, and
    /// each counts its channels from 1.
    #[tokio::test]
    async fn every_world_tier_has_its_own_channels() {
        let c = cases();
        let t1 = target("ow:0:0", 1, None, &[]);
        let t3 = target("ow:0:0", 3, None, &[]);
        let a = c.place("c1", &t1, "local").await.unwrap();
        let b = c.place("c2", &t3, "local").await.unwrap();
        assert_ne!(a.id, b.id);
        assert_eq!((a.channel, b.channel), (1, 1));
        // The same tier joins its own live channel.
        assert_eq!(c.place("c3", &t1, "local").await.unwrap().id, a.id);
        assert_eq!(c.place("c4", &t3, "local").await.unwrap().id, b.id);
        // The node reads the tier from the spec the placement writes.
        for tier in [2_u8, 4] {
            let row = c
                .place("c5", &target("ow:0:0", tier, None, &[]), "local")
                .await
                .unwrap();
            assert!(row.id != a.id && row.id != b.id);
            assert_eq!(row.channel, 1);
        }
    }

    /// §14.2, §7.1: a party's members share its instance only on the same tier, a spent key
    /// opens only an instance of that key, and a member without one walks into it.
    #[tokio::test]
    async fn a_party_shares_a_dungeon_per_tier_and_key() {
        let c = cases();
        let party = Some(Uuid::from_u128(7));
        let key = vec!["scorch".to_owned()];
        let other = vec!["erasure".to_owned()];
        let place = async |who: &str, tier: u8, keys: &[String]| {
            c.place(who, &target("dg:0:0:3:1", tier, party, keys), "local")
                .await
                .unwrap()
        };
        let keyed = place("c1", 3, &key).await;
        assert_eq!(keyed.key_affixes, key);
        assert_eq!(place("c2", 3, &[]).await.id, keyed.id, "walks in");
        assert_eq!(place("c3", 3, &key).await.id, keyed.id);
        assert_ne!(place("c4", 4, &[]).await.id, keyed.id, "another tier");
        let second = place("c5", 3, &other).await;
        assert_ne!(second.id, keyed.id, "another key");
        assert_eq!(second.channel, 2);
    }

    /// M16, P26: a seasonal character and an eternal one never share an instance, not even
    /// the shared overworld or a dungeon of the same owner.
    #[tokio::test]
    async fn seasonal_and_eternal_characters_never_share_an_instance() {
        let c = cases();
        let in_realm = |zone_key: &'static str, owner: Option<Uuid>, realm: u16| Target {
            realm,
            ..target(zone_key, 1, owner, &[])
        };
        let eternal = c
            .place("c1", &in_realm("ow:0:0", None, 0), "local")
            .await
            .unwrap();
        let seasonal = c
            .place("c2", &in_realm("ow:0:0", None, 1), "local")
            .await
            .unwrap();
        assert_ne!(eternal.id, seasonal.id);
        assert_eq!((eternal.channel, seasonal.channel), (1, 1));
        let party = Some(Uuid::from_u128(9));
        let a = c
            .place("c3", &in_realm("dg:0:0:3:1", party, 0), "local")
            .await
            .unwrap();
        let b = c
            .place("c4", &in_realm("dg:0:0:3:1", party, 1), "local")
            .await
            .unwrap();
        assert_ne!(a.id, b.id);
    }
}
