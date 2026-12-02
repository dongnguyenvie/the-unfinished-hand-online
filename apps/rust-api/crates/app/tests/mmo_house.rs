//! The academy house across a zone session (`docs/specs/mmo.md` §11.4): `rb_mod_social` owns it,
//! so no zone save of `rb_mod_characters` writes it. The real two modules and their adapters on a
//! Postgres migrated by `rb_bin_cli migrate` (`TEST_DATABASE_URL`, skipped when unset), with the
//! memory cache.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use rb_app::Runtime;
use rb_app::adapters::{
    CharactersAdmin, CharactersSocial, SocialAdmin, SocialAuth, SocialCharacters,
};
use rb_kernel_config::{Config, Vars};
use rb_kernel_core::ids;
use rb_mod_characters::CharactersProvider;
use rb_mod_characters::app::{CreateCharacter, Leased, SaveOutcome};
use rb_mod_social::domain::HOUSE_CHANGE_COST;
use serde_json::{Value, json};
use uuid::Uuid;

const REPAIR: &str = include_str!("../../../migrations/20261203120000_social_house_repair.sql");

/// `content/` house ids.
const SEPIA: u8 = 0;
const CHALK: u8 = 2;

struct Rig {
    rt: Runtime,
    characters: CharactersProvider,
    social: rb_mod_social::app::UseCases,
    user: String,
    id: Uuid,
}

/// A level 10 character without a house.
async fn rig() -> Option<Rig> {
    let url = std::env::var("TEST_DATABASE_URL").ok()?;
    let pairs = [
        ("DATABASE_URL", url.as_str()),
        ("AUTH_OTP_SECRET", "otp-secret-otp-secret-otp-secret"),
        ("SMTP_HOST", ""),
    ];
    let rt = Runtime::build(Config::from_vars(&Vars::from_pairs(pairs)).unwrap())
        .await
        .unwrap();
    let characters = CharactersProvider::with_social(
        &rt.deps,
        Arc::new(CharactersSocial::new()),
        Arc::new(CharactersAdmin::new(&rt.deps)),
    );
    let social = rb_mod_social::use_cases(
        &rt.deps,
        rb_mod_social::Consumers {
            chars: Arc::new(SocialCharacters::new(&rt.deps)),
            auth: Arc::new(SocialAuth::new(&rt.deps)),
            audit: Arc::new(SocialAdmin::new(&rt.deps)),
        },
    );
    let user = rb_kernel_testkit::seed_user(&rt.deps.db, &rb_kernel_testkit::email("house")).await;
    // Letters only, and unique across the runs that share the database.
    let mut n = ids::new().as_u128() as u64;
    let mut name = String::from("H");
    for _ in 0..12 {
        name.push(char::from(b'a' + (n % 26) as u8));
        n /= 26;
    }
    let id = characters
        .cases
        .create(
            &user,
            CreateCharacter {
                name: &name,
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
    let rig = Rig {
        rt,
        characters,
        social,
        user,
        id,
    };
    rig.sql(&format!(
        "UPDATE characters SET level = 10, gold = {} WHERE id = $1::uuid",
        HOUSE_CHANGE_COST + 100
    ))
    .await;
    Some(rig)
}

impl Rig {
    async fn sql(&self, sql: &str) {
        rb_kernel_testkit::exec(&self.rt.deps.db, sql, &[(&self.id.to_string()).into()]).await;
    }

    async fn i64(&self, sql: &str) -> i64 {
        rb_kernel_testkit::fetch_i64(&self.rt.deps.db, sql, &[(&self.id.to_string()).into()]).await
    }

    /// `characters.faction`, `-1` for none.
    async fn faction(&self) -> i64 {
        self.i64("SELECT COALESCE(faction, -1)::bigint FROM characters WHERE id = $1::uuid")
            .await
    }

    async fn reputation(&self) -> i64 {
        self.i64("SELECT reputation::bigint FROM character_houses WHERE character_id = $1::uuid")
            .await
    }

    async fn lease(&self, handoff: Option<Value>) -> Leased {
        let handoff = handoff.map(|h| serde_json::from_value(h).unwrap());
        self.characters
            .cases
            .lease_alone(
                Uuid::parse_str(&self.user).unwrap(),
                self.id,
                handoff.as_ref(),
            )
            .await
            .unwrap()
    }

    async fn sort(&self, house: &str) {
        self.social
            .sort_house(&self.user, &self.id.to_string(), house)
            .await
            .unwrap();
    }
}

/// A save of the session `leased` loaded, as the node builds it: the state it loaded.
fn save_of(leased: &Leased, seq: u64, reputation: Option<i32>) -> Value {
    let c = &leased.character;
    json!({
        "character_id": c.character_id,
        "epoch": c.lease_epoch,
        "seq": seq,
        "reason": "periodic",
        "state": c.state,
        "items": c.items,
        "stash": c.stash,
        "quests": [],
        "ledger": [],
        "pk_kills": [],
        "reputation": reputation,
        "saved_unix_ms": 0,
    })
}

#[tokio::test]
async fn a_save_from_before_the_sort_keeps_the_house() {
    let Some(rig) = rig().await else { return };
    let leased = rig.lease(None).await;
    assert_eq!(leased.character.state.faction, None);

    rig.sort("chalk").await;
    assert_eq!(rig.faction().await, i64::from(CHALK));

    let save = serde_json::from_value(save_of(&leased, 1, None)).unwrap();
    let out = rig.characters.cases.apply_save(&save).await.unwrap();
    assert_eq!(out, SaveOutcome::Applied);
    assert_eq!(rig.faction().await, i64::from(CHALK), "after a zone save");

    // A zone change: the handoff of the same session, applied by the next lease.
    let next = rig.lease(Some(save_of(&leased, 2, None))).await;
    assert_eq!(next.handoff, Some(SaveOutcome::Applied));
    assert_eq!(next.character.state.faction, Some(CHALK));
    assert_eq!(rig.faction().await, i64::from(CHALK), "after a handoff");
}

#[tokio::test]
async fn an_erased_house_comes_back_by_migration_and_at_a_lease() {
    let Some(rig) = rig().await else { return };
    rig.sort("chalk").await;
    let erase = "UPDATE characters SET faction = NULL WHERE id = $1::uuid";

    // What a save of the old server did, then the migration, twice.
    rig.sql(erase).await;
    for _ in 0..2 {
        sqlx::raw_sql(REPAIR)
            .execute(rig.rt.deps.db.pool())
            .await
            .unwrap();
        assert_eq!(rig.faction().await, i64::from(CHALK));
    }

    // The old server saved once more after the migration: the lease reads the house's own row.
    rig.sql(erase).await;
    let leased = rig.lease(None).await;
    assert_eq!(leased.character.state.faction, Some(CHALK));
    assert_eq!(rig.faction().await, i64::from(CHALK), "the row is repaired");
}

#[tokio::test]
async fn a_late_save_keeps_its_reputation_off_another_house() {
    let Some(rig) = rig().await else { return };
    rig.sort("sepia").await;
    let leased = rig.lease(None).await;
    assert_eq!(leased.character.state.faction, Some(SEPIA));

    let save = serde_json::from_value(save_of(&leased, 1, Some(300))).unwrap();
    rig.characters.cases.apply_save(&save).await.unwrap();
    assert_eq!(rig.reputation().await, 300);

    // Offline for the switch, with a save of the old session still queued.
    rig.social
        .change_house(&rig.user, &rig.id.to_string(), "chalk")
        .await
        .unwrap();
    let late = serde_json::from_value(save_of(&leased, 2, Some(300))).unwrap();
    let out = rig.characters.cases.apply_save(&late).await.unwrap();
    assert_eq!(out, SaveOutcome::Applied);
    assert_eq!(rig.faction().await, i64::from(CHALK));
    assert_eq!(rig.reputation().await, 0);
}
