//! The marketplace at a town's market clerk (`docs/specs/mmo.md` §13.7, M17, phase P21). Not in
//! the reference.
//!
//! The sim never sees another character's listing: it takes what leaves this avatar and writes
//! a pending [`MarketEntry`]; the save that carries it settles it in Postgres (`apply_save`),
//! in the transaction that writes the character, so nothing is lost or doubled on a crash.
//!
//! - **List**: a bag item (not bound) and a price; the listing fee (2 %, at least 10 gold) is
//!   paid now and the item leaves the bag into escrow. The listing id comes from the zone's
//!   uid counter, so the save is idempotent.
//! - **Buy**: a listing id and its price; the gold leaves the purse into a hold. The item (or
//!   a refund, when someone else was first) comes back by mail.
//! - **Cancel**: a listing id; the item comes back by mail when the listing was this
//!   character's and still open.
//!
//! Every accepted op asks for a priority save (the room reads the `OpResult` events). Heap-free
//! after [`MarketState::new`].

use rb_sim_content::common::NpcRole;
use rb_sim_math::len2;

use crate::rpg::items::ItemInstance;
use crate::zone::systems::pvp;
use crate::zone::systems::vendors::{OP_MARKET, OpResult, VENDOR_RANGE};
use crate::zone::world::ZoneWorld;

/// Open listings one character may have (§13.7).
pub const MAX_LISTINGS: u16 = 20;
/// The highest price (§13.7: ≤ 10⁹).
pub const MAX_PRICE: u32 = 1_000_000_000;
/// The listing fee: 2 % of the price (§13.7, design default 11).
pub const FEE_PERCENT: u32 = 2;
/// The smallest listing fee.
pub const MIN_FEE: u32 = 10;
/// Market operations one avatar may have waiting for its save. Each forces a priority save,
/// so this many in one save window is already a flood.
pub const MAX_MARKET_PENDING: usize = 8;
/// The site NPC role (`SiteNpcRole::Stash`) that stands in for the market clerk and the
/// mailbox: generated towns have no clerk of their own until content NPCs are placed.
pub(crate) const SITE_CLERK_ROLE: u8 = 3;

/// The listing fee of `price`.
#[inline]
pub const fn listing_fee(price: u32) -> u32 {
    let fee = price / 100 * FEE_PERCENT + (price % 100) * FEE_PERCENT / 100;
    if fee < MIN_FEE { MIN_FEE } else { fee }
}

/// The uuid bytes of the listing with uid `uid` (`market_listings.id`): `rbmarket` then the
/// uid, big endian. Unique because uids are (§8.6).
#[inline]
pub const fn listing_id(uid: u64) -> [u8; 16] {
    let u = uid.to_be_bytes();
    [
        b'r', b'b', b'm', b'a', b'r', b'k', b'e', b't', u[0], u[1], u[2], u[3], u[4], u[5], u[6],
        u[7],
    ]
}

/// `Action::Market{op}`: op codes `0x0500..=0x050F` (mail takes `0x0510..`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MarketOp {
    /// List bag slot `bag` for `price` gold at clerk `npc`.
    List { npc: u16, bag: u16, price: u32 },
    /// Buy listing `listing` for `price` (the price the buyer saw: a changed price refunds).
    Buy {
        npc: u16,
        listing: [u8; 16],
        price: u32,
    },
    /// Take listing `listing` off the market.
    Cancel { npc: u16, listing: [u8; 16] },
}

impl MarketOp {
    /// Code of the operation in `Outcome::op`.
    pub const fn code(&self) -> u16 {
        OP_MARKET
            | match self {
                Self::List { .. } => 0,
                Self::Buy { .. } => 1,
                Self::Cancel { .. } => 2,
            }
    }
}

/// What a pending entry asks the save to settle.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MarketKind {
    #[default]
    List,
    Buy,
    Cancel,
}

/// One market operation waiting for the avatar's next save (`market` of the save, §13.7).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct MarketEntry {
    pub kind: MarketKind,
    pub listing: [u8; 16],
    /// List: the asking price; Buy: the gold held.
    pub price: u32,
    /// List: the fee paid.
    pub fee: u32,
    /// Buy: the hold id (a zone uid), the reference of a refund.
    pub hold: u64,
    /// List: the item in escrow.
    pub item: Option<ItemInstance>,
}

/// Per-avatar open listing counts and pending entries.
#[derive(Clone, Debug)]
pub struct MarketState {
    /// Open listings of the character: the count at entry plus the ones listed here.
    open: Vec<u16>,
    pending: Vec<[MarketEntry; MAX_MARKET_PENDING]>,
    pending_len: Vec<u8>,
}

impl MarketState {
    pub(crate) fn new(avatars: usize) -> Self {
        Self {
            open: vec![0; avatars],
            pending: vec![[MarketEntry::default(); MAX_MARKET_PENDING]; avatars],
            pending_len: vec![0; avatars],
        }
    }

    pub(crate) fn reset(&mut self, a: usize) {
        if let Some(n) = self.open.get_mut(a) {
            *n = 0;
        }
        if let Some(n) = self.pending_len.get_mut(a) {
            *n = 0;
        }
    }

    /// Sets the open listing count of a joined avatar (from its record).
    pub(crate) fn set_open(&mut self, a: usize, n: u16) {
        if let Some(o) = self.open.get_mut(a) {
            *o = n;
        }
    }

    /// The open listing count of avatar `a`.
    pub fn open(&self, a: usize) -> u16 {
        self.open.get(a).copied().unwrap_or(0)
    }

    fn room(&self, a: usize) -> bool {
        self.pending_len
            .get(a)
            .is_some_and(|&n| usize::from(n) < MAX_MARKET_PENDING)
    }

    fn push(&mut self, a: usize, e: MarketEntry) {
        let Some(len) = self.pending_len.get_mut(a) else {
            return;
        };
        let i = usize::from(*len);
        if i < MAX_MARKET_PENDING {
            self.pending[a][i] = e;
            *len += 1;
        }
    }

    /// Moves avatar `slot`'s pending entries into `out` (the save's record); the count moved.
    pub fn drain(&mut self, slot: u16, out: &mut [MarketEntry]) -> usize {
        let a = usize::from(slot);
        let Some(len) = self.pending_len.get_mut(a) else {
            return 0;
        };
        let n = usize::from(*len).min(out.len());
        out[..n].copy_from_slice(&self.pending[a][..n]);
        let rest = usize::from(*len) - n;
        if rest > 0 {
            self.pending[a].copy_within(n..usize::from(*len), 0);
        }
        *len = rest as u8;
        n
    }
}

/// Avatar `a` stands next to a market clerk (or the stash NPC of a generated town) and is not a
/// red name (`pvp::outlaw`). Also the mailbox check of `mail`.
pub(crate) fn need_clerk(w: &ZoneWorld, a: usize, npc: u16) -> Result<(), OpResult> {
    let Some(n) = w.npcs.list.get(usize::from(npc)) else {
        return Err(OpResult::UnknownVendor);
    };
    let v = &w.avatars.mv[a];
    if len2(v.x - n.x, v.z - n.z) > VENDOR_RANGE * VENDOR_RANGE {
        return Err(OpResult::NotNearVendor);
    }
    let clerk = match n.npc.and_then(|id| w.db.npcs.get(id.index())) {
        Some(def) => matches!(def.role, NpcRole::MarketClerk | NpcRole::Stash),
        None => n.role == SITE_CLERK_ROLE,
    };
    // A wanderer never reaches the market or the stash (issue 116).
    if !clerk || pvp::wanderer(w, a) {
        return Err(OpResult::WrongVendor);
    }
    // Red names are refused by the clerk (P27, §15.3), as by the town vendors.
    if pvp::outlaw(w, a) {
        return Err(OpResult::Outlaw);
    }
    Ok(())
}

/// Runs one market operation; `(result, gold spent)`.
pub(crate) fn run_op(w: &mut ZoneWorld, a: usize, op: MarketOp) -> (OpResult, u32) {
    match try_op(w, a, op) {
        Ok(gold) => (OpResult::Ok, gold),
        Err(r) => (r, 0),
    }
}

fn try_op(w: &mut ZoneWorld, a: usize, op: MarketOp) -> Result<u32, OpResult> {
    let npc = match op {
        MarketOp::List { npc, .. } | MarketOp::Buy { npc, .. } | MarketOp::Cancel { npc, .. } => {
            npc
        }
    };
    need_clerk(w, a, npc)?;
    if !w.market.room(a) {
        return Err(OpResult::Busy);
    }
    match op {
        MarketOp::List { bag, price, .. } => {
            if price == 0 || price > MAX_PRICE {
                return Err(OpResult::BadPrice);
            }
            if w.market.open(a) >= MAX_LISTINGS {
                return Err(OpResult::TooManyListings);
            }
            let Some(item) = w.avatars.sheet[a]
                .inventory
                .bag
                .get(usize::from(bag))
                .copied()
                .flatten()
            else {
                return Err(OpResult::NothingThere);
            };
            if item.bound {
                return Err(OpResult::Bound);
            }
            let fee = listing_fee(price);
            let goods = &mut w.goods[a];
            goods.gold = goods.gold.checked_sub(fee).ok_or(OpResult::NoGold)?;
            w.avatars.sheet[a].inventory.bag[usize::from(bag)] = None;
            let uid = w.next_uid;
            w.next_uid = w.next_uid.wrapping_add(1);
            w.market.push(
                a,
                MarketEntry {
                    kind: MarketKind::List,
                    listing: listing_id(uid),
                    price,
                    fee,
                    hold: 0,
                    item: Some(item),
                },
            );
            w.market.open[a] = w.market.open[a].saturating_add(1);
            Ok(fee)
        }
        MarketOp::Buy { listing, price, .. } => {
            if price == 0 || price > MAX_PRICE {
                return Err(OpResult::BadPrice);
            }
            let goods = &mut w.goods[a];
            goods.gold = goods.gold.checked_sub(price).ok_or(OpResult::NoGold)?;
            let hold = w.next_uid;
            w.next_uid = w.next_uid.wrapping_add(1);
            w.market.push(
                a,
                MarketEntry {
                    kind: MarketKind::Buy,
                    listing,
                    price,
                    fee: 0,
                    hold,
                    item: None,
                },
            );
            Ok(price)
        }
        MarketOp::Cancel { listing, .. } => {
            w.market.push(
                a,
                MarketEntry {
                    kind: MarketKind::Cancel,
                    listing,
                    ..MarketEntry::default()
                },
            );
            Ok(0)
        }
    }
}

pub(crate) fn hash_state(h: &mut crate::StateHasher, w: &ZoneWorld) {
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] {
            continue;
        }
        h.u32(u32::from(w.market.open[a]));
        let n = usize::from(w.market.pending_len[a]);
        h.u32(n as u32);
        for e in &w.market.pending[a][..n] {
            h.u32(e.kind as u32);
            h.u32(e.price);
            h.u32(e.fee);
            h.u64(e.hold);
            h.u64(e.item.map_or(0, |i| i.uid));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fee_is_two_percent_with_a_floor() {
        assert_eq!(listing_fee(1), MIN_FEE);
        assert_eq!(listing_fee(499), MIN_FEE);
        assert_eq!(listing_fee(1_000), 20);
        assert_eq!(listing_fee(1_050), 21);
        assert_eq!(listing_fee(MAX_PRICE), 20_000_000);
    }

    #[test]
    fn listing_ids_follow_uids() {
        assert_ne!(listing_id(1), listing_id(2));
        assert_eq!(&listing_id(0x0102)[..8], b"rbmarket");
        assert_eq!(listing_id(0x0102)[14..], [1, 2]);
    }
}
