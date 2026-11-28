//! Marketplace and mail (§13.7, M17, P21): the settlement of a save's market operations and
//! mail claims inside the save's transaction, the mail notices after its commit, the market
//! browse, a character's mailbox and the expiry job.
//!
//! - **Claims** run before the save's items are written: the mail is marked claimed by the
//!   save's `(epoch, seq)` only while it is unclaimed, and its items become the character's, so
//!   the item upsert places them in the bag. A claim whose mail is gone or taken gives nothing
//!   (its gold and items are taken out of the save); one that names other gold or items than
//!   the stored mail refuses the save.
//! - **List** moves the item row into escrow (`owner_kind 2`) and creates the listing; over the
//!   limit, the item and the fee come back by a return mail.
//! - **Buy** locks the listing row (`FOR UPDATE`): the first buyer's transaction marks it sold
//!   and mails the item to the buyer and the proceeds (minus the tax) to the seller; any later
//!   buyer of the same listing waits on the lock and then gets its hold back by a refund mail.
//! - **Cancel** and **expiry** mail the item back to the seller.
//!
//! The epoch fence (M7) covers all of it: a save of a fenced lease is stale before any of this
//! runs, and the save's transaction is one unit, so a crash leaves either everything or nothing.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use chrono::Duration as ChronoDuration;
use rb_game_ticket::mmo::{
    CharacterSaveDto, LISTING_TTL_HOURS, ListingStatus, MAIL_TTL_DAYS, MARKET_MAX_LISTINGS,
    MailClaimDto, MailDto, MailKind, MailNoticeDto, MarketOpDto, OwnerKind, sale_proceeds,
};
use rb_kernel_core::AppError;
use rb_kernel_db::Tx;
use serde_json::json;
use uuid::Uuid;

use super::{Lease, ListingView, MarketQuery, NewListing, NewMail, UseCases, uuid_of};
use crate::domain::market::id_of;
use crate::domain::{CharactersError, claim_matches};

/// How long a market page is served from memory (§13.7: cached 5 s).
const BROWSE_TTL: Duration = Duration::from_secs(5);
/// Pages kept; the cache is cleared when it grows past this.
const BROWSE_KEPT: usize = 512;
/// Rows one expiry run closes or deletes per table.
const EXPIRY_BATCH: i64 = 500;

/// A market page and when it was read.
type Page = (Instant, Arc<Vec<ListingView>>);

/// The market pages served lately.
#[derive(Default)]
pub struct BrowseCache {
    pages: Mutex<HashMap<MarketQuery, Page>>,
}

/// The outcome of a save's mail claims.
pub(crate) enum Claims<'s> {
    /// Every claim settled, or some could not and must be taken out of the save.
    Settled(Vec<&'s MailClaimDto>),
    /// A claim names other gold or items than its mail: refuse the save.
    Mismatch(String),
}

/// What one expiry run did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ExpiryRun {
    pub listings: usize,
    pub mails: u64,
}

impl UseCases {
    pub(super) fn new_mail<'a>(
        &self,
        realm: u16,
        character: Uuid,
        kind: MailKind,
        gold: u64,
        reference: &'a str,
    ) -> NewMail<'a> {
        NewMail {
            id: Uuid::now_v7(),
            realm,
            character,
            kind,
            gold,
            reference,
            expires_at: self.clock.now() + ChronoDuration::days(MAIL_TTL_DAYS),
        }
    }

    /// Settles the claims of `save` in `sp` (before its items are written).
    pub(crate) async fn settle_claims<'s>(
        &self,
        sp: &mut Tx<'_>,
        id: Uuid,
        save: &'s CharacterSaveDto,
    ) -> Result<Claims<'s>, AppError> {
        let mut failed = Vec::new();
        for c in &save.mail_claims {
            let Some(mail) = id_of(&c.mail_id) else {
                return Ok(Claims::Mismatch("bad_mail_claim".into()));
            };
            match self
                .store
                .claim_mail(sp, id, mail, save.epoch, save.seq)
                .await?
            {
                Some((gold, uids)) if claim_matches(c, gold, &uids) => {
                    tracing::info!(character_id = %id, mail = %mail, gold, items = uids.len(), metric = "market_settle_total", result = "mail_claimed", "mail claimed");
                }
                Some(_) => return Ok(Claims::Mismatch("bad_mail_claim".into())),
                None => {
                    tracing::warn!(character_id = %id, mail = %mail, metric = "market_settle_total", result = "mail_claim_failed", "mail claim failed: gone or taken");
                    failed.push(c);
                }
            }
        }
        Ok(Claims::Settled(failed))
    }

    /// Settles the market operations of `save` in `sp`, in order (after its items are written,
    /// before the rows it no longer lists are deleted). `Some(reason)` refuses the save.
    pub(crate) async fn settle_market(
        &self,
        sp: &mut Tx<'_>,
        id: Uuid,
        lease: &Lease,
        save: &CharacterSaveDto,
        notices: &mut Vec<(Uuid, Uuid)>,
    ) -> Result<Option<String>, AppError> {
        let realm = lease.realm;
        for op in &save.market {
            match op {
                MarketOpDto::List {
                    listing,
                    item,
                    price,
                    fee,
                    slot_kind,
                    power,
                } => {
                    let Some(lid) = id_of(listing) else {
                        return Ok(Some("bad_market".into()));
                    };
                    let open = self.store.open_listings(sp.conn(), id).await?;
                    if i64::from(open) >= MARKET_MAX_LISTINGS {
                        // Over the limit (the sim counts too): the item and the fee come back.
                        let m = self.new_mail(realm, id, MailKind::MarketReturn, *fee, listing);
                        self.store.insert_mail(sp, &m).await?;
                        if !self
                            .store
                            .escrow_item(sp, id, realm, item, OwnerKind::Mail, m.id)
                            .await?
                        {
                            return Ok(Some("market_foreign_item".into()));
                        }
                        notices.push((id, m.id));
                        tracing::info!(character_id = %id, listing = %lid, metric = "market_settle_total", result = "list_refused", "listing refused: limit");
                        continue;
                    }
                    if !self
                        .store
                        .escrow_item(sp, id, realm, item, OwnerKind::Listing, lid)
                        .await?
                    {
                        return Ok(Some("market_foreign_item".into()));
                    }
                    let l = NewListing {
                        id: lid,
                        realm,
                        seller: id,
                        item,
                        price: *price,
                        fee: *fee,
                        slot_kind: *slot_kind,
                        power: *power,
                        expires_at: self.clock.now() + ChronoDuration::hours(LISTING_TTL_HOURS),
                    };
                    if !self.store.insert_listing(sp, &l).await? {
                        // A listing id is a fresh uid of the sim: it never repeats.
                        return Ok(Some("market_listing_exists".into()));
                    }
                    tracing::info!(character_id = %id, listing = %lid, price, metric = "market_settle_total", result = "listed", "listed");
                }
                MarketOpDto::Buy {
                    hold,
                    listing,
                    price,
                } => {
                    let Some(lid) = id_of(listing) else {
                        return Ok(Some("bad_market".into()));
                    };
                    let now = self.clock.now();
                    let row = self.store.lock_listing(sp, lid).await?;
                    match row {
                        Some(l)
                            if l.status == ListingStatus::Open
                                && l.price == *price
                                && l.seller != id
                                && l.realm == realm
                                && l.expires_at > now =>
                        {
                            self.store.mark_sold(sp, lid, id).await?;
                            let bought =
                                self.new_mail(realm, id, MailKind::MarketPurchase, 0, listing);
                            self.store.insert_mail(sp, &bought).await?;
                            self.store
                                .move_to_mail(sp, bought.id, &[l.item_uid])
                                .await?;
                            let sold = self.new_mail(
                                realm,
                                l.seller,
                                MailKind::MarketSale,
                                sale_proceeds(*price),
                                listing,
                            );
                            self.store.insert_mail(sp, &sold).await?;
                            notices.push((id, bought.id));
                            notices.push((l.seller, sold.id));
                            tracing::info!(character_id = %id, listing = %lid, price, metric = "market_settle_total", result = "sold", "listing sold");
                        }
                        _ => {
                            let reference = format!("hold:{hold}");
                            let m = self.new_mail(realm, id, MailKind::Refund, *price, &reference);
                            self.store.insert_mail(sp, &m).await?;
                            notices.push((id, m.id));
                            tracing::info!(character_id = %id, listing = %lid, price, metric = "market_settle_total", result = "buy_refunded", "buy refunded");
                        }
                    }
                }
                MarketOpDto::Cancel { listing } => {
                    let Some(lid) = id_of(listing) else {
                        return Ok(Some("bad_market".into()));
                    };
                    if let Some((r, uid)) = self.store.cancel_listing(sp, lid, id).await? {
                        let m = self.new_mail(r, id, MailKind::MarketReturn, 0, listing);
                        self.store.insert_mail(sp, &m).await?;
                        self.store.move_to_mail(sp, m.id, &[uid]).await?;
                        notices.push((id, m.id));
                        tracing::info!(character_id = %id, listing = %lid, metric = "market_settle_total", result = "cancelled", "listing cancelled");
                    }
                }
            }
        }
        Ok(None)
    }

    /// After `tx` commits: tells each recipient's node about its new mail
    /// (`mmo:mail:<character_id>`, with the mail). Lost notices wait for the next entry.
    pub(crate) fn notify_after_commit(&self, tx: &mut Tx<'_>, notices: Vec<(Uuid, Uuid)>) {
        if notices.is_empty() {
            return;
        }
        let (db, store, bus) = (self.db.clone(), self.store.clone(), self.mail_bus.clone());
        tx.after_commit(async move {
            for (character, mail) in notices {
                let dto = match store.mail_by_id(db.conn(), mail).await {
                    Ok(Some((_, dto))) => dto,
                    Ok(None) => continue,
                    Err(e) => {
                        tracing::warn!(error = %e, mail = %mail, "mail notice read failed");
                        continue;
                    }
                };
                let notice = MailNoticeDto {
                    mail_id: mail.hyphenated().to_string(),
                    mail: Some(dto),
                };
                if let Err(e) = bus.mail(character, &notice).await {
                    tracing::warn!(error = %e, mail = %mail, "mail notice failed");
                }
            }
        });
    }

    /// `GET /v1/mmo/market`: open listings of a realm, served from memory for 5 s.
    pub async fn browse_market(&self, q: &MarketQuery) -> Result<Arc<Vec<ListingView>>, AppError> {
        let now = Instant::now();
        {
            let pages = self
                .browse
                .pages
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            if let Some((at, page)) = pages.get(q)
                && now.duration_since(*at) < BROWSE_TTL
            {
                return Ok(page.clone());
            }
        }
        let page = Arc::new(self.store.browse(self.db.conn(), q).await?);
        let mut pages = self
            .browse
            .pages
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if pages.len() >= BROWSE_KEPT {
            pages.retain(|_, (at, _)| now.duration_since(*at) < BROWSE_TTL);
            if pages.len() >= BROWSE_KEPT {
                pages.clear();
            }
        }
        pages.insert(q.clone(), (now, page.clone()));
        Ok(page)
    }

    /// `GET /v1/mmo/characters/{id}/mail`: the unclaimed mail of one of my characters.
    pub async fn mail_of(&self, user_id: &str, id: &str) -> Result<Vec<MailDto>, AppError> {
        let (user, id) = (uuid_of(user_id)?, uuid_of(id)?);
        if self.store.get(self.db.conn(), id, user).await?.is_none() {
            return Err(CharactersError::NotFound.into());
        }
        Ok(self.store.open_mail(self.db.conn(), id).await?)
    }

    /// Job `characters.market-expiry` (every minute on the worker): listings past 48 h go back
    /// to their sellers by mail; unclaimed mail past 30 days of characters that are not
    /// online is deleted with its items (an online character may be taking it right now).
    pub async fn expire_market(&self) -> Result<ExpiryRun, AppError> {
        let now = self.clock.now();
        let mut tx = self.db.begin().await?;
        let expired = self
            .store
            .expire_listings(&mut tx, now, EXPIRY_BATCH)
            .await?;
        let mut notices = Vec::with_capacity(expired.len());
        for e in &expired {
            let reference = e.id.hyphenated().to_string();
            let m = self.new_mail(e.realm, e.seller, MailKind::MarketReturn, 0, &reference);
            self.store.insert_mail(&mut tx, &m).await?;
            self.store
                .move_to_mail(&mut tx, m.id, &[e.item_uid])
                .await?;
            notices.push((e.seller, m.id));
        }
        self.notify_after_commit(&mut tx, notices);
        tx.commit().await?;

        let old = self
            .store
            .expired_mail(self.db.conn(), now, EXPIRY_BATCH)
            .await?;
        let mut gone = Vec::with_capacity(old.len());
        for (mail, character) in old {
            if !self.presence.online(character).await? {
                gone.push(mail);
            }
        }
        let mut mails = 0;
        if !gone.is_empty() {
            let mut tx = self.db.begin().await?;
            mails = self.store.delete_mail(&mut tx, &gone).await?;
            tx.commit().await?;
        }
        let run = ExpiryRun {
            listings: expired.len(),
            mails,
        };
        if run != ExpiryRun::default() {
            tracing::info!(
                listings = run.listings,
                mails = run.mails,
                metric = "market_expired_total",
                "market expiry"
            );
        }
        Ok(run)
    }

    /// The `character_flags` detail of a refused market save.
    pub(crate) fn market_flag(save: &CharacterSaveDto) -> serde_json::Value {
        json!({ "market": save.market.len(), "mail_claims": save.mail_claims.len() })
    }
}
