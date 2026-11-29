//! House wars on Postgres (mmo.md §15.7, P28): the channels' scores are summed, the territory
//! changes hands and the new holder is persisted, cached and announced once
//! (`TEST_DATABASE_URL`, a database migrated by `rb_bin_cli migrate up`; skipped when unset).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::{DateTime, TimeDelta, Utc};
use rb_game_ticket::mmo::{TerritoryDto, WORLD_CHANNEL, WarScoreDto, territory_key};
use rb_infra_cache::Cache;
use rb_infra_cache::memory::MemoryCache;
use rb_infra_pubsub::PubSub;
use rb_infra_pubsub::memory::MemoryPubSub;
use rb_kernel_core::{AppError, FixedClock};
use rb_kernel_db::{Db, Tx};
use rb_kernel_http::Guards;
use rb_mod_zones::app::{CharacterLeases, CharacterSaveDto, HouseCup, Lease, Ports, UseCases};
use rb_mod_zones::infra;
use uuid::Uuid;

struct NoLeases;

#[async_trait]
impl CharacterLeases for NoLeases {
    async fn supply_uid_spares(&self) -> Result<(), AppError> {
        Ok(())
    }

    async fn supply_room_uids(&self, _: Uuid) -> Result<(), AppError> {
        Ok(())
    }

    async fn lease(
        &self,
        _tx: &mut Tx<'_>,
        _user: Uuid,
        _id: Uuid,
        _handoff: Option<&CharacterSaveDto>,
    ) -> Result<Lease, AppError> {
        Err(AppError::not_found("no characters here"))
    }
}

/// What the house cup was given.
#[derive(Default)]
struct Cup(Mutex<Vec<(u8, i64, String)>>);

#[async_trait]
impl HouseCup for Cup {
    async fn award(
        &self,
        _tx: &mut Tx<'_>,
        house: u8,
        points: i64,
        source: &str,
        _now: DateTime<Utc>,
    ) -> Result<(), AppError> {
        self.0
            .lock()
            .unwrap()
            .push((house, points, source.to_owned()));
        Ok(())
    }
}

struct Rig {
    db: Db,
    cache: Arc<dyn Cache>,
    pubsub: Arc<dyn PubSub>,
    cup: Arc<Cup>,
    now: DateTime<Utc>,
    /// A zone no other run uses: the rows stay in the database.
    zone: String,
}

impl Rig {
    async fn new() -> Option<Self> {
        let db = rb_kernel_testkit::migrated_db().await?;
        let id = Uuid::new_v4();
        let b = id.as_bytes();
        let zx = i32::from_le_bytes([b[0], b[1], b[2], 0]);
        Some(Self {
            db,
            cache: Arc::new(MemoryCache::new(1_000)),
            pubsub: Arc::new(MemoryPubSub::new(64)),
            cup: Arc::new(Cup::default()),
            now: Utc::now(),
            zone: format!("ow:{zx}:{}", b[3]),
        })
    }

    /// The use cases as a fresh process builds them, at `now`.
    fn cases(&self, now: DateTime<Utc>) -> UseCases {
        UseCases::new(
            Ports {
                leases: Arc::new(NoLeases),
                instances: Arc::new(infra::PgInstances),
                territories: Arc::new(infra::PgTerritories),
                cup: self.cup.clone(),
                directory: Arc::new(infra::CacheZoneDirectory::new(
                    self.cache.clone(),
                    self.pubsub.clone(),
                )),
                picker: Arc::new(infra::CacheServerPicker::new(
                    self.cache.clone(),
                    Vec::new(),
                    1,
                )),
                minter: Arc::new(infra::Ed25519ZoneMinter::from_seed(1, &[7; 32])),
            },
            self.db.clone(),
            Arc::new(FixedClock::new(now)),
            Arc::new(Guards::new()),
        )
    }

    fn score(
        &self,
        war: u32,
        ends: DateTime<Utc>,
        channel: u128,
        seq: u32,
        score: [u32; 3],
    ) -> WarScoreDto {
        WarScoreDto {
            zone_key: self.zone.clone(),
            realm: 0,
            event: "the_hanging".into(),
            war,
            ends_unix_ms: ends.timestamp_millis() as u64,
            instance: Uuid::from_u128(channel).hyphenated().to_string(),
            seq,
            score,
            cup_points: 500,
        }
    }

    /// The territory as the database holds it.
    async fn held(&self) -> Option<TerritoryDto> {
        self.cases(self.now)
            .territories(0)
            .await
            .unwrap()
            .into_iter()
            .find(|t| t.zone_key == self.zone)
    }

    fn awards(&self) -> Vec<(u8, i64, String)> {
        self.cup
            .0
            .lock()
            .unwrap()
            .iter()
            .filter(|a| a.2.contains(&self.zone))
            .cloned()
            .collect()
    }
}

#[tokio::test]
async fn channel_scores_are_summed_and_the_territory_changes_hands_once() {
    let Some(rig) = Rig::new().await else { return };
    let mut world = rig.pubsub.subscribe(WORLD_CHANNEL).await.unwrap();
    let cases = rig.cases(rig.now);
    let ends = rig.now - TimeDelta::seconds(200);
    let war = 29_000_000;
    let (a, b) = (0xA, 0xB);

    // Channel A reports twice, channel B once; a repeated and an older report change nothing.
    assert!(
        cases
            .apply_war_score(&rig.score(war, ends, a, 1, [100, 60, 0]))
            .await
            .unwrap()
    );
    assert!(
        cases
            .apply_war_score(&rig.score(war, ends, a, 2, [120, 70, 0]))
            .await
            .unwrap()
    );
    assert!(
        !cases
            .apply_war_score(&rig.score(war, ends, a, 2, [999, 0, 0]))
            .await
            .unwrap()
    );
    assert!(
        !cases
            .apply_war_score(&rig.score(war, ends, a, 1, [100, 60, 0]))
            .await
            .unwrap()
    );
    assert!(
        cases
            .apply_war_score(&rig.score(war, ends, b, 1, [0, 80, 10]))
            .await
            .unwrap()
    );
    assert_eq!(rig.held().await, None, "unheld before the war is settled");

    // Sepia led channel A, Graphite leads the sum.
    assert!(cases.settle_wars().await.unwrap() >= 1);
    let held = rig.held().await.expect("persisted");
    assert_eq!(held.owner, Some(1));
    assert_eq!(held.score, [120, 150, 10]);
    assert_eq!(held.war, war);
    assert_eq!(
        rig.awards(),
        [(1, 500, format!("war:{}:0:{war}", rig.zone))]
    );
    // The nodes hear of it: the cache a join reads, and `mmo:world`.
    let cached = rig
        .cache
        .get(&territory_key(0, &rig.zone))
        .await
        .unwrap()
        .expect("cached");
    assert_eq!(
        serde_json::from_slice::<TerritoryDto>(&cached).unwrap(),
        held
    );
    let notice = loop {
        let m = world.recv().await.unwrap();
        let t: TerritoryDto = serde_json::from_slice(&m.payload).unwrap();
        if t.zone_key == rig.zone {
            break t;
        }
    };
    assert_eq!(notice, held);

    // Settled once: another run of the job and a late report change nothing.
    cases.settle_wars().await.unwrap();
    assert!(
        !cases
            .apply_war_score(&rig.score(war, ends, b, 9, [900, 0, 0]))
            .await
            .unwrap()
    );
    assert_eq!(rig.held().await, Some(held.clone()));
    assert_eq!(rig.awards().len(), 1);

    // A war still inside its grace is not settled yet.
    let next = war + 10_080;
    let just = rig.now - TimeDelta::seconds(10);
    assert!(
        cases
            .apply_war_score(&rig.score(next, just, a, 1, [0, 10, 40]))
            .await
            .unwrap()
    );
    cases.settle_wars().await.unwrap();
    assert_eq!(rig.held().await, Some(held));

    // A minute and a half later it is: the territory passes to Chalk.
    let later = rig.cases(rig.now + TimeDelta::seconds(100));
    later.settle_wars().await.unwrap();
    let held = rig.held().await.unwrap();
    assert_eq!((held.owner, held.war), (Some(2), next));
    assert_eq!(rig.awards().len(), 2);

    // Two challengers tie above the holder: it keeps the territory and gets no cup points.
    let third = next + 10_080;
    assert!(
        cases
            .apply_war_score(&rig.score(third, ends, a, 1, [50, 50, 5]))
            .await
            .unwrap()
    );
    cases.settle_wars().await.unwrap();
    let held = rig.held().await.unwrap();
    assert_eq!((held.owner, held.war), (Some(2), third));
    assert_eq!(rig.awards().len(), 2);
}
