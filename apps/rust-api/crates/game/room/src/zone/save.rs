//! `ZoneRoom` save queuing, snapshotting, trade pairs and panic/shutdown save flush.

use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::player::Link;
use crate::zone::record::{
    AvatarRecord, SatchelSpot, SaveReason, SaveTicket, TradeTicket, TransferTicket, ZoneEffect,
};
use crate::zone::room::{CLOSE_EFFECTS, EFFECTS, Slot, SlotState, ZoneRoom, ZoneStatus};

impl ZoneRoom {
    /// The step is complete: what it queued is owed whatever happens next. Every slot with a
    /// save queued keeps its record as it is now, which a later panic cannot touch.
    pub(super) fn commit(&mut self) {
        for k in 0..self.effects.len() {
            if let ZoneEffect::Save(t) = self.effects.get(k)
                && let Some(c) = self.committed.get_mut(usize::from(t.slot))
            {
                c.queued = true;
            }
        }
        for i in 0..self.slots.len() {
            // A slot whose trade pair is not queued yet keeps its record from before the trade.
            if !core::mem::take(&mut self.committed[i].queued) || self.trading(i) {
                continue;
            }
            self.snapshot(i);
            let s = &self.slots[i];
            if let Some(record) = s.record.as_deref() {
                let c = &mut self.committed[i];
                *c.record = *record;
                c.seq = Some(s.seq);
            }
        }
        self.committed_effects = self.effects.len();
    }

    /// A trade of slot `i`'s avatar, on either side, whose pair of saves is not queued yet.
    pub(super) fn trading(&self, i: usize) -> bool {
        let avatar = self.slots[i].avatar;
        self.slots.iter().any(|s| {
            s.pending_trade
                .is_some_and(|c| c.a.avatar == avatar || c.b.avatar == avatar)
        })
    }

    /// Queues a save of slot `i`. False when the effect queue is full (retried next tick).
    pub(super) fn push_save(&mut self, i: usize, reason: SaveReason) -> bool {
        self.push_save_with(i, reason, None)
    }

    pub(super) fn push_save_with(
        &mut self,
        i: usize,
        reason: SaveReason,
        transfer: Option<TransferTicket>,
    ) -> bool {
        // An arena fights with a copy of the character: nothing of it is ever saved.
        if self.roster.is_some() {
            return true;
        }
        if self.effects.len() >= EFFECTS {
            return false;
        }
        let s = &mut self.slots[i];
        let Some(rec) = s.record.as_ref() else {
            return false;
        };
        s.seq += 1;
        let ticket = SaveTicket {
            slot: i as u16,
            character_id: rec.character_id,
            epoch: rec.epoch,
            seq: s.seq,
            reason,
            requires_seq: s.trade_seq,
            trade: None,
            transfer,
        };
        self.effects.push(ZoneEffect::Save(ticket))
    }

    /// Queues the two saves of slot `i`'s pending trade back to back (the side runtime joins
    /// them into one `characters.save-pair` job). Kept for the next tick when the effect queue
    /// has no room for both. Both sides were live at the commit: they left the world only
    /// through `leave_world`, which waits for this.
    pub(super) fn push_trade(&mut self, i: usize) {
        let Some(c) = self.slots[i].pending_trade else {
            return;
        };
        if self.roster.is_some() {
            self.slots[i].pending_trade = None;
            return;
        }
        let Some(j) = self.room_slot(c.b.avatar) else {
            // The partner slot is gone (cannot happen: `leave_world` waits); drop it.
            self.slots[i].pending_trade = None;
            return;
        };
        if self.effects.len() + 2 > EFFECTS {
            return;
        }
        let (Some(ra), Some(rb)) = (self.slots[i].character(), self.slots[j].character()) else {
            self.slots[i].pending_trade = None;
            return;
        };
        for (me, partner, gave, got) in [(i, rb, c.a, c.b), (j, ra, c.b, c.a)] {
            let s = &mut self.slots[me];
            let Some(rec) = s.record.as_ref() else {
                continue;
            };
            s.seq += 1;
            let ticket = SaveTicket {
                slot: me as u16,
                character_id: rec.character_id,
                epoch: rec.epoch,
                seq: s.seq,
                reason: SaveReason::Priority,
                requires_seq: s.trade_seq,
                trade: Some(TradeTicket {
                    id: c.id,
                    partner,
                    gave,
                    got,
                }),
                transfer: None,
            };
            s.trade_seq = s.seq;
            s.pending_trade = None;
            self.effects.push(ZoneEffect::Save(ticket));
        }
    }

    /// Copies the avatar's live values into its slot record.
    pub(super) fn snapshot(&mut self, i: usize) {
        let hz = u64::from(self.world.config().tick_hz.max(1));
        let t = self.tick();
        let s = &mut self.slots[i];
        if s.state != SlotState::Live {
            return;
        }
        let Some(rec) = s.record.as_mut() else {
            return;
        };
        let a = usize::from(s.avatar);
        let av = self.world.avatars();
        rec.sheet = av.sheet[a];
        rec.x = av.mv[a].x;
        rec.z = av.mv[a].z;
        rec.hp = if av.life[a].dead { 0.0 } else { av.life[a].hp };
        rec.resource = av.life[a].resource;
        rec.xp = av.progress[a].xp;
        rec.kills = av.progress[a].kills;
        rec.deaths = av.progress[a].deaths;
        rec.party = av.party[a];
        if let Some(p) = self.world.progression(s.avatar) {
            rec.progress = *p;
        }
        rec.potions = self.world.potions(s.avatar);
        if let Some(g) = self.world.goods(s.avatar) {
            rec.goods = *g;
        }
        if let Some(j) = self.world.journey(s.avatar) {
            rec.journey = *j;
        }
        rec.pets = self.world.pet_save(s.avatar);
        rec.companion = self.world.companion_save(s.avatar);
        rec.book = self.world.book(s.avatar);
        if let Some(c) = self.world.craft_progress(s.avatar) {
            rec.craft = *c;
        }
        rec.gold_flows.merge(&self.world.take_gold_flows(s.avatar));
        let start = usize::from(rec.craft_ledger_len);
        if start < rec.craft_ledger.len() {
            let added = self
                .world
                .drain_craft_ledger(s.avatar, &mut rec.craft_ledger[start..]);
            rec.craft_ledger_len = (start + added) as u8;
        }
        let start = usize::from(rec.market_len);
        if start < rec.market.len() {
            let added = self.world.drain_market(s.avatar, &mut rec.market[start..]);
            rec.market_len = (start + added) as u8;
        }
        let start = usize::from(rec.mail_claims_len);
        if start < rec.mail_claims.len() {
            let added = self
                .world
                .drain_mail_claims(s.avatar, &mut rec.mail_claims[start..]);
            rec.mail_claims_len = (start + added) as u8;
        }
        if let Some(q) = self.world.quests(s.avatar) {
            rec.quests = *q;
        }
        rec.cup_points = rec
            .cup_points
            .saturating_add(self.world.take_cup_points(s.avatar));
        if let Some(p) = self.world.pvp(s.avatar) {
            rec.pk.restore.mode = p.mode as u8;
            rec.pk.restore.vendettas = p.vendettas;
        }
        rec.pk.restore.decay_s = self.world.pk_decay_s(s.avatar);
        if let Some(tr) = self.world.transit(s.avatar) {
            rec.ways = tr.ways;
        }
        rec.satchel = self.world.satchel(s.avatar).map(|sp| SatchelSpot {
            x: sp.x,
            z: sp.z,
            n: sp.n,
        });
        rec.played_s = s.played_base + u64::from(t.wrapping_sub(s.joined_tick)) / hz;
    }

    /// Fills `out` for a queued save (the shard calls this with a pooled record when it
    /// forwards `ZoneEffect::Save`) and completes `t.requires_seq`, which depends on the rows
    /// the records before this one took. The caller sends the ticket it passed in. False when
    /// the ticket no longer matches its slot.
    pub fn write_save(&mut self, t: &mut SaveTicket, out: &mut AvatarRecord) -> bool {
        let i = usize::from(t.slot);
        if self.slots.get(i).and_then(Slot::character) != Some(t.character_id) {
            return false;
        }
        self.snapshot(i);
        let s = &mut self.slots[i];
        let offers = s.state == SlotState::Live && self.world.note_trade_save(s.avatar);
        match s.record.as_mut() {
            Some(rec) => {
                *out = **rec;
                clear_once(rec);
                // Gone with this save: a flush after a panic must not send them again.
                let committed = &mut self.committed[i];
                if committed.record.character_id == t.character_id {
                    clear_once(&mut committed.record);
                }
                order_saves(&mut committed.once_seq, t, out);
                if offers {
                    committed.once_seq = t.seq;
                }
                true
            }
            None => false,
        }
    }

    /// The last drain of a healthy room its shard hands back: every avatar still in the world
    /// gets a `Drain` save, the room closes, and `sink` takes every effect in order, a save
    /// with its record in `record`. It does not depend on the effect list having room, kicks
    /// nobody (dropping the room closes the sockets) and may be called on a finished room.
    ///
    /// A panic on the way makes it a broken room: nothing more is read from it, only what
    /// completed steps had queued goes out ([`Self::drain_committed`]), and the result is
    /// false. Side runtime only.
    pub fn drain_final(
        &mut self,
        record: &mut AvatarRecord,
        mut sink: impl FnMut(ZoneEffect, Option<&AvatarRecord>),
    ) -> bool {
        let clean = catch_unwind(AssertUnwindSafe(|| self.drain_all(record, &mut sink))).is_ok();
        if !clean {
            self.drain_committed(record, sink);
        }
        clean
    }

    fn drain_all(
        &mut self,
        record: &mut AvatarRecord,
        sink: &mut impl FnMut(ZoneEffect, Option<&AvatarRecord>),
    ) {
        loop {
            // Trades first: no other save of their two slots may go out before the pair.
            for i in 0..self.slots.len() {
                self.push_trade(i);
            }
            for i in 0..self.slots.len() {
                if self.slots[i].state == SlotState::Live {
                    self.save_out(i);
                }
            }
            let live = self.slots.iter().any(|s| s.state == SlotState::Live);
            // With the list too full for it, closing waits for the next round.
            if self.status != ZoneStatus::Closed
                && (!live || self.effects.len() == 0)
                && self.effects.len() + CLOSE_EFFECTS <= EFFECTS
            {
                self.queue_close();
            }
            if self.effects.len() == 0 {
                return;
            }
            while let Some(&effect) = self.effects.peek() {
                if let ZoneEffect::Save(mut ticket) = effect {
                    if self.write_save(&mut ticket, record) {
                        sink(ZoneEffect::Save(ticket), Some(record));
                    }
                } else {
                    sink(effect, None);
                }
                self.effect_sent();
            }
        }
    }

    /// What a room that panicked still gives out (§4.4). Nothing is read from its world, which
    /// may be half way through a change: only what completed steps queued goes out, each save
    /// as its character stood at the end of the last of them. What the step that panicked
    /// queued is dropped, and every character keeps the last save that went out.
    ///
    /// Returns the saves handed to `sink` and the saves dropped. Side runtime only.
    pub fn drain_committed(
        &mut self,
        record: &mut AvatarRecord,
        mut sink: impl FnMut(ZoneEffect, Option<&AvatarRecord>),
    ) -> (u32, u32) {
        let (mut saved, mut dropped) = (0, 0);
        let mut owed = core::mem::take(&mut self.committed_effects);
        while let Some(effect) = self.effects.pop() {
            let committed = owed > 0;
            owed = owed.saturating_sub(1);
            let sent = match effect {
                ZoneEffect::Save(mut ticket) => {
                    let sent = committed
                        && self.committed_save(&mut ticket, record)
                        && catch_unwind(AssertUnwindSafe(|| {
                            sink(ZoneEffect::Save(ticket), Some(record));
                        }))
                        .is_ok();
                    saved += u32::from(sent);
                    dropped += u32::from(!sent);
                    continue;
                }
                // The room is gone: nobody entered it, and its end is not news.
                ZoneEffect::Entered { .. } | ZoneEffect::Closed => false,
                _ => committed,
            };
            if sent {
                // One effect the host cannot handle does not cost the rest.
                let _ = catch_unwind(AssertUnwindSafe(|| sink(effect, None)));
            }
        }
        (saved, dropped)
    }

    /// Fills `out` for a queued save from the committed record of its slot.
    fn committed_save(&mut self, t: &mut SaveTicket, out: &mut AvatarRecord) -> bool {
        let Some(c) = self.committed.get_mut(usize::from(t.slot)) else {
            return false;
        };
        if c.seq.is_none_or(|seq| seq < t.seq)
            || c.record.character_id != t.character_id
            || c.record.epoch != t.epoch
        {
            return false;
        }
        *out = *c.record;
        clear_once(&mut c.record);
        order_saves(&mut c.once_seq, t, out);
        true
    }

    /// [`Self::leave_world`] for the final drain: the avatar stays in the world, which is
    /// dropped with the room. Nothing happens while the effect list is full or a trade of the
    /// slot still waits.
    fn save_out(&mut self, i: usize) {
        if self.trading(i) || self.effects.len() + 2 > EFFECTS {
            return;
        }
        self.snapshot(i);
        self.push_save_with(i, SaveReason::Drain, None);
        let s = &mut self.slots[i];
        s.state = SlotState::Leaving;
        s.link = Link::Empty;
        if let Some(rec) = s.record.as_ref() {
            let (character_id, epoch) = (rec.character_id, rec.epoch);
            self.effects.push(ZoneEffect::Left {
                character_id,
                epoch,
            });
        }
        if self.roster.is_some() {
            self.free_slot(i);
        }
    }
}

/// Market operations, mail claims, PK kills, cup points and the rows that let a picked-up item
/// change hands (a later save with the item and without its row is refused) travel with one save only. The
/// queue may apply a later save first, which would drop that one as stale and lose them while
/// the later state already shows their effect (a listed item gone, a claim's gold kept). So `t`
/// waits for the lease's last save that carried some, and becomes that save when `rec`, the
/// record it takes, does. Audit rows (gold flows, the craft ledger) need no order.
fn order_saves(once_seq: &mut u64, t: &mut SaveTicket, rec: &AvatarRecord) {
    t.requires_seq = t.requires_seq.max(*once_seq);
    if rec.market_len > 0
        || rec.mail_claims_len > 0
        || rec.pk.kill_count > 0
        || rec.cup_points > 0
        || !rec.loot_takes.is_empty()
    {
        *once_seq = t.seq;
    }
}

/// The rows of a record that travel with one save only.
fn clear_once(rec: &mut AvatarRecord) {
    rec.craft_ledger_len = 0;
    rec.gold_flows = Default::default();
    rec.loot_takes.clear();
    rec.market_len = 0;
    rec.mail_claims_len = 0;
    rec.pk.kill_count = 0;
    rec.cup_points = 0;
}
