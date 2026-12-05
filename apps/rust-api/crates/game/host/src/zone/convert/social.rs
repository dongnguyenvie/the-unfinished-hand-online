//! Mail, market operations (P21), and PK / vendettas (P27).

use rb_game_room::zone::{AvatarRecord, PkRecord};
use rb_game_ticket::mmo::{
    CharacterDto, LedgerEntryDto, LedgerKind, MAIL_TITLE_REF, MailClaimDto, MailDto, MarketOpDto,
    Place, VendettaDto,
};
use rb_sim_content::ContentDb;
use rb_sim_content::common::BaseSlot;
use rb_sim_world::rpg::items::{ItemInstance, rarity_rank};
use rb_sim_world::zone::NONE;
use rb_sim_world::zone::systems::mail::{MAIL_ITEMS, MailDelivery, Mailbox, NO_TITLE};
use rb_sim_world::zone::systems::market::MarketKind;
use rb_sim_world::zone::systems::pvp::{PvpRestore, VENDETTAS, Vendetta};

use super::ids::{id_string, parse_id, stable_key};
use super::items::{Priors, item_dto, item_of, source_of_origin};

// ---- Mail and market (P21) ------------------------------------------------------------------

/// The sim form of a stored mail; `None` when its gold does not fit the sim purse, it carries
/// more items than a mail may, or an item's base left the content (it then stays in Postgres).
pub(crate) fn mail_delivery_of(m: &MailDto, db: &ContentDb) -> Option<MailDelivery> {
    let id = parse_id(&m.id).ok()?;
    if m.items.len() > MAIL_ITEMS {
        return None;
    }
    let mut d = MailDelivery {
        id,
        kind: m.kind,
        gold: u32::try_from(m.gold).ok()?,
        title: mail_title(m, db),
        ..MailDelivery::EMPTY
    };
    for (k, it) in m.items.iter().enumerate() {
        d.items[k] = Some(item_of(it, db)?);
    }
    Some(d)
}

/// The title a mail grants (`ref` `title:<key>`, season rewards, P26); a key the content no
/// longer has grants nothing.
fn mail_title(m: &MailDto, db: &ContentDb) -> u16 {
    m.reference
        .as_deref()
        .and_then(|r| r.strip_prefix(MAIL_TITLE_REF))
        .and_then(|k| db.titles.find(k))
        .and_then(|i| u16::try_from(i).ok())
        .unwrap_or(NO_TITLE)
}

/// The mailbox of the unclaimed mail at entry, oldest first; what does not fit waits.
pub(super) fn mailbox_of(mail: &[MailDto], db: &ContentDb) -> Mailbox {
    let mut b = Mailbox::EMPTY;
    for m in mail {
        if let Some(d) = mail_delivery_of(m, db) {
            let _ = b.put(&d);
        }
    }
    b
}

/// The search score of a listed item (`market_listings.power`): item level, rarity and
/// upgrade, so `sort=power` puts the strongest first.
fn market_power(it: &ItemInstance) -> u32 {
    u32::from(it.ilvl) + 25 * u32::from(rarity_rank(it.rarity)) + 5 * u32::from(it.upgrade)
}

/// The market operations and mail claims of `rec` with their ledger entries (§13.7).
pub(super) fn market_of(
    rec: &AvatarRecord,
    priors: &Priors<'_>,
    db: &ContentDb,
    ledger: &mut Vec<LedgerEntryDto>,
) -> (Vec<MarketOpDto>, Vec<MailClaimDto>) {
    let mut ops = Vec::new();
    for e in rec.market.iter().take(usize::from(rec.market_len)) {
        let listing = id_string(&e.listing);
        match e.kind {
            MarketKind::List => {
                let Some(it) = e.item else { continue };
                let Some(item) = item_dto(
                    &it,
                    Place::Escrow,
                    0,
                    priors.get(it.uid),
                    source_of_origin(it.origin),
                    db,
                ) else {
                    continue;
                };
                let slot_kind = db
                    .item_bases
                    .get(it.base.index())
                    .and_then(|b| BaseSlot::ALL.iter().position(|s| *s == b.slot))
                    .unwrap_or(0) as u8;
                ledger.push(LedgerEntryDto {
                    kind: LedgerKind::MarketList,
                    amount: -i64::from(e.fee),
                    item_uid: Some(it.uid),
                    reference: Some(listing.clone()),
                });
                ops.push(MarketOpDto::List {
                    listing,
                    item: Box::new(item),
                    price: u64::from(e.price),
                    fee: u64::from(e.fee),
                    slot_kind,
                    power: market_power(&it),
                });
            }
            MarketKind::Buy => {
                ledger.push(LedgerEntryDto {
                    kind: LedgerKind::MarketBuy,
                    amount: -i64::from(e.price),
                    item_uid: None,
                    reference: Some(listing.clone()),
                });
                ops.push(MarketOpDto::Buy {
                    hold: e.hold,
                    listing,
                    price: u64::from(e.price),
                });
            }
            MarketKind::Cancel => {
                ledger.push(LedgerEntryDto {
                    kind: LedgerKind::MarketCancel,
                    amount: 0,
                    item_uid: None,
                    reference: Some(listing.clone()),
                });
                ops.push(MarketOpDto::Cancel { listing });
            }
        }
    }
    let mut claims = Vec::new();
    for c in rec
        .mail_claims
        .iter()
        .take(usize::from(rec.mail_claims_len))
    {
        let mail_id = id_string(&c.id);
        ledger.push(LedgerEntryDto {
            kind: LedgerKind::MailClaim,
            amount: i64::from(c.gold),
            item_uid: None,
            reference: Some(mail_id.clone()),
        });
        for &uid in c.uids() {
            ledger.push(LedgerEntryDto {
                kind: LedgerKind::MailClaim,
                amount: 1,
                item_uid: Some(uid),
                reference: Some(mail_id.clone()),
            });
        }
        claims.push(MailClaimDto {
            mail_id,
            gold: u64::from(c.gold),
            items: c.uids().to_vec(),
        });
    }
    (ops, claims)
}

// ---- PK and vendettas (P27) -----------------------------------------------------------------

/// The PK record of a loaded character (P27): mode, decay, the character and guild numbers,
/// and the live vendettas.
pub(super) fn pk_of(c: &CharacterDto, now_ms: u64) -> PkRecord {
    let mut pk = PkRecord {
        restore: PvpRestore {
            mode: c.state.pk_mode,
            decay_s: c.state.pk_decay_s,
            key: stable_key(&c.character_id),
            guild: c
                .guild_id
                .as_deref()
                .map_or(0, |g| (stable_key(g) as u32).max(1)),
            guild_house: c.guild_house.map_or(NONE, u16::from),
            vendettas: [Vendetta::EMPTY; VENDETTAS],
            wanderer: c.wanderer,
            scraper: c.scraper,
        },
        ..PkRecord::default()
    };
    let live = c.vendettas.iter().filter(|v| v.until_unix_ms > now_ms);
    for (k, v) in live.take(VENDETTAS).enumerate() {
        let Ok(target) = parse_id(&v.target) else {
            continue;
        };
        pk.restore.vendettas[k] = Vendetta {
            target: stable_key(&v.target),
            until_ms: v.until_unix_ms,
        };
        pk.vendetta_targets[k] = target;
    }
    pk
}

/// The live vendettas of a save: a vendetta loaded keeps its row id, a new one gets one.
pub(super) fn vendettas_of(base: &CharacterDto, pk: &PkRecord, now_ms: u64) -> Vec<VendettaDto> {
    let mut out = Vec::new();
    for (v, target) in pk.restore.vendettas.iter().zip(&pk.vendetta_targets) {
        if !v.live(now_ms) || *target == [0; 16] {
            continue;
        }
        let target = id_string(target);
        let id = base
            .vendettas
            .iter()
            .find(|d| d.target == target)
            .map_or_else(
                || uuid::Uuid::now_v7().hyphenated().to_string(),
                |d| d.id.clone(),
            );
        out.push(VendettaDto {
            id,
            target,
            until_unix_ms: v.until_ms,
        });
    }
    out
}
