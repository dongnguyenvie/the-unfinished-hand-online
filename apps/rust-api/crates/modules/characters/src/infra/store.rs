//! sqlx: `characters`, `items`, `character_quests`, `character_ledger`, `character_flags`,
//! `pk_kills`, `pk_vendettas`, `mail` and the purge of every characters table. Batches go in as
//! one `jsonb` array read with `jsonb_to_recordset`, so a save is a fixed handful of statements
//! whatever its size (§4.4).

use std::collections::BTreeMap;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rb_game_ticket::mmo::{
    AffixDto, AspectDto, CharacterStateDto, CompanionDto, ItemDto, ItemSource, JourneyDto,
    LedgerEntryDto, LedgerKind, LoadoutDto, LookDto, MailDto, OwnerKind, PkKillDto, Place,
    QuestDto, QuestState, RestDto, TallyDto, VendettaDto,
};
use rb_kernel_db::{Conn, DbError, Tx, first};
use serde_json::{Value, json};
use sqlx::types::Json;
use uuid::Uuid;

use crate::app::{
    CharacterRow, CharacterStore, Lease, NewCharacter, OwnedItem, Purged, RecentPlayer, TradeAbort,
    WornPiece,
};
use crate::domain::DATA_VERSION;

/// Stateless: the connection comes in as a [`Conn`] or a [`Tx`].
pub struct PgStore;

const CHARACTER_COLUMNS: &str = "id, user_id, name, class, look, level, xp, gold, skill_ranks, \
     bonus_points, stat_points, attributes, mastery_level, mastery_xp, mastery_board, loadouts, \
     realm, world_tier, rested_xp, rest, bar, materials, gems, potions, potion_tier, journey, \
     flags, tally, faction, pk_mode, pk_points, pk_decay_s, zone_key, pos_x, pos_z, hp, resource, played_s, \
     lease_epoch, save_seq, created_at, updated_at, deleted_at, wanderer, scraper, companion";

pub(super) const ITEM_COLUMNS: &str = "uid, place, slot, base, rarity, ilvl, quality, affixes, aspect, \
     unique_id, set_id, class, sockets, upgrade, durability, durability_max, bound, source, \
     power_roll, rare_name, reroll_slot, reroll_count";

#[derive(sqlx::FromRow)]
struct CharacterDbRow {
    id: Uuid,
    user_id: Uuid,
    name: String,
    class: String,
    look: Json<LookDto>,
    level: i16,
    xp: i64,
    gold: i64,
    skill_ranks: Json<BTreeMap<String, u8>>,
    bonus_points: i16,
    stat_points: i16,
    attributes: Json<BTreeMap<String, u16>>,
    mastery_level: i16,
    mastery_xp: i64,
    mastery_board: Json<BTreeMap<String, u8>>,
    loadouts: Json<Vec<LoadoutDto>>,
    realm: i16,
    world_tier: i16,
    rested_xp: i64,
    rest: Json<RestDto>,
    bar: Json<Vec<Option<String>>>,
    materials: Json<BTreeMap<String, u32>>,
    gems: Json<BTreeMap<String, u32>>,
    potions: i16,
    potion_tier: i16,
    journey: Json<JourneyDto>,
    flags: Vec<u8>,
    tally: Json<TallyDto>,
    faction: Option<i16>,
    pk_mode: i16,
    pk_points: i16,
    pk_decay_s: i32,
    zone_key: String,
    pos_x: f32,
    pos_z: f32,
    hp: i32,
    resource: i32,
    played_s: i64,
    lease_epoch: i64,
    save_seq: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    deleted_at: Option<DateTime<Utc>>,
    wanderer: bool,
    scraper: bool,
    companion: Json<CompanionDto>,
}

pub(super) fn u16_of(v: i16) -> u16 {
    u16::try_from(v).unwrap_or(0)
}

pub(super) fn u8_of(v: i16) -> u8 {
    u8::try_from(v).unwrap_or(0)
}

pub(super) fn u64_of(v: i64) -> u64 {
    u64::try_from(v).unwrap_or(0)
}

/// u64 → bigint; the domain checks of a save keep every value in range.
pub(super) fn i64_of(v: u64) -> i64 {
    i64::try_from(v).unwrap_or(i64::MAX)
}

/// An item uid → `bigint`: the same 64 bits (two's complement, P26). Uid blocks from 2^23
/// make uids from 2^63, which are stored as negative bigints and read back exactly
/// (migration `characters_item_uids`); [`i64_of`] would clamp them all to one value.
pub fn uid_db(v: u64) -> i64 {
    i64::from_ne_bytes(v.to_ne_bytes())
}

/// `bigint` → item uid, the inverse of [`uid_db`].
pub fn uid_of(v: i64) -> u64 {
    u64::from_ne_bytes(v.to_ne_bytes())
}

impl From<CharacterDbRow> for CharacterRow {
    fn from(r: CharacterDbRow) -> Self {
        Self {
            id: r.id,
            user_id: r.user_id,
            name: r.name,
            class: r.class,
            look: r.look.0,
            realm: u16_of(r.realm),
            state: CharacterStateDto {
                level: u16_of(r.level),
                xp: u64_of(r.xp),
                gold: u64_of(r.gold),
                skill_ranks: r.skill_ranks.0,
                bonus_points: u16_of(r.bonus_points),
                stat_points: u16_of(r.stat_points),
                attributes: r.attributes.0,
                mastery_level: u16_of(r.mastery_level),
                mastery_xp: u64_of(r.mastery_xp),
                mastery_board: r.mastery_board.0,
                loadouts: r.loadouts.0,
                world_tier: u8_of(r.world_tier),
                rested_xp: u64_of(r.rested_xp),
                rest: r.rest.0,
                bar: r.bar.0,
                materials: r.materials.0,
                gems: r.gems.0,
                potions: u16_of(r.potions),
                potion_tier: u8_of(r.potion_tier),
                journey: r.journey.0,
                companion: r.companion.0,
                flags: r.flags,
                tally: r.tally.0,
                faction: r.faction.map(u8_of),
                pk_mode: u8_of(r.pk_mode),
                pk_points: r.pk_points,
                pk_decay_s: u32::try_from(r.pk_decay_s).unwrap_or(0),
                zone_key: r.zone_key,
                pos_x: r.pos_x,
                pos_z: r.pos_z,
                hp: r.hp,
                resource: r.resource,
                played_s: u64_of(r.played_s),
            },
            lease_epoch: u64_of(r.lease_epoch),
            save_seq: u64_of(r.save_seq),
            created_at: r.created_at,
            updated_at: r.updated_at,
            deleted_at: r.deleted_at,
            wanderer: r.wanderer,
            scraper: r.scraper,
        }
    }
}

#[derive(sqlx::FromRow)]
pub(super) struct ItemDbRow {
    uid: i64,
    place: i16,
    slot: i16,
    base: String,
    rarity: i16,
    ilvl: i16,
    quality: i16,
    affixes: Json<Vec<AffixDto>>,
    aspect: Option<Json<AspectDto>>,
    unique_id: Option<String>,
    set_id: Option<String>,
    class: Option<String>,
    sockets: Json<Vec<Option<String>>>,
    upgrade: i16,
    durability: i16,
    durability_max: i16,
    bound: bool,
    source: i16,
    power_roll: Option<i32>,
    rare_name: Option<Vec<i16>>,
    reroll_slot: Option<i16>,
    reroll_count: i16,
}

fn decode_err(what: &str, v: i16) -> DbError {
    DbError::Other(sqlx::Error::Decode(
        format!("items.{what}: unknown value {v}").into(),
    ))
}

impl TryFrom<ItemDbRow> for ItemDto {
    type Error = DbError;

    fn try_from(r: ItemDbRow) -> Result<Self, DbError> {
        Ok(Self {
            uid: uid_of(r.uid),
            place: Place::from_code(r.place).ok_or_else(|| decode_err("place", r.place))?,
            slot: u16_of(r.slot),
            base: r.base,
            rarity: u8_of(r.rarity),
            ilvl: u16_of(r.ilvl),
            quality: u8_of(r.quality),
            affixes: r.affixes.0,
            aspect: r.aspect.map(|a| a.0),
            unique_id: r.unique_id,
            set_id: r.set_id,
            class: r.class,
            sockets: r.sockets.0,
            upgrade: u8_of(r.upgrade),
            durability: u16_of(r.durability),
            durability_max: u16_of(r.durability_max),
            bound: r.bound,
            source: ItemSource::from_code(r.source)
                .ok_or_else(|| decode_err("source", r.source))?,
            power_roll: r.power_roll.and_then(|v| u16::try_from(v).ok()),
            rare_name: r
                .rare_name
                .filter(|v| v.len() == 2)
                .map(|v| [u16_of(v[0]), u16_of(v[1])]),
            reroll_slot: r.reroll_slot.and_then(|v| u8::try_from(v).ok()),
            reroll_count: u8_of(r.reroll_count),
        })
    }
}

fn items_from(rows: Vec<ItemDbRow>) -> Result<Vec<ItemDto>, DbError> {
    rows.into_iter().map(ItemDto::try_from).collect()
}

/// One `jsonb_to_recordset` row of an item.
pub(super) fn item_json(owner_kind: OwnerKind, owner_id: Uuid, it: &ItemDto) -> Value {
    json!({
        "uid": uid_db(it.uid),
        "owner_kind": owner_kind.code(),
        "owner_id": owner_id,
        "place": it.place.code(),
        "slot": it.slot,
        "base": it.base,
        "rarity": it.rarity,
        "ilvl": it.ilvl,
        "quality": it.quality,
        "affixes": it.affixes,
        "aspect": it.aspect,
        "unique_id": it.unique_id,
        "set_id": it.set_id,
        "class": it.class,
        "sockets": it.sockets,
        "upgrade": it.upgrade,
        "durability": it.durability,
        "durability_max": it.durability_max,
        "bound": it.bound,
        "source": it.source.code(),
        "power_roll": it.power_roll,
        "rare_name": it.rare_name,
        "reroll_slot": it.reroll_slot,
        "reroll_count": it.reroll_count,
    })
}

pub(super) const ITEM_RECORD: &str = "r(uid bigint, owner_kind smallint, owner_id uuid, place smallint, \
     slot smallint, base text, rarity smallint, ilvl smallint, quality smallint, affixes jsonb, \
     aspect jsonb, unique_id text, set_id text, class text, sockets jsonb, upgrade smallint, \
     durability smallint, durability_max smallint, bound boolean, source smallint, \
     power_roll integer, rare_name smallint[], reroll_slot smallint, reroll_count smallint)";

pub(super) const ITEM_SELECT: &str = "r.uid, $1, r.owner_kind, r.owner_id, r.place, r.slot, r.base, \
     r.rarity, r.ilvl, r.quality, r.affixes, r.aspect, r.unique_id, r.set_id, r.class, r.sockets, \
     r.upgrade, r.durability, r.durability_max, r.bound, r.source, r.power_roll, r.rare_name, \
     r.reroll_slot, COALESCE(r.reroll_count, 0)";

pub(super) const ITEM_INSERT: &str = "INSERT INTO items AS i (uid, realm, owner_kind, owner_id, place, \
     slot, base, rarity, ilvl, quality, affixes, aspect, unique_id, set_id, class, sockets, \
     upgrade, durability, durability_max, bound, source, power_roll, rare_name, reroll_slot, \
     reroll_count)";

fn ms_time(ms: u64) -> Option<DateTime<Utc>> {
    DateTime::from_timestamp_millis(i64_of(ms))
}

pub(super) fn time_ms(t: DateTime<Utc>) -> u64 {
    u64_of(t.timestamp_millis())
}

#[derive(sqlx::FromRow)]
struct QuestRow {
    quest: String,
    state: i16,
    stage: i16,
    counters: Vec<i16>,
    completions: i32,
    available_at: Option<DateTime<Utc>>,
}

#[derive(sqlx::FromRow)]
struct PkRow {
    killer: Uuid,
    victim: Uuid,
    zone_key: String,
    lawful: bool,
    reason: i16,
    at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct MailRow {
    id: Uuid,
    kind: i16,
    gold: i64,
    r#ref: Option<String>,
    expires_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct MailItemRow {
    owner_id: Uuid,
    #[sqlx(flatten)]
    item: ItemDbRow,
}

#[derive(sqlx::FromRow)]
struct VendettaRow {
    id: Uuid,
    target: Uuid,
    until: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct LeaseRow {
    user_id: Uuid,
    realm: i16,
    lease_epoch: i64,
    save_seq: i64,
}

/// Written into the SQL: the index `character_ledger_loot` is for this kind only.
const PK_LOOT: i16 = LedgerKind::PkLoot.code();

pub(super) fn uids(v: &[u64]) -> Vec<i64> {
    v.iter().copied().map(uid_db).collect()
}

#[async_trait]
impl CharacterStore for PgStore {
    async fn count_live(&self, conn: Conn<'_>, user: Uuid, realm: u16) -> Result<i64, DbError> {
        let mut g = conn.acquire().await?;
        let (n,): (i64,) = sqlx::query_as(
            "SELECT count(*) FROM characters WHERE user_id = $1 AND realm = $2 \
             AND deleted_at IS NULL",
        )
        .bind(user)
        .bind(realm as i16)
        .fetch_one(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(n)
    }

    async fn max_level(&self, conn: Conn<'_>, user: Uuid, realm: u16) -> Result<u16, DbError> {
        let mut g = conn.acquire().await?;
        let (n,): (i16,) = sqlx::query_as(
            "SELECT COALESCE(MAX(level), 0)::smallint FROM characters WHERE user_id = $1 \
             AND realm = $2 AND deleted_at IS NULL",
        )
        .bind(user)
        .bind(realm as i16)
        .fetch_one(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(u16_of(n))
    }

    async fn insert(&self, tx: &mut Tx<'_>, c: &NewCharacter<'_>) -> Result<(), DbError> {
        let s = c.state;
        sqlx::query(
            "INSERT INTO characters (id, user_id, name, name_key, class, look, level, xp, gold, \
             skill_ranks, bonus_points, stat_points, attributes, mastery_level, mastery_xp, \
             mastery_board, loadouts, realm, world_tier, rested_xp, bar, materials, potions, \
             potion_tier, journey, flags, tally, faction, pk_mode, pk_points, pk_decay_s, \
             zone_key, pos_x, pos_z, hp, resource, played_s, data_version, rest, gems, companion) \
             VALUES ($1, $2, $3, \
             $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21, \
             $22, $23, $24, $25, $26, $27, $28, $29, $30, $31, $32, $33, $34, $35, $36, $37, $38, $39, $40, $41)",
        )
        .bind(c.id)
        .bind(c.user_id)
        .bind(c.name)
        .bind(c.name_key)
        .bind(c.class)
        .bind(Json(c.look))
        .bind(s.level as i16)
        .bind(i64_of(s.xp))
        .bind(i64_of(s.gold))
        .bind(Json(&s.skill_ranks))
        .bind(s.bonus_points as i16)
        .bind(s.stat_points as i16)
        .bind(Json(&s.attributes))
        .bind(s.mastery_level as i16)
        .bind(i64_of(s.mastery_xp))
        .bind(Json(&s.mastery_board))
        .bind(Json(&s.loadouts))
        .bind(c.realm as i16)
        .bind(i16::from(s.world_tier))
        .bind(i64_of(s.rested_xp))
        .bind(Json(&s.bar))
        .bind(Json(&s.materials))
        .bind(s.potions as i16)
        .bind(i16::from(s.potion_tier))
        .bind(Json(&s.journey))
        .bind(&s.flags)
        .bind(Json(&s.tally))
        .bind(s.faction.map(i16::from))
        .bind(i16::from(s.pk_mode))
        .bind(s.pk_points)
        .bind(i32::try_from(s.pk_decay_s).unwrap_or(i32::MAX))
        .bind(&s.zone_key)
        .bind(s.pos_x)
        .bind(s.pos_z)
        .bind(s.hp)
        .bind(s.resource)
        .bind(i64_of(s.played_s))
        .bind(DATA_VERSION)
        .bind(Json(&s.rest))
        .bind(Json(&s.gems))
        .bind(Json(&s.companion))
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn list(&self, conn: Conn<'_>, user: Uuid) -> Result<Vec<CharacterRow>, DbError> {
        let mut g = conn.acquire().await?;
        let rows: Vec<CharacterDbRow> = sqlx::query_as(&format!(
            "SELECT {CHARACTER_COLUMNS} FROM characters WHERE user_id = $1 \
             AND deleted_at IS NULL ORDER BY created_at, id"
        ))
        .bind(user)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn worn(&self, conn: Conn<'_>, user: Uuid) -> Result<Vec<WornPiece>, DbError> {
        let mut g = conn.acquire().await?;
        // Equip slots helm 0 … boots 4, mainhand 8, offhand 9 (`EQUIP_SLOTS`).
        type Row = (Uuid, i16, String, Option<String>, i16, i16, i16);
        let rows: Vec<Row> = sqlx::query_as(
            "SELECT i.owner_id, i.slot, i.base, i.unique_id, i.rarity, i.ilvl, i.upgrade \
             FROM items i JOIN characters c ON c.id = i.owner_id AND c.realm = i.realm \
             WHERE c.user_id = $1 AND c.deleted_at IS NULL AND i.owner_kind = 0 \
             AND i.place = 1 AND i.slot IN (0, 1, 2, 3, 4, 8, 9)",
        )
        .bind(user)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows
            .into_iter()
            .map(
                |(character, slot, base, unique, rarity, ilvl, upgrade)| WornPiece {
                    character,
                    slot: u16_of(slot),
                    base,
                    unique,
                    rarity: u8_of(rarity),
                    ilvl: u16_of(ilvl),
                    upgrade: u8_of(upgrade),
                },
            )
            .collect())
    }

    async fn get(
        &self,
        conn: Conn<'_>,
        id: Uuid,
        user: Uuid,
    ) -> Result<Option<CharacterRow>, DbError> {
        let sql = format!(
            "SELECT {CHARACTER_COLUMNS} FROM characters WHERE id = $1 AND user_id = $2 \
             AND deleted_at IS NULL"
        );
        let row: Option<CharacterDbRow> =
            first(conn, sqlx::query_as(&sql).bind(id).bind(user)).await?;
        Ok(row.map(Into::into))
    }

    async fn all_of(&self, conn: Conn<'_>, user: Uuid) -> Result<Vec<CharacterRow>, DbError> {
        let mut g = conn.acquire().await?;
        let rows: Vec<CharacterDbRow> = sqlx::query_as(&format!(
            "SELECT {CHARACTER_COLUMNS} FROM characters WHERE user_id = $1 ORDER BY created_at, id"
        ))
        .bind(user)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn lock(
        &self,
        tx: &mut Tx<'_>,
        id: Uuid,
        user: Uuid,
    ) -> Result<Option<CharacterRow>, DbError> {
        let row: Option<CharacterDbRow> = sqlx::query_as(&format!(
            "SELECT {CHARACTER_COLUMNS} FROM characters WHERE id = $1 AND user_id = $2 \
             AND deleted_at IS NULL FOR UPDATE"
        ))
        .bind(id)
        .bind(user)
        .fetch_optional(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(row.map(Into::into))
    }

    async fn lock_lease(&self, tx: &mut Tx<'_>, id: Uuid) -> Result<Option<Lease>, DbError> {
        let row: Option<LeaseRow> = sqlx::query_as(
            "SELECT user_id, realm, lease_epoch, save_seq FROM characters WHERE id = $1 \
             AND deleted_at IS NULL FOR UPDATE",
        )
        .bind(id)
        .fetch_optional(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(row.map(|r| Lease {
            user_id: r.user_id,
            realm: u16_of(r.realm),
            lease_epoch: u64_of(r.lease_epoch),
            save_seq: u64_of(r.save_seq),
        }))
    }

    async fn soft_delete(
        &self,
        tx: &mut Tx<'_>,
        id: Uuid,
        user: Uuid,
        now: DateTime<Utc>,
    ) -> Result<bool, DbError> {
        let r = sqlx::query(
            "UPDATE characters SET deleted_at = $3, updated_at = $3 WHERE id = $1 \
             AND user_id = $2 AND deleted_at IS NULL",
        )
        .bind(id)
        .bind(user)
        .bind(now)
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(r.rows_affected() == 1)
    }

    async fn name_free(&self, conn: Conn<'_>, name_key: &str) -> Result<bool, DbError> {
        let mut g = conn.acquire().await?;
        let (taken,): (bool,) = sqlx::query_as(
            "SELECT EXISTS (SELECT 1 FROM characters WHERE name_key = $1 AND deleted_at IS NULL)",
        )
        .bind(name_key)
        .fetch_one(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(!taken)
    }

    async fn write_state(
        &self,
        tx: &mut Tx<'_>,
        id: Uuid,
        epoch: u64,
        seq: Option<u64>,
        s: &CharacterStateDto,
    ) -> Result<bool, DbError> {
        // Not `faction`: the house is `rb_mod_social`'s (`set_faction`), and `s` holds it as the
        // session loaded it, which may be older (§11.4).
        let r = sqlx::query(
            "UPDATE characters SET level = $4, xp = $5, gold = $6, skill_ranks = $7, \
             bonus_points = $8, stat_points = $9, attributes = $10, mastery_level = $11, \
             mastery_xp = $12, mastery_board = $13, loadouts = $14, world_tier = $15, \
             rested_xp = $16, bar = $17, materials = $18, potions = $19, potion_tier = $20, \
             journey = $21, flags = $22, tally = $23, pk_mode = $24, pk_points = $25, \
             pk_decay_s = $26, zone_key = $27, pos_x = $28, pos_z = $29, hp = $30, \
             resource = $31, played_s = $32, rest = $33, gems = $34, companion = $35, \
             save_seq = COALESCE($3, save_seq), updated_at = now() \
             WHERE id = $1 AND lease_epoch = $2 AND ($3::bigint IS NULL OR save_seq < $3) \
             AND deleted_at IS NULL",
        )
        .bind(id)
        .bind(i64_of(epoch))
        .bind(seq.map(i64_of))
        .bind(s.level as i16)
        .bind(i64_of(s.xp))
        .bind(i64_of(s.gold))
        .bind(Json(&s.skill_ranks))
        .bind(s.bonus_points as i16)
        .bind(s.stat_points as i16)
        .bind(Json(&s.attributes))
        .bind(s.mastery_level as i16)
        .bind(i64_of(s.mastery_xp))
        .bind(Json(&s.mastery_board))
        .bind(Json(&s.loadouts))
        .bind(i16::from(s.world_tier))
        .bind(i64_of(s.rested_xp))
        .bind(Json(&s.bar))
        .bind(Json(&s.materials))
        .bind(s.potions as i16)
        .bind(i16::from(s.potion_tier))
        .bind(Json(&s.journey))
        .bind(&s.flags)
        .bind(Json(&s.tally))
        .bind(i16::from(s.pk_mode))
        .bind(s.pk_points)
        .bind(i32::try_from(s.pk_decay_s).unwrap_or(i32::MAX))
        .bind(&s.zone_key)
        .bind(s.pos_x)
        .bind(s.pos_z)
        .bind(s.hp)
        .bind(s.resource)
        .bind(i64_of(s.played_s))
        .bind(Json(&s.rest))
        .bind(Json(&s.gems))
        .bind(Json(&s.companion))
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(r.rows_affected() == 1)
    }

    async fn bump_epoch(&self, tx: &mut Tx<'_>, id: Uuid) -> Result<u64, DbError> {
        let (e,): (i64,) = sqlx::query_as(
            "UPDATE characters SET lease_epoch = lease_epoch + 1, save_seq = 0, \
             updated_at = now() WHERE id = $1 RETURNING lease_epoch",
        )
        .bind(id)
        .fetch_one(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(u64_of(e))
    }

    async fn upsert_items(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        user: Uuid,
        realm: u16,
        items: &[OwnedItem<'_>],
        take: &[u64],
    ) -> Result<Vec<u64>, DbError> {
        if items.is_empty() {
            return Ok(Vec::new());
        }
        let rows: Vec<Value> = items
            .iter()
            .map(|o| item_json(o.owner_kind, o.owner_id, o.item))
            .collect();
        // The stored row is updated only when it is the character's or its account stash's
        // (same realm), or it is a taken uid (trade, PK loot) out of another character or
        // stash; escrow and mail rows never move here.
        let sql = format!(
            "{ITEM_INSERT} SELECT {ITEM_SELECT} FROM jsonb_to_recordset($2) AS {ITEM_RECORD} \
             ON CONFLICT (uid) DO UPDATE SET owner_kind = EXCLUDED.owner_kind, \
             owner_id = EXCLUDED.owner_id, place = EXCLUDED.place, slot = EXCLUDED.slot, \
             base = EXCLUDED.base, rarity = EXCLUDED.rarity, ilvl = EXCLUDED.ilvl, \
             quality = EXCLUDED.quality, affixes = EXCLUDED.affixes, aspect = EXCLUDED.aspect, \
             unique_id = EXCLUDED.unique_id, set_id = EXCLUDED.set_id, class = EXCLUDED.class, \
             sockets = EXCLUDED.sockets, upgrade = EXCLUDED.upgrade, \
             durability = EXCLUDED.durability, durability_max = EXCLUDED.durability_max, \
             bound = EXCLUDED.bound, \
             power_roll = EXCLUDED.power_roll, rare_name = EXCLUDED.rare_name, \
             reroll_slot = EXCLUDED.reroll_slot, reroll_count = EXCLUDED.reroll_count \
             WHERE i.realm = EXCLUDED.realm AND ((i.owner_kind = 0 AND i.owner_id = $3) \
             OR (i.owner_kind = 1 AND i.owner_id = $4) \
             OR (i.uid = ANY($5) AND i.owner_kind IN (0, 1) AND NOT i.bound)) \
             RETURNING uid"
        );
        let written: Vec<(i64,)> = sqlx::query_as(&sql)
            .bind(realm as i16)
            .bind(Json(rows))
            .bind(character)
            .bind(user)
            .bind(uids(take))
            .fetch_all(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(written.into_iter().map(|(u,)| uid_of(u)).collect())
    }

    async fn taken_later(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        takes: &[(u64, String)],
    ) -> Result<Vec<u64>, DbError> {
        if takes.is_empty() {
            return Ok(Vec::new());
        }
        let (list, refs): (Vec<u64>, Vec<&str>) =
            takes.iter().map(|(u, r)| (*u, r.as_str())).unzip();
        let list = uids(&list);
        // The lock first: the check must see what a save that held a row committed.
        sqlx::query("SELECT 1 FROM items WHERE uid = ANY($1) ORDER BY uid FOR UPDATE")
            .bind(&list)
            .execute(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        let rows: Vec<(i64,)> = sqlx::query_as(&format!(
            "SELECT t.uid FROM unnest($2::bigint[], $3::text[]) AS t(uid, ref) \
             WHERE EXISTS (SELECT 1 FROM character_ledger l WHERE l.item_uid = t.uid \
               AND l.kind = {PK_LOOT} AND l.character_id <> $1 \
               AND left(l.ref, 13) COLLATE \"C\" > left(t.ref, 13) COLLATE \"C\")"
        ))
        .bind(character)
        .bind(&list)
        .bind(refs)
        .fetch_all(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows.into_iter().map(|(u,)| uid_of(u)).collect())
    }

    async fn adopt_items(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        realm: u16,
        list: &[u64],
    ) -> Result<(), DbError> {
        sqlx::query(
            "UPDATE items SET owner_kind = 0, owner_id = $1 WHERE uid = ANY($2) AND realm = $3 \
             AND owner_kind IN (0, 1) AND NOT bound",
        )
        .bind(character)
        .bind(uids(list))
        .bind(realm as i16)
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn looted_by_others(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        list: &[u64],
    ) -> Result<Vec<u64>, DbError> {
        let rows: Vec<(i64,)> = sqlx::query_as(&format!(
            "SELECT i.uid FROM items i WHERE i.uid = ANY($2) AND EXISTS (\
               SELECT 1 FROM character_ledger l WHERE l.item_uid = i.uid \
               AND l.kind = {PK_LOOT} AND l.character_id <> $1 \
               AND ((i.owner_kind = 0 AND i.owner_id = l.character_id) \
                 OR length(l.ref) = 13 OR right(l.ref, 36) = $1::text))"
        ))
        .bind(character)
        .bind(uids(list))
        .fetch_all(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows.into_iter().map(|(u,)| uid_of(u)).collect())
    }

    async fn delete_missing_items(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        user: Uuid,
        realm: u16,
        keep: &[u64],
    ) -> Result<u64, DbError> {
        let r = sqlx::query(
            "DELETE FROM items WHERE ((owner_kind = 0 AND owner_id = $1) \
             OR (owner_kind = 1 AND owner_id = $2 AND realm = $3)) AND NOT (uid = ANY($4))",
        )
        .bind(character)
        .bind(user)
        .bind(realm as i16)
        .bind(uids(keep))
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(r.rows_affected())
    }

    async fn insert_items(
        &self,
        tx: &mut Tx<'_>,
        realm: u16,
        owner_kind: OwnerKind,
        owner: Uuid,
        items: &[ItemDto],
    ) -> Result<(), DbError> {
        if items.is_empty() {
            return Ok(());
        }
        let rows: Vec<Value> = items
            .iter()
            .map(|it| item_json(owner_kind, owner, it))
            .collect();
        sqlx::query(&format!(
            "{ITEM_INSERT} SELECT {ITEM_SELECT} FROM jsonb_to_recordset($2) AS {ITEM_RECORD}"
        ))
        .bind(realm as i16)
        .bind(Json(rows))
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn upsert_quests(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        quests: &[QuestDto],
    ) -> Result<(), DbError> {
        if quests.is_empty() {
            return Ok(());
        }
        let rows: Vec<Value> = quests
            .iter()
            .map(|q| {
                json!({
                    "quest": q.quest,
                    "state": q.state.code(),
                    "stage": q.stage,
                    "counters": q.counters,
                    "completions": q.completions,
                    "available_at": q.available_unix_ms.and_then(ms_time),
                })
            })
            .collect();
        sqlx::query(
            "INSERT INTO character_quests (character_id, quest, state, stage, counters, \
             completions, available_at, updated_at) SELECT $1, r.quest, r.state, r.stage, \
             r.counters, r.completions, r.available_at, now() FROM jsonb_to_recordset($2) AS \
             r(quest text, state smallint, stage smallint, counters smallint[], \
             completions integer, available_at timestamptz) \
             ON CONFLICT (character_id, quest) DO UPDATE SET state = EXCLUDED.state, \
             stage = EXCLUDED.stage, counters = EXCLUDED.counters, \
             completions = EXCLUDED.completions, available_at = EXCLUDED.available_at, \
             updated_at = now()",
        )
        .bind(character)
        .bind(Json(rows))
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn append_ledger(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        epoch: u64,
        seq: u64,
        entries: &[LedgerEntryDto],
    ) -> Result<(), DbError> {
        if entries.is_empty() {
            return Ok(());
        }
        let rows: Vec<Value> = entries
            .iter()
            .map(|e| {
                json!({
                    "kind": e.kind.code(),
                    "amount": e.amount,
                    "item_uid": e.item_uid.map(uid_db),
                    "ref": e.reference,
                })
            })
            .collect();
        sqlx::query(
            "INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref) \
             SELECT $1, $2, $3, r.kind, r.amount, r.item_uid, r.ref FROM jsonb_to_recordset($4) \
             AS r(kind smallint, amount bigint, item_uid bigint, ref text)",
        )
        .bind(character)
        .bind(i64_of(epoch))
        .bind(i64_of(seq))
        .bind(Json(rows))
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn insert_pk_kills(&self, tx: &mut Tx<'_>, kills: &[PkKillDto]) -> Result<(), DbError> {
        if kills.is_empty() {
            return Ok(());
        }
        let rows: Vec<Value> = kills
            .iter()
            .map(|k| {
                json!({
                    "killer": k.killer,
                    "victim": k.victim,
                    "zone_key": k.zone_key,
                    "lawful": k.lawful,
                    "reason": k.reason,
                    "at": ms_time(k.at_unix_ms),
                })
            })
            .collect();
        sqlx::query(
            "INSERT INTO pk_kills (killer, victim, zone_key, lawful, reason, at) \
             SELECT r.killer, r.victim, r.zone_key, r.lawful, r.reason, r.at \
             FROM jsonb_to_recordset($1) AS r(killer uuid, victim uuid, zone_key text, \
             lawful boolean, reason smallint, at timestamptz)",
        )
        .bind(Json(rows))
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn put_vendettas(
        &self,
        tx: &mut Tx<'_>,
        hunter: Uuid,
        live: &[VendettaDto],
    ) -> Result<(), DbError> {
        let rows: Vec<Value> = live
            .iter()
            .map(|v| {
                json!({
                    "id": v.id,
                    "target": v.target,
                    "until": ms_time(v.until_unix_ms),
                })
            })
            .collect();
        sqlx::query(
            "UPDATE pk_vendettas SET done = true WHERE hunter = $1 AND done = false \
             AND id NOT IN (SELECT r.id FROM jsonb_to_recordset($2) AS r(id uuid))",
        )
        .bind(hunter)
        .bind(Json(rows.clone()))
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        if rows.is_empty() {
            return Ok(());
        }
        sqlx::query(
            "INSERT INTO pk_vendettas (id, hunter, target, until) \
             SELECT r.id, $1, r.target, r.until \
             FROM jsonb_to_recordset($2) AS r(id uuid, target uuid, until timestamptz) \
             ON CONFLICT (id) DO UPDATE SET until = EXCLUDED.until \
             WHERE pk_vendettas.hunter = EXCLUDED.hunter",
        )
        .bind(hunter)
        .bind(Json(rows))
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn insert_arena_result(
        &self,
        tx: &mut Tx<'_>,
        match_id: Uuid,
        bracket: u8,
        winner: Option<u8>,
    ) -> Result<bool, DbError> {
        let res = sqlx::query(
            "INSERT INTO arena_results (match_id, bracket, winner) VALUES ($1, $2, $3) \
             ON CONFLICT (match_id) DO NOTHING",
        )
        .bind(match_id)
        .bind(i16::from(bracket))
        .bind(winner.map(i16::from))
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(res.rows_affected() > 0)
    }

    async fn lock_arena_rating(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        bracket: u8,
    ) -> Result<Option<i32>, DbError> {
        sqlx::query(
            "INSERT INTO arena_ratings (character_id, bracket) \
             SELECT id, $2 FROM characters WHERE id = $1 AND deleted_at IS NULL \
             ON CONFLICT (character_id, bracket) DO NOTHING",
        )
        .bind(character)
        .bind(i16::from(bracket))
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        let row: Option<(i32,)> = sqlx::query_as(
            "SELECT rating FROM arena_ratings WHERE character_id = $1 AND bracket = $2 FOR UPDATE",
        )
        .bind(character)
        .bind(i16::from(bracket))
        .fetch_optional(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(row.map(|r| r.0))
    }

    async fn write_arena_rating(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        bracket: u8,
        rating: i32,
        won: Option<bool>,
    ) -> Result<(), DbError> {
        sqlx::query(
            "UPDATE arena_ratings SET rating = $3, wins = wins + $4, losses = losses + $5 \
             WHERE character_id = $1 AND bracket = $2",
        )
        .bind(character)
        .bind(i16::from(bracket))
        .bind(rating)
        .bind(i32::from(won == Some(true)))
        .bind(i32::from(won == Some(false)))
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn arena_rating(
        &self,
        conn: Conn<'_>,
        character: Uuid,
        bracket: u8,
    ) -> Result<Option<(i32, i32, i32)>, DbError> {
        let mut g = conn.acquire().await?;
        sqlx::query_as(
            "SELECT rating, wins, losses FROM arena_ratings \
             WHERE character_id = $1 AND bracket = $2",
        )
        .bind(character)
        .bind(i16::from(bracket))
        .fetch_optional(&mut *g)
        .await
        .map_err(DbError::from_sqlx)
    }

    async fn save_refused(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        epoch: u64,
        seq: u64,
    ) -> Result<bool, DbError> {
        sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM character_flags \
             WHERE character_id = $1 AND epoch = $2 AND seq = $3)",
        )
        .bind(character)
        .bind(i64_of(epoch))
        .bind(i64_of(seq))
        .fetch_one(tx.executor())
        .await
        .map_err(DbError::from_sqlx)
    }

    async fn trade_aborts(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        epoch: u64,
    ) -> Result<Vec<TradeAbort>, DbError> {
        let rows: Vec<(i64, i64, Vec<i64>, i64)> = sqlx::query_as(
            "SELECT trade_seq, trade_id, strip, gold_in FROM trade_aborts \
             WHERE character_id = $1 AND epoch = $2",
        )
        .bind(character)
        .bind(i64_of(epoch))
        .fetch_all(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows
            .into_iter()
            .map(|(seq, id, strip, gold)| TradeAbort {
                character,
                epoch,
                trade_seq: u64_of(seq),
                trade_id: u64_of(id),
                strip: strip.into_iter().map(uid_of).collect(),
                gold_in: u64_of(gold),
            })
            .collect())
    }

    async fn abort_trade(
        &self,
        tx: &mut Tx<'_>,
        a: &TradeAbort,
        realm: u16,
        gave: &[u64],
        gold_out: u64,
        reason: &str,
    ) -> Result<Option<Option<Uuid>>, DbError> {
        let mail = (!gave.is_empty() || gold_out > 0).then(Uuid::now_v7);
        let r = sqlx::query(
            "INSERT INTO trade_aborts (character_id, epoch, trade_seq, trade_id, strip, gold_in, \
             mail_id, reason) VALUES ($1, $2, $3, $4, $5, $6, $7, $8) ON CONFLICT DO NOTHING",
        )
        .bind(a.character)
        .bind(i64_of(a.epoch))
        .bind(i64_of(a.trade_seq))
        .bind(i64_of(a.trade_id))
        .bind(uids(&a.strip))
        .bind(i64_of(a.gold_in))
        .bind(mail)
        .bind(reason)
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        if r.rows_affected() == 0 {
            return Ok(None);
        }
        if let Some(mail) = mail {
            // Kind 3 (refund), 30 days like every mail (§13.7).
            sqlx::query(
                "INSERT INTO mail (id, realm, character_id, kind, gold, ref, expires_at) \
                 VALUES ($1, $2, $3, 3, $4, $5, now() + interval '30 days')",
            )
            .bind(mail)
            .bind(realm as i16)
            .bind(a.character)
            .bind(i64_of(gold_out))
            .bind(format!("trade:{}", a.trade_id))
            .execute(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
            sqlx::query(
                "UPDATE items i SET owner_kind = 3, owner_id = $2, place = 0, slot = n.k \
                 FROM (SELECT uid, (row_number() OVER (ORDER BY uid) - 1)::smallint AS k \
                 FROM items WHERE owner_kind = 0 AND owner_id = $1 AND uid = ANY($3)) n \
                 WHERE i.uid = n.uid",
            )
            .bind(a.character)
            .bind(mail)
            .bind(uids(gave))
            .execute(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        }
        Ok(Some(mail))
    }

    async fn owned_of(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        list: &[u64],
    ) -> Result<Vec<u64>, DbError> {
        let rows: Vec<(i64,)> = sqlx::query_as(
            "SELECT uid FROM items WHERE owner_kind = 0 AND owner_id = $1 AND uid = ANY($2)",
        )
        .bind(character)
        .bind(uids(list))
        .fetch_all(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows.into_iter().map(|(u,)| uid_of(u)).collect())
    }

    async fn flag(
        &self,
        conn: Conn<'_>,
        character: Uuid,
        epoch: u64,
        seq: u64,
        reason: &str,
        detail: Value,
    ) -> Result<(), DbError> {
        let mut g = conn.acquire().await?;
        sqlx::query(
            "INSERT INTO character_flags (character_id, epoch, seq, reason, detail) \
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(character)
        .bind(i64_of(epoch))
        .bind(i64_of(seq))
        .bind(reason)
        .bind(Json(detail))
        .execute(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn items_of(&self, conn: Conn<'_>, character: Uuid) -> Result<Vec<ItemDto>, DbError> {
        let mut g = conn.acquire().await?;
        let rows: Vec<ItemDbRow> = sqlx::query_as(&format!(
            "SELECT {ITEM_COLUMNS} FROM items WHERE owner_kind = 0 AND owner_id = $1 \
             ORDER BY place, slot"
        ))
        .bind(character)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        items_from(rows)
    }

    async fn stash_of(
        &self,
        conn: Conn<'_>,
        user: Uuid,
        realm: u16,
    ) -> Result<Vec<ItemDto>, DbError> {
        let mut g = conn.acquire().await?;
        let rows: Vec<ItemDbRow> = sqlx::query_as(&format!(
            "SELECT {ITEM_COLUMNS} FROM items WHERE owner_kind = 1 AND owner_id = $1 \
             AND realm = $2 ORDER BY slot"
        ))
        .bind(user)
        .bind(realm as i16)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        items_from(rows)
    }

    async fn quests_of(&self, conn: Conn<'_>, character: Uuid) -> Result<Vec<QuestDto>, DbError> {
        let mut g = conn.acquire().await?;
        let rows: Vec<QuestRow> = sqlx::query_as(
            "SELECT quest, state, stage, counters, completions, available_at \
             FROM character_quests WHERE character_id = $1 ORDER BY quest",
        )
        .bind(character)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        rows.into_iter()
            .map(|r| {
                Ok(QuestDto {
                    state: QuestState::from_code(r.state).ok_or_else(|| {
                        DbError::Other(sqlx::Error::Decode(
                            format!("character_quests.state: unknown value {}", r.state).into(),
                        ))
                    })?,
                    quest: r.quest,
                    stage: u16_of(r.stage),
                    counters: r.counters,
                    completions: u32::try_from(r.completions).unwrap_or(0),
                    available_unix_ms: r.available_at.map(time_ms),
                })
            })
            .collect()
    }

    async fn open_mail(&self, conn: Conn<'_>, character: Uuid) -> Result<Vec<MailDto>, DbError> {
        let mut g = conn.acquire().await?;
        let mails: Vec<MailRow> = sqlx::query_as(
            "SELECT id, kind, gold, ref, expires_at FROM mail WHERE character_id = $1 \
             AND claimed_at IS NULL ORDER BY created_at, id",
        )
        .bind(character)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        if mails.is_empty() {
            return Ok(Vec::new());
        }
        let ids: Vec<Uuid> = mails.iter().map(|m| m.id).collect();
        let rows: Vec<MailItemRow> = sqlx::query_as(&format!(
            "SELECT owner_id, {ITEM_COLUMNS} FROM items WHERE owner_kind = 3 \
             AND owner_id = ANY($1) ORDER BY slot"
        ))
        .bind(&ids)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        let mut by_mail: BTreeMap<Uuid, Vec<ItemDto>> = BTreeMap::new();
        for r in rows {
            by_mail
                .entry(r.owner_id)
                .or_default()
                .push(ItemDto::try_from(r.item)?);
        }
        Ok(mails
            .into_iter()
            .map(|m| MailDto {
                id: m.id.hyphenated().to_string(),
                kind: u8_of(m.kind),
                gold: u64_of(m.gold),
                items: by_mail.remove(&m.id).unwrap_or_default(),
                reference: m.r#ref,
                expires_unix_ms: time_ms(m.expires_at),
            })
            .collect())
    }

    async fn count_open_mail(&self, conn: Conn<'_>, character: Uuid) -> Result<i64, DbError> {
        let mut g = conn.acquire().await?;
        let (n,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM mail WHERE character_id = $1 AND claimed_at IS NULL \
             AND expires_at > now()",
        )
        .bind(character)
        .fetch_one(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(n)
    }

    async fn vendettas_of(
        &self,
        conn: Conn<'_>,
        character: Uuid,
    ) -> Result<Vec<VendettaDto>, DbError> {
        let mut g = conn.acquire().await?;
        let rows: Vec<VendettaRow> = sqlx::query_as(
            "SELECT id, target, until FROM pk_vendettas WHERE hunter = $1 AND done = false \
             ORDER BY created_at",
        )
        .bind(character)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows
            .into_iter()
            .map(|r| VendettaDto {
                id: r.id.hyphenated().to_string(),
                target: r.target.hyphenated().to_string(),
                until_unix_ms: time_ms(r.until),
            })
            .collect())
    }

    async fn pk_history(&self, conn: Conn<'_>, character: Uuid) -> Result<Vec<PkKillDto>, DbError> {
        let mut g = conn.acquire().await?;
        let rows: Vec<PkRow> = sqlx::query_as(
            "SELECT killer, victim, zone_key, lawful, reason, at FROM pk_kills \
             WHERE killer = $1 OR victim = $1 ORDER BY at, id",
        )
        .bind(character)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows
            .into_iter()
            .map(|r| PkKillDto {
                killer: r.killer.hyphenated().to_string(),
                victim: r.victim.hyphenated().to_string(),
                zone_key: r.zone_key,
                lawful: r.lawful,
                reason: u8_of(r.reason),
                at_unix_ms: time_ms(r.at),
            })
            .collect())
    }

    async fn purge_user(&self, tx: &mut Tx<'_>, user: Uuid) -> Result<Purged, DbError> {
        let chars: Vec<(Uuid,)> = sqlx::query_as("SELECT id FROM characters WHERE user_id = $1")
            .bind(user)
            .fetch_all(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        let chars: Vec<Uuid> = chars.into_iter().map(|(c,)| c).collect();
        let items = sqlx::query(
            "DELETE FROM items WHERE (owner_kind = 0 AND owner_id = ANY($1)) \
             OR (owner_kind = 1 AND owner_id = $2) \
             OR (owner_kind = 2 AND owner_id IN (SELECT id FROM market_listings \
                 WHERE seller = ANY($1))) \
             OR (owner_kind = 3 AND owner_id IN (SELECT id FROM mail WHERE character_id = ANY($1)))",
        )
        .bind(&chars)
        .bind(user)
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?
        .rows_affected();
        for sql in [
            "DELETE FROM mail WHERE character_id = ANY($1)",
            "DELETE FROM market_listings WHERE seller = ANY($1)",
            "DELETE FROM ladder_entries WHERE character_id = ANY($1)",
            "DELETE FROM character_ledger WHERE character_id = ANY($1)",
            "DELETE FROM character_flags WHERE character_id = ANY($1)",
            "DELETE FROM character_hourly WHERE character_id = ANY($1)",
            "DELETE FROM pk_kills WHERE killer = ANY($1) OR victim = ANY($1)",
            "DELETE FROM pk_vendettas WHERE hunter = ANY($1) OR target = ANY($1)",
            "DELETE FROM arena_ratings WHERE character_id = ANY($1)",
            // character_quests goes with its character (ON DELETE CASCADE).
            "DELETE FROM characters WHERE id = ANY($1)",
        ] {
            sqlx::query(sql)
                .bind(&chars)
                .execute(tx.executor())
                .await
                .map_err(DbError::from_sqlx)?;
        }
        Ok(Purged {
            characters: chars.len() as u64,
            items,
        })
    }

    async fn get_by_id(&self, conn: Conn<'_>, id: Uuid) -> Result<Option<CharacterRow>, DbError> {
        let mut g = conn.acquire().await?;
        let sql = format!(
            "SELECT {CHARACTER_COLUMNS} FROM characters WHERE id = $1 AND deleted_at IS NULL"
        );
        let row: Option<CharacterDbRow> = sqlx::query_as(&sql)
            .bind(id)
            .fetch_optional(&mut *g)
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(row.map(CharacterRow::from))
    }

    async fn get_by_ids(&self, conn: Conn<'_>, ids: &[Uuid]) -> Result<Vec<CharacterRow>, DbError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut g = conn.acquire().await?;
        let sql = format!(
            "SELECT {CHARACTER_COLUMNS} FROM characters WHERE id = ANY($1) AND deleted_at IS NULL"
        );
        let rows: Vec<CharacterDbRow> = sqlx::query_as(&sql)
            .bind(ids)
            .fetch_all(&mut *g)
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(rows.into_iter().map(CharacterRow::from).collect())
    }

    async fn get_by_name_key(
        &self,
        conn: Conn<'_>,
        name_key: &str,
    ) -> Result<Option<CharacterRow>, DbError> {
        let mut g = conn.acquire().await?;
        let sql = format!(
            "SELECT {CHARACTER_COLUMNS} FROM characters WHERE name_key = $1 AND deleted_at IS NULL"
        );
        let row: Option<CharacterDbRow> = sqlx::query_as(&sql)
            .bind(name_key)
            .fetch_optional(&mut *g)
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(row.map(CharacterRow::from))
    }

    async fn recent_players(
        &self,
        conn: Conn<'_>,
        since: DateTime<Utc>,
        limit: i64,
    ) -> Result<Vec<RecentPlayer>, DbError> {
        let mut g = conn.acquire().await?;
        let rows: Vec<(Uuid, i16, i16, String, f32, f32)> = sqlx::query_as(
            "SELECT id, realm, level, zone_key, pos_x, pos_z FROM characters \
             WHERE updated_at > $1 AND deleted_at IS NULL AND NOT wanderer \
             ORDER BY updated_at DESC LIMIT $2",
        )
        .bind(since)
        .bind(limit)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows
            .into_iter()
            .map(|(id, realm, level, zone_key, pos_x, pos_z)| RecentPlayer {
                id,
                realm: u16_of(realm),
                level: u16_of(level),
                zone_key,
                pos_x,
                pos_z,
            })
            .collect())
    }

    async fn mark_wanderer(&self, tx: &mut Tx<'_>, id: Uuid, scraper: bool) -> Result<(), DbError> {
        sqlx::query(
            "UPDATE characters SET wanderer = true, scraper = $2 WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(id)
        .bind(scraper)
            .execute(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn level_equipped(
        &self,
        tx: &mut Tx<'_>,
        id: Uuid,
        ilvl: u16,
    ) -> Result<Vec<u16>, DbError> {
        let rows: Vec<(i16,)> = sqlx::query_as(
            "UPDATE items SET ilvl = $2 WHERE owner_kind = 0 AND owner_id = $1 AND place = 1 \
             RETURNING slot",
        )
        .bind(id)
        .bind(i16::try_from(ilvl).unwrap_or(i16::MAX))
        .fetch_all(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows.into_iter().map(|(s,)| u16_of(s)).collect())
    }

    async fn set_faction(
        &self,
        tx: &mut Tx<'_>,
        id: Uuid,
        faction: Option<i16>,
    ) -> Result<(), DbError> {
        sqlx::query("UPDATE characters SET faction = $2, updated_at = now() WHERE id = $1 AND deleted_at IS NULL")
            .bind(id)
            .bind(faction)
            .execute(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn deduct_gold(&self, tx: &mut Tx<'_>, id: Uuid, amount: i64) -> Result<bool, DbError> {
        let res = sqlx::query(
            "UPDATE characters SET gold = gold - $2, updated_at = now() \
             WHERE id = $1 AND deleted_at IS NULL AND gold >= $2",
        )
        .bind(id)
        .bind(amount)
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(res.rows_affected() > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rb_game_ticket::mmo::{UID_BLOCK_MAX, UID_COUNTER_MAX, item_uid};

    /// Uids on both sides of 2^63 map to distinct bigints and back (P26).
    #[test]
    fn uids_round_trip_through_bigint() {
        let edge = [
            item_uid(1, 1),
            item_uid((1 << 23) - 1, UID_COUNTER_MAX),
            item_uid(1 << 23, 0),
            item_uid(1 << 23, 1),
            item_uid(UID_BLOCK_MAX, UID_COUNTER_MAX),
        ]
        .map(Option::unwrap_or_default);
        assert_eq!(edge[1], i64::MAX as u64);
        assert_eq!(edge[2], 1 << 63);
        assert_eq!(edge[4], u64::MAX);
        let db = edge.map(uid_db);
        assert_eq!(db[1], i64::MAX);
        assert_eq!(db[2], i64::MIN);
        assert_eq!(db[4], -1);
        assert_eq!(db.map(uid_of), edge);
        // Old rows, all below 2^63, keep their value.
        assert_eq!(uid_db(edge[0]), (1 << 40) | 1);
        // The clamp the uids used to go through collapses them.
        assert_eq!(i64_of(edge[2]), i64_of(edge[3]));
        assert_ne!(uid_db(edge[2]), uid_db(edge[3]));
    }
}
