//! P22 (`docs/specs/mmo.md` §13.8): the economy rollup on fixed ledger rows, on Postgres
//! (`TEST_DATABASE_URL`, skipped when unset). Every reason, the day's UTC edges, a failed mail
//! claim, the market tax, item rows that are no gold, and a second run changing nothing.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;
use std::time::Duration;

use chrono::{NaiveDate, Utc};
use rb_game_ticket::mmo::UID_BLOCK_KEY;
use rb_infra_cache::Cache;
use rb_infra_cache::memory::MemoryCache;
use rb_infra_events::MemoryOutbox;
use rb_kernel_core::FixedClock;
use rb_kernel_db::Db;
use rb_kernel_http::Guards;
use rb_kernel_testkit::{Arg, exec, fetch_string, migrated_db};
use rb_mod_characters::app::{CreateCharacter, UseCases};
use rb_mod_characters::domain::RealmTotals;
use rb_mod_characters::infra::{CachePresence, CacheUids, PgStore};
use uuid::Uuid;

/// A day no other writer touches.
const DAY: &str = "2001-03-05";

async fn run(db: &Db, sql: &str, args: &[&str]) {
    let args: Vec<Arg<'_>> = args.iter().map(|a| (*a).into()).collect();
    exec(db, sql, &args).await;
}

#[tokio::test]
async fn a_day_of_ledger_rows_rolls_up_by_reason() {
    let Some(db) = migrated_db().await else {
        return;
    };
    let cache: Arc<dyn Cache> = Arc::new(MemoryCache::new(100));
    // A uid block of its own: the starter kit of an earlier run holds the first ones.
    let seed = Uuid::new_v4();
    let start = u64::from(seed.as_u128() as u32 >> 9) + 1;
    cache
        .set(UID_BLOCK_KEY, start.to_string().as_bytes(), Duration::ZERO)
        .await
        .unwrap();
    let cases = UseCases::new(
        Arc::new(PgStore),
        Arc::new(CacheUids::new(cache.clone())),
        Arc::new(CachePresence(cache)),
        Arc::new(MemoryOutbox::new(None)),
        db.clone(),
        Arc::new(FixedClock::new(Utc::now())),
        Arc::new(Guards::new()),
    );
    let name: String = seed.as_bytes()[..10]
        .iter()
        .map(|b| char::from(b'a' + b % 26))
        .collect();
    let id = cases
        .create(
            &Uuid::now_v7().to_string(),
            CreateCharacter {
                name: &format!("E{name}"),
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
        .id
        .to_string();
    // A realm of its own, so rows of earlier runs do not mix in.
    let realm = 1000 + (seed.as_u128() % 30_000) as u16;
    let r = realm.to_string();
    run(
        &db,
        "UPDATE characters SET realm = $2::smallint WHERE id = $1::uuid",
        &[&id, &r],
    )
    .await;

    // The sale mail this save (epoch 1, seq 1) claimed, and one it failed to claim.
    let sale = Uuid::new_v4().to_string();
    let lost = Uuid::new_v4().to_string();
    for (mail, claimed) in [(&sale, "1"), (&lost, "9")] {
        run(
            &db,
            "INSERT INTO mail (id, realm, character_id, kind, gold, claimed_epoch, claimed_seq, \
             claimed_at, expires_at) VALUES ($1::uuid, $2::smallint, $3::uuid, 0, 920, \
             $4::bigint, 1, now(), now())",
            &[mail, &r, &id, claimed],
        )
        .await;
    }

    // (kind, amount, item uid, ref, time)
    let noon = "2001-03-05 12:00:00+00";
    let rows: [(&str, &str, &str, &str, &str); 17] = [
        ("0", "100", "", "loot", "2001-03-05 00:00:00+00"),
        ("0", "50", "", "loot", "2001-03-05 23:59:59+00"),
        ("0", "999", "", "loot", "2001-03-04 23:59:59+00"),
        ("0", "999", "", "loot", "2001-03-06 00:00:00+00"),
        ("0", "30", "", "quest", noon),
        ("0", "20", "", "vendor_sell", noon),
        ("0", "-40", "", "repair", noon),
        ("0", "-25", "", "satchel", noon),
        ("0", "10", "", "satchel", noon),
        ("11", "-200", "7", "upgrade", noon),
        ("13", "-20", "8", "listing", noon),
        ("14", "-1000", "", "listing", noon),
        // Trade and claim rows that name an item carry a count, not gold.
        ("9", "15", "", "partner", noon),
        ("9", "1", "9", "partner", noon),
        ("16", "920", "", &sale, noon),
        ("16", "920", "", &lost, noon),
        // An item row of another kind is no gold flow.
        ("1", "1", "10", "", noon),
    ];
    for (kind, amount, uid, reference, at) in rows {
        run(
            &db,
            "INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref, \
             at) VALUES ($1::uuid, 1, 1, $2::smallint, $3::bigint, NULLIF($4, '')::bigint, \
             NULLIF($5, ''), $6::timestamptz)",
            &[&id, kind, amount, uid, reference, at],
        )
        .await;
    }
    // A listing sold that day at 1000: the 8 % tax is a sink with no ledger row.
    let uid = (seed.as_u128() as u32).to_string();
    run(
        &db,
        "INSERT INTO market_listings (id, realm, seller, item_uid, price, fee, base, slot_kind, \
         rarity, ilvl, power, affix_ids, status, sold_at, expires_at) VALUES ($1::uuid, \
         $2::smallint, $3::uuid, $4::bigint, 1000, 20, 'x', 0, 0, 1, 1, '{}', 1, \
         $5::timestamptz, now())",
        &[&Uuid::new_v4().to_string(), &r, &id, &uid, noon],
    )
    .await;

    let day: NaiveDate = DAY.parse().unwrap();
    let table = "SELECT string_agg(concat_ws(' ', reason, gold_in, gold_out, items), ', ' \
                 ORDER BY reason) FROM economy_daily WHERE day = $1::date AND realm = $2::smallint";
    let expected = "loot 150 0 0, mail_sale 920 0 0, market_buy 0 1000 0, market_fee 0 20 1, \
                    market_tax 0 80 0, quest 30 0 0, repair 0 40 0, satchel 10 25 0, \
                    trade 15 0 1, upgrade 0 200 1, vendor_sell 20 0 0";
    for _ in 0..2 {
        let totals = cases.roll_up_day(day).await.unwrap();
        assert_eq!(
            fetch_string(&db, table, &[DAY.into(), r.as_str().into()]).await,
            expected
        );
        // Faucets 150 + 30 + 20; sinks 40 + 15 + 200 + 20 + 80. Transfers count in neither.
        let mine = totals.into_iter().find(|t| t.realm == realm).unwrap();
        assert_eq!(
            mine,
            RealmTotals {
                realm,
                faucet: 200,
                sink: 355
            }
        );
        assert_eq!(mine.net(), -155);
    }
}
