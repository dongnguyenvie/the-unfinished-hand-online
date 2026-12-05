//! `ZoneRoom` publish: quantizing the world, per-slot wire frames and local chat fan-out.

use rb_sim_netcode::zone::{
    BOOK_EVERY_S, BOOK_MAX, Book, ENTITY_INFO_MAX, GEAR_MAX, JOURNAL_MAX, Journal, OWNER_STATE_MAX,
    OwnerState, ZONE_DELTA_MAX, ZONE_EVENTS_MAX, ZONE_PROTO_VERSION, ZoneWelcome, avatar_wire,
    encode_book,
};
use rb_sim_netcode::{
    CHAT_MAX, Chat, ChatChannel, DeltaHeader, KickReason, MsgTag, NO_OWN_ID, encode_control,
};

use crate::player::Link;
use crate::room::{PublishReport, Sent};
use crate::zone::net::{KICK_AFTER_DROP_TICKS, SLOT_BYTES, or_empty, send};
use crate::zone::record::LocalChat;
use crate::zone::room::{SAY_RANGE, SlotState, ZoneRoom, ZoneStatus};

impl ZoneRoom {
    /// Quantizes the world once, then sends every connected client what it is owed this tick,
    /// then the queued say and yell lines (one frame per line, shared by every reader). Reports
    /// the kicks of replaced sessions. Alloc-free (the arena is sized for every slot in `new`).
    pub fn publish(&mut self) -> PublishReport {
        let mut rep = PublishReport {
            kicks: core::mem::take(&mut self.kicks),
            ..PublishReport::default()
        };
        if self.status == ZoneStatus::Closed {
            self.chats.clear();
            return rep;
        }
        let t = self.tick();
        self.frame.fill(&self.world);
        self.encoder.prepare(&self.frame, self.world.events());
        let connected = self
            .slots
            .iter()
            .filter(|s| s.state == SlotState::Live && s.session.is_some())
            .count();
        self.arena
            .begin(connected * SLOT_BYTES + self.chats.len() * CHAT_MAX);
        for i in 0..self.slots.len() {
            if self.slots[i].state != SlotState::Live || self.slots[i].session.is_none() {
                continue;
            }
            match self.publish_slot(i, t, &mut rep) {
                Sent::Ok => {}
                Sent::Full => {
                    let since = self.nets[i].drop_since.unwrap_or(t);
                    if t.wrapping_sub(since) >= KICK_AFTER_DROP_TICKS {
                        if let Some(mut parts) = self.slots[i].session.take() {
                            self.kick(&mut parts, KickReason::SlowConsumer);
                            self.slots[i].session = Some(parts);
                        }
                        self.disconnect(i, t);
                    }
                }
                Sent::Closed => self.disconnect(i, t),
            }
        }
        for k in 0..self.chats.len() {
            let c = self.chats[k];
            self.fan_out(&c, &mut rep);
        }
        self.chats.clear();
        rep.kicks = rep.kicks.saturating_add(core::mem::take(&mut self.kicks));
        rep.arena_grew = self.arena.take_grew() > 0;
        rep
    }

    /// One local line to every connected session in range (say) or in the room (yell).
    fn fan_out(&mut self, c: &LocalChat, rep: &mut PublishReport) {
        let speaker = self.slots.iter().find(|s| {
            s.state == SlotState::Live && s.character() == Some(c.from_character) && !s.kicked
        });
        let Some(speaker) = speaker else {
            self.chat_dropped += 1;
            return;
        };
        let av = self.world.avatars();
        let at = usize::from(speaker.avatar);
        let (x, z) = (av.mv[at].x, av.mv[at].z);
        let msg = Chat {
            channel: c.channel,
            from_character: c.from_character,
            from: c.from.as_str(),
            guild_tag: c.guild_tag.as_str(),
            text: c.text.as_str(),
        };
        let Ok(frame) = self.arena.frame(CHAT_MAX, |b| encode_control(&msg, b)) else {
            self.chat_dropped += 1;
            return;
        };
        let say = c.channel == ChatChannel::Say;
        for (s, net) in self.slots.iter_mut().zip(self.nets.iter()) {
            // Before `ZoneWelcome` the client takes no other message.
            if s.state != SlotState::Live || s.link != Link::Connected || !net.welcomed {
                continue;
            }
            let Some(parts) = s.session.as_mut() else {
                continue;
            };
            if say {
                let a = usize::from(s.avatar);
                let (dx, dz) = (av.mv[a].x - x, av.mv[a].z - z);
                if dx * dx + dz * dz > SAY_RANGE * SAY_RANGE {
                    continue;
                }
            }
            match parts.outbox.try_send(frame.clone()) {
                Ok(()) => {
                    rep.frames = rep.frames.saturating_add(1);
                    rep.bytes = rep.bytes.saturating_add(frame.len() as u32);
                }
                Err(_) => {
                    rep.drops = rep.drops.saturating_add(1);
                    self.chat_dropped += 1;
                }
            }
        }
    }

    /// `ZoneWelcome` (once per session), then `ZoneDelta`, owed `EntityInfo`, `ZoneEvents`,
    /// changed `OwnerState` sections and queued `ActionResult`s. A refused frame stops the slot
    /// for this tick; nothing it would have committed is (§10, as `sync_mode`).
    fn publish_slot(&mut self, i: usize, t: u32, rep: &mut PublishReport) -> Sent {
        let avatar = self.slots[i].avatar;
        let own_id = avatar_wire(avatar);
        let own = self.frame.get(own_id).copied();
        let content = self.world.content();
        let Self {
            slots,
            nets,
            arena,
            frame,
            encoder,
            world,
            ..
        } = self;
        let session = &mut slots[i].session;
        let net = &mut nets[i];

        if !net.welcomed {
            let welcome = ZoneWelcome {
                proto: ZONE_PROTO_VERSION,
                session: session.as_ref().map_or(0, |p| p.session.0),
                instance: u64::from_le_bytes(prefix8(&self.instance_id.0)),
                mode: self.mode.id,
                channel: 0,
                own_id,
                own_gen: own.map_or(0, |e| e.generation),
                world_seed: world.terrain().seed(),
                terrain: self.terrain_key,
                origin: world.terrain().origin(),
                tick_hz: world.config().tick_hz,
                server_tick: t,
                unix_ms: self.unix_ms,
                input_redundancy: rb_sim_netcode::MAX_REDUNDANCY as u8,
                content_hash: self.content_hash,
            };
            let Ok(m) = arena.frame(MsgTag::ZoneWelcome.max_size(), |b| {
                encode_control(&welcome, b)
            }) else {
                return Sent::Ok;
            };
            match send(session, net, t, m, rep) {
                Sent::Ok => {
                    net.sync.reset();
                    net.welcomed = true;
                    net.owner_full = true;
                }
                other => return other,
            }
        }

        // 1. The delta.
        let header = DeltaHeader {
            tick: t,
            ack_input_tick: net.buffer.newest,
            lead_100us: net.lead.lead_100us(),
            own_id: if own.is_some() { own_id } else { NO_OWN_ID },
            count: 0,
        };
        let sync = &mut net.sync;
        let Ok(m) = arena.frame(ZONE_DELTA_MAX, |out| {
            encoder.encode(frame, sync, avatar, &header, out)
        }) else {
            net.sync.discard();
            return Sent::Ok;
        };
        match send(session, net, t, m, rep) {
            Sent::Ok => net.sync.commit(),
            other => {
                net.sync.discard();
                return other;
            }
        }

        // 2. `EntityInfo` for what entered the client's view, and for avatars that changed gear.
        net.sync.refresh_gear(frame);
        if net.sync.info_due() > 0 {
            let mut covered = 0;
            let sync = &net.sync;
            let r = arena.frame(ENTITY_INFO_MAX, |out| {
                or_empty(encoder.encode_info(frame, world, sync, out).map(|(n, c)| {
                    covered = c;
                    n
                }))
            });
            if let Ok(m) = r {
                if m.is_empty() {
                    net.sync.info_sent(covered);
                } else {
                    match send(session, net, t, m, rep) {
                        Sent::Ok => net.sync.info_sent(covered),
                        other => return other,
                    }
                }
            }
        }

        // 3. Events in the client's interest (after the commit: the held set).
        let sync = &net.sync;
        if let Ok(m) = arena.frame(ZONE_EVENTS_MAX, |out| {
            or_empty(encoder.encode_events(sync, avatar, out))
        }) && !m.is_empty()
        {
            // Events are not resent: a full outbox loses them like a dropped frame.
            if let s @ (Sent::Full | Sent::Closed) = send(session, net, t, m, rep) {
                return s;
            }
        }

        // 4. The own avatar's private state.
        let mut cur = OwnerState::default();
        if cur.fill(world, avatar) {
            let sections = net.owner_due(&cur, t);
            if !net.owner_full {
                // Only the quest slots that moved (a full send carries every used slot).
                cur.diff_quests(&net.owner);
            }
            if sections != 0
                && let Ok(m) = arena.frame(OWNER_STATE_MAX, |out| cur.encode(sections, out))
            {
                match send(session, net, t, m, rep) {
                    Sent::Ok => {
                        net.owner = cur;
                        net.owner_tick = t;
                        net.owner_full = false;
                    }
                    other => return other,
                }
            }
        }

        // 4a. Bag, gear, stock and progress (P29), the difference only.
        if let Ok(m) = arena.frame(GEAR_MAX, |out| {
            net.gear.build(world, content, avatar, t, out)
        }) && !m.is_empty()
        {
            match send(session, net, t, m, rep) {
                Sent::Ok => net.gear.commit(),
                other => return other,
            }
        }

        // 4b. The quests done and open to take: when the log moved, and once a second (levels,
        // resets and the clock open quests without moving it).
        if let Some(version) = world.quests(avatar).map(|l| l.version) {
            let hz = u32::from(world.config().tick_hz.max(1));
            if net.journal_version != Some(version) || t.wrapping_add(u32::from(avatar)) % hz == 0 {
                let mut cur = Journal::default();
                if cur.fill(world, avatar) {
                    if net.journal_version.is_none() || cur != net.journal {
                        if let Ok(m) = arena.frame(JOURNAL_MAX, |out| cur.encode(out)) {
                            match send(session, net, t, m, rep) {
                                Sent::Ok => {
                                    net.journal = cur;
                                    net.journal_version = Some(version);
                                }
                                other => return other,
                            }
                        }
                    } else {
                        net.journal_version = Some(version);
                    }
                }
            }
        }

        // 4b'. The achievements and the collection book (§12.8).
        let book = world.book(avatar);
        let every = BOOK_EVERY_S * u32::from(world.config().tick_hz.max(1));
        if net.book_due(&book, t.wrapping_add(u32::from(avatar)) % every == 0)
            && let Ok(m) = arena.frame(BOOK_MAX, |out| {
                encode_book(&Book::of(world, avatar, &book), out)
            })
        {
            match send(session, net, t, m, rep) {
                Sent::Ok => net.book = Some((book.version, book.achievements, book.pages)),
                other => return other,
            }
        }

        // 4c. The open dialogue, when it moved (§12.2).
        if let Some(v) = world.dialogue(avatar)
            && v.seq != net.dialogue_seq
        {
            let d = rb_sim_netcode::zone::Dialogue::of(v);
            if let Ok(m) = arena.frame(MsgTag::Dialogue.max_size(), |b| encode_control(&d, b)) {
                match send(session, net, t, m, rep) {
                    Sent::Ok => net.dialogue_seq = v.seq,
                    other => return other,
                }
            }
        }

        // 5. Action answers.
        while let Some(&r) = net.results.peek() {
            let Ok(m) = arena.frame(MsgTag::ActionResult.max_size(), |b| encode_control(&r, b))
            else {
                net.results.pop();
                continue;
            };
            match send(session, net, t, m, rep) {
                Sent::Ok => {
                    net.results.pop();
                }
                other => return other,
            }
        }
        Sent::Ok
    }
}

#[inline]
fn prefix8(id: &[u8; 16]) -> [u8; 8] {
    let mut b = [0; 8];
    b.copy_from_slice(&id[..8]);
    b
}
