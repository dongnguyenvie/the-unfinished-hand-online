//! What one session is owed of `OwnerGear` (P29): the room compares the avatar's bag, gear,
//! buy-back, open stock, counts and progress with what it last sent and sends the difference, a
//! few items a message. Buffers are sized in `new`; nothing allocates afterwards.

use rb_sim_content::ContentDb;
use rb_sim_netcode::EncodeError;
use rb_sim_netcode::zone::{
    COUNT_SLOTS, EMPTY_ITEM, GEAR_COUNTS_PER_MSG, GEAR_ITEMS_PER_MSG, GEAR_SLOTS, GearProgress,
    GearWriter, ItemBlock, SHOP_SLOTS, SLOT_BUYBACK, SLOT_COMPANION, SLOT_SHOP, SLOT_TRADE_MINE,
    SLOT_TRADE_THEIRS, TRADE_SLOTS, counts_of, item_block, own_slot,
};
use rb_sim_world::rpg::inventory::COMPANION_SLOTS;
use rb_sim_world::rpg::items::sell_value;
use rb_sim_world::zone::ZoneWorld;
use rb_sim_world::zone::state::NONE;
use rb_sim_world::zone::systems::progression;
use rb_sim_world::zone::systems::vendors::{
    BUY_BACK, repair_cost_for, shop_size, stock_bought, stock_item, stock_price, vendor_at,
};

/// A check runs every this many ticks (a session's own phase) unless a diff is pending.
const CHECK_EVERY: u32 = 2;

pub(crate) struct GearSync {
    items: Box<[ItemBlock; GEAR_SLOTS]>,
    counts: Box<[u32; COUNT_SLOTS]>,
    progress: GearProgress,
    /// Nothing was sent yet (join, resync): send every non-empty slot and the progress.
    fresh: bool,
    /// The NPC whose stock is open (world NPC index).
    shop: Option<u16>,
    /// Differences found by the last [`GearSync::build`] and not yet committed.
    p_items: [(u8, ItemBlock); GEAR_ITEMS_PER_MSG],
    p_item_n: usize,
    p_counts: [(u8, u32); GEAR_COUNTS_PER_MSG],
    p_count_n: usize,
    p_progress: Option<GearProgress>,
    /// More differences than one message holds: check again next tick.
    more: bool,
}

impl GearSync {
    pub fn new() -> Self {
        Self {
            items: Box::new([EMPTY_ITEM; GEAR_SLOTS]),
            counts: Box::new([0; COUNT_SLOTS]),
            progress: GearProgress::default(),
            fresh: true,
            shop: None,
            p_items: [(0, EMPTY_ITEM); GEAR_ITEMS_PER_MSG],
            p_item_n: 0,
            p_counts: [(0, 0); GEAR_COUNTS_PER_MSG],
            p_count_n: 0,
            p_progress: None,
            more: false,
        }
    }

    /// A new session: the client holds nothing.
    pub fn restart(&mut self) {
        self.items.fill(EMPTY_ITEM);
        self.counts.fill(0);
        self.fresh = true;
        self.shop = None;
        self.more = false;
        self.p_item_n = 0;
        self.p_count_n = 0;
        self.p_progress = None;
    }

    /// Opens the stock of NPC `npc`, or closes it (`None`).
    pub fn set_shop(&mut self, npc: Option<u16>) {
        self.shop = npc;
        self.more = true;
    }

    /// The gear message of tick `t` for avatar `avatar` written into `out`; 0 when nothing is due.
    /// Call [`GearSync::commit`] when it was handed to the outbox.
    pub fn build(
        &mut self,
        world: &ZoneWorld,
        db: &ContentDb,
        avatar: u16,
        t: u32,
        out: &mut [u8],
    ) -> Result<usize, EncodeError> {
        self.p_item_n = 0;
        self.p_count_n = 0;
        self.p_progress = None;
        let due = self.fresh || self.more || t.wrapping_add(u32::from(avatar)) % CHECK_EVERY == 0;
        if !due {
            return Ok(0);
        }
        let a = avatar as usize;
        let av = world.avatars();
        if !av.used.get(a).copied().unwrap_or(false) {
            return Ok(0);
        }
        let sheet = &av.sheet[a];
        let sell = |i: &rb_sim_world::rpg::items::ItemInstance| sell_value(db, i);
        let repair = |i: &rb_sim_world::rpg::items::ItemInstance| repair_cost_for(world, a, i);
        // Own items: bag and worn gear.
        let mut full = false;
        for slot in 0..SLOT_BUYBACK {
            let Some(b) = own_slot(db, sheet, slot, sell, repair) else {
                continue;
            };
            if !self.diff_item(slot, b) {
                full = true;
                break;
            }
        }
        // The story companion's gear.
        for slot in SLOT_COMPANION..SLOT_COMPANION + COMPANION_SLOTS {
            if !full
                && let Some(b) = own_slot(db, sheet, slot, sell, repair)
                && !self.diff_item(slot, b)
            {
                full = true;
            }
        }
        // Buy-back.
        if !full && let Some(g) = world.goods(avatar) {
            for i in 0..BUY_BACK {
                let b = g.buy_back(i as u8).map_or(EMPTY_ITEM, |it| {
                    item_block(db, it, sell_value(db, it), 0, false)
                });
                if !self.diff_item(SLOT_BUYBACK + i, b) {
                    full = true;
                    break;
                }
            }
        }
        // The open stock (closed when the avatar walked off).
        if !full {
            if let Some(npc) = self.shop
                && let Ok(vendor) = vendor_at(world, a, npc)
            {
                let n = shop_size(world, vendor).min(SHOP_SLOTS as u8);
                for i in 0..SHOP_SLOTS as u8 {
                    let b = if i < n {
                        stock_item(world, a, npc, vendor, i).map_or(EMPTY_ITEM, |it| {
                            item_block(
                                db,
                                &it,
                                stock_price(world, &it),
                                0,
                                stock_bought(world, a, npc, i),
                            )
                        })
                    } else {
                        EMPTY_ITEM
                    };
                    if !self.diff_item(SLOT_SHOP + i as usize, b) {
                        full = true;
                        break;
                    }
                }
            } else {
                self.shop = None;
                for i in 0..SHOP_SLOTS {
                    if !self.diff_item(SLOT_SHOP + i, EMPTY_ITEM) {
                        full = true;
                        break;
                    }
                }
            }
        }
        // The open trade table: what each side put on it (P20), as it is in that side's bag now.
        if !full {
            let table = world.trade_table(avatar).filter(|s| s.partner != NONE);
            let partner = table.and_then(|s| world.trade_table(s.partner).map(|p| (s.partner, p)));
            let sides = [
                (SLOT_TRADE_MINE, table.map(|s| (avatar, s))),
                (SLOT_TRADE_THEIRS, partner),
            ];
            'sides: for (base, side) in sides {
                for i in 0..TRADE_SLOTS {
                    let b = side
                        .and_then(|(who, s)| {
                            let bag = *s.offer.bags().get(i)?;
                            av.sheet
                                .get(usize::from(who))?
                                .inventory
                                .bag
                                .get(usize::from(bag))
                                .copied()
                                .flatten()
                        })
                        .map_or(EMPTY_ITEM, |it| {
                            item_block(db, &it, sell_value(db, &it), 0, false)
                        });
                    if !self.diff_item(base + i, b) {
                        full = true;
                        break 'sides;
                    }
                }
            }
        }
        // Counts.
        let mut cur = [0u32; COUNT_SLOTS];
        counts_of(&sheet.inventory, &mut cur);
        for (i, (&c, &old)) in cur.iter().zip(self.counts.iter()).enumerate() {
            if c != old {
                if self.p_count_n == GEAR_COUNTS_PER_MSG {
                    full = true;
                    break;
                }
                self.p_counts[self.p_count_n] = (i as u8, c);
                self.p_count_n += 1;
            }
        }
        let prog = GearProgress::of(sheet, &av.build[a].derived)
            .with(
                world.progression(avatar),
                progression::meditation(world, avatar),
            )
            .with_codex(world.craft_progress(avatar).map(|c| &c.codex))
            .with_roster(world.pet_squad(avatar));
        if self.fresh || prog != self.progress {
            self.p_progress = Some(prog);
        }
        self.more = full;
        let mut w = GearWriter::new(out, t)?;
        let mut refs = [(0u8, &EMPTY_ITEM); GEAR_ITEMS_PER_MSG];
        for (r, (s, b)) in refs.iter_mut().zip(self.p_items.iter()).take(self.p_item_n) {
            *r = (*s, b);
        }
        w.items(&refs[..self.p_item_n])?;
        w.counts(&self.p_counts[..self.p_count_n])?;
        if let Some(p) = &self.p_progress {
            w.progress(p)?;
        }
        Ok(w.finish())
    }

    /// Records slot `slot` as a pending change when it differs; false when the message is full.
    fn diff_item(&mut self, slot: usize, b: ItemBlock) -> bool {
        if self.items[slot] == b {
            return true;
        }
        if self.p_item_n == GEAR_ITEMS_PER_MSG {
            return false;
        }
        self.p_items[self.p_item_n] = (slot as u8, b);
        self.p_item_n += 1;
        true
    }

    /// The message of the last [`GearSync::build`] was sent: the client holds it now.
    pub fn commit(&mut self) {
        for (s, b) in &self.p_items[..self.p_item_n] {
            self.items[*s as usize] = *b;
        }
        for (i, c) in &self.p_counts[..self.p_count_n] {
            self.counts[*i as usize] = *c;
        }
        if let Some(p) = self.p_progress.take() {
            self.progress = p;
        }
        self.fresh = false;
        self.p_item_n = 0;
        self.p_count_n = 0;
    }
}
