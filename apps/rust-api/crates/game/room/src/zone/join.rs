//! `ZoneRoom` join/leave, social control, transfers and channel drain.

use rb_sim_netcode::zone::ZoneTransfer;
use rb_sim_netcode::{ChatChannel, KickReason, MsgTag, SessionId, encode_control};
use rb_sim_world::zone::ZoneEntry;
use rb_sim_world::zone::systems::arena::ArenaPhase;
use rb_sim_world::zone::systems::zones::{entry_point, walkable_near};

use crate::player::{Link, SessionParts};
use crate::zone::guard::Guard;
use crate::zone::record::{
    EntryPoint, Retired, SaveReason, SocialCtl, TransferCtl, TransferTicket, TransferTo,
    ZoneEffect, ZoneJoin, ZoneJoinError,
};
use crate::zone::room::{
    CHATS, DRAIN_PER_TICK, EFFECTS, Slot, SlotState, TRANSFER_WAIT_S, ZoneRoom, ZoneStatus,
};

impl ZoneRoom {
    /// Puts the character in the world, or gives a reconnecting session of the same character
    /// and epoch its avatar back (no reload). A newer lease replaces the avatar without a save
    /// (the old lease's saves are fenced anyway, M7). Alloc-free; on an error the join comes back.
    #[allow(clippy::result_large_err)]
    pub fn join(&mut self, j: ZoneJoin) -> Result<(), (ZoneJoinError, ZoneJoin)> {
        if self.status != ZoneStatus::Running || self.draining {
            return Err((ZoneJoinError::Closed, j));
        }
        let t = self.tick();
        let cid = j.character.character_id;
        // An arena takes its rostered accounts only, and nobody twice once the fight is on
        // (a fallen player cannot come back with a fresh lease).
        let side = match &self.roster {
            None => None,
            Some(roster) => {
                let Some(k) = roster.slot_of(j.character.user_id) else {
                    return Err((ZoneJoinError::NotInMatch, j));
                };
                let started = matches!(
                    self.world.arena_phase(),
                    Some(ArenaPhase::Fight | ArenaPhase::Done)
                );
                let same_lease = self.slots.iter().any(|s| {
                    s.state == SlotState::Live
                        && s.character() == Some(cid)
                        && s.record.as_ref().is_some_and(|r| r.epoch == j.epoch)
                });
                if started && !same_lease {
                    return Err((ZoneJoinError::NotInMatch, j));
                }
                Some((k, (k % 2) as u8))
            }
        };
        if let Some(i) = self.slots.iter().position(|s| s.character() == Some(cid)) {
            let cur = self.slots[i].record.as_ref().map_or(0, |r| r.epoch);
            if self.slots[i].state != SlotState::Live || j.epoch < cur || self.slots[i].kicked {
                return Err((ZoneJoinError::Duplicate, j));
            }
            if j.epoch == cur {
                self.take_back(i, j);
                return Ok(());
            }
            self.drop_stale(i);
        }
        let Some(i) = self.slots.iter().position(|s| s.state == SlotState::Free) else {
            return Err((ZoneJoinError::Full, j));
        };
        let rec = &j.character;
        let terrain = self.world.terrain();
        let (x, z) = match j.entry {
            // A saved point inside a prop or off the map (a GM `gm/zone`) lands on the nearest free ground.
            EntryPoint::Saved => walkable_near(terrain, rec.x, rec.z),
            EntryPoint::At { x, z } => walkable_near(terrain, x, z),
            EntryPoint::Waystone => entry_point(terrain, ZoneEntry::Waystone, rec.journey.attuned),
            EntryPoint::Door { site } => entry_point(terrain, ZoneEntry::Door { site }, 0),
            EntryPoint::Start => entry_point(terrain, ZoneEntry::Start, 0),
        };
        let Some(avatar) = self.world.join_avatar(&rec.sheet, x, z) else {
            return Err((ZoneJoinError::Full, j));
        };
        self.world.set_transit(avatar, rec.ways);
        self.world
            .restore_avatar(avatar, rec.xp, rec.hp, rec.resource);
        self.world.set_progression(avatar, &rec.progress);
        self.world.set_party(avatar, rec.party);
        self.world.set_potions(avatar, rec.potions, rec.potion_tier);
        self.world.set_goods(avatar, &rec.goods);
        self.world.set_journey(avatar, &rec.journey);
        self.world.set_craft_progress(avatar, &rec.craft);
        self.world.set_quests(avatar, &rec.quests);
        self.world.set_market_open(avatar, rec.market_open);
        self.world.set_mailbox(avatar, &rec.mailbox);
        self.world.set_pvp(avatar, &rec.pk.restore);
        self.world.set_pets(avatar, &rec.pets);
        self.world.set_companion(avatar, &rec.companion);
        self.world.set_book(avatar, &rec.book);
        if let Some(sp) = rec.satchel {
            self.world.restore_satchel(avatar, sp.x, sp.z, sp.n);
        }
        if let Some((k, team)) = side {
            self.world.set_arena_team(avatar, team);
            self.played[k] = cid;
        }
        let ZoneJoin {
            session,
            character,
            epoch,
            input,
            outbox,
            ..
        } = j;
        let user_id = character.user_id;
        let s = &mut self.slots[i];
        s.state = SlotState::Live;
        s.played_base = character.played_s;
        s.record = Some(character);
        s.avatar = avatar;
        s.session = Some(SessionParts {
            session,
            input,
            outbox,
        });
        s.link = Link::Connected;
        s.seq = 0;
        s.joined_tick = t;
        // Stagger the periodic saves by slot so a full channel does not save at one tick.
        s.next_save = t
            .wrapping_add(self.save_every)
            .wrapping_add((i as u32 * 7) % self.save_every);
        s.priority = false;
        s.trade_seq = 0;
        s.pending_trade = None;
        s.kicked = false;
        s.pending_transfer = None;
        if let Some(b) = self.by_avatar.get_mut(usize::from(avatar)) {
            *b = i as u16;
        }
        if let Some(roll) = self.rift.as_mut()
            && let Some(rec) = self.slots[i].record.as_deref()
        {
            roll.joined(cid, rec.sheet.class_id);
        }
        // A new avatar in the world slot: clients drop what they held of the last one.
        self.frame.bump_avatar(avatar);
        if let Some(rec) = self.slots[i].record.as_deref() {
            self.frame.set_avatar_ident(avatar, rec.name(), rec.look);
        }
        self.committed[i].seq = None;
        self.committed[i].once_seq = 0;
        self.nets[i].restart();
        self.nets[i].guard = Guard::NEW;
        self.empty_since = None;
        self.effects.push(ZoneEffect::Entered {
            character_id: cid,
            user_id,
            epoch,
        });
        Ok(())
    }

    /// Same character and epoch: the new session takes the avatar; the old one is kicked.
    fn take_back(&mut self, i: usize, j: ZoneJoin) {
        let ZoneJoin {
            session,
            character,
            input,
            outbox,
            ..
        } = j;
        if let Some(mut old) = self.slots[i].session.take() {
            self.kick(&mut old, KickReason::Replaced);
            self.retire(Retired::Session(old));
        }
        self.retire(Retired::Record(character));
        let s = &mut self.slots[i];
        s.session = Some(SessionParts {
            session,
            input,
            outbox,
        });
        s.link = Link::Connected;
        self.nets[i].restart();
    }

    /// A newer lease of the same character: the avatar leaves without a save.
    fn drop_stale(&mut self, i: usize) {
        let avatar = self.slots[i].avatar;
        self.world.leave(avatar);
        // Actions queued for this avatar must not reach the next one in its slot.
        self.actions.retain(|c| c.avatar != avatar);
        if let Some(b) = self.by_avatar.get_mut(usize::from(avatar)) {
            *b = u16::MAX;
        }
        if let Some(mut old) = self.slots[i].session.take() {
            self.kick(&mut old, KickReason::Replaced);
            self.retire(Retired::Session(old));
        }
        if let Some(rec) = self.slots[i].record.take() {
            let (character_id, epoch) = (rec.character_id, rec.epoch);
            self.retire(Retired::Record(rec));
            self.effects.push(ZoneEffect::Left {
                character_id,
                epoch,
            });
        }
        self.slots[i] = Slot::free();
    }

    /// The session is gone: the avatar stands still for the reconnect grace (a stale id is
    /// ignored).
    pub fn leave(&mut self, session: SessionId) {
        let t = self.tick();
        if let Some(i) = self
            .slots
            .iter()
            .position(|s| s.session.as_ref().is_some_and(|p| p.session == session))
        {
            self.disconnect(i, t);
        }
        #[cfg(feature = "fault-injection")]
        assert!(
            self.fault != Some(crate::Fault::Leave),
            "injected panic in a leave"
        );
    }

    pub(super) fn disconnect(&mut self, i: usize, t: u32) {
        if let Some(parts) = self.slots[i].session.take() {
            self.retire(Retired::Session(parts));
        }
        let s = &mut self.slots[i];
        if s.state == SlotState::Live {
            s.link = Link::Disconnected { since: t };
            let avatar = s.avatar;
            self.world.unattended(avatar);
        }
    }

    /// A message of the node's social bus (P14). Alloc-free.
    pub fn social(&mut self, msg: &SocialCtl) {
        match *msg {
            SocialCtl::Party {
                character_id,
                party,
            } => {
                // In an arena the side is the party.
                if self.roster.is_some() {
                    return;
                }
                if let Some(s) = self
                    .slots
                    .iter_mut()
                    .find(|s| s.state == SlotState::Live && s.character() == Some(character_id))
                {
                    self.world.set_party(s.avatar, party);
                    if let Some(r) = s.record.as_mut() {
                        r.party = party;
                    }
                }
            }
            SocialCtl::Kick {
                character_id,
                max_epoch,
                reason,
            } => self.kick_character(character_id, max_epoch, reason),
            SocialCtl::Chat(c) => {
                if matches!(c.channel, ChatChannel::Say | ChatChannel::Yell)
                    && self.chats.len() < CHATS
                {
                    self.chats.push(c);
                } else {
                    self.chat_dropped += 1;
                }
            }
            SocialCtl::Territory { owner } => {
                self.world.set_territory_owner(owner);
                self.state.owner_house = owner;
            }
            SocialCtl::Teleport { character_id, x, z } => {
                if let Some(avatar) = self.avatar_of(character_id) {
                    self.world.gm_teleport(avatar, x, z);
                }
            }
            #[cfg(feature = "debug-tools")]
            SocialCtl::Debug { character_id, op } => {
                if let rb_sim_world::zone::systems::debug::DebugOp::Warp { ms } = op {
                    self.clock_warp_ms = self.clock_warp_ms.saturating_add(ms);
                    self.debug_applied += 1;
                } else if let Some(avatar) = self.avatar_of(character_id) {
                    let out = self.world.debug_apply(avatar, &op);
                    self.debug_last = Some(out);
                    self.debug_applied += 1;
                }
            }
            SocialCtl::Mail {
                character_id,
                ref mail,
            } => {
                if let Some(avatar) = self.avatar_of(character_id)
                    && self.world.deliver_mail(avatar, mail)
                {
                    self.mail_notices += 1;
                }
            }
        }
    }

    /// Kicks every live lease of `character` up to `max_epoch`: the session gets `Kick`, the
    /// avatar stands still and the next step saves it (`Leave`, with the handoff) and takes it
    /// out, as at the end of the reconnect grace. Its pending trade is saved first.
    fn kick_character(&mut self, character: [u8; 16], max_epoch: u64, reason: KickReason) {
        let t = self.tick();
        for i in 0..self.slots.len() {
            let s = &self.slots[i];
            if s.state != SlotState::Live
                || s.character() != Some(character)
                || s.record.as_ref().is_none_or(|r| r.epoch > max_epoch)
            {
                continue;
            }
            if let Some(mut parts) = self.slots[i].session.take() {
                self.kick(&mut parts, reason);
                self.retire(Retired::Session(parts));
            }
            let grace = self.grace;
            let s = &mut self.slots[i];
            s.kicked = true;
            s.link = Link::Disconnected {
                since: t.wrapping_sub(grace),
            };
            let avatar = s.avatar;
            self.world.unattended(avatar);
        }
    }

    /// Takes the avatar out of the world: its last values are kept in the slot's record until
    /// the save is sent. False when the effect queue has no room (retried next tick).
    pub(super) fn leave_world(&mut self, i: usize, reason: SaveReason) -> bool {
        self.take_out(i, reason, None)
    }

    /// [`Self::leave_world`]; with a transfer the session stays in the slot until its token
    /// comes (`TransferCtl`), and the save is the `Handoff` that carries the transfer.
    pub(super) fn take_out(
        &mut self,
        i: usize,
        reason: SaveReason,
        transfer: Option<TransferTicket>,
    ) -> bool {
        if self.effects.len() + 2 > EFFECTS || self.slots[i].state != SlotState::Live {
            return false;
        }
        // A trade of this avatar (on either side) is saved first.
        let avatar = self.slots[i].avatar;
        for k in 0..self.slots.len() {
            if self.slots[k]
                .pending_trade
                .is_some_and(|c| c.a.avatar == avatar || c.b.avatar == avatar)
            {
                self.push_trade(k);
                if self.slots[k].pending_trade.is_some() {
                    return false;
                }
            }
        }
        if self.effects.len() + 2 > EFFECTS {
            return false;
        }
        self.snapshot(i);
        let avatar = self.slots[i].avatar;
        self.world.leave(avatar);
        // Actions queued for this avatar must not reach the next one in its slot.
        self.actions.retain(|c| c.avatar != avatar);
        if let Some(b) = self.by_avatar.get_mut(usize::from(avatar)) {
            *b = u16::MAX;
        }
        if transfer.is_none()
            && let Some(parts) = self.slots[i].session.take()
        {
            self.retire(Retired::Session(parts));
        }
        self.push_save_with(i, reason, transfer);
        let t = self.tick();
        let s = &mut self.slots[i];
        s.pending_transfer = None;
        if transfer.is_some() {
            s.state = SlotState::Transferring {
                since: t,
                sent: false,
            };
        } else {
            s.state = SlotState::Leaving;
            s.link = Link::Empty;
        }
        if let Some(rec) = s.record.as_ref() {
            let (character_id, epoch) = (rec.character_id, rec.epoch);
            self.effects.push(ZoneEffect::Left {
                character_id,
                epoch,
            });
        }
        // No save will come to free the slot of an arena player.
        if self.roster.is_some() {
            self.free_slot(i);
        }
        true
    }

    /// The node drains (§7.4): from the next step on, [`DRAIN_PER_TICK`] avatars a tick move
    /// to the same zone on another channel (a `Handoff` save each), disconnected ones save and
    /// leave, no one joins, and the room closes once it is empty.
    pub fn start_drain(&mut self) {
        self.draining = true;
        #[cfg(feature = "fault-injection")]
        assert!(
            self.fault != Some(crate::Fault::Drain),
            "injected panic in a drain"
        );
    }

    pub fn draining(&self) -> bool {
        self.draining
    }

    /// Transfers handed to clients so far, and those that failed (kicked: the client enters
    /// again).
    pub fn transfer_counts(&self) -> (u64, u64) {
        (self.transfers, self.transfers_failed)
    }

    pub(super) fn transfer_wait(&self) -> u32 {
        TRANSFER_WAIT_S.saturating_mul(u32::from(self.world.config().tick_hz.max(1)))
    }

    pub(super) fn drain_some(&mut self) {
        let mut moved = 0;
        for i in 0..self.slots.len() {
            if moved == DRAIN_PER_TICK {
                break;
            }
            let s = &self.slots[i];
            if s.state != SlotState::Live
                || s.pending_trade.is_some()
                || s.pending_transfer.is_some()
            {
                continue;
            }
            moved += 1;
            if s.session.is_some() && !s.kicked {
                self.slots[i].pending_transfer = Some(TransferTicket {
                    to: TransferTo::Channel,
                    entry: EntryPoint::Saved,
                });
            } else {
                self.leave_world(i, SaveReason::Drain);
            }
        }
    }

    /// The side runtime's answer to a `Handoff` save. Alloc-free.
    pub fn transfer(&mut self, msg: &TransferCtl) {
        let (cid, epoch) = match *msg {
            TransferCtl::Ready {
                character_id,
                epoch,
                ..
            }
            | TransferCtl::Failed {
                character_id,
                epoch,
            } => (character_id, epoch),
        };
        let Some(i) = self.slots.iter().position(|s| {
            matches!(s.state, SlotState::Transferring { .. })
                && s.record
                    .as_ref()
                    .is_some_and(|r| r.character_id == cid && r.epoch == epoch)
        }) else {
            return;
        };
        let TransferCtl::Ready {
            token,
            zone,
            zone_len,
            kind,
            ..
        } = *msg
        else {
            self.transfer_failed(i);
            return;
        };
        if let Some(mut parts) = self.slots[i].session.take() {
            let m = ZoneTransfer {
                token,
                zone,
                zone_len,
                kind,
            };
            if let Ok(frame) = self
                .arena
                .frame(MsgTag::ZoneTransfer.max_size(), |b| encode_control(&m, b))
            {
                let _ = parts.outbox.try_send(frame);
            }
            self.retire(Retired::Session(parts));
        }
        self.transfers += 1;
        self.free_slot(i);
    }

    /// No token: the session is kicked (the client enters again; the handoff is written).
    pub(super) fn transfer_failed(&mut self, i: usize) {
        if let Some(mut parts) = self.slots[i].session.take() {
            self.kick(&mut parts, KickReason::MatchEnded);
            self.retire(Retired::Session(parts));
        }
        self.transfers_failed += 1;
        self.free_slot(i);
    }

    pub(super) fn free_slot(&mut self, i: usize) {
        let rec = self.slots[i].record.take();
        self.slots[i] = Slot::free();
        if let Some(rec) = rec {
            self.retire(Retired::Record(rec));
        }
    }

    /// Every avatar is saved (`Drain`) and leaves; the zone state is saved; the room closes.
    /// With a full effect list some of it does not fit: the room then stays `Running`, and
    /// [`Self::drain_final`] finishes the job.
    pub fn abort(&mut self) {
        if self.status == ZoneStatus::Closed {
            return;
        }
        for i in 0..self.slots.len() {
            if let Some(mut parts) = self.slots[i].session.take() {
                self.kick(&mut parts, KickReason::ServerShutdown);
                self.retire(Retired::Session(parts));
            }
            self.leave_world(i, SaveReason::Drain);
        }
        if self.slots.iter().all(|s| s.state != SlotState::Live) {
            self.close(KickReason::ServerShutdown);
        }
    }
}
