//! Zone wire (`docs/specs/mmo.md` §9, §10): `ZEntity` delta, `ZoneEvents`, `EntityInfo` and
//! `OwnerState` round trips, `IdMap` slots, the client replica, and a server → client loopback
//! (a real `ZoneWorld`, the encoder, `ZoneClient` with its prediction) that must not allocate.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::OnceLock;

use allocation_counter::measure;
use rb_sim_content::common::MonsterRank;
use rb_sim_content::common::Rarity;
use rb_sim_content::ids::{ClassId, ItemBaseId, MonsterId, UniqueId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_netcode::zone::{Action, ActionOp, action_command, monster_wire};
use rb_sim_netcode::zone::{
    ENTITY_INFO_MAX, EntityInfo, EntityInfoReader, EntityInfoWriter, IdMap, NAME_MAX, NO_PURSUIT,
    NO_SKILL, OWNER_STATE_MAX, OwnerPursuit, OwnerState, TerrainKey, WireEvent, ZDeltaReader,
    ZDeltaWriter, ZEntity, ZONE_DELTA_MAX, ZONE_EVENTS_MAX, ZONE_PROTO_BIT, ZONE_PROTO_VERSION,
    ZRecord, ZReplica, ZoneClient, ZoneClientState, ZoneClientSync, ZoneEncoder, ZoneEventsReader,
    ZoneEventsWriter, ZoneFrame, ZoneSyncConfig, ZoneWelcome, avatar_wire, gear_digest, gear_look,
    owner_sections, zflags, zone_fingerprint, zone_input,
};
use rb_sim_netcode::{
    DeltaHeader, InputFrame, MsgTag, NET_PROTO_VERSION, NO_OWN_ID, decode_control, decode_input,
    encode_control, peek_tag,
};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::inventory::EquipSlot;
use rb_sim_world::rpg::items::ItemInstance;
use rb_sim_world::zone::systems::pvp::PvpRestore;
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use rb_sim_world::zone::{ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneWorld};

fn header(tick: u32) -> DeltaHeader {
    DeltaHeader {
        tick,
        ack_input_tick: 0,
        lead_100us: 0,
        own_id: NO_OWN_ID,
        count: 0,
    }
}

fn entity(id: u16, x: u32, y: u32) -> ZEntity {
    ZEntity {
        id,
        generation: 1,
        kind: 1,
        x,
        y,
        vx: -40,
        vy: 13,
        yaw: 700,
        hp: 200,
        flags: 0b101,
        action: 2,
        action_t: 99,
        status: 0x8001,
    }
}

/// Writes `cur` against `base` (by id), reads it back against the same base.
fn round_trip(cur: &[ZEntity], base: &[ZEntity], removed: &[u16]) -> Vec<ZRecord> {
    let mut buf = [0u8; ZONE_DELTA_MAX];
    let mut w = ZDeltaWriter::new(&mut buf, &header(9), ZONE_DELTA_MAX as u32);
    for e in cur {
        assert!(w.entity(e, base.iter().find(|b| b.id == e.id)));
    }
    for &id in removed {
        assert!(w.remove(id));
    }
    let n = w.finish().unwrap();
    let (h, mut r) = ZDeltaReader::new(&buf[..n]).unwrap();
    assert_eq!(h.tick, 9);
    assert_eq!(usize::from(h.count), cur.len() + removed.len());
    let mut out = Vec::new();
    while let Some(rec) = r
        .next(|id| base.iter().find(|b| b.id == id).copied())
        .unwrap()
    {
        out.push(rec);
    }
    out
}

#[test]
fn zentity_full_delta_and_remove_round_trip() {
    let base = [entity(3, 1000, 2000), entity(700, 262_000, 5)];
    // Full records (no base).
    let got = round_trip(&base, &[], &[]);
    assert_eq!(got, base.map(ZRecord::Upsert));

    // Deltas: a small move, a far move, a changed field, and an unchanged-but-sent record.
    let mut cur = base;
    cur[0].x += 50;
    cur[0].y -= 100;
    cur[0].hp = 0;
    cur[1].x = 10;
    cur[1].status = 0;
    let got = round_trip(&cur, &base, &[44]);
    assert_eq!(
        got,
        vec![
            ZRecord::Upsert(cur[0]),
            ZRecord::Upsert(cur[1]),
            ZRecord::Remove(44)
        ]
    );
    assert!(
        ZDeltaWriter::cost_bits(&cur[0], Some(&base[0])) < ZDeltaWriter::cost_bits(&cur[0], None)
    );

    // Another generation in the same id is a full record, not a delta on a stale base.
    let mut reborn = base[0];
    reborn.generation = 2;
    reborn.x = 5;
    assert_eq!(
        round_trip(&[reborn], &base, &[]),
        vec![ZRecord::Upsert(reborn)]
    );
    assert!(!ZDeltaWriter::changed(&base[0], Some(&base[0])));
}

#[test]
fn zone_delta_respects_the_byte_budget() {
    let mut buf = [0u8; ZONE_DELTA_MAX];
    let mut w = ZDeltaWriter::new(&mut buf, &header(1), 200);
    let mut n = 0;
    while w.entity(&entity(n, 100, 100), None) {
        n += 1;
    }
    let len = w.finish().unwrap();
    assert!(len <= 200, "{len}");
    assert!(n > 0);
    let (h, _) = ZDeltaReader::new(&buf[..len]).unwrap();
    assert_eq!(h.count, n);
}

#[test]
fn a_delta_without_its_base_is_refused() {
    let base = entity(3, 1000, 2000);
    let mut cur = base;
    cur.x += 1;
    let mut buf = [0u8; ZONE_DELTA_MAX];
    let mut w = ZDeltaWriter::new(&mut buf, &header(2), ZONE_DELTA_MAX as u32);
    assert!(w.entity(&cur, Some(&base)));
    let n = w.finish().unwrap();
    let (_, mut r) = ZDeltaReader::new(&buf[..n]).unwrap();
    assert!(r.next(|_| None).is_err());
}

#[test]
fn zone_events_round_trip() {
    let events: Vec<WireEvent> = (0..5)
        .map(|i| WireEvent {
            kind: i as u8,
            // All eight bits: a `SkillCast` packs its fork and hit delay in them.
            flags: 0xFF - i as u8,
            actor: 10 + i,
            other: 0xFFFF,
            x: 320 * i,
            z: 7,
            a: 1.5,
            b: -f32::from(i),
            value: 1000 + u32::from(i),
        })
        .collect();
    let mut buf = [0u8; ZONE_EVENTS_MAX];
    let mut w = ZoneEventsWriter::new(&mut buf, 77);
    for e in &events {
        assert!(w.push(e));
    }
    let n = w.finish().unwrap();
    let r = ZoneEventsReader::new(&buf[..n]).unwrap();
    assert_eq!(r.tick, 77);
    assert_eq!(r.collect::<Vec<_>>(), events);
    assert!(ZoneEventsReader::new(&buf[..n - 1]).is_err());
    // Nothing to send is no message.
    let mut buf2 = [0u8; ZONE_EVENTS_MAX];
    assert!(ZoneEventsWriter::new(&mut buf2, 1).finish().is_err());
}

#[test]
fn entity_info_round_trip() {
    let mut name = [0u8; NAME_MAX];
    name[..4].copy_from_slice(b"Wren");
    let infos = [
        EntityInfo {
            id: 0,
            generation: 3,
            kind: 0,
            def: 2,
            level: 12,
            rank: 0,
            affix_mask: 0,
            look: 0x0003_0001,
            value: 0,
            radius_q: 32,
            name,
            name_len: 4,
            // An avatar's worn gear, with an empty slot.
            gear: Some([0x2001, 0xFFFF, 0x0613, 0x8A05, 0, 0x1234, 0xFFFF, 0x403D]),
            // +7 weapon, +5 chest.
            upgrades: 0x5007,
        },
        EntityInfo {
            id: 200,
            generation: 1,
            kind: 1,
            def: 17,
            level: 9,
            rank: 2,
            affix_mask: 0b101,
            look: 0,
            value: 0,
            radius_q: 48,
            name: [0; NAME_MAX],
            name_len: 0,
            gear: None,
            upgrades: 0,
        },
    ];
    let mut buf = [0u8; ENTITY_INFO_MAX];
    let mut w = EntityInfoWriter::new(&mut buf);
    for i in &infos {
        assert!(w.push(i));
    }
    let n = w.finish().unwrap();
    let mut r = EntityInfoReader::new(&buf[..n]).unwrap();
    let mut got = Vec::new();
    while let Some(i) = r.next_info().unwrap() {
        got.push(i);
    }
    assert_eq!(got, infos);
    assert_eq!(got[0].name(), b"Wren");
    // A message cut inside the gear words is refused.
    let first = infos[0].encoded_len() + 2;
    let mut one = [0u8; ENTITY_INFO_MAX];
    let mut w = EntityInfoWriter::new(&mut one);
    assert!(w.push(&infos[0]));
    assert_eq!(w.finish().unwrap(), first);
    let mut cut = EntityInfoReader::new(&one[..first - 1]).unwrap();
    assert!(cut.next_info().is_err());
}

#[test]
fn owner_state_sends_only_the_quest_slots_that_moved() {
    use rb_sim_netcode::zone::{NO_QUEST, OwnerQuest};
    let mut a = OwnerState::default();
    a.quests[0] = OwnerQuest {
        quest: 7,
        stage: 1,
        state: 0,
        done: 1,
        counters: [3, 0, 0, 0],
    };
    a.quests[4] = OwnerQuest {
        quest: 9,
        ..OwnerQuest::default()
    };
    a.quest_send = 1 | 1 << 4;
    let mut buf = [0u8; OWNER_STATE_MAX];
    let n = a.encode(owner_sections::ALL, &mut buf).unwrap();
    let mut client = OwnerState::default();
    client.apply(&buf[..n]).unwrap();
    assert_eq!(client.quests, a.quests);

    // Slot 0 moves on, slot 4 is dropped: only those two are sent.
    let mut b = a;
    b.quests[0].counters[0] = 4;
    b.quests[4] = OwnerQuest::default();
    assert_eq!(b.changed(&a), owner_sections::QUESTS);
    b.diff_quests(&a);
    assert_eq!(b.quest_send, 1 | 1 << 4);
    let m = b.encode(owner_sections::QUESTS, &mut buf).unwrap();
    assert_eq!(m, 6 + 1 + 2 * 14);
    client.apply(&buf[..m]).unwrap();
    assert_eq!(client.quests[0].counters[0], 4);
    assert_eq!(client.quests[4].quest, NO_QUEST);

    // Every slot fits in one message.
    let mut full = OwnerState::default();
    for (i, q) in full.quests.iter_mut().enumerate() {
        q.quest = i as u16;
    }
    full.quest_send = u32::MAX;
    assert!(full.encode(owner_sections::ALL, &mut buf).is_ok());
}

#[test]
fn owner_state_sends_only_changed_sections() {
    let mut a = OwnerState {
        tick: 5,
        hp: 80.0,
        max_hp: 100.0,
        gold: 12,
        level: 3,
        move_speed: 6.5,
        radius: 0.5,
        ..OwnerState::default()
    };
    a.bar[1] = (42, 300);
    a.statuses[0].status = 4;
    a.statuses[0].end_tick = 900;
    a.statuses[0].stacks = 2;
    a.status_len = 1;

    let mut buf = [0u8; OWNER_STATE_MAX];
    let n = a.encode(owner_sections::ALL, &mut buf).unwrap();
    let mut client = OwnerState::default();
    assert_eq!(client.apply(&buf[..n]).unwrap(), owner_sections::ALL);
    assert_eq!(client, a);

    // Regeneration only: the vitals section, smaller, and the bar is kept.
    let mut b = a;
    b.tick = 6;
    b.hp = 81.0;
    let sections = b.changed(&a);
    assert_eq!(sections, owner_sections::VITALS);
    let m = b.encode(sections, &mut buf).unwrap();
    assert!(m < n);
    assert_eq!(client.apply(&buf[..m]).unwrap(), owner_sections::VITALS);
    assert_eq!(client, b);

    // A bad message leaves the state as it was.
    assert!(client.apply(&buf[..m - 1]).is_err());
    assert_eq!(client, b);

    // A pursuit starts, then ends: the eight-byte `PURSUIT` section alone, the stop exact.
    let mut c = b;
    c.pursuit = OwnerPursuit {
        target: 300,
        stop: 1.6 + 0.45 - 0.2,
    };
    assert_eq!(c.changed(&b), owner_sections::PURSUIT);
    let m = c.encode(owner_sections::PURSUIT, &mut buf).unwrap();
    assert_eq!(m, 6 + 7 + 1);
    client.apply(&buf[..m]).unwrap();
    assert_eq!(client.pursuit.active(), Some((300, 1.6 + 0.45 - 0.2)));
    let mut d = c;
    d.pursuit = OwnerPursuit::default();
    assert_eq!(d.changed(&c), owner_sections::PURSUIT);
    let m = d.encode(owner_sections::PURSUIT, &mut buf).unwrap();
    client.apply(&buf[..m]).unwrap();
    assert_eq!(client.pursuit.active(), None);
    assert_eq!(client.pursuit.target, NO_PURSUIT);
}

#[test]
fn id_map_keeps_slots_and_bumps_the_generation_on_reuse() {
    let mut m = IdMap::new(4);
    m.begin();
    for k in [100, 7, 55] {
        m.keep(k);
    }
    m.end();
    let s7 = m.slot(7).unwrap();
    let s55 = m.slot(55).unwrap();
    let s100 = m.slot(100).unwrap();
    assert_eq!(m.len(), 3);

    // 55 goes, 9 comes: the others keep their slots.
    m.begin();
    for k in [9, 100, 7] {
        m.keep(k);
    }
    m.end();
    assert_eq!(m.slot(7), Some(s7));
    assert_eq!(m.slot(100), Some(s100));
    assert_eq!(m.slot(55), None);
    let s9 = m.slot(9).unwrap();
    assert_ne!(s9.0, s7.0);
    assert_ne!(s9.0, s100.0);
    if s9.0 == s55.0 {
        assert_ne!(s9.1, s55.1, "a reused slot is a new generation");
    }

    // Past the capacity keys are not replicated.
    m.begin();
    for k in 0..10 {
        m.keep(k);
    }
    m.end();
    assert_eq!(m.len(), 4);
}

/// A `ZoneDelta` of `cur` written against what the replica holds.
fn delta_msg(tick: u32, cur: &[ZEntity], held: &[ZEntity], removed: &[u16]) -> Vec<u8> {
    let mut buf = vec![0u8; ZONE_DELTA_MAX];
    let mut w = ZDeltaWriter::new(&mut buf, &header(tick), ZONE_DELTA_MAX as u32);
    for e in cur {
        w.entity(e, held.iter().find(|b| b.id == e.id));
    }
    for &id in removed {
        w.remove(id);
    }
    let n = w.finish().unwrap();
    buf.truncate(n);
    buf
}

#[test]
fn the_replica_interpolates_between_frames_and_drops_removed_ids() {
    let mut r = ZReplica::new();
    r.reset((-100, -100));
    let a0 = entity(5, 64 * 10, 64 * 20);
    let b0 = entity(300, 64 * 50, 64 * 50);
    r.apply_delta(&delta_msg(10, &[a0, b0], &[], &[])).unwrap();
    let mut a1 = a0;
    a1.x += 64 * 2;
    r.apply_delta(&delta_msg(11, &[a1], &[a0, b0], &[300]))
        .unwrap();
    assert_eq!(r.newest_tick(), Some(11));
    assert_eq!(r.get(5), Some(&a1));
    assert_eq!(r.get(300), None);

    // Half way between tick 10 and 11: x = 10 + 1 world units, minus the origin.
    let views = r.sample(10.5);
    assert_eq!(views.len(), 1);
    assert!((views[0].x - (11.0 - 100.0)).abs() < 1e-4, "{:?}", views[0]);
    assert!((views[0].z - (20.0 - 100.0)).abs() < 1e-4);
    // Before the oldest frame: clamped to it.
    let x = r.sample(0.0)[0].x;
    assert!((x - (10.0 - 100.0)).abs() < 1e-4, "{x}");

    // An old or repeated tick is refused and changes nothing.
    assert!(r.apply_delta(&delta_msg(11, &[a0], &[a1], &[])).is_err());
    assert_eq!(r.get(5), Some(&a1));
    // Info matches only the generation held.
    let mut buf = [0u8; ENTITY_INFO_MAX];
    let mut w = EntityInfoWriter::new(&mut buf);
    w.push(&EntityInfo {
        id: 5,
        generation: 1,
        kind: 1,
        level: 4,
        ..EntityInfo::default()
    });
    let n = w.finish().unwrap();
    assert_eq!(r.apply_info(&buf[..n]).unwrap(), 1);
    assert_eq!(r.info(5).map(|i| i.level), Some(4));
    let mut reborn = a1;
    reborn.generation = 2;
    r.apply_delta(&delta_msg(12, &[reborn], &[a1], &[]))
        .unwrap();
    assert!(r.info(5).is_none());
}

// ---------------------------------------------------------------------------------------------
// Loopback

fn content() -> &'static Content {
    static CONTENT: OnceLock<Content> = OnceLock::new();
    CONTENT.get_or_init(|| {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../../content/gen/content.bin"
        );
        let bytes = std::fs::read(path)
            .expect("content/gen/content.bin missing; run `pnpm generate:content` first");
        Content::decode(&bytes).expect("valid content.bin")
    })
}

fn db() -> &'static ContentDb {
    &content().db
}

/// Open ground in `ow:0:0` with room to walk east.
fn spawn(t: &ZoneTerrain) -> (f32, f32) {
    for r in 0..200 {
        for k in 0..8 {
            let x = (k as f32 - 4.0) * r as f32 * 0.5;
            let z = r as f32 * 0.5;
            if (-3..=12).all(|i| (-3..=3).all(|j| t.is_walkable(x + i as f32, z + j as f32))) {
                return (x, z);
            }
        }
    }
    panic!("no open ground");
}

const TICKS: usize = 64;

/// The server half: a zone, one avatar, its sync state and the input ring.
struct Server {
    world: ZoneWorld,
    frame: ZoneFrame,
    encoder: ZoneEncoder,
    sync: ZoneClientSync,
    slot: u16,
    inputs: [(u32, InputFrame); TICKS],
    last: InputFrame,
    newest_input: u32,
    owner: OwnerState,
    buf: Vec<u8>,
    cmds: Vec<ZoneCommand>,
    /// Actions received since the last tick (the room applies them before the tick's input).
    actions: Vec<ZoneCommandKind>,
}

impl Server {
    fn new() -> Self {
        let terrain = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, 0);
        let (x, z) = spawn(&terrain);
        let (w, d) = terrain.collision().dimensions();
        let mut world = ZoneWorld::new(
            ZoneConfig {
                max_avatars: 4,
                ..ZoneConfig::overworld(7)
            },
            db(),
            terrain,
        )
        .unwrap();
        let cid = ClassId(db().classes.find("warrior").unwrap_or(0) as u16);
        let mut uid = 1;
        let sheet = CharacterSheet::new_starter(db(), cid, &mut Pcg32::new(3, 1), &mut uid);
        let slot = world.join_avatar(&sheet, x, z).unwrap();
        let cfg = ZoneSyncConfig {
            zone_size: w.max(d) as f32,
            ..ZoneSyncConfig::default()
        };
        let mut frame = ZoneFrame::new();
        frame.bump_avatar(slot);
        frame.set_avatar_ident(slot, b"Wren", 0);
        Self {
            world,
            frame,
            encoder: ZoneEncoder::new(cfg),
            sync: ZoneClientSync::new(&cfg),
            slot,
            inputs: [(0, InputFrame::default()); TICKS],
            last: InputFrame::default(),
            newest_input: 0,
            owner: OwnerState::default(),
            buf: vec![0; ZONE_DELTA_MAX + ENTITY_INFO_MAX],
            cmds: Vec::with_capacity(4),
            actions: Vec::with_capacity(4),
        }
    }

    fn welcome(&mut self) -> Vec<u8> {
        let t = self.world.tick_count() as u32;
        self.frame.fill(&self.world);
        let own_id = avatar_wire(self.slot);
        let terrain = self.world.terrain();
        let (zx, zz) = terrain.zone_coords();
        let w = ZoneWelcome {
            proto: ZONE_PROTO_VERSION,
            session: 1,
            instance: 2,
            mode: 5,
            channel: 0,
            own_id,
            own_gen: self.frame.get(own_id).map_or(0, |e| e.generation),
            world_seed: terrain.seed(),
            terrain: TerrainKey::Overworld { zx, zz },
            origin: terrain.origin(),
            tick_hz: self.world.config().tick_hz,
            server_tick: t,
            unix_ms: 0,
            input_redundancy: 2,
            content_hash: content().hash,
        };
        let mut b = vec![0; MsgTag::ZoneWelcome.max_size()];
        let n = encode_control(&w, &mut b).unwrap();
        b.truncate(n);
        b
    }

    /// Takes the client's outgoing messages (`u16` length + message).
    fn receive(&mut self, mut out: &[u8]) {
        while out.len() >= 2 {
            let n = usize::from(u16::from_le_bytes([out[0], out[1]]));
            let msg = &out[2..2 + n];
            out = &out[2 + n..];
            if peek_tag(msg) == Ok(MsgTag::Action) {
                let a: Action = decode_control(msg).unwrap();
                if let Ok(kind) = action_command(&a.op, &self.world) {
                    self.actions.push(kind);
                }
                continue;
            }
            if peek_tag(msg) != Ok(MsgTag::Input) {
                continue;
            }
            let pk = decode_input(msg, 0).unwrap();
            self.newest_input = self.newest_input.max(pk.newest_tick);
            for (k, f) in pk.frames[..usize::from(pk.count)].iter().enumerate() {
                let t = pk.newest_tick - k as u32;
                self.inputs[t as usize % TICKS] = (t, *f);
            }
        }
    }

    /// One tick, then each message for the client to `deliver`.
    fn tick(&mut self, mut deliver: impl FnMut(&[u8])) -> u32 {
        let t = self.world.tick_count() as u32 + 1;
        let (at, f) = self.inputs[t as usize % TICKS];
        let f = if at == t { f } else { self.last };
        self.last = f;
        self.cmds.clear();
        for kind in self.actions.drain(..) {
            self.cmds.push(ZoneCommand {
                avatar: self.slot,
                kind,
            });
        }
        self.cmds.push(ZoneCommand {
            avatar: self.slot,
            kind: ZoneCommandKind::Input(zone_input(&f)),
        });
        self.world.apply(&self.cmds);
        self.world.tick();
        self.frame.fill(&self.world);
        self.encoder.prepare(&self.frame, self.world.events());
        let own = avatar_wire(self.slot);
        let h = DeltaHeader {
            tick: t,
            ack_input_tick: self.newest_input,
            lead_100us: ((self.newest_input as i32 - t as i32) * 500) as i16,
            own_id: own,
            count: 0,
        };
        let n = self
            .encoder
            .encode(&self.frame, &mut self.sync, self.slot, &h, &mut self.buf)
            .unwrap();
        self.sync.commit();
        deliver(&self.buf[..n]);
        self.sync.refresh_gear(&self.frame);
        if let Some((n, covered)) =
            self.encoder
                .encode_info(&self.frame, &self.world, &self.sync, &mut self.buf)
        {
            if n > 0 {
                deliver(&self.buf[..n]);
            }
            self.sync.info_sent(covered);
        }
        if let Some(n) = self
            .encoder
            .encode_events(&self.sync, self.slot, &mut self.buf)
        {
            deliver(&self.buf[..n]);
        }
        let mut cur = OwnerState::default();
        assert!(cur.fill(&self.world, self.slot));
        let sections = if t == 1 || self.owner.tick == 0 {
            owner_sections::ALL
        } else {
            cur.changed(&self.owner)
        };
        if sections != 0 {
            let n = cur.encode(sections, &mut self.buf).unwrap();
            deliver(&self.buf[..n]);
            self.owner = cur;
        }
        t
    }
}

/// Runs `n` ticks of client and server in step (50 ms each), the client holding `stick`.
fn run(s: &mut Server, c: &mut ZoneClient, now: &mut u64, n: u32, stick: i16) {
    let input = InputFrame {
        buttons: 0,
        move_x: stick,
        move_y: 0,
        aim: 0,
    };
    for _ in 0..n {
        *now += 50_000;
        c.advance(*now, input);
        s.receive(c.outgoing());
        c.clear_outgoing();
        s.tick(|m| c.on_message(m, *now).unwrap());
        // The replica holds exactly what the server's sync state holds.
        c.sample();
        for v in c.replica().views() {
            assert_eq!(c.replica().get(v.id), s.sync.holds(v.id), "id {}", v.id);
        }
    }
}

#[test]
fn server_to_client_loopback_replicates_predicts_and_does_not_allocate() {
    let mut s = Server::new();
    let mut c = ZoneClient::new(content().hash);
    assert_eq!(c.fingerprint(), zone_fingerprint(content().hash));
    let mut now = 1_000_000;
    c.hello(b"ticket", now);
    assert_eq!(c.state(), &ZoneClientState::AwaitWelcome);
    c.clear_outgoing();
    c.on_message(&s.welcome(), now).unwrap();
    assert_eq!(c.state(), &ZoneClientState::Running);
    let own = avatar_wire(s.slot);

    // Standing still, then walking east.
    run(&mut s, &mut c, &mut now, 20, 0);
    assert!(c.predictor().started());
    assert!(c.owner().max_hp > 0.0 && c.owner().move_speed > 0.0);
    let info = c.replica().info(own).copied().expect("own EntityInfo");
    assert_eq!(info.name(), b"Wren");
    let x0 = c.replica().get(own).map(|e| e.x).unwrap();
    run(&mut s, &mut c, &mut now, 20, i16::MAX);
    let x1 = c.replica().get(own).map(|e| e.x).unwrap();
    assert!(x1 > x0 + 64 * 3, "walked east: {x0} → {x1}");

    // The prediction runs the server's rules on the same inputs: what it shows agrees with
    // the server (ahead by the lead), and no correction was needed.
    let q = *c.replica().quant();
    let server_x = q.world(x1, 0);
    let (px, _, _) = c.predictor().drawn();
    assert!(px >= server_x - 0.05, "predicted {px}, server {server_x}");
    assert!(px - server_x < 8.0, "predicted {px}, server {server_x}");
    assert_eq!(c.stats().corrections, 0, "{:?}", c.stats());
    assert!(c.stats().entities > 0);

    // Steady state allocates nothing on either side.
    let alloc = measure(|| run(&mut s, &mut c, &mut now, 40, i16::MIN));
    assert_eq!(alloc.count_total, 0, "{alloc:?}");
    assert_eq!(c.state(), &ZoneClientState::Running);
}

/// Worn gear travels in the avatar's `EntityInfo`: it is sent again when it changes, once, and the
/// high half of `look` (what a frame carries) changes with it.
#[test]
fn a_change_of_gear_sends_the_avatar_info_again() {
    let mut s = Server::new();
    let mut c = ZoneClient::new(content().hash);
    let mut now = 1_000_000;
    c.hello(b"ticket", now);
    c.clear_outgoing();
    c.on_message(&s.welcome(), now).unwrap();
    let own = avatar_wire(s.slot);
    run(&mut s, &mut c, &mut now, 5, 0);

    let mut sheet = s.world.avatars().sheet[usize::from(s.slot)];
    let before = c.replica().info(own).copied().expect("own EntityInfo");
    assert_eq!(
        before.gear,
        Some(gear_look(db(), &sheet.inventory.equipment))
    );

    // A legendary-looking unique in the main hand.
    let unique = UniqueId(db().uniques.find("galls_nib").unwrap() as u16);
    let base = db().uniques.get(unique.index()).unwrap().base;
    let mut blade = ItemInstance::new(900, base, Rarity::Unique, 40);
    blade.unique = Some(unique);
    blade.upgrade = 7;
    sheet
        .inventory
        .equipment
        .set(EquipSlot::Mainhand, Some(blade));
    // A +5 chest piece glows too.
    let jerkin = ItemBaseId(db().item_bases.find("jerkin").unwrap() as u16);
    let mut chest = ItemInstance::new(901, jerkin, Rarity::Magic, 40);
    chest.upgrade = 5;
    sheet.inventory.equipment.set(EquipSlot::Chest, Some(chest));
    s.world.set_sheet(s.slot, &sheet);
    run(&mut s, &mut c, &mut now, 3, 0);

    let after = c.replica().info(own).copied().expect("own EntityInfo");
    let gear = after.gear.expect("an avatar's gear");
    // Unique row, tier 3 (item level 40), rarity 4.
    assert_eq!(gear[0], unique.0 | (1 << 9) | (3 << 10) | (4 << 13));
    assert_eq!(gear, gear_look(db(), &sheet.inventory.equipment));
    assert_eq!(after.look & 0xFFFF, before.look & 0xFFFF, "tunic and hair");
    let upgrades = 7 | (5 << (4 * 3));
    assert_eq!(after.upgrades, upgrades, "each drawn piece's upgrade level");
    assert_eq!(after.look >> 16, u32::from(gear_digest(&gear, upgrades)));
    assert_eq!(after.value >> 16, 7, "the weapon's upgrade level");
    assert_ne!(after.look, before.look);
    assert_eq!(s.sync.info_due(), 0, "nothing left owed");
    run(&mut s, &mut c, &mut now, 3, 0);
    assert_eq!(s.sync.info_due(), 0, "unchanged gear is not sent again");
}

/// A worn mount (issue 211) out of combat: the owner snapshot's `move_speed` is the server's
/// mounted speed, the prediction walks at it with no correction, and other clients see `MOUNTED`.
#[test]
fn the_owner_move_speed_matches_the_server_while_mounted() {
    use rb_sim_netcode::zone::zflags;
    use rb_sim_world::rpg::items::mount_item;

    let mut s = Server::new();
    let mut c = ZoneClient::new(content().hash);
    let mut now = 1_000_000;
    c.hello(b"ticket", now);
    c.clear_outgoing();
    c.on_message(&s.welcome(), now).unwrap();
    let own = avatar_wire(s.slot);
    run(&mut s, &mut c, &mut now, 5, 0);
    let slot = usize::from(s.slot);
    let foot = s.world.avatars().mv[slot].speed;
    assert_eq!(c.owner().move_speed, foot);
    let flags = c.replica().get(own).map(|e| e.flags).unwrap();
    assert_eq!(flags & zflags::MOUNTED, 0, "on foot");

    let steed = ItemBaseId(db().item_bases.find("paper_steed").unwrap() as u16);
    let mut sheet = s.world.avatars().sheet[slot];
    sheet.inventory.equipment.set(
        EquipSlot::Mount,
        Some(mount_item(901, steed, Rarity::Rare, 20)),
    );
    s.world.set_sheet(s.slot, &sheet);
    run(&mut s, &mut c, &mut now, 5, 0);
    assert!(s.world.riding(s.slot));
    let ridden = s.world.avatars().mv[slot].speed;
    assert!((ridden - foot * 1.3).abs() < 1e-4, "{ridden} vs {foot}");
    assert_eq!(
        c.owner().move_speed,
        ridden,
        "the owner snapshot carries it"
    );
    let flags = c.replica().get(own).map(|e| e.flags).unwrap();
    assert_ne!(flags & zflags::MOUNTED, 0, "others see the mount");

    // Walking east at the mounted speed: the prediction agrees with the server.
    run(&mut s, &mut c, &mut now, 30, i16::MAX);
    assert_eq!(c.owner().move_speed, s.world.avatars().mv[slot].speed);
    assert_eq!(c.stats().corrections, 0, "{:?}", c.stats());
}

/// P17 and P20 actions ride the zone `Action` message: they fit its size, round-trip, and map to
/// the sim's `ProgressOp` and `TradeOp` (wire ids become slots; bad ones are refused).
#[test]
fn trade_and_progress_actions_round_trip_and_map() {
    use rb_sim_netcode::zone::{ActionCode, NPC_BASE, ProgressAction, TradeAction};
    use rb_sim_world::zone::ProgressOp;
    use rb_sim_world::zone::systems::trade::TradeOp;

    let server = Server::new();
    let w = &server.world;
    let ops = [
        ActionOp::Trade(TradeAction::Open { with: 3 }),
        ActionOp::Trade(TradeAction::Gold { amount: u32::MAX }),
        ActionOp::Trade(TradeAction::Confirm),
        ActionOp::Progress(ProgressAction::SetBar {
            slot: 5,
            skill: Some(u16::MAX - 1),
        }),
        ActionOp::Progress(ProgressAction::SpendStat { attr: 0, points: 3 }),
        ActionOp::Progress(ProgressAction::RespecMastery { npc: NPC_BASE + 1 }),
        ActionOp::Progress(ProgressAction::Meditate { on: true }),
    ];
    let mut buf = [0u8; 256];
    for (k, op) in ops.iter().enumerate() {
        let a = Action {
            seq: k as u16,
            op: *op,
        };
        let n = encode_control(&a, &mut buf).unwrap();
        assert!(n <= MsgTag::Action.max_size(), "{op:?}: {n} bytes");
        assert_eq!(decode_control::<Action>(&buf[..n]).unwrap(), a);
    }
    let cmd = |op| action_command(&op, w);
    assert!(matches!(
        cmd(ops[0]),
        Ok(ZoneCommandKind::Trade(TradeOp::Open { with: 3 }))
    ));
    assert!(matches!(
        cmd(ops[5]),
        Ok(ZoneCommandKind::Progress(ProgressOp::RespecMastery {
            npc: 1
        }))
    ));
    assert!(matches!(
        cmd(ops[6]),
        Ok(ZoneCommandKind::Progress(ProgressOp::Meditate { on: true }))
    ));
    // A monster's wire id is not a trade partner; an unknown attribute is invalid.
    assert_eq!(
        cmd(ActionOp::Trade(TradeAction::Open { with: 200 })).err(),
        Some(ActionCode::Invalid)
    );
    assert_eq!(
        cmd(ActionOp::Progress(ProgressAction::SpendStat {
            attr: 200,
            points: 1
        }))
        .err(),
        Some(ActionCode::Invalid)
    );
    assert_eq!(
        cmd(ActionOp::Progress(ProgressAction::RespecStats { npc: 5 })).err(),
        Some(ActionCode::Invalid)
    );
}

/// A generated town's NPCs have no content row: the smith's craft ops and the vendors' shop ops
/// still reach the sim, which checks the role (a free slot and a bad id stay invalid).
#[test]
fn site_npcs_take_craft_and_vendor_actions() {
    use rb_sim_netcode::zone::{ActionCode, CraftAction, NPC_BASE, VendorAction};
    use rb_sim_world::zone::systems::crafting::CraftOp;
    use rb_sim_world::zone::systems::vendors::VendorOp;

    let server = Server::new();
    let w = &server.world;
    let site = w
        .npcs()
        .list
        .iter()
        .position(|n| n.npc.is_none() && !n.is_free())
        .expect("a generated town npc") as u16;
    let cmd = |op| action_command(&op, w);
    assert!(matches!(
        cmd(ActionOp::Craft(CraftAction::Salvage {
            npc: NPC_BASE + site,
            bag: 0
        })),
        Ok(ZoneCommandKind::Craft(CraftOp::Salvage { npc, bag: 0 })) if npc == site
    ));
    assert!(matches!(
        cmd(ActionOp::Vendor {
            npc: NPC_BASE + site,
            op: VendorAction::Buy { item: 0 }
        }),
        Ok(ZoneCommandKind::Vendor { npc, op: VendorOp::Buy { item: 0 } }) if npc == site
    ));
    let past = NPC_BASE + w.npcs().list.len() as u16;
    assert_eq!(
        cmd(ActionOp::Craft(CraftAction::Salvage { npc: past, bag: 0 })).err(),
        Some(ActionCode::Invalid)
    );
}

/// The paid waystone jump (#239): `Travel` round-trips and maps to the sim (off the grid it is
/// refused), the journal tells the map which zones are attuned, and a step of the channel goes to
/// its owner alone with its fare.
#[test]
fn a_paid_waystone_jump_rides_the_wire() {
    use rb_sim_netcode::zone::{ActionCode, JOURNAL_MAX, Journal, Scope, event_scope};
    use rb_sim_world::zone::ZoneEventKind;
    use rb_sim_world::zone::systems::zones::{recall, zone_bit};

    let mut server = Server::new();
    let travel = Action {
        seq: 9,
        op: ActionOp::Travel { zx: -1, zz: 0 },
    };
    let mut buf = [0u8; JOURNAL_MAX];
    let n = encode_control(&travel, &mut buf).unwrap();
    assert!(n <= MsgTag::Action.max_size());
    assert_eq!(decode_control::<Action>(&buf[..n]).unwrap(), travel);
    assert_eq!(
        action_command(&travel.op, &server.world),
        Ok(ZoneCommandKind::Travel { zx: -1, zz: 0 })
    );
    assert_eq!(
        action_command(&ActionOp::Travel { zx: 4, zz: 0 }, &server.world),
        Err(ActionCode::Invalid)
    );

    let slot = server.slot;
    let ways = 1 << zone_bit(0, 0).unwrap() | 1 << zone_bit(3, 3).unwrap();
    server.world.set_transit(slot, ways);
    let mut sent = Journal::default();
    assert!(sent.fill(&server.world, slot));
    let n = sent.encode(&mut buf).unwrap();
    let mut got = Journal::default();
    got.apply(&buf[..n]).unwrap();
    assert_eq!(got.ways, ways);

    // From away from any waystone, with the gold for the fare: the channel starts.
    let mut goods = *server.world.goods(slot).unwrap();
    goods.gold = 1_000;
    server.world.set_goods(slot, &goods);
    server.world.apply(&[ZoneCommand {
        avatar: slot,
        kind: ZoneCommandKind::Travel { zx: 0, zz: 0 },
    }]);
    server.world.tick();
    let started = *server
        .world
        .events()
        .iter()
        .find(|e| e.kind == ZoneEventKind::Recall)
        .expect("a channel");
    server.frame.fill(&server.world);
    let (wire, scope) = event_scope(&started, &server.frame);
    assert_eq!(scope, Scope::Owner(slot));
    assert_eq!(
        (wire.kind, wire.flags, wire.value),
        (ZoneEventKind::Recall as u8, recall::STARTED, started.value)
    );
    assert!(started.value > 0, "the fare");
}

#[test]
fn match_and_zone_protocol_versions_cannot_collide() {
    assert_ne!(NET_PROTO_VERSION, ZONE_PROTO_VERSION);
    // Not by this bump either: each stays in its own half.
    assert_eq!(NET_PROTO_VERSION & ZONE_PROTO_BIT, 0);
    assert_eq!(ZONE_PROTO_VERSION & ZONE_PROTO_BIT, ZONE_PROTO_BIT);
}

// ---------------------------------------------------------------------------------------------
// Tamer companions (`docs/content/variety.md`)

#[test]
fn owner_state_carries_the_companions() {
    use rb_sim_netcode::zone::{NO_PET, OwnerPet};
    let mut a = OwnerState::default();
    a.pets.order = 1;
    a.pets.slots = 2;
    a.pets.entries[0] = OwnerPet {
        id: 2300,
        pet: 0,
        hp: 200,
        bond: 4,
        ready: 0,
    };
    a.pets.entries[1] = OwnerPet {
        id: NO_PET,
        pet: 1,
        hp: 0,
        bond: 1,
        ready: 940,
    };
    let mut buf = [0u8; OWNER_STATE_MAX];
    let n = a.encode(owner_sections::ALL, &mut buf).unwrap();
    assert!(n <= OWNER_STATE_MAX);
    let mut client = OwnerState::default();
    assert_eq!(client.apply(&buf[..n]).unwrap(), owner_sections::ALL);
    assert_eq!(client.pets, a.pets);
    let mut b = a;
    b.pets.entries[0].hp = 150;
    assert_eq!(b.changed(&a), owner_sections::PETS);
}

#[test]
fn a_summoned_companion_is_in_the_frame_with_its_info_and_owner_state() {
    use rb_sim_netcode::zone::{PET_BASE, ZKind};
    use rb_sim_world::rpg::tree::{TreeAllocation, build_tree};
    use rb_sim_world::zone::CastRequest;
    let terrain = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, 0);
    let (x, z) = spawn(&terrain);
    let mut world = ZoneWorld::new(
        ZoneConfig {
            spawning: false,
            ..ZoneConfig::overworld(3)
        },
        db(),
        terrain,
    )
    .unwrap();
    let class = ClassId(db().classes.find("tamer").unwrap() as u16);
    let mut rng = Pcg32::new(1, 1);
    let mut uid = 1;
    let mut sheet = CharacterSheet::new_starter(db(), class, &mut rng, &mut uid);
    sheet.level = 12;
    let tree = build_tree(db(), class);
    sheet.tree = TreeAllocation::new();
    assert!(sheet.tree.set_by_key(db(), &tree, "lash", 1));
    assert!(sheet.tree.set_by_key(db(), &tree, "sketch_mastiff", 1));
    let a = world.join_avatar(&sheet, x, z).unwrap();
    world.tick();
    world.apply(&[ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::Cast(CastRequest {
            slot: 1,
            target: None,
            point: None,
        }),
    }]);
    for _ in 0..20 {
        world.tick();
    }
    let mut frame = ZoneFrame::new();
    frame.fill(&world);
    let id = frame.pets_of(a)[0];
    assert_eq!(id, PET_BASE + a * 3);
    let e = *frame.get(id).unwrap();
    assert_eq!(e.kind, ZKind::Pet as u8);
    assert!(e.hp > 200);
    let info = frame.info(&world, id).unwrap();
    assert_eq!(
        usize::from(info.def),
        db().pets.find("blotmastiff").unwrap()
    );
    assert_eq!(info.value, u32::from(avatar_wire(a)));
    assert_eq!(info.level, 12);
    let mut owner = OwnerState::default();
    assert!(owner.fill(&world, a));
    assert_eq!(owner.pets.slots, 2);
    assert_eq!(owner.pets.entries[0].id, id);
    assert_eq!(owner.pets.entries[0].hp, 255);
}

/// The story companion (mmo.md §13.10) on the wire: its body in the room's second companion
/// block, its owner block, its gear in the gear table and its five actions.
#[test]
fn the_story_companion_crosses_the_wire() {
    use rb_sim_netcode::zone::{
        InvAction, PET_BASE, SLOT_COMPANION, ZKind, companion_flags, own_slot,
    };
    use rb_sim_world::zone::systems::companion::{COMPANION_KIND, CompanionSave, UNLOCK_FLAG};
    use rb_sim_world::zone::systems::vendors::InvOp;
    let terrain = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, 0);
    let (x, z) = spawn(&terrain);
    let mut world = ZoneWorld::new(
        ZoneConfig {
            spawning: false,
            ..ZoneConfig::overworld(3)
        },
        db(),
        terrain,
    )
    .unwrap();
    let class = ClassId(db().classes.find("warden").unwrap() as u16);
    let mut rng = Pcg32::new(1, 1);
    let mut uid = 1;
    let mut sheet = CharacterSheet::new_starter(db(), class, &mut rng, &mut uid);
    sheet.level = 20;
    let weapon = sheet
        .inventory
        .equipment
        .get(EquipSlot::Mainhand)
        .copied()
        .unwrap();
    sheet.inventory.companion[0] = Some(weapon);
    let a = world.join_avatar(&sheet, x, z).unwrap();
    let mut log = *world.quests(a).unwrap();
    log.flags.set(db().flags.find(UNLOCK_FLAG).unwrap());
    world.set_quests(a, &log);
    world.set_companion(
        a,
        &CompanionSave {
            role: 1,
            picks: [0, 1, 0],
            ..CompanionSave::EMPTY
        },
    );
    world.tick();
    let mut frame = ZoneFrame::new();
    frame.fill(&world);
    let ids = frame.pets_of(a);
    let id = ids[3];
    // It takes its avatar's first roster id, which only the Tamer fills.
    assert_eq!(id, PET_BASE + a * 3);
    assert_eq!(ids[..3], [u16::MAX; 3]);
    assert_eq!(frame.get(id).unwrap().kind, ZKind::Pet as u8);
    let info = frame.info(&world, id).unwrap();
    assert_eq!(info.def, COMPANION_KIND + 1);
    assert_eq!(info.value, u32::from(avatar_wire(a)));

    let mut owner = OwnerState::default();
    assert!(owner.fill(&world, a));
    let c = owner.pets.companion;
    assert_eq!(c.flags, companion_flags::UNLOCKED);
    assert_eq!((c.role, c.picks, c.free, c.hp, c.ready), (1, 1, 1, 255, 0));
    assert!(c.weapon > 0 && c.relic == 0);
    let mut buf = [0u8; rb_sim_netcode::zone::OWNER_STATE_MAX];
    let n = owner.encode(owner_sections::ALL, &mut buf).unwrap();
    let mut client = OwnerState::default();
    client.apply(&buf[..n]).unwrap();
    assert_eq!(client.pets, owner.pets);
    world.set_party(a, 4);
    let mut back = OwnerState::default();
    assert!(back.fill(&world, a));
    assert_eq!(
        back.pets.companion.flags,
        companion_flags::UNLOCKED | companion_flags::STEPPED_BACK
    );
    assert_eq!(
        back.changed(&owner) & owner_sections::PETS,
        owner_sections::PETS
    );

    let sheet = &world.avatars().sheet[usize::from(a)];
    let block = own_slot(db(), sheet, SLOT_COMPANION, |_| 0, |_| 0).unwrap();
    assert_eq!(block[rb_sim_netcode::zone::item_at::FLAGS] & 1, 1);
    let empty = own_slot(db(), sheet, SLOT_COMPANION + 1, |_| 0, |_| 0).unwrap();
    assert_eq!(empty[0], 0);

    let ops = [
        (
            InvAction::CompanionRole { role: 2 },
            InvOp::CompanionRole { role: 2 },
        ),
        (
            InvAction::CompanionLearn { node: 3 },
            InvOp::CompanionLearn { node: 3 },
        ),
        (InvAction::CompanionReset, InvOp::CompanionReset),
        (
            InvAction::CompanionEquip { bag: 32 },
            InvOp::CompanionEquip { bag: 32 },
        ),
        (
            InvAction::CompanionUnequip { slot: 1 },
            InvOp::CompanionUnequip { slot: 1 },
        ),
    ];
    for (k, (wire, sim)) in ops.into_iter().enumerate() {
        let action = Action {
            seq: k as u16,
            op: ActionOp::Inventory(wire),
        };
        let n = encode_control(&action, &mut buf).unwrap();
        assert!(n <= MsgTag::Action.max_size());
        assert_eq!(decode_control::<Action>(&buf[..n]).unwrap(), action);
        assert!(matches!(
            action_command(&action.op, &world),
            Ok(ZoneCommandKind::Inventory(op)) if op == sim
        ));
    }
}

#[test]
fn a_story_companion_stays_beside_the_sketch_soldiers() {
    use rb_sim_netcode::zone::{PET_BASE, ZKind};
    use rb_sim_world::rpg::tree::{BAR_SIZE, TreeAllocation, build_tree};
    use rb_sim_world::zone::CastRequest;
    use rb_sim_world::zone::systems::companion::{COMPANION_KIND, CompanionSave, UNLOCK_FLAG};
    let terrain = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, 0);
    let (x, z) = spawn(&terrain);
    let mut world = ZoneWorld::new(
        ZoneConfig {
            spawning: false,
            ..ZoneConfig::overworld(3)
        },
        db(),
        terrain,
    )
    .unwrap();
    let class = ClassId(db().classes.find("glossator").unwrap() as u16);
    let mut rng = Pcg32::new(1, 1);
    let mut uid = 1;
    let mut sheet = CharacterSheet::new_starter(db(), class, &mut rng, &mut uid);
    sheet.level = 60;
    let tree = build_tree(db(), class);
    sheet.tree = TreeAllocation::new();
    // A point in the trunk's basic opens the core group the soldier stands in.
    assert!(sheet.tree.set_by_key(db(), &tree, "inkflick", 1));
    assert!(sheet.tree.set_by_key(db(), &tree, "draft_sword", 1));
    sheet.bar = [None; BAR_SIZE];
    sheet.bar[1] = Some(rb_sim_content::ids::SkillId(
        db().skills.find("draft_sword").unwrap() as u16,
    ));
    let a = world.join_avatar(&sheet, x, z).unwrap();
    let mut log = *world.quests(a).unwrap();
    log.flags.set(db().flags.find(UNLOCK_FLAG).unwrap());
    world.set_quests(a, &log);
    world.set_companion(
        a,
        &CompanionSave {
            role: 1,
            ..CompanionSave::EMPTY
        },
    );
    world.tick();
    let mut frame = ZoneFrame::new();
    frame.fill(&world);
    let companion = frame.pets_of(a)[3];
    assert_eq!(companion, PET_BASE + a * 3);
    let generation = frame.get(companion).unwrap().generation;

    world.set_vitals(a, 1.0e9, 1.0e9);
    world.apply(&[ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::Cast(CastRequest {
            slot: 1,
            target: None,
            point: None,
        }),
    }]);
    for _ in 0..30 {
        world.tick();
    }
    frame.fill(&world);
    let ids = frame.pets_of(a);
    assert_eq!(ids, [u16::MAX, u16::MAX, u16::MAX, companion]);
    assert_eq!(frame.get(companion).unwrap().generation, generation);
    let info = frame.info(&world, companion).unwrap();
    assert_eq!(info.def, COMPANION_KIND + 1);
    // The soldier has its own id, after every avatar's roster ids.
    let avatars = world.avatars().used.len() as u16;
    let soldier = PET_BASE + avatars * 3 + a * 11;
    let e = frame.get(soldier).unwrap();
    assert_eq!(e.kind, ZKind::Pet as u8);
    assert_eq!(
        frame.info(&world, soldier).unwrap().value,
        u32::from(avatar_wire(a))
    );
}

/// A quest NPC can take the slot another one left between two frames. Its generation moves on,
/// so the client drops the old name and look and is sent the new `EntityInfo`.
#[test]
fn an_npc_slot_taken_by_someone_else_gets_a_new_generation() {
    use rb_sim_content::ids::NpcId;
    use rb_sim_netcode::zone::NPC_BASE;
    let world_with = |npc: u16| {
        let terrain = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, 0);
        let (x, z) = spawn(&terrain);
        let mut world = ZoneWorld::new(
            ZoneConfig {
                spawning: false,
                ..ZoneConfig::overworld(3)
            },
            db(),
            terrain,
        )
        .unwrap();
        let slot = world.spawn_npc(NpcId(npc), x, z).unwrap();
        (world, NPC_BASE + slot)
    };
    let (first, id) = world_with(0);
    let (second, same) = world_with(1);
    assert_eq!(id, same, "both take the same slot");
    let mut frame = ZoneFrame::new();
    frame.fill(&first);
    let g0 = frame.get(id).unwrap().generation;
    frame.fill(&first);
    assert_eq!(
        frame.get(id).unwrap().generation,
        g0,
        "the same NPC keeps it"
    );
    frame.fill(&second);
    assert_ne!(frame.get(id).unwrap().generation, g0);
}

/// An avatar standing with nothing on cooldown has nothing new to send: a ready skill, evade and
/// tonic are "ready tick 0", not "ready on this tick" (that moved every tick and resent the bar
/// and the vitals to every client every tick, T2).
#[test]
fn owner_state_of_an_idle_avatar_does_not_change_between_ticks() {
    let mut s = Server::new();
    for _ in 0..40 {
        s.tick(|_| {});
    }
    let mut prev = OwnerState::default();
    assert!(prev.fill(&s.world, s.slot));
    assert!(
        prev.bar.iter().any(|&(skill, _)| skill != NO_SKILL),
        "a starter has skills"
    );
    for _ in 0..10 {
        s.tick(|_| {});
        let mut cur = OwnerState::default();
        assert!(cur.fill(&s.world, s.slot));
        assert_eq!(cur.changed(&prev), 0, "tick {}", cur.tick);
        assert!(cur.bar.iter().all(|&(_, ready)| ready == 0));
        assert_eq!((cur.evade_ready_tick, cur.tonic_ready_tick), (0, 0));
        prev = cur;
    }
}

/// One fight of the pursuit test: a monster 6 units off, `Target` with pursuit, a basic attack
/// every 16 ticks until it dies. Returns (ticks, units walked, killed).
fn pursuit_fight(
    s: &mut Server,
    c: &mut ZoneClient,
    now: &mut u64,
    monster: MonsterId,
    side: f32,
) -> (u32, f32, bool) {
    let a = s.world.avatars().mv[s.slot as usize];
    let r = s
        .world
        .spawn_monster(monster, MonsterRank::Normal, 1, a.x + 6.0 * side, a.z + 1.5)
        .expect("spawned");
    let target = (monster_wire(r.slot), r.generation as u8);
    // The monster reaches the client first, as on a real server.
    run(s, c, now, 1, 0);
    c.send_action(ActionOp::Target {
        entity: target.0,
        generation: target.1,
        pursue: true,
    });
    let mut walked = 0.0f32;
    for k in 0..160u32 {
        if k % 16 == 4 {
            c.send_action(ActionOp::Cast {
                slot: 0,
                target: Some(target),
                point: None,
            });
        }
        let before = s.world.avatars().mv[s.slot as usize];
        run(s, c, now, 1, 0);
        let after = s.world.avatars().mv[s.slot as usize];
        let (dx, dz) = (after.x - before.x, after.z - before.z);
        walked += rb_sim_math::sqrt(dx * dx + dz * dz);
        if s.world.monster_ref(r.slot) != Some(r) {
            run(s, c, now, 10, 0);
            return (k + 1, walked, true);
        }
    }
    (160, walked, false)
}

/// Move to attack (the pursuit walk): the client predicts the server's walk toward its target
/// with the same functions and the server's pursuit state (`OwnerState` `PURSUIT`), so a fight
/// (walk in, swing, follow the target as it moves, the next monster) needs one correction at
/// most, at the start of the walk (the client learns of it a round trip after the server applies
/// the action), where it needed one every few ticks. A fight allocates nothing.
#[test]
fn a_pursuit_walk_is_predicted_without_corrections() {
    let mut s = Server::new();
    let mut c = ZoneClient::new(content().hash);
    let mut now = 1_000_000;
    c.hello(b"ticket", now);
    c.clear_outgoing();
    c.on_message(&s.welcome(), now).unwrap();
    run(&mut s, &mut c, &mut now, 20, 0);
    assert_eq!(c.stats().corrections, 0);
    let hog = MonsterId(db().monsters.find("bristlehog").unwrap() as u16);
    let (mut walked, mut ticks, mut kills) = (0.0f32, 0u32, 0u32);
    for round in 0..8 {
        let side = if round % 2 == 0 { 1.0 } else { -1.0 };
        let (t, w, killed) = pursuit_fight(&mut s, &mut c, &mut now, hog, side);
        ticks += t;
        walked += w;
        kills += u32::from(killed);
    }
    let corrections = c.stats().corrections;
    println!(
        "pursuit: {kills} kills in {ticks} ticks, walked {walked:.1} units, {corrections} corrections"
    );
    assert!(kills >= 6, "the fights ended: {kills} kills");
    assert!(walked > 20.0, "the avatar walked to its targets: {walked}");
    // Before the pursuit was predicted: 141 corrections over the same fights.
    assert!(
        corrections <= 8,
        "one correction a fight at most: {corrections}"
    );
    let before = c.stats().corrections;
    let alloc = measure(|| {
        pursuit_fight(&mut s, &mut c, &mut now, hog, 1.0);
    });
    assert_eq!(alloc.count_total, 0, "{alloc:?}");
    assert!(c.stats().corrections <= before + 1);
}

/// A Scraper (§11.9) is named over the wire as a monster is, is `HOSTILE` only for its foe and only
/// in the fight, and the walk to it is predicted. A fight to its end allocates nothing.
#[test]
fn a_scraper_is_hostile_to_its_foe_and_walked_to() {
    let mut s = Server::new();
    let t = s.world.terrain();
    let (x, z) = (-60..60)
        .flat_map(|i| (-60..60).map(move |j| (i as f32 * 8.0, j as f32 * 8.0)))
        .find(|&(x, z)| {
            (-6..=12).all(|i| (-3..=3).all(|j| t.is_walkable(x + i as f32, z + j as f32)))
                && t.sites()
                    .iter()
                    .all(|s| (s.x - x).abs().max((s.z - z).abs()) > s.safe + 40.0)
        })
        .expect("open country");
    assert!(s.world.gm_teleport(s.slot, x, z));
    let sheet = CharacterSheet::new_starter(db(), ClassId(0), &mut Pcg32::new(4, 1), &mut 100);
    let scraper = s.world.join_avatar(&sheet, x + 7.0, z).unwrap();
    s.world.set_pvp(
        scraper,
        &PvpRestore {
            key: 9,
            wanderer: true,
            scraper: true,
            ..PvpRestore::default()
        },
    );
    s.frame.bump_avatar(scraper);
    s.frame.set_avatar_ident(scraper, b"Nobody", 0);
    let mut c = ZoneClient::new(content().hash);
    let mut now = 1_000_000;
    c.hello(b"ticket", now);
    c.clear_outgoing();
    c.on_message(&s.welcome(), now).unwrap();
    run(&mut s, &mut c, &mut now, 20, 0);
    let (own, id) = (avatar_wire(s.slot), avatar_wire(scraper));
    let hostile = |c: &ZoneClient, id: u16| {
        let e = c.replica().get(id).expect("in view");
        e.flags & zflags::HOSTILE != 0
    };
    assert!(!hostile(&c, id));
    let target = (id, c.replica().get(id).unwrap().generation);
    c.send_action(ActionOp::Target {
        entity: target.0,
        generation: target.1,
        pursue: true,
    });
    run(&mut s, &mut c, &mut now, 10, 0);
    assert_eq!(s.world.scraper_foe(scraper), Some(s.slot));
    assert!(hostile(&c, id));
    let before = c.stats().corrections;
    let alloc = measure(|| {
        for k in 0..900 {
            if s.world.avatars().life[usize::from(scraper)].dead {
                break;
            }
            if k % 16 == 4 {
                c.send_action(ActionOp::Cast {
                    slot: 0,
                    target: Some(target),
                    point: None,
                });
            }
            run(&mut s, &mut c, &mut now, 1, 0);
        }
        run(&mut s, &mut c, &mut now, 5, 0);
    });
    assert!(s.world.avatars().life[usize::from(scraper)].dead, "slain");
    assert!(!hostile(&c, id) && !hostile(&c, own));
    assert_eq!(alloc.count_total, 0, "{alloc:?}");
    assert!(c.stats().corrections <= before + 1, "{:?}", c.stats());
}

/// A clock seconds behind (its thread stalled, a tab back from the background) catches up within
/// a few snaps: a snap owes all its ticks, run 4 extra an `advance`. It used to run 4 and lose
/// the rest, then wait out the snap cooldown (2 s) for the next 4, so a 3 s stall sent every input
/// late for about half a minute (docs/decisions.md, capacity ramp).
#[test]
fn a_clock_far_behind_catches_up_within_a_few_snaps() {
    let mut s = Server::new();
    let mut c = ZoneClient::new(content().hash);
    let mut now = 1_000_000;
    c.hello(b"ticket", now);
    c.clear_outgoing();
    c.on_message(&s.welcome(), now).unwrap();
    run(&mut s, &mut c, &mut now, 20, 0);
    assert!(c.stats().input_tick >= c.stats().server_tick);

    // 3 s without an `advance`: the server runs on, the client only reads.
    for _ in 0..60 {
        now += 50_000;
        s.tick(|m| c.on_message(m, now).unwrap());
    }
    let behind = c.stats().server_tick - c.stats().input_tick;
    assert!(behind > 50, "behind {behind} ticks");

    // Its first inputs tell the room it is late; the next snap must cover all of it.
    run(&mut s, &mut c, &mut now, 40, 0);
    let st = c.stats();
    assert!(
        st.input_tick >= st.server_tick,
        "input tick {} behind the server's {} after 2 s ({} snaps)",
        st.input_tick,
        st.server_tick,
        st.snaps
    );
    assert!(st.snaps <= 2, "{st:?}");
}

/// A terrain handed in before the welcome is the one the client runs: the welcome does not
/// generate it again (a load bot shares one per zone).
#[test]
fn a_preloaded_terrain_is_kept_by_the_welcome() {
    let mut s = Server::new();
    let mut c = ZoneClient::new(content().hash);
    let now = 1_000_000;
    c.hello(b"ticket", now);
    c.clear_outgoing();
    // Zone (1, 0)'s terrain under zone (0, 0)'s key: only a kept preload ends up running it.
    let other = rb_sim_netcode::zone::zone_terrain(
        DEFAULT_WORLD_SEED,
        TerrainKey::Overworld { zx: 1, zz: 0 },
    );
    c.preload_terrain(
        DEFAULT_WORLD_SEED,
        TerrainKey::Overworld { zx: 0, zz: 0 },
        Box::new(other),
    );
    c.on_message(&s.welcome(), now).unwrap();
    assert_eq!(c.state(), &ZoneClientState::Running);
    assert_eq!(c.terrain().map(|t| t.zone_coords()), Some((1, 0)));

    // Once running, a preload changes nothing.
    let own = rb_sim_netcode::zone::zone_terrain(
        DEFAULT_WORLD_SEED,
        TerrainKey::Overworld { zx: 0, zz: 0 },
    );
    c.preload_terrain(
        DEFAULT_WORLD_SEED,
        TerrainKey::Overworld { zx: 0, zz: -1 },
        Box::new(own),
    );
    assert_eq!(c.terrain().map(|t| t.zone_coords()), Some((1, 0)));
}

/// The network drops and comes back (mmo.md §9.5): the server keeps ticking while nothing reaches the client,
/// then the client says `Hello` again on a new socket. The room restarts the slot's sync (`SlotNet::restart`), so
/// every entity in interest goes out in full again, and the client's welcome throws its old world away: the replica
/// is rebuilt with the other player and the monsters, and the prediction runs on without corrections.
#[test]
fn a_reconnect_rebuilds_the_whole_world_from_a_fresh_join() {
    let mut s = Server::new();
    // Another hero three metres away.
    let (x, z) = spawn(s.world.terrain());
    let cid = ClassId(db().classes.find("warrior").unwrap_or(0) as u16);
    let mut uid = 100;
    let sheet = CharacterSheet::new_starter(db(), cid, &mut Pcg32::new(5, 1), &mut uid);
    let other = s.world.join_avatar(&sheet, x + 3.0, z).unwrap();
    s.frame.bump_avatar(other);
    s.frame.set_avatar_ident(other, b"Bex", 0);
    let other = avatar_wire(other);

    let mut c = ZoneClient::new(content().hash);
    let mut now = 1_000_000;
    c.hello(b"ticket", now);
    c.clear_outgoing();
    c.on_message(&s.welcome(), now).unwrap();
    run(&mut s, &mut c, &mut now, 30, 0);
    let before = c.replica().views().len();
    assert!(c.replica().get(other).is_some(), "sees the other hero");
    assert!(
        before > 2,
        "the hero, the other one and the monsters: {before}"
    );

    // The link is gone for two seconds: the client still predicts, the server still ticks and sends into nothing.
    for _ in 0..40 {
        now += 50_000;
        c.advance(now, InputFrame::default());
        c.clear_outgoing();
        s.tick(|_| {});
    }

    // A new socket: the room's `restart`, then `Hello` and the welcome.
    s.sync.reset();
    s.owner = OwnerState::default();
    c.hello(b"ticket-2", now);
    assert_eq!(c.state(), &ZoneClientState::AwaitWelcome);
    c.clear_outgoing();
    c.on_message(&s.welcome(), now).unwrap();
    assert_eq!(c.state(), &ZoneClientState::Running);
    assert!(
        c.replica().views().is_empty(),
        "the old world is gone with the welcome"
    );

    // A few ticks bring everything back in full (`run` checks the replica against the server's sync each tick).
    run(&mut s, &mut c, &mut now, 10, 0);
    assert!(
        c.replica().get(other).is_some(),
        "sees the other hero again"
    );
    let after = c.replica().views().len();
    assert!(
        after >= before,
        "everything in interest is back: {after} of {before}"
    );
    let info = c
        .replica()
        .info(other)
        .copied()
        .expect("the other hero's EntityInfo again");
    assert_eq!(info.name(), b"Bex");
    assert_eq!(c.stats().resyncs, 0, "{:?}", c.stats());

    // And the hero walks on, predicted, without a correction.
    run(&mut s, &mut c, &mut now, 20, i16::MAX);
    assert_eq!(c.stats().corrections, 0, "{:?}", c.stats());
}

#[test]
fn the_owner_state_carries_the_nemeses() {
    use rb_sim_netcode::zone::{NEMESIS_AWAY, NO_NEMESIS, OwnerNemesis};
    let mut a = OwnerState::default();
    assert_eq!(a.endgame.nemeses[0].monster, NO_NEMESIS);
    a.endgame.nemeses[0] = OwnerNemesis {
        monster: 4,
        level: 14,
        first: 2,
        second: 7,
        id: monster_wire(12),
    };
    a.endgame.nemeses[2] = OwnerNemesis {
        monster: 9,
        level: 30,
        first: 0,
        second: 1,
        id: NEMESIS_AWAY,
    };
    let mut buf = [0u8; OWNER_STATE_MAX];
    let n = a.encode(owner_sections::ALL, &mut buf).unwrap();
    assert!(n <= OWNER_STATE_MAX);
    let mut client = OwnerState::default();
    assert_eq!(client.apply(&buf[..n]).unwrap(), owner_sections::ALL);
    assert_eq!(client.endgame, a.endgame);
    let mut b = a;
    b.endgame.nemeses[2].id = monster_wire(3);
    assert_eq!(b.changed(&a), owner_sections::ENDGAME);
}

#[test]
fn pet_town_order_round_trips_through_action_codec() {
    use rb_sim_world::zone::systems::pets::PetOrder;

    let terrain = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, 0);
    let world = ZoneWorld::new(ZoneConfig::overworld(77), db(), terrain).unwrap();
    let msg = Action {
        seq: 7,
        op: ActionOp::Pet { order: 3 },
    };
    let mut buf = [0u8; 64];
    let n = encode_control(&msg, &mut buf).unwrap();
    assert!(n <= MsgTag::Action.max_size());
    let decoded: Action = decode_control(&buf[..n]).unwrap();
    assert_eq!(decoded, msg);
    assert_eq!(
        action_command(&decoded.op, &world).unwrap(),
        ZoneCommandKind::Pet(PetOrder::Town)
    );
}

#[test]
fn the_owner_state_carries_the_ink_flood_and_a_chest_action_round_trips() {
    use rb_sim_netcode::zone::{ActionCode, OwnerFlood};
    use rb_sim_world::zone::systems::endgame::EndgameOp;

    let mut a = OwnerState::default();
    assert_eq!(a.endgame.flood, OwnerFlood::default());
    a.endgame.flood = OwnerFlood {
        end: 90_000,
        ink: 1234,
        opened: 0b10_0101,
        chests: 6,
        // Half metres, on both sides of the origin.
        at: [
            (-7168, 7167),
            (-192, -2112),
            (64, -2432),
            (-448, -2431),
            (0, -1408),
            (1, -1),
        ],
    };
    let mut buf = [0u8; OWNER_STATE_MAX];
    let n = a.encode(owner_sections::ALL, &mut buf).unwrap();
    let mut client = OwnerState::default();
    assert_eq!(client.apply(&buf[..n]).unwrap(), owner_sections::ALL);
    assert_eq!(client.endgame, a.endgame);
    let mut b = a;
    b.endgame.flood.ink += 1;
    assert_eq!(b.changed(&a), owner_sections::ENDGAME);

    let terrain = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, 0);
    let world = ZoneWorld::new(ZoneConfig::overworld(77), db(), terrain).unwrap();
    let msg = Action {
        seq: 8,
        op: ActionOp::InkChest { chest: 5, slot: 7 },
    };
    let mut bytes = [0u8; 64];
    let n = encode_control(&msg, &mut bytes).unwrap();
    assert!(n <= MsgTag::Action.max_size());
    let decoded: Action = decode_control(&bytes[..n]).unwrap();
    assert_eq!(decoded, msg);
    assert_eq!(
        action_command(&decoded.op, &world).unwrap(),
        ZoneCommandKind::Endgame(EndgameOp::InkChest { chest: 5, slot: 7 })
    );
    for bad in [
        ActionOp::InkChest { chest: 6, slot: 0 },
        ActionOp::InkChest { chest: 0, slot: 10 },
    ] {
        assert_eq!(action_command(&bad, &world), Err(ActionCode::Invalid));
    }
}

/// So does the running cast (§9.3), after it: a byte without one, two with. Once it is over it is not sent.
#[test]
fn the_owner_state_carries_the_running_cast() {
    use rb_sim_world::zone::systems::run_cast::RunCast;

    let run = |percent, end| RunCast { percent, end };
    let mut a = OwnerState {
        tick: 100,
        run: run(85, 107),
        ..OwnerState::default()
    };
    assert_eq!(a.changed(&OwnerState::default()), owner_sections::PURSUIT);
    let mut buf = [0u8; OWNER_STATE_MAX];
    let n = a.encode(owner_sections::PURSUIT, &mut buf).unwrap();
    assert_eq!(n, 6 + 7 + 2);
    let mut client = OwnerState::default();
    client.apply(&buf[..n]).unwrap();
    assert_eq!(client.run, a.run);
    buf[n - 2] = 101;
    assert!(client.apply(&buf[..n]).is_err());
    a.tick = 107;
    let n = a.encode(owner_sections::PURSUIT, &mut buf).unwrap();
    assert_eq!(n, 6 + 7 + 1);
    client.apply(&buf[..n]).unwrap();
    assert_eq!(client.run, RunCast::default());
}

/// The tally (mmo.md §15.14) shares the `PURSUIT` section: a byte without one, three more an entry.
#[test]
fn the_owner_state_carries_the_tally() {
    use rb_sim_netcode::zone::{OwnerTally, TALLIES_ON};

    let mut a = OwnerState::default();
    let mut buf = [0u8; OWNER_STATE_MAX];
    let empty = a.encode(owner_sections::PURSUIT, &mut buf).unwrap();
    assert_eq!(empty, 6 + 7 + 1);
    for (i, e) in a.tallies.mine.iter_mut().enumerate() {
        *e = OwnerTally {
            id: 1000 + i as u16,
            kinds: i as u8,
            count: 120 + i as u8,
            fading: i % 2 == 0,
        };
    }
    a.tallies.mine_len = 6;
    assert_eq!(a.changed(&OwnerState::default()), owner_sections::PURSUIT);
    a.tallies.on_me = [OwnerTally {
        id: 3,
        kinds: 7,
        count: 10,
        fading: false,
    }; TALLIES_ON];
    a.tallies.on_me_len = TALLIES_ON as u8;
    let n = a.encode(owner_sections::PURSUIT, &mut buf).unwrap();
    assert_eq!(n, empty + 3 * (6 + TALLIES_ON));
    let mut client = OwnerState::default();
    client.apply(&buf[..n]).unwrap();
    assert_eq!(client.tallies, a.tallies);
    // The fullest state fits its frame.
    a.quest_send = u32::MAX;
    a.status_len = 8;
    assert!(a.encode(owner_sections::ALL, &mut buf).is_ok());
    // More entries than there are is a bad message.
    let at = 6 + 6;
    let mut bad = buf;
    let m = a.encode(owner_sections::PURSUIT, &mut bad).unwrap();
    bad[at] = 0x4F;
    assert!(client.apply(&bad[..m]).is_err());
}

/// A mark on the ground is sent to who is near it, whoever its owner is and wherever that is.
#[test]
fn a_placed_mark_is_told_by_place() {
    use rb_sim_netcode::zone::{Scope, event_scope};
    use rb_sim_world::zone::{ZoneEvent, ZoneEventKind};

    let frame = ZoneFrame::new();
    let o = frame.quant.origin;
    let e = ZoneEvent::new(ZoneEventKind::Placed, 5, 17)
        .at(o[0] + 100.0, o[1] + 40.0)
        .ab(o[0] + 107.0, o[1] + 40.0)
        .value(160 | 1 << 16);
    let (w, scope) = event_scope(&e, &frame);
    assert_eq!(scope, Scope::Near(100.0, 40.0));
    assert_eq!((w.kind, w.actor, w.other), (50, avatar_wire(5), 17));
    assert_eq!(w.local_pos(), (100.0, 40.0));
}
