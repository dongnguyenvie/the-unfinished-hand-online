//! sqlx: `economy_daily`, rebuilt a day at a time from `character_ledger` and the market sales
//! (§13.8, P22).

use async_trait::async_trait;
use chrono::NaiveDate;
use rb_game_ticket::mmo::{LedgerKind, MARKET_TAX_PERCENT, MailKind};
use rb_kernel_db::{DbError, Tx};

use super::store::{PgStore, i64_of, u16_of};
use crate::app::EconomyStore;
use crate::domain::EconomyRow;

/// The gold of one UTC day (`$1`) per realm, ledger kind and reason.
///
/// Gold amounts are the `amount` of: gold rows (their `ref` is the reason), crafting rows (the op),
/// market fees and buys, and the rows of trades and mail claims that name no item. A mail claim
/// counts only when that save settled it (a failed claim leaves its ledger rows). The market tax
/// has no ledger row: it is taken from the day's sold listings.
fn rollup_sql() -> String {
    let (gold, trade, craft) = (
        LedgerKind::Gold.code(),
        LedgerKind::Trade.code(),
        LedgerKind::Craft.code(),
    );
    let (list, buy, cancel, claim) = (
        LedgerKind::MarketList.code(),
        LedgerKind::MarketBuy.code(),
        LedgerKind::MarketCancel.code(),
        LedgerKind::MailClaim.code(),
    );
    let mail_reasons: String = [
        (MailKind::MarketSale, "mail_sale"),
        (MailKind::MarketPurchase, "mail_purchase"),
        (MailKind::MarketReturn, "mail_return"),
        (MailKind::Refund, "mail_refund"),
        (MailKind::Season, "mail_season"),
        (MailKind::Gm, "mail_gm"),
        (MailKind::EventReward, "mail_event"),
    ]
    .iter()
    .map(|(k, r)| format!("WHEN {} THEN '{r}' ", k.code()))
    .collect();
    format!(
        "WITH flows AS ( \
           SELECT c.realm, l.kind, \
             CASE l.kind \
               WHEN {trade} THEN 'trade' \
               WHEN {list} THEN 'market_fee' \
               WHEN {buy} THEN 'market_buy' \
               WHEN {cancel} THEN 'market_cancel' \
               WHEN {claim} THEN CASE m.kind {mail_reasons} ELSE 'mail' END \
               ELSE COALESCE(l.ref, 'other') \
             END AS reason, \
             CASE WHEN l.kind IN ({trade}, {claim}) AND l.item_uid IS NOT NULL THEN 0 \
               ELSE l.amount END AS gold, \
             (l.item_uid IS NOT NULL)::int AS item \
           FROM character_ledger l \
           JOIN characters c ON c.id = l.character_id \
           LEFT JOIN mail m ON l.kind = {claim} AND m.id::text = l.ref \
             AND m.character_id = l.character_id \
             AND m.claimed_epoch = l.epoch AND m.claimed_seq = l.seq \
           WHERE l.at >= $1::timestamp AT TIME ZONE 'UTC' \
             AND l.at < ($1 + 1)::timestamp AT TIME ZONE 'UTC' \
             AND l.kind IN ({gold}, {trade}, {craft}, {list}, {buy}, {cancel}, {claim}) \
             AND (l.kind <> {claim} OR m.id IS NOT NULL) \
           UNION ALL \
           SELECT realm, {buy}, 'market_tax', -(price * $2 / 100), 0 \
           FROM market_listings \
           WHERE status = 1 \
             AND sold_at >= $1::timestamp AT TIME ZONE 'UTC' \
             AND sold_at < ($1 + 1)::timestamp AT TIME ZONE 'UTC' \
         ) \
         INSERT INTO economy_daily (day, realm, kind, reason, gold_in, gold_out, items) \
         SELECT $1, realm, kind, reason, \
           COALESCE(SUM(gold) FILTER (WHERE gold > 0), 0)::bigint, \
           COALESCE(-SUM(gold) FILTER (WHERE gold < 0), 0)::bigint, \
           SUM(item)::int \
         FROM flows GROUP BY realm, kind, reason \
         RETURNING realm, kind, reason, gold_in, gold_out, items"
    )
}

#[async_trait]
impl EconomyStore for PgStore {
    async fn roll_up_economy(
        &self,
        tx: &mut Tx<'_>,
        day: NaiveDate,
    ) -> Result<Vec<EconomyRow>, DbError> {
        sqlx::query("DELETE FROM economy_daily WHERE day = $1")
            .bind(day)
            .execute(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        let rows: Vec<(i16, i16, String, i64, i64, i32)> = sqlx::query_as(&rollup_sql())
            .bind(day)
            .bind(i64_of(MARKET_TAX_PERCENT))
            .fetch_all(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(rows
            .into_iter()
            .map(
                |(realm, kind, reason, gold_in, gold_out, items)| EconomyRow {
                    realm: u16_of(realm),
                    kind,
                    reason,
                    gold_in,
                    gold_out,
                    items,
                },
            )
            .collect())
    }
}
