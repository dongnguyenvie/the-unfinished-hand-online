//! Item uid blocks across a lost Redis (`docs/specs/mmo.md` §8.6): the API's allocator on real
//! Postgres (`TEST_DATABASE_URL`, migrated) and real Redis (`REDIS_URL`, under a prefix of the
//! test's own), and the game nodes' side of the rooms' blocks and the spares, as `rb_game_app`'s
//! `CacheUidBlocks` takes them. Skipped when either is unset. The seeding test needs the database
//! only.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use rb_game_ticket::mmo::{
    UID_BLOCK_KEY, UID_BLOCK_MAX, UID_BLOCK_TTL_S, UID_POOL_KEY, UID_POOL_SLOTS, UID_ROOM_KEY,
    item_uid,
};
use rb_infra_cache::Cache;
use rb_infra_cache::redis_driver::RedisCache;
use rb_infra_cache::supply::{IdSupply, Supply};
use rb_infra_events::MemoryOutbox;
use rb_kernel_core::FixedClock;
use rb_kernel_db::Db;
use rb_kernel_http::Guards;
use rb_mod_characters::app::{CreateCharacter, UidSource, UseCases};
use rb_mod_characters::infra::{CachePresence, PgStore, PgUids};
use uuid::Uuid;

const BLOCK_TTL: Duration = Duration::from_secs(UID_BLOCK_TTL_S);
const POOL: Supply = Supply::new(UID_POOL_KEY, UID_POOL_SLOTS, BLOCK_TTL);
const ROOM: IdSupply = IdSupply::new(UID_ROOM_KEY, BLOCK_TTL);

/// One test's own corner of the shared Redis.
struct Redis {
    url: String,
    prefix: String,
    cache: Arc<dyn Cache>,
}

impl Redis {
    async fn new() -> Option<Self> {
        let Ok(url) = std::env::var("REDIS_URL") else {
            eprintln!("skipped: set REDIS_URL");
            return None;
        };
        let prefix = format!("uid-test-{}:", Uuid::now_v7().simple());
        let cache = Arc::new(RedisCache::connect(&url, &prefix).await.expect("REDIS_URL"));
        Some(Self { url, prefix, cache })
    }

    /// Deletes every key under the prefix, as a Redis that lost its data holds none: how many.
    async fn wipe(&self) -> usize {
        let client = redis::Client::open(self.url.as_str()).unwrap();
        let mut conn = client.get_multiplexed_async_connection().await.unwrap();
        let pattern = format!("{}*", self.prefix);
        let mut keys = HashSet::new();
        let mut cursor = 0u64;
        loop {
            let (next, found): (u64, Vec<String>) = redis::cmd("SCAN")
                .arg(cursor)
                .arg("MATCH")
                .arg(&pattern)
                .arg("COUNT")
                .arg(1000)
                .query_async(&mut conn)
                .await
                .unwrap();
            keys.extend(found);
            cursor = next;
            if cursor == 0 {
                break;
            }
        }
        for key in &keys {
            let _: () = redis::cmd("DEL")
                .arg(key)
                .query_async(&mut conn)
                .await
                .unwrap();
        }
        keys.len()
    }

    /// A game node building a room: the block it gets, if the pool has one.
    async fn room_block(&self) -> Option<u64> {
        let value = POOL.take(self.cache.as_ref()).await.unwrap()?;
        Some(std::str::from_utf8(&value).unwrap().parse().unwrap())
    }

    /// The block waiting for the room of `instance`, which a node building it takes.
    async fn own_block(&self, instance: Uuid) -> Option<u64> {
        let instance = instance.hyphenated().to_string();
        let value = ROOM.take(self.cache.as_ref(), &instance).await.unwrap()?;
        Some(std::str::from_utf8(&value).unwrap().parse().unwrap())
    }

    /// [`Self::own_block`] without taking it.
    async fn waiting_block(&self, instance: Uuid) -> Option<Vec<u8>> {
        let incarnation = self.cache.incarnation().await.unwrap();
        let key = format!("{UID_ROOM_KEY}:{incarnation}:{}", instance.hyphenated());
        self.cache.get(&key).await.unwrap()
    }

    /// Spare blocks until the pool is empty.
    async fn every_room_block(&self) -> Vec<u64> {
        let mut out = Vec::new();
        while let Some(block) = self.room_block().await {
            out.push(block);
        }
        out
    }

    /// An API process that just started.
    fn api(&self, db: &Db) -> Arc<PgUids> {
        Arc::new(PgUids::new(db.clone(), self.cache.clone()))
    }

    fn cases(&self, db: &Db, uids: Arc<PgUids>) -> UseCases {
        UseCases::new(
            Arc::new(PgStore),
            uids,
            Arc::new(CachePresence(self.cache.clone())),
            Arc::new(MemoryOutbox::new(None)),
            db.clone(),
            Arc::new(FixedClock::new(Utc::now())),
            Arc::new(Guards::new()),
        )
    }
}

fn block_of(uid: u64) -> u64 {
    (uid >> 40) & UID_BLOCK_MAX
}

/// Records every uid handed out: none may come back.
#[derive(Default)]
struct Seen(HashSet<u64>);

impl Seen {
    fn add(&mut self, uids: impl IntoIterator<Item = u64>) {
        for uid in uids {
            assert!(
                self.0.insert(uid),
                "uid {uid:#x} (block {}) was handed out twice",
                block_of(uid)
            );
        }
    }

    /// The first items a room would make of `block`.
    fn add_room(&mut self, block: u64) {
        self.add((1..=3).map(|counter| item_uid(block, counter).unwrap()));
    }

    fn highest_block(&self) -> u64 {
        self.0.iter().map(|uid| block_of(*uid)).max().unwrap_or(0)
    }
}

async fn high_water(db: &Db) -> u64 {
    let mark =
        rb_kernel_testkit::fetch_i64(db, "SELECT high_water FROM item_uid_blocks", &[]).await;
    u64::try_from(mark).unwrap()
}

/// A new character, whose starter items take uids from `cases`; returns them.
async fn character_items(db: &Db, cases: &UseCases) -> Vec<u64> {
    let user = Uuid::now_v7().hyphenated().to_string();
    let letters: String = Uuid::new_v4().as_bytes()[..10]
        .iter()
        .map(|b| char::from(b'a' + b % 26))
        .collect();
    let id = cases
        .create(
            &user,
            CreateCharacter {
                name: &format!("U{letters}"),
                class: "warden",
                tunic: "tunic_brick",
                hair: "hair_ink",
                face: "",
                hair_style: "",
                cloak: "",
                seasonal: false,
            },
        )
        .await
        .expect("create: a reused uid fails on items_pkey")
        .id
        .hyphenated()
        .to_string();
    let list = rb_kernel_testkit::fetch_string(
        db,
        "SELECT string_agg(uid::text, ',') FROM items WHERE owner_id = $1::uuid",
        &[(&id).into()],
    )
    .await;
    list.split(',')
        .map(|uid| uid.parse::<i64>().unwrap().cast_unsigned())
        .collect()
}

/// The T1 bug: with the counter in Redis alone, a lost Redis started again at block 1.
#[tokio::test]
async fn a_wiped_redis_hands_out_no_uid_twice() {
    let (Some(db), Some(redis)) = (rb_kernel_testkit::migrated_db().await, Redis::new().await)
    else {
        return;
    };
    let mut seen = Seen::default();

    // Before: the API makes items, and rooms are built.
    let api = redis.api(&db);
    let cases = redis.cases(&db, api.clone());
    seen.add(character_items(&db, &cases).await);
    seen.add(api.take(50).await.unwrap());
    api.supply_spares().await.unwrap();
    // These rooms save nothing: only the mark in Postgres knows their blocks are taken.
    for _ in 0..3 {
        seen.add_room(redis.room_block().await.expect("a block for the room"));
    }
    let before = seen.highest_block();

    assert!(
        redis.wipe().await > UID_POOL_SLOTS - 3,
        "the mark and the pool"
    );
    assert_eq!(redis.cache.get(UID_BLOCK_KEY).await.unwrap(), None);
    assert_eq!(
        redis.room_block().await,
        None,
        "a node makes no block of its own"
    );

    // An API that ran through the loss finishes its block, then starts another.
    seen.add(api.take(50).await.unwrap());
    seen.add(character_items(&db, &cases).await);

    // An API that restarted: every block it reserves is above all from before.
    let restarted = redis.api(&db);
    let fresh = restarted.take(50).await.unwrap();
    assert!(fresh.iter().all(|uid| block_of(*uid) > before));
    seen.add(fresh);
    seen.add(character_items(&db, &redis.cases(&db, restarted.clone())).await);
    restarted.supply_spares().await.unwrap();
    let rooms = redis.every_room_block().await;
    assert_eq!(rooms.len(), UID_POOL_SLOTS);
    for block in rooms {
        assert!(
            block > before,
            "block {block} is not above {before} from before the wipe"
        );
        seen.add_room(block);
    }
    assert!(high_water(&db).await >= seen.highest_block());
}

#[tokio::test]
async fn allocators_and_rooms_at_once_share_no_block() {
    let (Some(db), Some(redis)) = (rb_kernel_testkit::migrated_db().await, Redis::new().await)
    else {
        return;
    };
    let mut api_blocks = HashSet::new();
    let mut room_blocks = HashSet::new();
    for round in 0..4 {
        let mut apis = tokio::task::JoinSet::new();
        for _ in 0..6 {
            let api = redis.api(&db);
            apis.spawn(async move {
                api.supply_spares().await.unwrap();
                block_of(api.take(1).await.unwrap()[0])
            });
        }
        let mut nodes = tokio::task::JoinSet::new();
        let redis = Arc::new(Redis {
            url: redis.url.clone(),
            prefix: redis.prefix.clone(),
            cache: redis.cache.clone(),
        });
        for _ in 0..40 {
            let redis = redis.clone();
            nodes.spawn(async move { redis.room_block().await });
        }
        for block in apis.join_all().await {
            assert!(
                api_blocks.insert(block),
                "round {round}: two APIs got {block}"
            );
        }
        for block in nodes.join_all().await.into_iter().flatten() {
            assert!(
                room_blocks.insert(block),
                "round {round}: two rooms got {block}"
            );
        }
    }
    for block in redis.every_room_block().await {
        assert!(room_blocks.insert(block), "two rooms got {block}");
    }
    assert!(room_blocks.len() >= UID_POOL_SLOTS);
    assert!(api_blocks.is_disjoint(&room_blocks));
}

/// Any number of rooms ticketed before the first is built, with no top-up in between: the pool
/// holds 64 spares, so before each room had its own block the 65th room had none.
#[tokio::test]
async fn more_rooms_than_the_pool_holds_each_have_a_block() {
    let (Some(db), Some(redis)) = (rb_kernel_testkit::migrated_db().await, Redis::new().await)
    else {
        return;
    };
    let mut seen = Seen::default();
    let apis = [redis.api(&db), redis.api(&db)];
    let rooms: Vec<Uuid> = (0..3 * UID_POOL_SLOTS + 1)
        .map(|_| Uuid::now_v7())
        .collect();
    for (i, room) in rooms.iter().enumerate() {
        apis[i % 2].supply_room(*room).await.unwrap();
    }
    // Another ticket for a room nobody built yet reserves nothing more.
    for (i, room) in rooms.iter().enumerate() {
        let waiting = redis.waiting_block(*room).await;
        assert!(waiting.is_some(), "room {i}");
        apis[(i + 1) % 2].supply_room(*room).await.unwrap();
        assert_eq!(redis.waiting_block(*room).await, waiting, "room {i}");
    }
    assert_eq!(redis.room_block().await, None, "no spare was put or used");
    for (i, room) in rooms.iter().enumerate() {
        let block = redis.own_block(*room).await;
        seen.add_room(block.unwrap_or_else(|| panic!("room {i} has no block")));
        assert_eq!(redis.own_block(*room).await, None, "taken once");
    }

    // A ticket into a room that runs leaves a block for when the node builds it again.
    apis[0].supply_room(rooms[0]).await.unwrap();
    seen.add_room(redis.own_block(rooms[0]).await.unwrap());

    // A wiped Redis loses the waiting blocks; the next tickets bring new ones.
    apis[0].supply_room(rooms[0]).await.unwrap();
    redis.wipe().await;
    assert_eq!(redis.own_block(rooms[0]).await, None);
    let restarted = redis.api(&db);
    restarted.supply_room(rooms[0]).await.unwrap();
    seen.add_room(redis.own_block(rooms[0]).await.unwrap());
    assert!(high_water(&db).await >= seen.highest_block());
}

/// Tickets for one new room from many APIs at once may reserve more than one block; only the
/// last stays, and one node gets it.
#[tokio::test]
async fn tickets_for_one_room_at_once_give_it_one_block() {
    let (Some(db), Some(redis)) = (rb_kernel_testkit::migrated_db().await, Redis::new().await)
    else {
        return;
    };
    let mut seen = Seen::default();
    for _ in 0..4 {
        let room = Uuid::now_v7();
        let mut apis = tokio::task::JoinSet::new();
        for _ in 0..6 {
            let api = redis.api(&db);
            apis.spawn(async move { api.supply_room(room).await.unwrap() });
        }
        apis.join_all().await;
        seen.add_room(redis.own_block(room).await.expect("a block for the room"));
        assert_eq!(redis.own_block(room).await, None);
    }
}

/// The cache keeps a copy of the mark. It is ahead of Postgres after an upgrade from the counter
/// that lived in Redis, and after a Postgres restored from a backup with Redis kept.
#[tokio::test]
async fn a_cache_ahead_of_postgres_is_a_floor() {
    let (Some(db), Some(redis)) = (rb_kernel_testkit::migrated_db().await, Redis::new().await)
    else {
        return;
    };
    let ahead = high_water(&db).await + 5_000;
    redis
        .cache
        .set(UID_BLOCK_KEY, ahead.to_string().as_bytes(), Duration::ZERO)
        .await
        .unwrap();
    let first = block_of(redis.api(&db).take(1).await.unwrap()[0]);
    assert!(first > ahead, "{first} <= {ahead}");
    assert!(high_water(&db).await >= first, "Postgres caught up");

    // From here on the mark holds without the cache.
    redis.wipe().await;
    let next = block_of(redis.api(&db).take(1).await.unwrap()[0]);
    assert!(next > first);

    // A value that is no block stops the allocator: it may stand for a mark nobody can read.
    for bad in ["not a block", "-1", "16777216"] {
        redis
            .cache
            .set(UID_BLOCK_KEY, bad.as_bytes(), Duration::ZERO)
            .await
            .unwrap();
        assert!(redis.api(&db).take(1).await.is_err(), "{bad}");
        assert!(redis.api(&db).supply_spares().await.is_err(), "{bad}");
    }
}

/// The migration starts the mark above every block the database has seen. Its own SQL runs here
/// on stand-ins for the three tables it reads, in a schema that is rolled back.
#[tokio::test]
async fn the_migration_seeds_the_mark_above_every_saved_uid() {
    let Some(db) = rb_kernel_testkit::migrated_db().await else {
        return;
    };
    let migration = include_str!("../../../../migrations/20261129000800_characters_uid_blocks.sql");
    let uid = |block: u64| item_uid(block, 7).unwrap().cast_signed();
    let high = 1u64 << 23; // Negative as a bigint.
    assert!(uid(high + 3) < 0);
    // The blocks of the saved items, the ledger and the strip lists, and the mark they seed.
    type Case<'a> = (&'a [u64], &'a [u64], &'a [u64], u64);
    let cases: [Case<'_>; 7] = [
        (&[], &[], &[], 0),
        (&[5, 2], &[], &[], 10_005),
        (&[5], &[900], &[], 10_900),
        (&[5], &[900], &[70_000, 4], 80_000),
        (&[], &[], &[12], 10_012),
        (&[5, high + 3], &[900], &[], high + 10_003),
        (&[UID_BLOCK_MAX - 4], &[], &[], UID_BLOCK_MAX),
    ];
    for (items, ledger, strip, want) in cases {
        let mut tx = db.pool().begin().await.unwrap();
        let schema = format!("uid_seed_{}", Uuid::now_v7().simple());
        sqlx::raw_sql(&format!(
            "CREATE SCHEMA {schema}; SET LOCAL search_path TO {schema}; \
             CREATE TABLE items (uid bigint NOT NULL); \
             CREATE TABLE character_ledger (item_uid bigint); \
             CREATE TABLE trade_aborts (strip bigint[] NOT NULL);"
        ))
        .execute(&mut *tx)
        .await
        .unwrap();
        for block in items {
            sqlx::query("INSERT INTO items VALUES ($1)")
                .bind(uid(*block))
                .execute(&mut *tx)
                .await
                .unwrap();
        }
        // A ledger row without an item is the common one.
        sqlx::query("INSERT INTO character_ledger VALUES (NULL)")
            .execute(&mut *tx)
            .await
            .unwrap();
        for block in ledger {
            sqlx::query("INSERT INTO character_ledger VALUES ($1)")
                .bind(uid(*block))
                .execute(&mut *tx)
                .await
                .unwrap();
        }
        if !strip.is_empty() {
            let strip: Vec<i64> = strip.iter().map(|block| uid(*block)).collect();
            sqlx::query("INSERT INTO trade_aborts VALUES ($1)")
                .bind(strip)
                .execute(&mut *tx)
                .await
                .unwrap();
        }
        sqlx::raw_sql(migration).execute(&mut *tx).await.unwrap();
        let mark: i64 = sqlx::query_scalar("SELECT high_water FROM item_uid_blocks")
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        assert_eq!(
            u64::try_from(mark).unwrap(),
            want,
            "items {items:?} ledger {ledger:?} strip {strip:?}"
        );
        tx.rollback().await.unwrap();
    }
}
