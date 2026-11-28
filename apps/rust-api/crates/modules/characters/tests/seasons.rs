//! P26 (`docs/specs/mmo.md` §14.5): the season end on Postgres (`TEST_DATABASE_URL`, skipped when
//! unset). Every test makes its own season (a random realm) and accounts, so parallel runs never
//! meet.
//!
//! - `season.merge` run twice gives the same result: the seasonal characters with their items,
//!   gold and mail are in the eternal realm, the listings are cancelled and returned, the stash
//!   came by mail, the house cup reward went out once and the second run changes nothing.
//! - The ladders freeze at the season's end and their rewards are mailed once.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Duration as ChronoDuration, Utc};
use rb_game_ticket::mmo::UID_BLOCK_KEY;
use rb_infra_cache::Cache;
use rb_infra_cache::memory::MemoryCache;
use rb_infra_events::MemoryOutbox;
use rb_kernel_core::{AppError, FixedClock};
use rb_kernel_db::{Conn, Db, Tx};
use rb_kernel_http::Guards;
use rb_mod_characters::app::{
    CreateCharacter, LadderStore, LadderWrite, MergeRun, SocialMembership, UseCases,
};
use rb_mod_characters::infra::{CachePresence, CacheUids, PgStore};
use rb_mod_social_port::CharacterSocial;
use serde_json::json;
use uuid::Uuid;

/// The house cup of the test: the characters in `winners` won it.
struct Cup {
    winners: Arc<Mutex<Vec<Uuid>>>,
}

#[async_trait]
impl SocialMembership for Cup {
    async fn membership(&self, _: Conn<'_>, _: Uuid) -> Result<CharacterSocial, AppError> {
        Ok(CharacterSocial::default())
    }

    async fn close_cup(
        &self,
        _: &mut Tx<'_>,
        _: u16,
        _: DateTime<Utc>,
    ) -> Result<Option<Vec<Uuid>>, AppError> {
        Ok(Some(self.winners.lock().unwrap().clone()))
    }
}

struct Rig {
    cases: UseCases,
    db: Db,
    now: DateTime<Utc>,
    season: u16,
    ended_ago: ChronoDuration,
    winners: Arc<Mutex<Vec<Uuid>>>,
}

impl Rig {
    /// A season (realm) `season_embers` that ended `ended_ago` before the rig's clock.
    async fn new(ended_ago: ChronoDuration) -> Option<Self> {
        let db = rb_kernel_testkit::migrated_db().await?;
        let cache: Arc<dyn Cache> = Arc::new(MemoryCache::new(10_000));
        let start = u64::from(Uuid::new_v4().as_u128() as u32 >> 9) + 1;
        cache
            .set(UID_BLOCK_KEY, start.to_string().as_bytes(), Duration::ZERO)
            .await
            .unwrap();
        let now = Utc::now();
        let winners = Arc::new(Mutex::new(Vec::new()));
        let cases = UseCases::new(
            Arc::new(PgStore),
            Arc::new(CacheUids::new(cache.clone())),
            Arc::new(CachePresence(cache)),
            Arc::new(MemoryOutbox::new(None)),
            db.clone(),
            Arc::new(FixedClock::new(now)),
            Arc::new(Guards::new()),
        )
        .with_social(Arc::new(Cup {
            winners: winners.clone(),
        }));
        let season = (Uuid::new_v4().as_u128() % 15_000) as u16 + 1000;
        rb_kernel_testkit::exec(
            &db,
            "INSERT INTO seasons (id, name, theme, starts_at, ends_at) \
             VALUES ($1::smallint, 'season_embers', 'season_embers', $2, $3)",
            &[
                (&season.to_string()).into(),
                (now - ChronoDuration::days(30)).into(),
                (now - ended_ago).into(),
            ],
        )
        .await;
        Some(Self {
            cases,
            db,
            now,
            season,
            ended_ago,
            winners,
        })
    }

    /// A warden of `user`, moved with its starter items to the season unless `eternal`.
    async fn warden(&self, user: Uuid, eternal: bool) -> Uuid {
        let id = self
            .cases
            .create(
                &user.hyphenated().to_string(),
                CreateCharacter {
                    name: &unique_name(),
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
            .unwrap()
            .id;
        if !eternal {
            let realm = self.season;
            for sql in [
                format!("UPDATE characters SET realm = {realm}, gold = 300 WHERE id = $1::uuid"),
                format!("UPDATE items SET realm = {realm} WHERE owner_id = $1::uuid"),
            ] {
                rb_kernel_testkit::exec(&self.db, &sql, &[(&id.to_string()).into()]).await;
            }
        }
        id
    }

    async fn exec(&self, sql: &str, args: &[&str]) {
        let owned: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
        let binds: Vec<rb_kernel_testkit::Arg<'_>> = owned.iter().map(Into::into).collect();
        rb_kernel_testkit::exec(&self.db, sql, &binds).await;
    }

    async fn i64(&self, sql: &str, args: &[&str]) -> i64 {
        let owned: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
        let binds: Vec<rb_kernel_testkit::Arg<'_>> = owned.iter().map(Into::into).collect();
        rb_kernel_testkit::fetch_i64(&self.db, sql, &binds).await
    }

    /// A copy of `like`'s first item as `uid`, owned by `(owner_kind, owner)` in `realm`.
    async fn item(&self, uid: u64, realm: u16, kind: u8, owner: Uuid, slot: u16, like: Uuid) {
        let place = match kind {
            1 => 2,
            2 | 3 => 3,
            _ => 0,
        };
        self.exec(
            "INSERT INTO items (uid, realm, owner_kind, owner_id, place, slot, base, rarity, ilvl, \
             affixes, durability, durability_max, source) \
             SELECT $1::bigint, $2::smallint, $3::smallint, $4::uuid, $5::smallint, $6::smallint, \
             base, rarity, ilvl, affixes, durability, durability_max, source \
             FROM items WHERE owner_id = $7::uuid ORDER BY uid LIMIT 1",
            &[
                &uid.to_string(),
                &realm.to_string(),
                &kind.to_string(),
                &owner.to_string(),
                &place.to_string(),
                &slot.to_string(),
                &like.to_string(),
            ],
        )
        .await;
    }

    /// Moves the season's end an hour ahead (`open`) or back to where the rig put it.
    async fn open(&self, open: bool) {
        let end = if open {
            self.now + ChronoDuration::hours(1)
        } else {
            self.now - self.ended_ago
        };
        rb_kernel_testkit::exec(
            &self.db,
            "UPDATE seasons SET ends_at = $2 WHERE id = $1::smallint",
            &[(&self.season.to_string()).into(), end.into()],
        )
        .await;
    }

    /// A ladder row of `character` on the solo rift board of the season.
    async fn rift(&self, character: Uuid, level: i64) {
        let mut tx = self.db.begin().await.unwrap();
        PgStore
            .put_ladder(
                &mut tx,
                &LadderWrite {
                    realm: self.season,
                    board: 1,
                    character,
                    score: level,
                    time_ms: Some(60_000),
                    detail: json!({ "classes": ["warden"] }),
                    at: self.now,
                },
            )
            .await
            .unwrap();
        tx.commit().await.unwrap();
    }

    async fn rift_score(&self, character: Uuid) -> i64 {
        self.i64(
            "SELECT COALESCE(max(score), -1) FROM ladder_entries \
             WHERE character_id = $1::uuid AND realm = $2::smallint AND board = 1",
            &[&character.to_string(), &self.season.to_string()],
        )
        .await
    }

    /// Mail of `character` with `reference`, in realm `realm`.
    async fn mails(&self, character: Uuid, reference: &str, realm: u16) -> i64 {
        self.i64(
            "SELECT count(*) FROM mail WHERE character_id = $1::uuid AND ref = $2 \
             AND realm = $3::smallint",
            &[&character.to_string(), reference, &realm.to_string()],
        )
        .await
    }

    /// Everything the merge touches, as one comparable row.
    async fn snapshot(&self, user: Uuid, chars: &[Uuid]) -> Vec<i64> {
        let (s, u) = (self.season.to_string(), user.to_string());
        let mut out = vec![
            self.i64(
                "SELECT count(*) FROM characters WHERE realm = $1::smallint",
                &[&s],
            )
            .await,
            self.i64(
                "SELECT count(*) FROM items WHERE realm = $1::smallint",
                &[&s],
            )
            .await,
            self.i64(
                "SELECT count(*) FROM mail WHERE realm = $1::smallint",
                &[&s],
            )
            .await,
            self.i64(
                "SELECT count(*) FROM season_rewards WHERE season = $1::smallint",
                &[&s],
            )
            .await,
            self.i64(
                "SELECT count(*) FROM seasons WHERE id = $1::smallint \
                 AND frozen_at IS NOT NULL AND merged_at IS NOT NULL",
                &[&s],
            )
            .await,
            self.i64(
                "SELECT count(*) FROM items WHERE owner_kind = 1 AND owner_id = $1::uuid",
                &[&u],
            )
            .await,
        ];
        for c in chars {
            let c = c.to_string();
            for sql in [
                "SELECT realm::bigint FROM characters WHERE id = $1::uuid",
                "SELECT gold FROM characters WHERE id = $1::uuid",
                "SELECT lease_epoch FROM characters WHERE id = $1::uuid",
                "SELECT count(*) FROM mail WHERE character_id = $1::uuid AND realm = 0",
                "SELECT COALESCE(sum(gold), 0)::bigint FROM mail WHERE character_id = $1::uuid",
                "SELECT count(*) FROM items i WHERE i.realm = 0 AND ((i.owner_kind = 0 AND \
                 i.owner_id = $1::uuid) OR (i.owner_kind = 3 AND i.owner_id IN \
                 (SELECT id FROM mail WHERE character_id = $1::uuid)))",
                "SELECT count(*) FROM market_listings WHERE seller = $1::uuid AND status = 0",
            ] {
                out.push(self.i64(sql, &[&c]).await);
            }
        }
        out
    }
}

fn unique_name() -> String {
    let id = Uuid::new_v4();
    let letters: String = id.as_bytes()[..10]
        .iter()
        .map(|b| char::from(b'a' + b % 26))
        .collect();
    format!("S{letters}")
}

fn uid_base() -> u64 {
    (u64::from(Uuid::new_v4().as_u128() as u32) << 20) | 1
}

/// `season.merge` run twice gives the same result, and a seasonal character of an ended season
/// cannot enter the world until it is merged.
#[tokio::test]
async fn season_merge_run_twice_gives_the_same_result() {
    let Some(rig) = Rig::new(ChronoDuration::hours(1)).await else {
        return;
    };
    let user = Uuid::now_v7();
    let a = rig.warden(user, false).await;
    let b = rig.warden(user, false).await;
    let e = rig.warden(user, true).await;
    // B won the house cup.
    rig.winners.lock().unwrap().push(b);
    let (season, s) = (rig.season, rig.season.to_string());
    let base = uid_base();

    // A's mail (50 gold and one item), A's open listing, nine stash items of the account.
    let mail = Uuid::now_v7();
    rig.exec(
        "INSERT INTO mail (id, realm, character_id, kind, gold, ref, expires_at) \
         VALUES ($1::uuid, $2::smallint, $3::uuid, 5, 50, 'gm', now() + interval '30 days')",
        &[&mail.to_string(), &s, &a.to_string()],
    )
    .await;
    rig.item(base, season, 3, mail, 0, a).await;
    let listing = Uuid::now_v7();
    rig.item(base + 1, season, 2, listing, 0, a).await;
    rig.exec(
        "INSERT INTO market_listings (id, realm, seller, item_uid, price, fee, base, slot_kind, \
         rarity, ilvl, power, affix_ids, expires_at) \
         VALUES ($1::uuid, $2::smallint, $3::uuid, $4::bigint, 100, 1, 'x', 0, 0, 1, 1, '{}', \
         now() + interval '1 day')",
        &[
            &listing.to_string(),
            &s,
            &a.to_string(),
            &(base + 1).to_string(),
        ],
    )
    .await;
    for k in 0..9_u16 {
        rig.item(base + 10 + u64::from(k), season, 1, user, k, a)
            .await;
    }
    // The eternal stash keeps its own item in slot 0.
    rig.item(base + 30, 0, 1, user, 0, e).await;
    rig.open(true).await;
    rig.rift(a, 7).await;
    rig.open(false).await;

    // The season has ended: its characters stay out of the world until the merge.
    let err = rig.cases.lease_alone(user, a, None).await.unwrap_err();
    assert_eq!(err.code(), "SEASON_ENDED");

    let chars = [a, b, e];
    let first = rig.cases.merge_season(season).await.unwrap();
    assert_eq!(
        first,
        MergeRun {
            frozen: 1,
            rewards: 2,
            accounts: 1,
            characters: 2,
            kicked: 0,
            merged: 1,
        }
    );
    let after = rig.snapshot(user, &chars).await;
    // Nothing is left in the season; its rows are merged and frozen.
    assert_eq!(&after[..5], &[0, 0, 0, 2, 1]);
    // The eternal stash item stays; the nine seasonal ones came by mail.
    assert_eq!(after[5], 1);
    assert_eq!(
        rig.mails(a, &format!("season:{season}:stash"), 0).await,
        2,
        "8 + 1 items"
    );
    // A: eternal, its gold, the gm mail, the listing returned, the ladder title, the stash.
    let row = |c: usize| &after[6 + c * 7..6 + (c + 1) * 7];
    let a_row = row(0);
    assert_eq!((a_row[0], a_row[1]), (0, 300));
    assert_eq!(a_row[4], 50, "the mailed gold moved");
    assert_eq!(a_row[6], 0, "the listing is cancelled");
    assert_eq!(
        rig.mails(a, &listing.to_string(), 0).await,
        1,
        "and returned"
    );
    assert_eq!(rig.mails(a, "title:ember_riftwalker", 0).await, 1);
    // B (the house cup winner): eternal, with the cup title.
    assert_eq!(row(1)[0], 0);
    assert_eq!(rig.mails(b, "title:ember_cup", 0).await, 1);
    // E was eternal all along and its epoch did not move.
    let e_epoch = row(2)[2];

    let second = rig.cases.merge_season(season).await.unwrap();
    assert_eq!(second, MergeRun::default());
    let again = rig.snapshot(user, &chars).await;
    assert_eq!(after, again, "a second run changes nothing");
    assert_eq!(row(2)[2], e_epoch);
    // Merged: A enters the eternal realm.
    let l = rig.cases.lease_alone(user, a, None).await.unwrap();
    assert_eq!(l.character.realm, 0);
}

/// The ladders freeze at the season's end: no row joins or improves after it, and the top of
/// each board gets its title by mail once, however often the job runs.
#[tokio::test]
async fn the_ladder_freezes_and_its_rewards_are_mailed_once() {
    // Ended a minute ago: within the grace, so only the freeze runs.
    let Some(rig) = Rig::new(ChronoDuration::minutes(1)).await else {
        return;
    };
    let (ua, ub) = (Uuid::now_v7(), Uuid::now_v7());
    let a = rig.warden(ua, false).await;
    let b = rig.warden(ub, false).await;
    // Rows written while the season ran.
    rig.open(true).await;
    rig.rift(a, 9).await;
    rig.rift(b, 5).await;
    rig.open(false).await;

    // After the end: a better run of B and a new row of a third character are refused.
    rig.rift(b, 20).await;
    assert_eq!(rig.rift_score(b).await, 5);
    let c = rig.warden(Uuid::now_v7(), false).await;
    rig.rift(c, 30).await;
    assert_eq!(rig.rift_score(c).await, -1);

    let first = rig.cases.merge_season(rig.season).await.unwrap();
    assert_eq!((first.frozen, first.rewards, first.accounts), (1, 2, 0));
    for _ in 0..2 {
        let again = rig.cases.merge_season(rig.season).await.unwrap();
        assert_eq!((again.frozen, again.rewards, again.accounts), (0, 0, 0));
    }
    let s = rig.season;
    for (who, rank) in [(a, 1), (b, 2)] {
        assert_eq!(rig.mails(who, "title:ember_riftwalker", s).await, 1);
        assert_eq!(
            rig.i64(
                "SELECT rank::bigint FROM season_rewards WHERE season = $1::smallint \
                 AND character_id = $2::uuid AND reward = 'ladder:rift-solo'",
                &[&s.to_string(), &who.to_string()],
            )
            .await,
            rank
        );
    }
    assert_eq!(rig.mails(c, "title:ember_riftwalker", s).await, 0);
    // Frozen for good, even with the season's end moved later.
    rig.open(true).await;
    rig.rift(b, 20).await;
    assert_eq!(rig.rift_score(b).await, 5);
}
