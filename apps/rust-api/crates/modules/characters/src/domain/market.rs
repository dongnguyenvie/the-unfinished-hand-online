//! Marketplace and mail rules without IO (§13.7, M17, P21): the shape checks of a save's
//! market operations and mail claims, the listing fee and the strip of a claim that could not
//! be settled.

use std::collections::BTreeSet;

use rb_game_ticket::mmo::{
    CharacterSaveDto, MAIL_ITEMS_MAX, MARKET_MAX_PRICE, MailClaimDto, MarketOpDto, Place,
};
use uuid::Uuid;

use super::SaveError;

/// The listing fee: 2 % of the price, at least 10 gold (the sim's `market::listing_fee`).
pub const fn listing_fee(price: u64) -> u64 {
    let fee = price * 2 / 100;
    if fee < 10 { 10 } else { fee }
}

/// A hyphenated (or plain) uuid of a market or mail id.
pub fn id_of(s: &str) -> Option<Uuid> {
    Uuid::parse_str(s).ok()
}

/// The checks of `save.market` and `save.mail_claims` on top of `validate_save`: ids parse,
/// prices and fees follow the rules, a listed item is in no other set of the save and is not
/// bound, a claim names at most a mail's worth of items and every mail once.
pub fn validate_market(save: &CharacterSaveDto) -> Result<(), SaveError> {
    let held: BTreeSet<u64> = save
        .items
        .iter()
        .chain(&save.stash)
        .chain(&save.state.journey.buy_back)
        .map(|i| i.uid)
        .collect();
    let mut listed = BTreeSet::new();
    let mut listings = BTreeSet::new();
    for op in &save.market {
        match op {
            MarketOpDto::List {
                listing,
                item,
                price,
                fee,
                ..
            } => {
                let id = id_of(listing).ok_or(SaveError::Market("listing id"))?;
                if !listings.insert(id) {
                    return Err(SaveError::Market("listing twice"));
                }
                if *price == 0 || *price > MARKET_MAX_PRICE || *fee != listing_fee(*price) {
                    return Err(SaveError::Market("price or fee"));
                }
                if item.bound || item.place != Place::Escrow || item.uid == 0 {
                    return Err(SaveError::Market("listed item"));
                }
                if i64::try_from(item.uid).is_err() || held.contains(&item.uid) {
                    return Err(SaveError::DuplicateUid { uid: item.uid });
                }
                if !listed.insert(item.uid) {
                    return Err(SaveError::DuplicateUid { uid: item.uid });
                }
            }
            MarketOpDto::Buy {
                hold,
                listing,
                price,
            } => {
                id_of(listing).ok_or(SaveError::Market("listing id"))?;
                if *hold == 0 || *price == 0 || *price > MARKET_MAX_PRICE {
                    return Err(SaveError::Market("hold or price"));
                }
            }
            MarketOpDto::Cancel { listing } => {
                id_of(listing).ok_or(SaveError::Market("listing id"))?;
            }
        }
    }
    let mut mails = BTreeSet::new();
    for c in &save.mail_claims {
        let id = id_of(&c.mail_id).ok_or(SaveError::Market("mail id"))?;
        if !mails.insert(id) {
            return Err(SaveError::Market("mail claimed twice"));
        }
        if c.items.len() > MAIL_ITEMS_MAX || i64::try_from(c.gold).is_err() {
            return Err(SaveError::Market("mail claim"));
        }
        let mut uids = BTreeSet::new();
        if c.items
            .iter()
            .any(|u| !uids.insert(*u) || listed.contains(u))
        {
            return Err(SaveError::Market("mail claim items"));
        }
    }
    Ok(())
}

/// A claim that matches the stored mail: the same gold and the same item uids.
pub fn claim_matches(claim: &MailClaimDto, gold: u64, uids: &[u64]) -> bool {
    let a: BTreeSet<u64> = claim.items.iter().copied().collect();
    let b: BTreeSet<u64> = uids.iter().copied().collect();
    claim.gold == gold && a == b && a.len() == claim.items.len()
}

/// `save` without the claims that could not be settled (the mail was gone or already taken):
/// their items leave the bag and their gold the purse (not below 0), so a failed claim gives
/// nothing (§13.7: never doubled).
pub fn strip_claims(save: &CharacterSaveDto, failed: &[&MailClaimDto]) -> CharacterSaveDto {
    let uids: BTreeSet<u64> = failed
        .iter()
        .flat_map(|c| c.items.iter().copied())
        .collect();
    let gold: u64 = failed.iter().map(|c| c.gold).sum();
    let mut s = save.clone();
    s.items.retain(|i| !uids.contains(&i.uid));
    s.state.journey.buy_back.retain(|i| !uids.contains(&i.uid));
    s.state.gold = s.state.gold.saturating_sub(gold);
    for l in &mut s.state.loadouts {
        for uid in &mut l.gear {
            if uids.contains(uid) {
                *uid = 0;
            }
        }
    }
    let ids: BTreeSet<&str> = failed.iter().map(|c| c.mail_id.as_str()).collect();
    s.mail_claims.retain(|c| !ids.contains(c.mail_id.as_str()));
    s
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::domain::save::tests::save;

    fn listed(uid: u64, price: u64) -> MarketOpDto {
        let mut item = save().items[0].clone();
        item.uid = uid;
        item.bound = false;
        item.place = Place::Escrow;
        item.slot = 0;
        MarketOpDto::List {
            listing: Uuid::now_v7().to_string(),
            item: Box::new(item),
            price,
            fee: listing_fee(price),
            slot_kind: 0,
            power: 1,
        }
    }

    #[test]
    fn fee_matches_the_sim() {
        assert_eq!(listing_fee(1), 10);
        assert_eq!(listing_fee(1_050), 21);
        assert_eq!(listing_fee(1_000_000_000), 20_000_000);
    }

    #[test]
    fn a_listing_must_follow_the_rules() {
        let mut s = save();
        s.market = vec![listed(900, 1_000)];
        assert_eq!(validate_market(&s), Ok(()));
        // The listed item is still in the bag: a dupe.
        let mut s = save();
        let uid = s.items[0].uid;
        s.market = vec![listed(uid, 1_000)];
        assert!(validate_market(&s).is_err());
        // A wrong fee.
        let mut s = save();
        let mut op = listed(900, 1_000);
        if let MarketOpDto::List { fee, .. } = &mut op {
            *fee = 1;
        }
        s.market = vec![op];
        assert!(validate_market(&s).is_err());
        // A bound item never lists.
        let mut s = save();
        let mut op = listed(900, 1_000);
        if let MarketOpDto::List { item, .. } = &mut op {
            item.bound = true;
        }
        s.market = vec![op];
        assert!(validate_market(&s).is_err());
    }

    #[test]
    fn a_failed_claim_gives_nothing() {
        let mut s = save();
        s.state.gold = 100;
        let uid = s.items[1].uid;
        let claim = MailClaimDto {
            mail_id: Uuid::now_v7().to_string(),
            gold: 40,
            items: vec![uid],
        };
        s.mail_claims = vec![claim.clone()];
        assert_eq!(validate_market(&s), Ok(()));
        let out = strip_claims(&s, &[&claim]);
        assert_eq!(out.state.gold, 60);
        assert!(out.items.iter().all(|i| i.uid != uid));
        assert!(out.mail_claims.is_empty());
        assert!(claim_matches(&claim, 40, &[uid]));
        assert!(!claim_matches(&claim, 41, &[uid]));
        assert!(!claim_matches(&claim, 40, &[]));
    }
}
