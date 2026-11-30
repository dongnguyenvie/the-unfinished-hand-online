//! sqlx: `market_listings` and `mail` (§4.2, §13.7, P21). Every write runs on the caller's
//! transaction, so a listing, a sale or a claim commits with the save that carries it (M17).

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rb_game_ticket::mmo::{ItemDto, ListingStatus, MailDto, OwnerKind};
use rb_kernel_db::{Conn, DbError, Tx};
use sqlx::types::Json;
use uuid::Uuid;

use super::store::{
    ITEM_COLUMNS, ITEM_INSERT, ITEM_RECORD, ITEM_SELECT, ItemDbRow, PgStore, i64_of, item_json,
    time_ms, u8_of, u16_of, u64_of, uid_db, uid_of, uids,
};
use crate::app::{
    Expired, ListingRow, ListingView, MarketQuery, MarketSort, MarketStore, NewListing, NewMail,
};

/// Temporary slots of claimed items until the save's item upsert places them (the unique slot
/// constraint is checked at commit).
const CLAIM_SLOT_BASE: i64 = 1_000;

#[derive(sqlx::FromRow)]
struct ListingDbRow {
    id: Uuid,
    realm: i16,
    seller: Uuid,
    item_uid: i64,
    price: i64,
    status: i16,
    expires_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct ViewRow {
    listing_id: Uuid,
    seller_name: Option<String>,
    price: i64,
    power: i32,
    slot_kind: i16,
    expires_at: DateTime<Utc>,
    #[sqlx(flatten)]
    item: ItemDbRow,
}

#[derive(sqlx::FromRow)]
struct MailHeadRow {
    id: Uuid,
    character_id: Uuid,
    kind: i16,
    gold: i64,
    r#ref: Option<String>,
    expires_at: DateTime<Utc>,
}

/// `ITEM_COLUMNS` of table alias `a`.
fn item_columns(a: &str) -> String {
    ITEM_COLUMNS
        .split(',')
        .map(|c| format!("{a}.{}", c.trim()))
        .collect::<Vec<_>>()
        .join(", ")
}

#[async_trait]
impl MarketStore for PgStore {
    async fn claim_mail(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        mail: Uuid,
        epoch: u64,
        seq: u64,
    ) -> Result<Option<(u64, Vec<u64>)>, DbError> {
        let gold: Option<(i64,)> = sqlx::query_as(
            "UPDATE mail SET claimed_epoch = $3, claimed_seq = $4, claimed_at = now() \
             WHERE id = $1 AND character_id = $2 AND claimed_at IS NULL RETURNING gold",
        )
        .bind(mail)
        .bind(character)
        .bind(i64_of(epoch))
        .bind(i64_of(seq))
        .fetch_optional(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        let Some((gold,)) = gold else {
            return Ok(None);
        };
        let moved: Vec<(i64,)> = sqlx::query_as(
            "UPDATE items i SET owner_kind = 0, owner_id = $2, place = 3, \
             slot = ($3 + n.k)::smallint \
             FROM (SELECT uid, row_number() OVER (ORDER BY uid) AS k FROM items \
             WHERE owner_kind = 3 AND owner_id = $1) n WHERE i.uid = n.uid RETURNING i.uid",
        )
        .bind(mail)
        .bind(character)
        .bind(CLAIM_SLOT_BASE)
        .fetch_all(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(Some((
            u64_of(gold),
            moved.into_iter().map(|(u,)| uid_of(u)).collect(),
        )))
    }

    async fn insert_mail(&self, tx: &mut Tx<'_>, m: &NewMail<'_>) -> Result<(), DbError> {
        sqlx::query(
            "INSERT INTO mail (id, realm, character_id, kind, gold, ref, expires_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(m.id)
        .bind(m.realm as i16)
        .bind(m.character)
        .bind(m.kind.code())
        .bind(i64_of(m.gold))
        .bind(m.reference)
        .bind(m.expires_at)
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn move_to_mail(
        &self,
        tx: &mut Tx<'_>,
        mail: Uuid,
        list: &[u64],
    ) -> Result<u64, DbError> {
        let r = sqlx::query(
            "UPDATE items i SET owner_kind = 3, owner_id = $1, place = 3, slot = n.k \
             FROM (SELECT uid, (row_number() OVER (ORDER BY uid) - 1)::smallint AS k \
             FROM items WHERE uid = ANY($2)) n WHERE i.uid = n.uid",
        )
        .bind(mail)
        .bind(uids(list))
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(r.rows_affected())
    }

    async fn escrow_item(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        realm: u16,
        item: &ItemDto,
        owner_kind: OwnerKind,
        owner: Uuid,
    ) -> Result<bool, DbError> {
        let row = item_json(owner_kind, owner, item);
        let sql = format!(
            "{ITEM_INSERT} SELECT {ITEM_SELECT} FROM jsonb_to_recordset($2) AS {ITEM_RECORD} \
             ON CONFLICT (uid) DO UPDATE SET owner_kind = EXCLUDED.owner_kind, \
             owner_id = EXCLUDED.owner_id, place = EXCLUDED.place, slot = EXCLUDED.slot, \
             base = EXCLUDED.base, rarity = EXCLUDED.rarity, ilvl = EXCLUDED.ilvl, \
             quality = EXCLUDED.quality, affixes = EXCLUDED.affixes, aspect = EXCLUDED.aspect, \
             unique_id = EXCLUDED.unique_id, set_id = EXCLUDED.set_id, class = EXCLUDED.class, \
             sockets = EXCLUDED.sockets, upgrade = EXCLUDED.upgrade, \
             durability = EXCLUDED.durability, durability_max = EXCLUDED.durability_max, \
             power_roll = EXCLUDED.power_roll, rare_name = EXCLUDED.rare_name, \
             reroll_slot = EXCLUDED.reroll_slot, reroll_count = EXCLUDED.reroll_count \
             WHERE i.realm = EXCLUDED.realm AND i.owner_kind = 0 AND i.owner_id = $3 \
             AND NOT i.bound RETURNING uid"
        );
        let written: Option<(i64,)> = sqlx::query_as(&sql)
            .bind(realm as i16)
            .bind(Json(vec![row]))
            .bind(character)
            .fetch_optional(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(written.is_some())
    }

    async fn open_listings(&self, conn: Conn<'_>, seller: Uuid) -> Result<u16, DbError> {
        let mut g = conn.acquire().await?;
        let (n,): (i64,) =
            sqlx::query_as("SELECT count(*) FROM market_listings WHERE seller = $1 AND status = 0")
                .bind(seller)
                .fetch_one(&mut *g)
                .await
                .map_err(DbError::from_sqlx)?;
        Ok(u16::try_from(n).unwrap_or(u16::MAX))
    }

    async fn insert_listing(&self, tx: &mut Tx<'_>, l: &NewListing<'_>) -> Result<bool, DbError> {
        let affix_ids: Vec<&str> = l.item.affixes.iter().map(|a| a.id.as_str()).collect();
        let r = sqlx::query(
            "INSERT INTO market_listings (id, realm, seller, item_uid, price, fee, base, \
             slot_kind, rarity, ilvl, class, power, affix_ids, expires_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14) \
             ON CONFLICT (id) DO NOTHING",
        )
        .bind(l.id)
        .bind(l.realm as i16)
        .bind(l.seller)
        .bind(uid_db(l.item.uid))
        .bind(i64_of(l.price))
        .bind(i64_of(l.fee))
        .bind(&l.item.base)
        .bind(i16::from(l.slot_kind))
        .bind(i16::from(l.item.rarity))
        .bind(l.item.ilvl as i16)
        .bind(&l.item.class)
        .bind(i32::try_from(l.power).unwrap_or(i32::MAX))
        .bind(&affix_ids)
        .bind(l.expires_at)
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(r.rows_affected() == 1)
    }

    async fn lock_listing(&self, tx: &mut Tx<'_>, id: Uuid) -> Result<Option<ListingRow>, DbError> {
        let r: Option<ListingDbRow> = sqlx::query_as(
            "SELECT id, realm, seller, item_uid, price, status, expires_at \
             FROM market_listings WHERE id = $1 FOR UPDATE",
        )
        .bind(id)
        .fetch_optional(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(r.map(|r| ListingRow {
            id: r.id,
            realm: u16_of(r.realm),
            seller: r.seller,
            item_uid: uid_of(r.item_uid),
            price: u64_of(r.price),
            status: ListingStatus::from_code(r.status).unwrap_or(ListingStatus::Cancelled),
            expires_at: r.expires_at,
        }))
    }

    async fn mark_sold(&self, tx: &mut Tx<'_>, id: Uuid, buyer: Uuid) -> Result<(), DbError> {
        sqlx::query(
            "UPDATE market_listings SET status = 1, buyer = $2, sold_at = now() WHERE id = $1",
        )
        .bind(id)
        .bind(buyer)
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn cancel_listing(
        &self,
        tx: &mut Tx<'_>,
        id: Uuid,
        seller: Uuid,
    ) -> Result<Option<(u16, u64)>, DbError> {
        let r: Option<(i16, i64)> = sqlx::query_as(
            "UPDATE market_listings SET status = 2 WHERE id = $1 AND seller = $2 AND status = 0 \
             RETURNING realm, item_uid",
        )
        .bind(id)
        .bind(seller)
        .fetch_optional(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(r.map(|(realm, uid)| (u16_of(realm), uid_of(uid))))
    }

    async fn expire_listings(
        &self,
        tx: &mut Tx<'_>,
        now: DateTime<Utc>,
        limit: i64,
    ) -> Result<Vec<Expired>, DbError> {
        let rows: Vec<(Uuid, i16, Uuid, i64)> = sqlx::query_as(
            "UPDATE market_listings m SET status = 3 FROM (SELECT id FROM market_listings \
             WHERE status = 0 AND expires_at <= $1 ORDER BY expires_at LIMIT $2 \
             FOR UPDATE SKIP LOCKED) e WHERE m.id = e.id \
             RETURNING m.id, m.realm, m.seller, m.item_uid",
        )
        .bind(now)
        .bind(limit)
        .fetch_all(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows
            .into_iter()
            .map(|(id, realm, seller, uid)| Expired {
                id,
                realm: u16_of(realm),
                seller,
                item_uid: uid_of(uid),
            })
            .collect())
    }

    async fn expired_mail(
        &self,
        conn: Conn<'_>,
        now: DateTime<Utc>,
        limit: i64,
    ) -> Result<Vec<(Uuid, Uuid)>, DbError> {
        let mut g = conn.acquire().await?;
        sqlx::query_as(
            "SELECT id, character_id FROM mail WHERE claimed_at IS NULL AND expires_at <= $1 \
             ORDER BY expires_at LIMIT $2",
        )
        .bind(now)
        .bind(limit)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)
    }

    async fn delete_mail(&self, tx: &mut Tx<'_>, ids: &[Uuid]) -> Result<u64, DbError> {
        // Locked first: a claim of the same mail either commits before (the row is claimed and
        // kept) or waits and finds it gone.
        let open: Vec<(Uuid,)> = sqlx::query_as(
            "SELECT id FROM mail WHERE id = ANY($1) AND claimed_at IS NULL FOR UPDATE",
        )
        .bind(ids)
        .fetch_all(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        let open: Vec<Uuid> = open.into_iter().map(|(id,)| id).collect();
        if open.is_empty() {
            return Ok(0);
        }
        sqlx::query("DELETE FROM items WHERE owner_kind = 3 AND owner_id = ANY($1)")
            .bind(&open)
            .execute(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        let r = sqlx::query("DELETE FROM mail WHERE id = ANY($1)")
            .bind(&open)
            .execute(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(r.rows_affected())
    }

    async fn mail_by_id(
        &self,
        conn: Conn<'_>,
        id: Uuid,
    ) -> Result<Option<(Uuid, MailDto)>, DbError> {
        let mut g = conn.acquire().await?;
        let head: Option<MailHeadRow> = sqlx::query_as(
            "SELECT id, character_id, kind, gold, ref, expires_at FROM mail \
             WHERE id = $1 AND claimed_at IS NULL",
        )
        .bind(id)
        .fetch_optional(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        let Some(h) = head else {
            return Ok(None);
        };
        let rows: Vec<ItemDbRow> = sqlx::query_as(&format!(
            "SELECT {ITEM_COLUMNS} FROM items WHERE owner_kind = 3 AND owner_id = $1 ORDER BY slot"
        ))
        .bind(id)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        let items = rows
            .into_iter()
            .map(ItemDto::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Some((
            h.character_id,
            MailDto {
                id: h.id.hyphenated().to_string(),
                kind: u8_of(h.kind),
                gold: u64_of(h.gold),
                items,
                reference: h.r#ref,
                expires_unix_ms: time_ms(h.expires_at),
            },
        )))
    }

    async fn browse(&self, conn: Conn<'_>, q: &MarketQuery) -> Result<Vec<ListingView>, DbError> {
        let order = match q.sort {
            MarketSort::New => "l.created_at DESC, l.id",
            MarketSort::PriceAsc => "l.price ASC, l.id",
            MarketSort::PriceDesc => "l.price DESC, l.id",
            MarketSort::Power => "l.power DESC, l.id",
        };
        let sql = format!(
            "SELECT l.id AS listing_id, c.name AS seller_name, l.price, l.power, l.slot_kind, \
             l.expires_at, {} FROM market_listings l JOIN items i ON i.uid = l.item_uid \
             LEFT JOIN characters c ON c.id = l.seller \
             WHERE l.status = 0 AND l.realm = $1 AND l.expires_at > now() \
             AND ($2::smallint IS NULL OR l.slot_kind = $2) \
             AND ($3::smallint IS NULL OR l.rarity = $3) \
             AND ($4::smallint IS NULL OR l.ilvl >= $4) \
             AND ($5::text IS NULL OR l.affix_ids @> ARRAY[$5::text]) \
             AND ($6::text IS NULL OR l.class = $6) \
             ORDER BY {order} LIMIT $7 OFFSET $8",
            item_columns("i")
        );
        let mut g = conn.acquire().await?;
        let rows: Vec<ViewRow> = sqlx::query_as(&sql)
            .bind(q.realm as i16)
            .bind(q.slot_kind.map(i16::from))
            .bind(q.rarity.map(i16::from))
            .bind(q.ilvl_min.map(|v| v as i16))
            .bind(q.affix.as_deref())
            .bind(q.class.as_deref())
            .bind(i64::from(q.limit))
            .bind(i64::from(q.offset))
            .fetch_all(&mut *g)
            .await
            .map_err(DbError::from_sqlx)?;
        rows.into_iter()
            .map(|r| {
                Ok(ListingView {
                    id: r.listing_id,
                    seller_name: r.seller_name.unwrap_or_default(),
                    price: u64_of(r.price),
                    power: u32::try_from(r.power).unwrap_or(0),
                    slot_kind: u8_of(r.slot_kind),
                    item: ItemDto::try_from(r.item)?,
                    expires_at: r.expires_at,
                })
            })
            .collect()
    }
}
