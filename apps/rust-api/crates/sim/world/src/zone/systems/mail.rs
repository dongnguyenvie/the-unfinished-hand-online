//! The mailbox of an avatar (`docs/specs/mmo.md` §13.7, M17, phase P21). Not in the reference.
//!
//! Mail is the only way items or gold reach a character from outside its zone (market sales
//! and purchases, returns, refunds, GM). The node puts each unclaimed mail into the mailbox:
//! the ones of the character's record at entry, and the ones the worker announces on
//! `mmo:mail:<character_id>` while it plays ([`ZoneWorld::deliver_mail`]). Deduplicated by mail
//! id: a mail already in the box, or taken in this room, is ignored.
//!
//! Taking a mail at a mailbox (the market clerk or the stash) moves its items into the bag and
//! its gold into the purse and writes a pending [`MailClaim`]; the save that carries it marks
//! the mail claimed in the same transaction that adds them (`apply_save`). A crash before that
//! save leaves the mail unclaimed, so it comes again at the next entry.
//!
//! A mailbox holds [`MAILBOX`] mails whose items share a pool of [`MAIL_POOL`] slots; a mail
//! that does not fit stays in Postgres for the next entry. Heap-free after [`MailState::new`].

use crate::rpg::inventory::BAG_SIZE;
use crate::rpg::items::ItemInstance;
use crate::zone::NONE;
use crate::zone::systems::market::need_clerk;
use crate::zone::systems::vendors::{OP_MARKET, OpResult};
use crate::zone::world::{ZoneEvent, ZoneEventKind, ZoneWorld};

/// Mails one mailbox holds (§13.7).
pub const MAILBOX: usize = 32;
/// Items one mail carries (a trade refund gives back at most `trade::TRADE_ITEMS`).
pub const MAIL_ITEMS: usize = 8;
/// [`MailDelivery::title`] of a mail that grants no title.
pub const NO_TITLE: u16 = u16::MAX;
/// Item slots shared by the mails of one mailbox.
pub const MAIL_POOL: usize = 16;
/// Recently taken mail ids remembered against a late notice of the same mail.
pub const TAKEN_RING: usize = 16;
/// Claims one avatar may have waiting for its save (each forces a priority save).
pub const MAX_MAIL_PENDING: usize = 8;

/// `Action::MailTake`: op code `0x0510`.
pub const OP_MAIL_TAKE: u16 = OP_MARKET | 0x10;
/// The `OpResult` event code of a mail put into the mailbox (`value` = mail kind).
pub const OP_MAIL_ARRIVED: u16 = OP_MARKET | 0x11;

/// `mail.kind` (§4.2).
pub mod mail_kind {
    pub const MARKET_SALE: u8 = 0;
    pub const MARKET_PURCHASE: u8 = 1;
    pub const MARKET_RETURN: u8 = 2;
    pub const REFUND: u8 = 3;
    pub const SEASON: u8 = 4;
    pub const GM: u8 = 5;
    pub const EVENT: u8 = 6;
}

/// `Action::MailTake{npc, mail}`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MailOp {
    /// Take mail `mail` at the mailbox NPC `npc`.
    Take { npc: u16, mail: [u8; 16] },
}

impl MailOp {
    pub const fn code(&self) -> u16 {
        match self {
            Self::Take { .. } => OP_MAIL_TAKE,
        }
    }
}

/// One mail as the node hands it over (from `MailDto`): plain data, so it crosses the shard
/// queue inline.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct MailDelivery {
    pub id: [u8; 16],
    pub kind: u8,
    pub gold: u32,
    pub items: [Option<ItemInstance>; MAIL_ITEMS],
    /// A title the mail grants when taken (season rewards, P26): a `titles` row, [`NO_TITLE`]
    /// for none.
    pub title: u16,
}

impl MailDelivery {
    pub const EMPTY: MailDelivery = MailDelivery {
        id: [0; 16],
        kind: 0,
        gold: 0,
        items: [None; MAIL_ITEMS],
        title: NO_TITLE,
    };

    /// Items carried.
    pub fn item_count(&self) -> usize {
        self.items.iter().flatten().count()
    }
}

/// One mail in a mailbox: its items are pool slots.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MailHead {
    pub id: [u8; 16],
    pub kind: u8,
    pub gold: u32,
    /// Pool indices of its items, `u8::MAX` for none.
    pub items: [u8; MAIL_ITEMS],
    pub title: u16,
    pub used: bool,
}

impl MailHead {
    pub const EMPTY: MailHead = MailHead {
        id: [0; 16],
        kind: 0,
        gold: 0,
        items: [u8::MAX; MAIL_ITEMS],
        title: NO_TITLE,
        used: false,
    };

    pub fn item_count(&self) -> usize {
        self.items.iter().filter(|&&i| i != u8::MAX).count()
    }
}

/// The mailbox of one avatar.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mailbox {
    pub heads: [MailHead; MAILBOX],
    pub pool: [Option<ItemInstance>; MAIL_POOL],
    /// Ids taken in this room, newest at `taken_at - 1` (a ring).
    taken: [[u8; 16]; TAKEN_RING],
    taken_at: u8,
}

impl Mailbox {
    pub const EMPTY: Mailbox = Mailbox {
        heads: [MailHead::EMPTY; MAILBOX],
        pool: [None; MAIL_POOL],
        taken: [[0; 16]; TAKEN_RING],
        taken_at: 0,
    };

    /// The mail with id `id`.
    pub fn find(&self, id: &[u8; 16]) -> Option<usize> {
        self.heads.iter().position(|h| h.used && h.id == *id)
    }

    /// Mails in the box.
    pub fn len(&self) -> usize {
        self.heads.iter().filter(|h| h.used).count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn was_taken(&self, id: &[u8; 16]) -> bool {
        self.taken.iter().any(|t| t == id)
    }

    /// Adds `m` unless it is here, was taken here, or does not fit. True when added.
    pub fn put(&mut self, m: &MailDelivery) -> bool {
        if m.id == [0; 16] || self.find(&m.id).is_some() || self.was_taken(&m.id) {
            return false;
        }
        let Some(h) = self.heads.iter().position(|h| !h.used) else {
            return false;
        };
        let need = m.item_count();
        if self.pool.iter().filter(|p| p.is_none()).count() < need {
            return false;
        }
        let mut head = MailHead {
            id: m.id,
            kind: m.kind,
            gold: m.gold,
            title: m.title,
            used: true,
            ..MailHead::EMPTY
        };
        let mut k = 0;
        for it in m.items.iter().flatten() {
            if let Some(p) = self.pool.iter().position(Option::is_none) {
                self.pool[p] = Some(*it);
                head.items[k] = p as u8;
                k += 1;
            }
        }
        self.heads[h] = head;
        true
    }

    /// Removes mail `i`, remembering its id; its items are returned in `out`.
    fn take(&mut self, i: usize, out: &mut [Option<ItemInstance>; MAIL_ITEMS]) -> MailHead {
        let head = self.heads[i];
        for (k, &p) in head.items.iter().enumerate() {
            out[k] = None;
            if let Some(slot) = self.pool.get_mut(usize::from(p)) {
                out[k] = slot.take();
            }
        }
        self.heads[i] = MailHead::EMPTY;
        let at = usize::from(self.taken_at) % TAKEN_RING;
        self.taken[at] = head.id;
        self.taken_at = ((at + 1) % TAKEN_RING) as u8;
        head
    }
}

/// A taken mail waiting for the avatar's next save (`mail_claims` of the save, §13.7).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct MailClaim {
    pub id: [u8; 16],
    pub gold: u32,
    /// Uids of the items that went into the bag.
    pub uids: [u64; MAIL_ITEMS],
    pub len: u8,
}

impl MailClaim {
    pub fn uids(&self) -> &[u64] {
        &self.uids[..usize::from(self.len).min(MAIL_ITEMS)]
    }
}

/// Mailboxes and pending claims of every avatar slot.
#[derive(Clone, Debug)]
pub struct MailState {
    boxes: Vec<Mailbox>,
    pending: Vec<[MailClaim; MAX_MAIL_PENDING]>,
    pending_len: Vec<u8>,
    /// Mails that did not fit a mailbox (they come again at the next entry).
    pub overflow: u32,
}

impl MailState {
    pub(crate) fn new(avatars: usize) -> Self {
        Self {
            boxes: vec![Mailbox::EMPTY; avatars],
            pending: vec![[MailClaim::default(); MAX_MAIL_PENDING]; avatars],
            pending_len: vec![0; avatars],
            overflow: 0,
        }
    }

    pub(crate) fn reset(&mut self, a: usize) {
        if let Some(b) = self.boxes.get_mut(a) {
            *b = Mailbox::EMPTY;
        }
        if let Some(n) = self.pending_len.get_mut(a) {
            *n = 0;
        }
    }

    /// The mailbox of avatar slot `a`.
    pub fn mailbox(&self, a: usize) -> Option<&Mailbox> {
        self.boxes.get(a)
    }

    /// Moves avatar `slot`'s pending claims into `out` (the save's record); the count moved.
    pub fn drain(&mut self, slot: u16, out: &mut [MailClaim]) -> usize {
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

/// Puts `m` into the mailbox of avatar `a`; an `OP_MAIL_ARRIVED` event tells the client.
pub(crate) fn deliver(w: &mut ZoneWorld, a: usize, m: &MailDelivery) -> bool {
    if !w.avatars.used.get(a).copied().unwrap_or(false) {
        return false;
    }
    let Some(b) = w.mail.boxes.get_mut(a) else {
        return false;
    };
    if b.find(&m.id).is_some() || b.was_taken(&m.id) {
        return false;
    }
    if !b.put(m) {
        w.mail.overflow = w.mail.overflow.saturating_add(1);
        return false;
    }
    w.events.push(
        ZoneEvent::new(ZoneEventKind::OpResult, a as u16, NONE)
            .value(u32::from(OP_MAIL_ARRIVED))
            .ab(f32::from(m.kind), 0.0)
            .flags(OpResult::Ok as u8),
    );
    true
}

/// Runs one mail operation; `(result, gold received)`.
pub(crate) fn run_op(w: &mut ZoneWorld, a: usize, op: MailOp) -> (OpResult, u32) {
    match try_op(w, a, op) {
        Ok(gold) => (OpResult::Ok, gold),
        Err(r) => (r, 0),
    }
}

fn try_op(w: &mut ZoneWorld, a: usize, op: MailOp) -> Result<u32, OpResult> {
    let MailOp::Take { npc, mail } = op;
    need_clerk(w, a, npc)?;
    if w.mail
        .pending_len
        .get(a)
        .is_none_or(|&n| usize::from(n) >= MAX_MAIL_PENDING)
    {
        return Err(OpResult::Busy);
    }
    let b = &w.mail.boxes[a];
    let Some(i) = b.find(&mail) else {
        return Err(OpResult::NoMail);
    };
    let head = b.heads[i];
    let free = w.avatars.sheet[a]
        .inventory
        .bag
        .iter()
        .take(BAG_SIZE)
        .filter(|s| s.is_none())
        .count();
    if free < head.item_count() {
        return Err(OpResult::BagFull);
    }
    let gold = w.goods[a]
        .gold
        .checked_add(head.gold)
        .ok_or(OpResult::NoRoom)?;
    let mut items = [None; MAIL_ITEMS];
    let head = w.mail.boxes[a].take(i, &mut items);
    let mut claim = MailClaim {
        id: head.id,
        gold: head.gold,
        ..MailClaim::default()
    };
    let bag = &mut w.avatars.sheet[a].inventory.bag;
    for it in items.iter().flatten() {
        if let Some(slot) = bag.iter_mut().find(|s| s.is_none()) {
            let mut it = *it;
            it.fresh = true;
            *slot = Some(it);
            claim.uids[usize::from(claim.len)] = it.uid;
            claim.len += 1;
        }
    }
    w.goods[a].gold = gold;
    if head.title != NO_TITLE {
        crate::zone::systems::quests::grant_title(w, a, head.title);
    }
    let n = usize::from(w.mail.pending_len[a]);
    w.mail.pending[a][n] = claim;
    w.mail.pending_len[a] += 1;
    Ok(head.gold)
}

pub(crate) fn hash_state(h: &mut crate::StateHasher, w: &ZoneWorld) {
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] {
            continue;
        }
        for head in w.mail.boxes[a].heads.iter().filter(|h| h.used) {
            h.u64(u64::from_be_bytes([
                head.id[8],
                head.id[9],
                head.id[10],
                head.id[11],
                head.id[12],
                head.id[13],
                head.id[14],
                head.id[15],
            ]));
            h.u32(head.gold);
        }
        h.u32(u32::from(w.mail.pending_len[a]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rb_sim_content::common::Rarity;
    use rb_sim_content::ids::ItemBaseId;

    fn mail(id: u8, items: usize) -> MailDelivery {
        let mut m = MailDelivery {
            id: [id; 16],
            gold: 5,
            ..MailDelivery::EMPTY
        };
        for k in 0..items {
            m.items[k] = Some(ItemInstance::new(
                u64::from(id) * 100 + k as u64,
                ItemBaseId(0),
                Rarity::Common,
                1,
            ));
        }
        m
    }

    #[test]
    fn a_mailbox_dedupes_and_shares_its_pool() {
        let mut b = Mailbox::EMPTY;
        assert!(b.put(&mail(1, 8)));
        assert!(!b.put(&mail(1, 8)), "same id twice");
        assert!(b.put(&mail(2, 8)));
        assert!(!b.put(&mail(3, 1)), "pool full");
        assert!(b.put(&mail(4, 0)), "gold only still fits");
        let mut out = [None; MAIL_ITEMS];
        let i = b.find(&[1; 16]).unwrap_or(usize::MAX);
        let h = b.take(i, &mut out);
        assert_eq!(h.gold, 5);
        assert_eq!(out.iter().flatten().count(), 8);
        assert!(
            !b.put(&mail(1, 0)),
            "a taken mail never comes back in this room"
        );
        assert!(b.put(&mail(3, 1)));
        assert_eq!(b.len(), 3);
    }
}
