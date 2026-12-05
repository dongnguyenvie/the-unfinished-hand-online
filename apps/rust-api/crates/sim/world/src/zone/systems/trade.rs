//! Direct trade between two avatars of one zone room (`docs/specs/mmo.md` §13.7, §16.2, phase
//! P20). Not in the reference.
//!
//! Flow: `Open{with}` from both sides opens the table → each side `Offer`s bag items and `Gold`
//! → each side `Lock`s its offer → each side `Confirm`s once both are locked → the trade step of
//! that tick commits both sides at once (items swap bags, gold swaps purses) and reports a
//! [`TradeCommit`]. The room saves both characters as one `characters.save-pair` job from it.
//!
//! Rules: both avatars alive and within [`TRADE_RANGE`] the whole time; bound items are never
//! offered; an offer change (`Offer`, `Withdraw`, `Gold`, `Unlock`) unlocks both sides; at the
//! commit every offered item must still be in its bag slot exactly as it was offered (same uid,
//! upgrade, sockets, gems, affixes: an item upgraded down or unsocketed after the partner saw it
//! cancels the trade), the purses must
//! cover the gold and each bag must have room, or the trade is cancelled whole. A commit moves
//! nothing when a check fails, so no item can be in both bags or in neither.
//!
//! In a room that saves its characters a confirmed trade waits for a save that holds what each side
//! gives (a tick or two): see [`TradeState::after_save`].
//!
//! Commands are latched by `apply` and run by the trade step after the vendor step, so an
//! inventory operation of the same tick is seen. Heap-free after `new`.

use rb_sim_math::len2;

use crate::rpg::inventory::BAG_SIZE;
use crate::rpg::items::ItemInstance;
use crate::zone::state::NONE;
use crate::zone::systems::vendors::OP_TRADE;
use crate::zone::world::{ZoneCommand, ZoneCommandKind, ZoneEvent, ZoneEventKind, ZoneWorld};

/// Both avatars stay within this distance (§16.2: 6 units).
pub const TRADE_RANGE: f32 = 6.0;
/// Items one side may put on the table.
pub const TRADE_ITEMS: usize = 8;
/// Trade commands latched between two ticks; more are counted in `dropped`.
pub const MAX_TRADE_OPS: usize = 128;

/// `Action::Trade{op}`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TradeOp {
    /// Asks avatar `with` to trade; when `with` already asked this avatar, the table opens.
    Open { with: u16 },
    /// Puts bag slot `bag` on the table.
    Offer { bag: u16 },
    /// Takes bag slot `bag` off the table.
    Withdraw { bag: u16 },
    /// Sets the gold on the table.
    Gold { amount: u32 },
    /// Freezes this side's offer.
    Lock,
    /// Unfreezes both sides.
    Unlock,
    /// Accepts the other side's locked offer; the trade commits when both confirmed.
    Confirm,
    /// Closes the table (or withdraws an ask).
    Cancel,
}

impl TradeOp {
    /// Code of the operation (`vendors::OP_TRADE` range).
    pub const fn code(&self) -> u16 {
        OP_TRADE
            | match self {
                Self::Open { .. } => 0,
                Self::Offer { .. } => 1,
                Self::Withdraw { .. } => 2,
                Self::Gold { .. } => 3,
                Self::Lock => 4,
                Self::Unlock => 5,
                Self::Confirm => 6,
                Self::Cancel => 7,
            }
    }
}

/// What a trade operation or step did (`ZoneEvent::flags` of [`ZoneEventKind::Trade`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum TradeResult {
    Ok = 0,
    /// The other avatar is gone, dead or the avatar itself.
    NoPartner,
    TooFar,
    /// One side is already trading with someone else.
    Busy,
    /// No open table.
    NotTrading,
    NothingThere,
    /// Bound items never trade (§16.2).
    Bound,
    /// Already on the table, or the table is full.
    TableFull,
    /// The offer is locked: `Unlock` first.
    Locked,
    /// `Confirm` before both sides locked.
    NotLocked,
    NoGold,
    /// A bag has no room for what it would receive.
    BagFull,
    /// An offered item moved or changed before the commit.
    Changed,
    /// The other side cancelled, left, died or walked away.
    Cancelled,
}

/// The `value` of a [`ZoneEventKind::Trade`] event.
pub mod trade_event {
    /// `actor` asked `other`.
    pub const ASKED: u32 = 0;
    /// The table of `actor` and `other` opened.
    pub const OPENED: u32 = 1;
    /// The offer of `actor` changed (both sides unlocked). `a` is the low 16 bits of the gold
    /// `actor` now puts on the table, `b` the high 16 bits (both exact in an `f32`).
    pub const OFFER: u32 = 2;
    pub const LOCKED: u32 = 3;
    pub const CONFIRMED: u32 = 4;
    /// The trade committed (one event per side).
    pub const DONE: u32 = 5;
    /// The table closed without a trade; `flags` is the reason.
    pub const CANCELLED: u32 = 6;
    /// An operation was refused; `flags` is the reason, `a` the op code (`0x03xx`).
    pub const REFUSED: u32 = 7;
}

/// One side's offer: bag slots with the uid they held when offered, the item as it was then,
/// and gold.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Offer {
    bags: [u16; TRADE_ITEMS],
    uids: [u64; TRADE_ITEMS],
    /// Each offered item when it was put on the table; the commit refuses any change to it.
    items: [Option<ItemInstance>; TRADE_ITEMS],
    len: u8,
    pub gold: u32,
}

impl Offer {
    pub const EMPTY: Offer = Offer {
        bags: [0; TRADE_ITEMS],
        uids: [0; TRADE_ITEMS],
        items: [None; TRADE_ITEMS],
        len: 0,
        gold: 0,
    };

    /// Offered bag slots.
    pub fn bags(&self) -> &[u16] {
        &self.bags[..usize::from(self.len)]
    }

    /// Offered uids, in offer order.
    pub fn uids(&self) -> &[u64] {
        &self.uids[..usize::from(self.len)]
    }

    fn has(&self, bag: u16) -> bool {
        self.bags().contains(&bag)
    }

    fn push(&mut self, bag: u16, item: ItemInstance) -> bool {
        let n = usize::from(self.len);
        if n >= TRADE_ITEMS || self.has(bag) {
            return false;
        }
        self.bags[n] = bag;
        self.uids[n] = item.uid;
        self.items[n] = Some(item);
        self.len += 1;
        true
    }

    fn remove(&mut self, bag: u16) -> bool {
        let n = usize::from(self.len);
        let Some(k) = self.bags[..n].iter().position(|&b| b == bag) else {
            return false;
        };
        for j in k..n - 1 {
            self.bags[j] = self.bags[j + 1];
            self.uids[j] = self.uids[j + 1];
            self.items[j] = self.items[j + 1];
        }
        self.items[n - 1] = None;
        self.len -= 1;
        true
    }
}

/// The trade table of one avatar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TradeSlot {
    /// The avatar this one asked ([`NONE`]).
    pub asked: u16,
    /// The other side of an open table ([`NONE`]).
    pub partner: u16,
    pub offer: Offer,
    pub locked: bool,
    pub confirmed: bool,
    /// The last save taken of this side holds its offer as it is ([`note_save`]).
    pub saved: bool,
}

impl TradeSlot {
    pub const IDLE: TradeSlot = TradeSlot {
        asked: NONE,
        partner: NONE,
        offer: Offer::EMPTY,
        locked: false,
        confirmed: false,
        saved: false,
    };
}

/// What one side gave in a committed trade.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TradeSide {
    pub avatar: u16,
    pub gold: u32,
    items: [u64; TRADE_ITEMS],
    len: u8,
}

impl TradeSide {
    pub const EMPTY: TradeSide = TradeSide {
        avatar: NONE,
        gold: 0,
        items: [0; TRADE_ITEMS],
        len: 0,
    };

    /// The uids this side gave.
    pub fn items(&self) -> &[u64] {
        &self.items[..usize::from(self.len)]
    }
}

/// A committed trade: both sides moved in the same tick.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TradeCommit {
    /// Unique across rooms: taken from the zone's item uid counter (§8.6).
    pub id: u64,
    pub a: TradeSide,
    pub b: TradeSide,
}

impl TradeCommit {
    pub const EMPTY: TradeCommit = TradeCommit {
        id: 0,
        a: TradeSide::EMPTY,
        b: TradeSide::EMPTY,
    };
}

/// Tables, latched operations and the commits of the last tick.
#[derive(Clone, Debug)]
pub struct TradeState {
    pub slots: Vec<TradeSlot>,
    queue: Vec<(u16, TradeOp)>,
    /// Trades committed by the last tick.
    pub commits: Vec<TradeCommit>,
    /// Operations refused because the queue was full.
    pub dropped: u32,
    /// The room saves the characters: a trade commits only once a save holds what each side gives.
    /// The stored trade moves the items' rows, and one just dropped or picked up has none yet (§16.2).
    pub after_save: bool,
    /// Saves are queued that will be written from the world as it is then: no trade may come first.
    pub hold: bool,
}

impl TradeState {
    pub(crate) fn new(max_avatars: usize) -> Self {
        Self {
            slots: vec![TradeSlot::IDLE; max_avatars],
            queue: Vec::with_capacity(MAX_TRADE_OPS),
            // At most one trade per avatar pair a tick.
            commits: Vec::with_capacity(max_avatars / 2 + 1),
            dropped: 0,
            after_save: false,
            hold: false,
        }
    }
}

fn alive(w: &ZoneWorld, a: usize) -> bool {
    w.avatars.used.get(a).copied().unwrap_or(false) && !w.avatars.life[a].dead
}

fn near(w: &ZoneWorld, a: usize, b: usize) -> bool {
    let (p, q) = (w.avatars.mv[a], w.avatars.mv[b]);
    len2(p.x - q.x, p.z - q.z) <= TRADE_RANGE * TRADE_RANGE
}

fn event(w: &mut ZoneWorld, a: usize, other: u16, value: u32, result: TradeResult, op: u16) {
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Trade, a as u16, other)
            .value(value)
            .ab(f32::from(op), 0.0)
            .flags(result as u8),
    );
}

/// The offer of `a` changed: both sides see its gold (`trade_event::OFFER`).
fn offer_event(w: &mut ZoneWorld, a: usize) {
    let (other, gold) = (w.trade.slots[a].partner, w.trade.slots[a].offer.gold);
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Trade, a as u16, other)
            .value(trade_event::OFFER)
            .ab(
                f32::from((gold & 0xffff) as u16),
                f32::from((gold >> 16) as u16),
            )
            .flags(TradeResult::Ok as u8),
    );
}

/// `Trade{op}` commands of `apply`, kept for the trade step.
pub(crate) fn latch(w: &mut ZoneWorld, cmds: &[ZoneCommand]) {
    for c in cmds {
        if let ZoneCommandKind::Trade(op) = c.kind {
            if super::zones::leaving(w, usize::from(c.avatar)) {
                continue;
            }
            if w.trade.queue.len() < MAX_TRADE_OPS {
                w.trade.queue.push((c.avatar, op));
            } else {
                w.trade.dropped = w.trade.dropped.saturating_add(1);
            }
        }
    }
}

/// The table of avatar `slot`, while it is in the world.
pub fn table(w: &ZoneWorld, slot: u16) -> Option<&TradeSlot> {
    let i = usize::from(slot);
    w.trade.slots.get(i).filter(|_| w.avatars.used[i])
}

/// Closes the table of `a` and its partner's, with `why` for both.
fn close(w: &mut ZoneWorld, a: usize, why: TradeResult) {
    let p = w.trade.slots[a].partner;
    w.trade.slots[a] = TradeSlot::IDLE;
    if let Some(ps) = w.trade.slots.get_mut(usize::from(p))
        && usize::from(ps.partner) == a
    {
        *ps = TradeSlot::IDLE;
        event(w, usize::from(p), a as u16, trade_event::CANCELLED, why, 0);
    }
    event(w, a, p, trade_event::CANCELLED, why, 0);
}

/// Avatar `a` left: its table closes and nobody keeps an ask to it.
pub(crate) fn forget(w: &mut ZoneWorld, a: u16) {
    let i = usize::from(a);
    if w.trade.slots.get(i).is_some_and(|s| s.partner != NONE) {
        close(w, i, TradeResult::Cancelled);
    }
    if let Some(s) = w.trade.slots.get_mut(i) {
        *s = TradeSlot::IDLE;
    }
    for s in &mut w.trade.slots {
        if s.asked == a {
            s.asked = NONE;
        }
    }
    w.trade.queue.retain(|(owner, _)| *owner != a);
}

/// Any offer change unlocks both sides (the other side must look again).
fn unlock_both(w: &mut ZoneWorld, a: usize) {
    let p = usize::from(w.trade.slots[a].partner);
    for i in [a, p] {
        if let Some(s) = w.trade.slots.get_mut(i) {
            s.locked = false;
            s.confirmed = false;
            s.saved = false;
        }
    }
}

fn run_op(w: &mut ZoneWorld, a: usize, op: TradeOp) -> TradeResult {
    let me = w.trade.slots[a];
    match op {
        TradeOp::Open { with } => {
            let b = usize::from(with);
            // A wanderer never opens a table (issue 116): asking one is never answered.
            if b == a || !alive(w, b) || super::pvp::wanderer(w, a) {
                return TradeResult::NoPartner;
            }
            if me.partner != NONE || w.trade.slots[b].partner != NONE {
                return TradeResult::Busy;
            }
            if !near(w, a, b) {
                return TradeResult::TooFar;
            }
            if usize::from(w.trade.slots[b].asked) == a {
                w.trade.slots[a] = TradeSlot {
                    partner: with,
                    ..TradeSlot::IDLE
                };
                w.trade.slots[b] = TradeSlot {
                    partner: a as u16,
                    ..TradeSlot::IDLE
                };
                event(w, a, with, trade_event::OPENED, TradeResult::Ok, 0);
                event(w, b, a as u16, trade_event::OPENED, TradeResult::Ok, 0);
            } else {
                w.trade.slots[a].asked = with;
                event(w, a, with, trade_event::ASKED, TradeResult::Ok, 0);
            }
            TradeResult::Ok
        }
        TradeOp::Cancel => {
            if me.partner == NONE {
                w.trade.slots[a].asked = NONE;
            } else {
                close(w, a, TradeResult::Cancelled);
            }
            TradeResult::Ok
        }
        _ if me.partner == NONE => TradeResult::NotTrading,
        TradeOp::Offer { bag } => {
            if me.locked {
                return TradeResult::Locked;
            }
            let Some(item) = bag_item(w, a, bag) else {
                return TradeResult::NothingThere;
            };
            if item.bound {
                return TradeResult::Bound;
            }
            if !w.trade.slots[a].offer.push(bag, item) {
                return TradeResult::TableFull;
            }
            unlock_both(w, a);
            offer_event(w, a);
            TradeResult::Ok
        }
        TradeOp::Withdraw { bag } => {
            if me.locked {
                return TradeResult::Locked;
            }
            if !w.trade.slots[a].offer.remove(bag) {
                return TradeResult::NothingThere;
            }
            unlock_both(w, a);
            offer_event(w, a);
            TradeResult::Ok
        }
        TradeOp::Gold { amount } => {
            if me.locked {
                return TradeResult::Locked;
            }
            if amount > w.goods[a].gold {
                return TradeResult::NoGold;
            }
            w.trade.slots[a].offer.gold = amount;
            unlock_both(w, a);
            offer_event(w, a);
            TradeResult::Ok
        }
        TradeOp::Lock => {
            w.trade.slots[a].locked = true;
            event(w, a, me.partner, trade_event::LOCKED, TradeResult::Ok, 0);
            TradeResult::Ok
        }
        TradeOp::Unlock => {
            unlock_both(w, a);
            offer_event(w, a);
            TradeResult::Ok
        }
        TradeOp::Confirm => {
            let other = w.trade.slots[usize::from(me.partner)];
            if !me.locked || !other.locked {
                return TradeResult::NotLocked;
            }
            w.trade.slots[a].confirmed = true;
            event(w, a, me.partner, trade_event::CONFIRMED, TradeResult::Ok, 0);
            TradeResult::Ok
        }
    }
}

fn bag_item(w: &ZoneWorld, a: usize, bag: u16) -> Option<ItemInstance> {
    w.avatars.sheet[a]
        .inventory
        .bag
        .get(usize::from(bag))
        .copied()
        .flatten()
}

/// Every offered item is still where it was offered, unbound, and unchanged since the offer.
/// Only the "new" mark (`fresh`) may differ: the client clears it by looking at the bag.
fn offer_holds(w: &ZoneWorld, a: usize, o: &Offer) -> bool {
    o.bags()
        .iter()
        .zip(&o.items)
        .all(|(&bag, then)| match (bag_item(w, a, bag), then) {
            (Some(mut now), Some(then)) => {
                now.fresh = then.fresh;
                !now.bound && now == *then
            }
            _ => false,
        })
}

/// A save of avatar `slot` was just taken: whether its open table has an offer that the save holds,
/// so that the trade's save must come after this one.
pub(crate) fn note_save(w: &mut ZoneWorld, slot: u16) -> bool {
    let a = usize::from(slot);
    let Some(s) = table(w, slot).copied().filter(|s| s.partner != NONE) else {
        return false;
    };
    let holds = s.offer.len > 0 && offer_holds(w, a, &s.offer);
    w.trade.slots[a].saved = holds;
    holds
}

/// Both sides of the table of avatar `slot` confirmed and the trade waits for a save of this one.
pub(crate) fn needs_save(w: &ZoneWorld, slot: u16) -> bool {
    w.trade.after_save
        && table(w, slot).is_some_and(|s| {
            s.confirmed
                && s.offer.len > 0
                && !s.saved
                && table(w, s.partner).is_some_and(|p| p.confirmed)
        })
}

/// Free bag slots of `a` once its own offer has left the bag.
fn room_after(w: &ZoneWorld, a: usize, o: &Offer) -> usize {
    let bag = &w.avatars.sheet[a].inventory.bag;
    bag.iter().filter(|s| s.is_none()).count() + usize::from(o.len)
}

/// Checks both sides; `Ok` when the commit can move everything.
fn check(w: &ZoneWorld, a: usize, b: usize) -> TradeResult {
    let (oa, ob) = (w.trade.slots[a].offer, w.trade.slots[b].offer);
    if !offer_holds(w, a, &oa) || !offer_holds(w, b, &ob) {
        return TradeResult::Changed;
    }
    let (ga, gb) = (w.goods[a].gold, w.goods[b].gold);
    if oa.gold > ga || ob.gold > gb {
        return TradeResult::NoGold;
    }
    // Purse after the swap must fit u32.
    if (ga - oa.gold).checked_add(ob.gold).is_none()
        || (gb - ob.gold).checked_add(oa.gold).is_none()
    {
        return TradeResult::NoGold;
    }
    if room_after(w, a, &oa) < usize::from(ob.len) || room_after(w, b, &ob) < usize::from(oa.len) {
        return TradeResult::BagFull;
    }
    TradeResult::Ok
}

/// Moves both offers. Called only after [`check`] passed in the same step.
fn commit(w: &mut ZoneWorld, a: usize, b: usize) -> TradeCommit {
    let (oa, ob) = (w.trade.slots[a].offer, w.trade.slots[b].offer);
    let mut from_a = [None::<ItemInstance>; TRADE_ITEMS];
    let mut from_b = [None::<ItemInstance>; TRADE_ITEMS];
    for (k, &bag) in oa.bags().iter().enumerate() {
        from_a[k] = w.avatars.sheet[a].inventory.bag[usize::from(bag)].take();
    }
    for (k, &bag) in ob.bags().iter().enumerate() {
        from_b[k] = w.avatars.sheet[b].inventory.bag[usize::from(bag)].take();
    }
    put_all(&mut w.avatars.sheet[a].inventory.bag, &from_b);
    put_all(&mut w.avatars.sheet[b].inventory.bag, &from_a);
    w.goods[a].gold = w.goods[a].gold - oa.gold + ob.gold;
    w.goods[b].gold = w.goods[b].gold - ob.gold + oa.gold;
    let id = w.next_uid;
    w.next_uid = w.next_uid.wrapping_add(1);
    TradeCommit {
        id,
        a: side(a, &oa),
        b: side(b, &ob),
    }
}

fn put_all(bag: &mut [Option<ItemInstance>; BAG_SIZE], items: &[Option<ItemInstance>]) {
    for it in items.iter().flatten() {
        // Room was checked: `room_after` counts the slots this side's offer just freed.
        if let Some(slot) = bag.iter_mut().find(|s| s.is_none()) {
            let mut it = *it;
            it.fresh = true;
            *slot = Some(it);
        }
    }
}

fn side(avatar: usize, o: &Offer) -> TradeSide {
    let mut s = TradeSide {
        avatar: avatar as u16,
        gold: o.gold,
        ..TradeSide::EMPTY
    };
    for (k, &uid) in o.uids().iter().enumerate() {
        s.items[k] = uid;
    }
    s.len = o.len;
    s
}

/// The trade step: latched operations in order, then range and life checks, then commits.
pub fn run(w: &mut ZoneWorld) {
    w.trade.commits.clear();
    let mut k = 0;
    while k < w.trade.queue.len() {
        let (avatar, op) = w.trade.queue[k];
        k += 1;
        let a = usize::from(avatar);
        if !alive(w, a) {
            continue;
        }
        let r = run_op(w, a, op);
        if r != TradeResult::Ok {
            let other = w.trade.slots[a].partner;
            event(w, a, other, trade_event::REFUSED, r, op.code());
        }
    }
    w.trade.queue.clear();

    for a in 0..w.trade.slots.len() {
        let s = w.trade.slots[a];
        if s.asked != NONE && (!alive(w, usize::from(s.asked)) || !alive(w, a)) {
            w.trade.slots[a].asked = NONE;
        }
        let b = usize::from(s.partner);
        // Each table once, from its lower side.
        if s.partner == NONE || b < a {
            continue;
        }
        if !alive(w, a) || !alive(w, b) {
            close(w, a, TradeResult::Cancelled);
            continue;
        }
        if !near(w, a, b) {
            close(w, a, TradeResult::TooFar);
            continue;
        }
        if !(s.confirmed && w.trade.slots[b].confirmed) {
            continue;
        }
        let r = check(w, a, b);
        if r != TradeResult::Ok {
            close(w, a, r);
            continue;
        }
        if w.trade.after_save
            && (w.trade.hold || needs_save(w, a as u16) || needs_save(w, s.partner))
        {
            continue;
        }
        let c = commit(w, a, b);
        w.trade.slots[a] = TradeSlot::IDLE;
        w.trade.slots[b] = TradeSlot::IDLE;
        event(w, a, b as u16, trade_event::DONE, TradeResult::Ok, 0);
        event(w, b, a as u16, trade_event::DONE, TradeResult::Ok, 0);
        if w.trade.commits.len() < w.trade.commits.capacity() {
            w.trade.commits.push(c);
        }
    }
}
