//! `ZoneSim` (`docs/specs/mmo.md` §9.4): a welcome and hand-written `ZoneDelta`s become a zone
//! frame — slot = wire id, the kind per id block, `ZoneMeta`, hidden when removed — and the
//! steady-state snapshot write does not allocate.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use allocation_counter::measure;
use rb_bin_wasm::ZoneSim;
use rb_sim_contract::{
    FrameHeader, Kind, Layout, Meta, Pose, RangeDesc, StaticHeader, ZoneMeta, meta_flags,
    zone_slot_layout,
};
use rb_sim_netcode::zone::{
    MONSTER_BASE, PET_BASE, PET_IDS, TerrainKey, ZDeltaWriter, ZEntity, ZONE_DELTA_MAX,
    ZONE_PROTO_VERSION, ZoneWelcome,
};
use rb_sim_netcode::{DeltaHeader, MsgTag, encode_control};
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};

const HASH: u64 = 0x0123_4567_89ab_cdef;
const HZ: u16 = 20;

fn w(at: usize, field: usize) -> usize {
    at / 4 + field
}

fn feed(sim: &mut ZoneSim, msg: &[u8], now_ms: f64) -> u32 {
    sim.inbox_mut()[..msg.len()].copy_from_slice(msg);
    sim.zone_on_message(msg.len() as u32, now_ms)
}

fn welcome(t: &ZoneTerrain) -> Vec<u8> {
    let (zx, zz) = t.zone_coords();
    let w = ZoneWelcome {
        proto: ZONE_PROTO_VERSION,
        session: 1,
        instance: 1,
        mode: 5,
        channel: 0,
        own_id: 0,
        own_gen: 1,
        world_seed: t.seed(),
        terrain: TerrainKey::Overworld { zx, zz },
        origin: t.origin(),
        tick_hz: HZ,
        server_tick: 100,
        unix_ms: 0,
        input_redundancy: 2,
        content_hash: HASH,
    };
    let mut b = vec![
        0;
        MsgTag::ZoneDelta
            .max_size()
            .max(MsgTag::ZoneWelcome.max_size())
    ];
    let n = encode_control(&w, &mut b).unwrap();
    b.truncate(n);
    b
}

fn monster(x: u32, y: u32) -> ZEntity {
    ZEntity {
        id: MONSTER_BASE + 2,
        generation: 3,
        kind: 1,
        x,
        y,
        vx: 0,
        vy: 0,
        yaw: 256,
        hp: 128,
        flags: 0,
        action: 2,
        action_t: 51,
        status: 0x0004,
    }
}

fn delta(tick: u32, cur: &[ZEntity], held: &[ZEntity], removed: &[u16]) -> Vec<u8> {
    let header = DeltaHeader {
        tick,
        ack_input_tick: 0,
        lead_100us: 0,
        own_id: 0,
        count: 0,
    };
    let mut buf = vec![0u8; ZONE_DELTA_MAX];
    let mut wr = ZDeltaWriter::new(&mut buf, &header, ZONE_DELTA_MAX as u32);
    for e in cur {
        wr.entity(e, held.iter().find(|b| b.id == e.id));
    }
    for &id in removed {
        wr.remove(id);
    }
    let n = wr.finish().unwrap();
    buf.truncate(n);
    buf
}

#[test]
fn zone_frame_maps_wire_ids_to_slots_and_hides_removed_ones() {
    let terrain = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, 0);
    let mut sim = ZoneSim::new(HASH as u32, (HASH >> 32) as u32);
    let l = zone_slot_layout();
    assert_eq!(sim.layout(), l);
    assert!(l.zone_offset > l.meta_offset && l.stats_offset > l.zone_offset);

    // The static region: one range per wire id block, the two hazard kinds over the same ids,
    // and the tamer companions last.
    let st = sim.statics();
    let range_at = st[std::mem::offset_of!(StaticHeader, range_offset) / 4] as usize / 4;
    assert_eq!(st[std::mem::offset_of!(StaticHeader, range_count) / 4], 7);
    let range = |i: usize| {
        let at = range_at + i * RangeDesc::WORDS as usize;
        (st[at], st[at + 1], st[at + 2])
    };
    assert_eq!(
        range(0),
        (Kind::ZoneAvatar as u32, 0, u32::from(MONSTER_BASE))
    );
    assert_eq!(range(1).0, Kind::ZoneMonster as u32);
    assert_eq!(range(4).1, range(5).1);
    assert_eq!(
        range(6),
        (
            Kind::ZonePet as u32,
            u32::from(PET_BASE),
            u32::from(PET_IDS)
        )
    );

    let ticket = b"ticket";
    sim.inbox_mut()[..ticket.len()].copy_from_slice(ticket);
    sim.zone_hello(ticket.len() as u32, 1000.0);
    assert_eq!(sim.zone_state(), 1);
    sim.zone_outbox_clear();
    assert_eq!(feed(&mut sim, &welcome(&terrain), 1000.0), 3);

    let m0 = monster(64 * 100, 64 * 200);
    let m1 = monster(64 * 101, 64 * 200);
    feed(&mut sim, &delta(101, &[m0], &[], &[]), 1050.0);
    feed(&mut sim, &delta(102, &[m1], &[m0], &[]), 1100.0);
    sim.zone_advance(1100.0);
    sim.write_snapshot(0.0, 0.0, f32::MAX, f32::MAX, 0);

    let snap = sim.snapshot();
    assert_eq!(
        snap[std::mem::offset_of!(FrameHeader, zone_offset) / 4],
        l.zone_offset
    );
    let slot = usize::from(m0.id);
    let meta = w(l.meta_offset as usize, slot * Meta::WORDS as usize);
    assert_eq!(
        snap[meta + std::mem::offset_of!(Meta, kind) / 4],
        Kind::ZoneMonster as u32
    );
    let flags = snap[meta + std::mem::offset_of!(Meta, flags) / 4];
    assert_ne!(flags & meta_flags::VISIBLE, 0);
    assert_eq!(flags >> meta_flags::GEN_SHIFT & 0xFF, 3);
    // Ground plane: sim x = zone x, sim y = -zone z.
    let (ox, oz) = terrain.origin();
    let pose = w(l.pose_offset as usize, slot * Pose::WORDS as usize);
    let px = f32::from_bits(snap[pose]);
    let py = f32::from_bits(snap[pose + 1]);
    assert!(
        px >= ox as f32 + 100.0 - 0.01 && px <= ox as f32 + 101.0 + 0.01,
        "{px}"
    );
    assert!((py + (oz as f32 + 200.0)).abs() < 0.01, "{py}");
    let z = w(l.zone_offset as usize, slot * ZoneMeta::WORDS as usize);
    assert_eq!(snap[z + std::mem::offset_of!(ZoneMeta, archetype) / 4], 0);
    assert_eq!(
        snap[z + std::mem::offset_of!(ZoneMeta, action) / 4],
        2 | (51 << 8) | (4 << 16)
    );
    assert_eq!(
        snap[z + std::mem::offset_of!(ZoneMeta, state) / 4] & 0xFF,
        128
    );

    // Steady state: no allocation.
    let alloc = measure(|| {
        sim.zone_advance(1110.0);
        sim.write_snapshot(0.0, 0.0, f32::MAX, f32::MAX, 0);
    });
    assert_eq!(alloc.count_total, 0, "{alloc:?}");

    // Removed: hidden.
    feed(&mut sim, &delta(103, &[], &[m1], &[m1.id]), 1150.0);
    sim.write_snapshot(0.0, 0.0, f32::MAX, f32::MAX, 0);
    let flags = sim.snapshot()[meta + std::mem::offset_of!(Meta, flags) / 4];
    assert_eq!(flags & meta_flags::VISIBLE, 0);
}
