//! `ZoneRoom` (mmo.md §6.2, §4.4, MMO P9): join, periodic and leave saves with their seq, the
//! reconnect grace, lease fencing, empty close, drain, the drain handoff (P12, §7.4), and no
//! allocation per tick.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use allocation_counter::measure;
use bytes::Bytes;
use rb_game_room::zone::{
    ArenaRoster, AvatarRecord, EntryPoint, FlagKind, InlineStr, LocalChat, Reject, RejectCounts,
    Retired, SAY_RANGE, SaveReason, SocialCtl, TransferCtl, TransferTo, ZoneEffect, ZoneJoin,
    ZoneJoinError, ZoneRoom, ZoneRoomConfig, ZoneStatus,
};
use rb_game_room::{ModeSpec, Outbox, OutboxError, SessionId};
use rb_sim_content::ids::ClassId;
use rb_sim_content::{Content, ContentDb};
use rb_sim_netcode::zone::{Action, ActionCode, ActionOp, ActionResult, ZoneTransfer};
use rb_sim_netcode::{
    Chat, ChatChannel, Inbound, InputFrame, InputPacket, Kick, KickReason, MatchId, MsgTag,
    NetMode, TickTimeline, decode_control, peek_tag,
};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use rb_sim_world::zone::{ZoneConfig, ZoneEventKind};

static MODE: ModeSpec = ModeSpec {
    id: 5,
    name: "zone",
    net: NetMode::StateSync,
    tick_hz: 20,
    slots: 3,
    byte_budget: 800,
    view_radius_cells: 8,
};

fn db() -> &'static ContentDb {
    static CONTENT: OnceLock<Content> = OnceLock::new();
    &CONTENT
        .get_or_init(|| {
            let path = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../../../content/gen/content.bin"
            );
            let bytes = std::fs::read(path)
                .expect("content/gen/content.bin missing; run `pnpm generate:content` first");
            Content::decode(&bytes).expect("valid content.bin")
        })
        .db
}

fn terrain() -> ZoneTerrain {
    static T: OnceLock<ZoneTerrain> = OnceLock::new();
    T.get_or_init(|| {
        ZoneTerrain::generate_overworld_rect(DEFAULT_WORLD_SEED, 0, 0, -128, -128, 256, 256)
    })
    .clone()
}

/// A walkable point near the origin.
fn spawn() -> (f32, f32) {
    let t = terrain();
    for r in 0..200 {
        for k in 0..8 {
            let x = (k as f32 - 4.0) * r as f32 * 0.5;
            let z = r as f32 * 0.5;
            if (-3..=3).all(|i| (-3..=3).all(|j| t.is_walkable(x + i as f32, z + j as f32))) {
                return (x, z);
            }
        }
    }
    panic!("no open ground");
}

fn room(save_every: u32, grace: u32, empty_close: u32) -> ZoneRoom {
    let mut cfg = ZoneRoomConfig::new(
        MatchId([1; 16]),
        &MODE,
        ZoneConfig {
            max_avatars: 8,
            ..ZoneConfig::overworld(7)
        },
        terrain(),
    );
    cfg.save_every_ticks = save_every;
    cfg.reconnect_grace_ticks = grace;
    cfg.empty_close_ticks = empty_close;
    cfg.state.epoch = 4;
    ZoneRoom::new(cfg, db(), Arc::new(TickTimeline::new(0, 20))).unwrap()
}

fn record(id: u8, epoch: u64) -> Box<AvatarRecord> {
    let cid = ClassId(db().classes.find("warrior").unwrap_or(0) as u16);
    let mut rng = Pcg32::new(u64::from(id), 1);
    let mut uid = 1;
    let (x, z) = spawn();
    Box::new(AvatarRecord {
        character_id: [id; 16],
        user_id: [id + 100; 16],
        epoch,
        sheet: CharacterSheet::new_starter(db(), cid, &mut rng, &mut uid),
        xp: 7,
        x,
        z,
        hp: 0.0,
        resource: -1.0,
        played_s: 100,
        kills: 0,
        deaths: 0,
        party: 0,
        potions: 2,
        potion_tier: 0,
        goods: rb_sim_world::zone::systems::vendors::Goods::new(),
        journey: rb_sim_world::zone::systems::discover::Journey::new(),
        satchel: None,
        progress: Default::default(),
        quests: rb_sim_world::zone::systems::quests::QuestLog::new(),
        name: [0; rb_sim_netcode::zone::NAME_MAX],
        name_len: 0,
        look: 0,
        craft: Default::default(),
        craft_ledger: [Default::default(); rb_sim_world::zone::MAX_CRAFT_LEDGER],
        craft_ledger_len: 0,
        gold_flows: Default::default(),
        loot_takes: Default::default(),
        mailbox: rb_sim_world::zone::systems::mail::Mailbox::EMPTY,
        market_open: 0,
        market: [Default::default(); rb_sim_world::zone::systems::market::MAX_MARKET_PENDING],
        market_len: 0,
        mail_claims: [Default::default(); rb_sim_world::zone::systems::mail::MAX_MAIL_PENDING],
        mail_claims_len: 0,
        ways: 0,
        pk: Default::default(),
        cup_points: 0,
        pets: rb_sim_world::zone::systems::pets::PetSave::EMPTY,
        companion: Default::default(),
        book: Default::default(),
    })
}

#[derive(Clone, Default)]
struct Out(Arc<Mutex<Vec<Bytes>>>, Arc<AtomicBool>);

impl Out {
    /// From now on frames are counted out and dropped, as a socket writer would (a kept frame
    /// pins the room's arena, which then grows).
    fn discard(&self) {
        self.0.lock().unwrap().clear();
        self.1.store(true, Ordering::Relaxed);
    }

    fn tags(&self) -> Vec<u8> {
        self.0.lock().unwrap().iter().map(|b| b[0]).collect()
    }
}

impl Outbox for Out {
    fn try_send(&mut self, frame: Bytes) -> Result<(), OutboxError> {
        if !self.1.load(Ordering::Relaxed) {
            self.0.lock().unwrap().push(frame);
        }
        Ok(())
    }
}

fn join(id: u8, epoch: u64, session: u64) -> (ZoneJoin, rtrb::Producer<Inbound>, Out) {
    let (tx, rx) = rtrb::RingBuffer::new(64);
    let out = Out::default();
    let j = ZoneJoin {
        session: SessionId(session),
        character: record(id, epoch),
        epoch,
        entry: EntryPoint::Saved,
        input: rx,
        outbox: Box::new(out.clone()),
    };
    (j, tx, out)
}

/// The stick for room tick `tick` (the room applies each frame at its tick).
fn stick(x: i16, tick: u32) -> Inbound {
    let mut frames = [InputFrame::default(); 8];
    frames[0].move_x = x;
    Inbound::Input(InputPacket {
        newest_tick: tick,
        ack_tick: 0,
        count: 1,
        frames,
        recv_us: 0,
    })
}

/// Steps `n` ticks and returns every effect, filling a record for each save.
fn run(r: &mut ZoneRoom, n: u32) -> Vec<(ZoneEffect, Option<AvatarRecord>)> {
    let mut out = Vec::new();
    for _ in 0..n {
        r.step(0, 1_000);
        r.publish();
        drain_effects(r, &mut out);
    }
    out
}

fn drain_effects(r: &mut ZoneRoom, out: &mut Vec<(ZoneEffect, Option<AvatarRecord>)>) {
    while let Some(mut e) = r.peek_effect().copied() {
        let rec = match &mut e {
            ZoneEffect::Save(t) => {
                let mut rec = *record(0, 0);
                assert!(r.write_save(t, &mut rec));
                Some(rec)
            }
            _ => None,
        };
        r.effect_sent();
        out.push((e, rec));
    }
}

fn saves(es: &[(ZoneEffect, Option<AvatarRecord>)]) -> Vec<(SaveReason, u64, AvatarRecord)> {
    es.iter()
        .filter_map(|(e, r)| match e {
            ZoneEffect::Save(t) => Some((t.reason, t.seq, r.unwrap())),
            _ => None,
        })
        .collect()
}

fn evade(seq: u16) -> Inbound {
    Inbound::Action(Action {
        seq,
        op: ActionOp::Evade {
            dir_x: 1.0,
            dir_z: 0.0,
            tick: 0,
        },
    })
}

/// The flags among the effects, as (character, epoch, kind, counts).
fn flags(
    es: &[(ZoneEffect, Option<AvatarRecord>)],
) -> Vec<([u8; 16], u64, FlagKind, RejectCounts)> {
    es.iter()
        .filter_map(|(e, _)| match *e {
            ZoneEffect::Flag {
                character_id,
                epoch,
                kind,
                counts,
            } => Some((character_id, epoch, kind, counts)),
            _ => None,
        })
        .collect()
}

/// P31 (§16.3, §16.4): a client that spams actions gets `RateLimited`, every refusal is
/// counted for the metric, and the character is flagged once in the window.
#[test]
fn an_action_spamming_client_is_rejected_and_flagged() {
    let mut r = room(1000, 100, 0);
    let (j, mut tx, out) = join(1, 6, 1);
    r.join(j).map_err(|(e, _)| e).unwrap();
    run(&mut r, 2);
    let mut es = Vec::new();
    let mut seq = 0;
    for _ in 0..20 {
        for _ in 0..4 {
            seq += 1;
            tx.push(evade(seq)).unwrap();
        }
        es.extend(run(&mut r, 1));
    }
    let codes: Vec<ActionCode> = out
        .0
        .lock()
        .unwrap()
        .iter()
        .filter(|f| peek_tag(f) == Ok(MsgTag::ActionResult))
        .map(|f| decode_control::<ActionResult>(f).unwrap().code)
        .collect();
    assert_eq!(codes.len(), 80, "every action is answered");
    let limited = codes
        .iter()
        .filter(|&&c| c == ActionCode::RateLimited)
        .count();
    // Evade: a burst of 5, then 3 a second over the one second the spam lasts.
    assert!((70..=75).contains(&limited), "{limited} of 80");
    let counted = r.take_rejects();
    assert_eq!(counted[Reject::RateEvade as usize] as usize, limited);
    assert_eq!(r.take_rejects(), [0; Reject::ALL.len()], "taken once");
    let f = flags(&es);
    assert_eq!(f.len(), 1, "one flag a window: {f:?}");
    let (cid, epoch, kind, counts) = f[0];
    assert_eq!((cid, epoch, kind), ([1; 16], 6, FlagKind::ActionSpam));
    assert!(counts[Reject::RateEvade as usize] >= 30, "{counts:?}");
}

/// An input that misses its tick still turns the hero on the next one, and an evade runs on the
/// tick it is stamped with.
#[test]
fn a_late_input_turns_the_hero_and_an_evade_waits_for_its_tick() {
    let mut r = room(1000, 100, 0);
    let (j, mut tx, _out) = join(1, 6, 1);
    r.join(j).map_err(|(e, _)| e).unwrap();
    run(&mut r, 2);
    let x = |r: &ZoneRoom| r.world().avatars().mv[0].x;
    for _ in 0..5 {
        tx.push(stick(32767, r.tick() + 1)).unwrap();
        run(&mut r, 1);
    }
    // Every input from here on comes a tick late.
    run(&mut r, 1);
    let at = x(&r);
    for _ in 0..5 {
        tx.push(stick(-32767, r.tick())).unwrap();
        run(&mut r, 1);
    }
    assert!(x(&r) < at - 1.0, "{} from {at}", x(&r));
    tx.push(stick(0, r.tick())).unwrap();
    run(&mut r, 1);

    let evades = |r: &ZoneRoom| {
        let events = r.world().events().iter();
        events.filter(|e| e.kind == ZoneEventKind::Evade).count()
    };
    let Inbound::Action(mut a) = evade(1) else {
        unreachable!()
    };
    if let ActionOp::Evade { tick, .. } = &mut a.op {
        *tick = r.tick() + 3;
    }
    tx.push(Inbound::Action(a)).unwrap();
    let ran: Vec<usize> = (0..4)
        .map(|_| {
            run(&mut r, 1);
            evades(&r)
        })
        .collect();
    assert_eq!(ran, [0, 0, 1, 0]);
}

/// P31: a sped-up client (two ticks of input for each server tick) gains no ground, since the
/// server applies one frame a tick; its inputs run ahead, are refused and flag it.
#[test]
fn a_speed_hacking_client_gains_nothing_and_is_flagged() {
    const TICKS: u32 = 160;
    let play = |per_tick: u32| {
        let mut r = room(TICKS, 100, 0);
        let (j, mut tx, _out) = join(1, 6, 1);
        r.join(j).map_err(|(e, _)| e).unwrap();
        run(&mut r, 1);
        let base = r.tick();
        let mut sent = 0;
        let mut es = Vec::new();
        for _ in 0..TICKS {
            for _ in 0..per_tick {
                sent += 1;
                tx.push(stick(i16::MAX, base + sent)).unwrap();
            }
            es.extend(run(&mut r, 1));
        }
        let x = saves(&es).last().expect("a periodic save").2.x;
        (x, flags(&es), r.take_rejects())
    };
    let (honest_x, honest_flags, honest_counts) = play(1);
    assert!(honest_flags.is_empty(), "{honest_flags:?}");
    assert_eq!(honest_counts[Reject::InputFlood as usize], 0);
    let (cheat_x, cheat_flags, cheat_counts) = play(2);
    assert!(cheat_x <= honest_x + 0.5, "{cheat_x} against {honest_x}");
    assert!(cheat_counts[Reject::InputFlood as usize] >= 100);
    assert_eq!(cheat_flags.len(), 1, "{cheat_flags:?}");
    assert_eq!(cheat_flags[0].2, FlagKind::InputFlood);
}

#[test]
fn join_play_and_periodic_saves_carry_the_epoch_and_a_rising_seq() {
    let mut r = room(10, 200, 0);
    let (j, mut tx, _out) = join(1, 9, 1);
    let start = (j.character.x, j.character.z);
    r.join(j).map_err(|(e, _)| e).unwrap();
    assert_eq!(r.players(), 1);
    for k in 1..=30 {
        tx.push(stick(i16::MAX, k)).unwrap();
    }
    let es = run(&mut r, 30);
    assert!(matches!(es[0].0, ZoneEffect::Entered { epoch: 9, .. }));
    let s = saves(&es);
    assert!(s.len() >= 2, "{s:?}");
    for (k, (reason, seq, rec)) in s.iter().enumerate() {
        assert_eq!(*reason, SaveReason::Periodic);
        assert_eq!(*seq, k as u64 + 1);
        assert_eq!(rec.epoch, 9);
        assert_eq!(rec.character_id, [1; 16]);
        assert!(rec.hp > 0.0, "full at load");
    }
    let last = s.last().unwrap().2;
    assert!(
        last.x > start.0 + 1.0,
        "moved right: {} → {}",
        start.0,
        last.x
    );
    // The loaded xp is restored; walking may add a discovery (P7).
    assert!(last.xp >= 7, "the loaded xp is restored: {}", last.xp);
}

#[test]
fn a_leave_saves_after_the_grace_and_frees_the_slot() {
    let mut r = room(1000, 5, 0);
    let (j, _tx, _out) = join(2, 3, 7);
    r.join(j).map_err(|(e, _)| e).unwrap();
    run(&mut r, 2);
    r.leave(SessionId(7));
    // Inside the grace the avatar is still in the world.
    let es = run(&mut r, 3);
    assert!(saves(&es).is_empty());
    assert_eq!(r.players(), 1);
    assert_eq!(r.connected(), 0);
    let es = run(&mut r, 3);
    let s = saves(&es);
    assert_eq!(s.len(), 1);
    assert_eq!((s[0].0, s[0].1), (SaveReason::Leave, 1));
    assert!(
        es.iter()
            .any(|(e, _)| matches!(e, ZoneEffect::Left { epoch: 3, .. }))
    );
    assert_eq!(r.players(), 0);
    // The session and the record come back to be freed on the side runtime.
    let mut kinds = (0, 0);
    while let Some(x) = r.retired() {
        match x {
            Retired::Session(_) => kinds.0 += 1,
            Retired::Record(_) => kinds.1 += 1,
        }
    }
    assert_eq!(kinds, (1, 1));
    // The slot is free again.
    let (j, _tx, _out) = join(3, 1, 8);
    r.join(j).map_err(|(e, _)| e).unwrap();
}

#[test]
fn a_reconnect_with_the_same_lease_takes_the_avatar_back() {
    let mut r = room(1000, 50, 0);
    let (j, _tx, _out) = join(4, 2, 1);
    r.join(j).map_err(|(e, _)| e).unwrap();
    run(&mut r, 3);
    r.leave(SessionId(1));
    run(&mut r, 10);
    let (j, _tx2, _out2) = join(4, 2, 2);
    r.join(j).map_err(|(e, _)| e).unwrap();
    assert_eq!(r.connected(), 1);
    let es = run(&mut r, 60);
    assert!(saves(&es).is_empty(), "no leave save after a reconnect");
    assert_eq!(r.players(), 1);
}

#[test]
fn leases_fence_joins() {
    let mut r = room(1000, 50, 0);
    let (j, _tx, old_out) = join(5, 4, 1);
    r.join(j).map_err(|(e, _)| e).unwrap();
    // An older lease is stale.
    let (j, _tx2, _o) = join(5, 3, 2);
    assert_eq!(
        r.join(j).err().map(|(e, _)| e),
        Some(ZoneJoinError::Duplicate)
    );
    // A newer lease replaces the avatar; the old session is kicked.
    let (j, _tx3, _o3) = join(5, 5, 3);
    r.join(j).map_err(|(e, _)| e).unwrap();
    assert_eq!(r.players(), 1);
    assert_eq!(old_out.0.lock().unwrap().len(), 1, "a Kick frame");
    let es = run(&mut r, 1);
    assert!(
        es.iter()
            .any(|(e, _)| matches!(e, ZoneEffect::Left { epoch: 4, .. }))
    );
    assert!(
        es.iter()
            .any(|(e, _)| matches!(e, ZoneEffect::Entered { epoch: 5, .. }))
    );
}

#[test]
fn the_hard_cap_rejects_full() {
    let mut r = room(1000, 50, 0);
    let mut keep = Vec::new();
    for id in 0..3 {
        let (j, tx, o) = join(10 + id, 1, u64::from(id));
        r.join(j).map_err(|(e, _)| e).unwrap();
        keep.push((tx, o));
    }
    let (j, _tx, _o) = join(20, 1, 99);
    let (e, back) = r.join(j).err().unwrap();
    assert_eq!(e, ZoneJoinError::Full);
    assert_eq!(
        back.character.character_id, [20; 16],
        "the join comes back whole"
    );
}

#[test]
fn an_empty_room_saves_its_state_and_closes() {
    let mut r = room(1000, 2, 20);
    let (j, _tx, _out) = join(6, 1, 1);
    r.join(j).map_err(|(e, _)| e).unwrap();
    run(&mut r, 2);
    r.leave(SessionId(1));
    let es = run(&mut r, 30);
    assert_eq!(r.status(), ZoneStatus::Closed);
    let n = es.len();
    assert!(matches!(
        es[n - 2].0,
        ZoneEffect::ZoneStateSave { seq: 1, state } if state.epoch == 4
    ));
    assert!(matches!(es[n - 1].0, ZoneEffect::Closed));
    let (j, _tx, _out) = join(6, 1, 2);
    assert_eq!(r.join(j).err().map(|(e, _)| e), Some(ZoneJoinError::Closed));
}

#[test]
fn abort_drains_every_avatar() {
    let mut r = room(1000, 50, 0);
    let mut keep = Vec::new();
    for id in 0..2 {
        let (j, tx, o) = join(30 + id, 1, u64::from(id));
        r.join(j).map_err(|(e, _)| e).unwrap();
        keep.push((tx, o));
    }
    run(&mut r, 3);
    for (_, o) in &keep {
        o.0.lock().unwrap().clear();
    }
    r.abort();
    let mut es = Vec::new();
    drain_effects(&mut r, &mut es);
    let s = saves(&es);
    assert_eq!(s.len(), 2);
    assert!(s.iter().all(|(reason, _, _)| *reason == SaveReason::Drain));
    assert!(matches!(es.last().unwrap().0, ZoneEffect::Closed));
    for (_, o) in &keep {
        assert_eq!(o.tags(), [MsgTag::Kick as u8], "a ServerShutdown kick");
    }
}

/// The drain (§7.4): every connected avatar gets one `Handoff` save naming a channel transfer;
/// a written token reaches the client as `ZoneTransfer`, a failed one kicks it (the client
/// enters again); nothing more is saved of either lease, and the empty room closes.
#[test]
fn a_drain_hands_every_avatar_to_another_channel() {
    let mut r = room(1000, 50, 0);
    let mut keep = Vec::new();
    for id in 0..2 {
        let (j, tx, o) = join(60 + id, 3, u64::from(id));
        r.join(j).map_err(|(e, _)| e).unwrap();
        keep.push((tx, o));
    }
    run(&mut r, 3);
    for (_, o) in &keep {
        o.0.lock().unwrap().clear();
    }
    r.start_drain();
    let es = run(&mut r, 3);
    let hands: Vec<_> = es
        .iter()
        .filter_map(|(e, _)| match e {
            ZoneEffect::Save(t) => Some(*t),
            _ => None,
        })
        .collect();
    assert_eq!(hands.len(), 2, "one save per avatar: {hands:?}");
    for t in &hands {
        assert_eq!(t.reason, SaveReason::Handoff);
        assert_eq!(t.epoch, 3);
        let tr = t.transfer.expect("a transfer ticket");
        assert_eq!(tr.to, TransferTo::Channel);
        assert_eq!(tr.entry, EntryPoint::Saved);
    }
    assert!(
        r.join(join(62, 1, 9).0).is_err(),
        "no one joins a draining room"
    );

    let mut token = [b'a'; 32];
    token[0] = b'7';
    let mut zone = [0u8; 32];
    zone[..6].copy_from_slice(b"ow:0:0");
    r.transfer(&TransferCtl::Ready {
        character_id: hands[0].character_id,
        epoch: 3,
        token,
        zone,
        zone_len: 6,
        kind: 0,
    });
    r.transfer(&TransferCtl::Failed {
        character_id: hands[1].character_id,
        epoch: 3,
    });
    // A late or repeated answer changes nothing.
    r.transfer(&TransferCtl::Failed {
        character_id: hands[0].character_id,
        epoch: 3,
    });
    assert_eq!(r.transfer_counts(), (1, 1));
    let rest = run(&mut r, 3);
    assert!(
        saves(&rest).is_empty(),
        "nothing is saved after the handoff"
    );
    assert_eq!(r.status(), ZoneStatus::Closed, "the drained room closes");

    let by_id = |id: [u8; 16]| usize::from(id[0] - 60);
    let sent = keep[by_id(hands[0].character_id)]
        .1
        .0
        .lock()
        .unwrap()
        .clone();
    let msg = sent
        .iter()
        .find(|b| peek_tag(b) == Ok(MsgTag::ZoneTransfer))
        .expect("a ZoneTransfer");
    let m = decode_control::<ZoneTransfer>(msg).unwrap();
    assert_eq!(m.token, token);
    assert_eq!(&m.zone[..usize::from(m.zone_len)], b"ow:0:0");
    let kicked = keep[by_id(hands[1].character_id)].1.tags();
    assert!(
        kicked.contains(&(MsgTag::Kick as u8)),
        "a failed transfer kicks: {kicked:?}"
    );
    assert!(!kicked.contains(&(MsgTag::ZoneTransfer as u8)));
}

#[test]
fn a_full_channel_steps_without_allocating() {
    let mut r = room(5, 3, 0);
    let mut keep = Vec::new();
    for id in 0..3 {
        let (j, tx, o) = join(40 + id, 1, u64::from(id));
        r.join(j).map_err(|(e, _)| e).unwrap();
        keep.push((tx, o));
    }
    let mut pooled = *record(0, 0);
    let saved = std::cell::Cell::new(0_u32);
    let mut step = |r: &mut ZoneRoom, n: u32| {
        for _ in 0..n {
            r.step(0, 1);
            r.publish();
            while let Some(e) = r.peek_effect().copied() {
                if let ZoneEffect::Save(mut t) = e {
                    r.write_save(&mut t, &mut pooled);
                    saved.set(saved.get() + 1);
                }
                r.effect_sent();
            }
        }
    };
    step(&mut r, 40);
    let t = r.tick();
    for (tx, o) in keep.iter_mut() {
        // The room streamed the zone to every session: welcome, deltas, owner state.
        let tags = o.tags();
        for tag in [MsgTag::ZoneWelcome, MsgTag::ZoneDelta, MsgTag::OwnerState] {
            assert!(tags.contains(&(tag as u8)), "{tag:?} missing in {tags:?}");
        }
        o.discard();
        for k in 1..=20 {
            let _ = tx.push(stick(1000, t + k));
        }
        // P31: enough spam to be rate limited and flagged inside the measured ticks.
        for seq in 0..40 {
            let _ = tx.push(evade(seq));
        }
    }
    let before = saved.get();
    let info = measure(|| step(&mut r, 40));
    assert_eq!(info.count_total, 0, "{info:?}");
    // Saves fell due in the measured ticks, so each of those steps kept a record copy.
    assert!(saved.get() - before >= 20, "{} saves", saved.get() - before);
    assert!(r.take_rejects()[Reject::RateEvade as usize] >= 90);
}

/// P20: a trade commit leaves the room as two saves back to back, each with its trade ticket
/// (same id, the partner, what it gave and got) and the record after the swap; every later
/// save of either character names the trade save it builds on (`requires_seq`).
#[test]
fn a_trade_commit_saves_both_sides_as_a_pair() {
    use rb_sim_world::rpg::items::ItemInstance;
    use rb_sim_world::zone::ZoneCommandKind;
    use rb_sim_world::zone::systems::trade::TradeOp;

    let mut r = room(40, 100, 0);
    let (mut ja, _ta, _) = join(1, 4, 1);
    let (mut jb, _tb, _) = join(2, 4, 2);
    let base = ja
        .character
        .sheet
        .inventory
        .bag
        .iter()
        .flatten()
        .next()
        .map(|i| i.base);
    let base = base.unwrap_or(rb_sim_content::ids::ItemBaseId(0));
    ja.character.sheet.inventory.bag = [None; 33];
    jb.character.sheet.inventory.bag = [None; 33];
    ja.character.sheet.inventory.bag[0] = Some(ItemInstance::new(
        900,
        base,
        rb_sim_content::common::Rarity::Magic,
        3,
    ));
    ja.character.goods.gold = 10;
    jb.character.goods.gold = 300;
    jb.character.x = ja.character.x + 1.0;
    jb.character.z = ja.character.z;
    r.join(ja).ok().unwrap();
    r.join(jb).ok().unwrap();
    let (a, b) = ([1; 16], [2; 16]);
    let (sa, sb) = (r.avatar_of(a).unwrap(), r.avatar_of(b).unwrap());
    let mut all = run(&mut r, 1);
    for (who, op) in [
        (a, TradeOp::Open { with: sb }),
        (b, TradeOp::Open { with: sa }),
    ] {
        assert!(r.act(who, ZoneCommandKind::Trade(op)));
        all.extend(run(&mut r, 1));
    }
    assert!(r.act(a, ZoneCommandKind::Trade(TradeOp::Offer { bag: 0 })));
    assert!(r.act(b, ZoneCommandKind::Trade(TradeOp::Gold { amount: 250 })));
    all.extend(run(&mut r, 1));
    for op in [TradeOp::Lock, TradeOp::Confirm] {
        assert!(r.act(a, ZoneCommandKind::Trade(op)));
        assert!(r.act(b, ZoneCommandKind::Trade(op)));
        all.extend(run(&mut r, 1));
    }
    // The tick of the second `Confirm` saves the giver; the trade commits in the next one.
    all.extend(run(&mut r, 1));
    let trade: Vec<_> = all
        .iter()
        .filter_map(|(e, rec)| match e {
            ZoneEffect::Save(t) if t.trade.is_some() => Some((*t, rec.unwrap())),
            _ => None,
        })
        .collect();
    assert_eq!(trade.len(), 2, "one save per side");
    let (ta, ra) = trade[0];
    let (tb, rb) = trade[1];
    let (tra, trb) = (ta.trade.unwrap(), tb.trade.unwrap());
    assert_eq!(tra.id, trb.id);
    assert_eq!((ta.character_id, tb.character_id), (a, b));
    assert_eq!((tra.partner, trb.partner), (b, a));
    assert_eq!((tra.gave.items(), tra.got.gold), (&[900u64][..], 250));
    assert_eq!((trb.got.items(), trb.gave.gold), (&[900u64][..], 250));
    // The records are after the swap.
    assert!(
        ra.sheet
            .inventory
            .bag
            .iter()
            .flatten()
            .all(|i| i.uid != 900)
    );
    assert!(
        rb.sheet
            .inventory
            .bag
            .iter()
            .flatten()
            .any(|i| i.uid == 900)
    );
    assert_eq!((ra.goods.gold, rb.goods.gold), (260, 50));
    // The two halves are next to each other in the effect queue.
    let pos: Vec<_> = all
        .iter()
        .enumerate()
        .filter(|(_, (e, _))| matches!(e, ZoneEffect::Save(t) if t.trade.is_some()))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(pos[1], pos[0] + 1);

    // Later saves of both wait for their trade save.
    let later = run(&mut r, 50);
    for (e, _) in &later {
        if let ZoneEffect::Save(t) = e {
            let want = if t.character_id == a { ta.seq } else { tb.seq };
            assert_eq!(t.requires_seq, want);
            assert!(t.seq > want);
        }
    }
    assert!(later.iter().any(|(e, _)| matches!(e, ZoneEffect::Save(_))));
}

/// A walkable point at least `min` units from `spawn()`.
fn far_spawn(min: f32) -> (f32, f32) {
    let t = terrain();
    let (sx, sz) = spawn();
    for r in 0..240 {
        for k in 0..16 {
            let a = k as f32 * std::f32::consts::TAU / 16.0;
            let (x, z) = (
                sx + a.cos() * (min + r as f32 * 0.5),
                sz + a.sin() * (min + r as f32 * 0.5),
            );
            if (-2..=2).all(|i| (-2..=2).all(|j| t.is_walkable(x + i as f32, z + j as f32))) {
                return (x, z);
            }
        }
    }
    panic!("no far ground");
}

fn chat(channel: ChatChannel, from: u8, text: &str) -> SocialCtl {
    SocialCtl::Chat(LocalChat {
        channel,
        from_character: [from; 16],
        from: InlineStr::new("Wren"),
        guild_tag: InlineStr::new("INK"),
        text: InlineStr::new(text),
    })
}

/// The chat lines in `out`, as (channel, from, text).
fn lines(out: &Out) -> Vec<(ChatChannel, [u8; 16], String)> {
    out.0
        .lock()
        .unwrap()
        .iter()
        .filter(|f| peek_tag(f) == Ok(MsgTag::Chat))
        .map(|f| {
            let c: Chat<'_> = decode_control(f).unwrap();
            (c.channel, c.from_character, c.text.to_owned())
        })
        .collect()
}

/// P14 local chat: a say reaches the sessions within 30 units of the speaker (itself
/// included), a yell the whole instance; an unknown speaker is dropped.
#[test]
fn say_reaches_30_units_and_yell_the_room() {
    let mut r = room(1000, 100, 0);
    let (a, _ta, oa) = join(1, 1, 1);
    let (b, _tb, ob) = join(2, 1, 2);
    let (mut c, _tc, oc) = join(3, 1, 3);
    let (fx, fz) = far_spawn(SAY_RANGE + 5.0);
    c.character.x = fx;
    c.character.z = fz;
    for j in [a, b, c] {
        r.join(j).map_err(|(e, _)| e).unwrap();
    }
    run(&mut r, 2);
    r.social(&chat(ChatChannel::Say, 1, "near"));
    r.social(&chat(ChatChannel::Yell, 1, "all"));
    r.social(&chat(ChatChannel::Say, 9, "nobody"));
    r.social(&chat(ChatChannel::Zone, 1, "not local"));
    let rep = {
        r.step(0, 1_000);
        r.publish()
    };
    // The publish also sends the zone frames (P10): count the chat lines only.
    let sent = lines(&oa).len() + lines(&ob).len() + lines(&oc).len();
    assert_eq!(sent, 5, "say to 2, yell to 3");
    assert!(rep.frames >= 5);
    let say = (ChatChannel::Say, [1; 16], "near".to_owned());
    let yell = (ChatChannel::Yell, [1; 16], "all".to_owned());
    assert_eq!(lines(&oa), vec![say.clone(), yell.clone()]);
    assert_eq!(lines(&ob), vec![say, yell.clone()]);
    assert_eq!(lines(&oc), vec![yell], "out of say range");
    assert_eq!(r.chat_dropped(), 2, "the unknown speaker and the zone line");
}

/// P14 kick (`mmo:kick:<character>`): the session gets `Kick{reason}`, the avatar is saved
/// with a `Leave` save at the next step and leaves; a newer lease is not kicked, and the
/// kicked lease cannot take its avatar back.
#[test]
fn a_kick_saves_and_removes_the_lease() {
    let mut r = room(1000, 400, 0);
    let (a, _ta, oa) = join(1, 3, 1);
    let (b, _tb, ob) = join(2, 5, 2);
    r.join(a).map_err(|(e, _)| e).unwrap();
    r.join(b).map_err(|(e, _)| e).unwrap();
    run(&mut r, 3);
    // An older kick of character 2 (sent before its lease 5) leaves it alone.
    r.social(&SocialCtl::Kick {
        character_id: [2; 16],
        max_epoch: 4,
        reason: KickReason::Replaced,
    });
    r.social(&SocialCtl::Kick {
        character_id: [1; 16],
        max_epoch: 3,
        reason: KickReason::Banned,
    });
    let kick: Vec<Kick> =
        oa.0.lock()
            .unwrap()
            .iter()
            .filter(|f| peek_tag(f) == Ok(MsgTag::Kick))
            .map(|f| decode_control(f).unwrap())
            .collect();
    assert_eq!(
        kick,
        vec![Kick {
            reason: KickReason::Banned
        }]
    );
    // The same lease cannot come back on the kicked avatar.
    let (again, _t, _o) = join(1, 3, 7);
    assert_eq!(
        r.join(again).map_err(|(e, _)| e).unwrap_err(),
        ZoneJoinError::Duplicate
    );
    let es = run(&mut r, 1);
    let s = saves(&es);
    assert_eq!(s.len(), 1, "{s:?}");
    assert_eq!(s[0].0, SaveReason::Leave);
    assert_eq!(s[0].2.character_id, [1; 16]);
    assert!(es.iter().any(|(e, _)| matches!(e, ZoneEffect::Left { character_id, epoch: 3 } if *character_id == [1; 16])));
    assert_eq!(r.avatar_of([1; 16]), None);
    assert!(r.avatar_of([2; 16]).is_some());
    assert!(
        ob.0.lock()
            .unwrap()
            .iter()
            .all(|f| peek_tag(f) != Ok(MsgTag::Kick))
    );
    // A fresh lease joins the freed slot.
    let (next, _t, _o) = join(1, 4, 8);
    r.join(next).map_err(|(e, _)| e).unwrap();
}

/// Chat fan-out and kicks stay inside the room's preallocated memory.
#[test]
fn local_chat_steps_without_allocating() {
    let mut r = room(1000, 3, 0);
    let mut keep = Vec::new();
    for id in 0..3 {
        let (j, tx, o) = join(60 + id, 1, u64::from(id));
        r.join(j).map_err(|(e, _)| e).unwrap();
        keep.push((tx, o));
    }
    let say = chat(ChatChannel::Say, 60, "hello there");
    let yell = chat(ChatChannel::Yell, 61, "HELLO");
    let step = |r: &mut ZoneRoom, n: u32| {
        for _ in 0..n {
            r.social(&say);
            r.social(&yell);
            r.step(0, 1);
            r.publish();
            while r.peek_effect().is_some() {
                r.effect_sent();
            }
        }
    };
    step(&mut r, 10);
    // The test outboxes keep every frame: let the arena have its storage back.
    for (_, o) in &keep {
        o.0.lock().unwrap().clear();
    }
    let info = measure(|| {
        step(&mut r, 1);
    });
    assert_eq!(info.count_total, 0, "{info:?}");
    assert!(lines(&keep[0].1).len() >= 2);
    for (_, o) in &keep {
        o.0.lock().unwrap().clear();
    }
    // Clearing frees on this thread; the room frees nothing itself.
    let info = measure(|| step(&mut r, 1));
    assert_eq!(info.count_total, 0, "{info:?}");
}

/// An arena room (§15.8, P28): only its roster joins, nothing is ever saved, a rated result
/// leaves it once and the room closes after it.
#[test]
fn an_arena_room_saves_nothing_and_reports_its_result() {
    static ARENA: ModeSpec = ModeSpec {
        id: 8,
        name: "arena1",
        net: NetMode::StateSync,
        tick_hz: 20,
        slots: 2,
        byte_budget: 800,
        view_radius_cells: 8,
    };
    let mut cfg = ZoneRoomConfig::new(
        MatchId([8; 16]),
        &ARENA,
        ZoneConfig::arena(7, 2),
        ZoneTerrain::generate_dungeon(
            0x4152_454E,
            rb_sim_world::zone::terrain::DungeonTheme::from_u8(0),
        ),
    );
    cfg.save_every_ticks = 20;
    let mut roster = ArenaRoster {
        len: 2,
        ..ArenaRoster::default()
    };
    roster.users[0] = [101; 16];
    roster.users[1] = [102; 16];
    cfg.arena = Some(roster);
    let mut r = ZoneRoom::new(cfg, db(), Arc::new(TickTimeline::new(0, 20))).unwrap();

    // Account 103 is not in this match.
    let (stranger, _tx, _out) = join(3, 1, 3);
    assert!(matches!(
        r.join(stranger),
        Err((ZoneJoinError::NotInMatch, _))
    ));
    let (a, _atx, _aout) = join(1, 1, 1);
    let (b, _btx, _bout) = join(2, 1, 2);
    r.join(a).map_err(|e| e.0).unwrap();
    r.join(b).map_err(|e| e.0).unwrap();
    // 5 s of countdown and 300 s of fight with nobody hitting: a draw on time.
    let mut effects = Vec::new();
    for _ in 0..(5 + 300 + 10) * 20 {
        effects.extend(run(&mut r, 1));
        if r.status() == ZoneStatus::Closed {
            break;
        }
    }
    assert_eq!(r.status(), ZoneStatus::Closed);
    assert!(saves(&effects).is_empty(), "an arena saves nothing");
    let results: Vec<_> = effects
        .iter()
        .filter_map(|(e, _)| match e {
            ZoneEffect::ArenaResult(o) => Some(*o),
            _ => None,
        })
        .collect();
    assert_eq!(results.len(), 1);
    let o = results[0];
    assert_eq!((o.winner, o.team_size, o.len), (None, 1, 2));
    assert_eq!(o.players[0], ([1; 16], 0));
    assert_eq!(o.players[1], ([2; 16], 1));
    let left = effects
        .iter()
        .filter(|(e, _)| matches!(e, ZoneEffect::Left { .. }))
        .count();
    assert_eq!(left, 2, "both are offline again");
}

#[test]
fn drain_final_saves_everyone_when_abort_found_the_effect_list_full() {
    // A save of every avatar each tick, and nobody forwards them.
    let mut r = room(1, 100, 0);
    let mut keep = Vec::new();
    for id in 1..=3 {
        let (mut j, tx, o) = join(id, 4, u64::from(id));
        j.character.cup_points = u32::from(id);
        j.character.market_len = 1;
        o.discard();
        r.join(j).map_err(|(e, _)| e).unwrap();
        keep.push(tx);
    }
    for _ in 0..200 {
        r.step(0, 1_000);
        r.publish();
    }
    r.abort();
    assert_eq!(r.status(), ZoneStatus::Running, "no room to close yet");

    let mut buf = *record(0, 0);
    let mut all = Vec::new();
    assert!(r.drain_final(&mut buf, |e, rec| all.push((e, rec.copied()))));
    assert_eq!(r.status(), ZoneStatus::Closed);
    assert!(r.peek_effect().is_none());
    let saves = saves(&all);
    for id in 1..=3_u8 {
        let of: Vec<_> = saves
            .iter()
            .filter(|(_, _, rec)| rec.character_id == [id; 16])
            .collect();
        let drains = of.iter().filter(|s| s.0 == SaveReason::Drain).count();
        assert_eq!(drains, 1, "character {id}");
        assert_eq!(of.last().unwrap().0, SaveReason::Drain);
        // The once-only rows went out, and once.
        let cup: u32 = of.iter().map(|s| s.2.cup_points).sum();
        let market: u32 = of.iter().map(|s| u32::from(s.2.market_len)).sum();
        assert_eq!((cup, market), (u32::from(id), 1), "character {id}");
    }
    let count = |f: fn(&ZoneEffect) -> bool| all.iter().filter(|(e, _)| f(e)).count();
    assert_eq!(count(|e| matches!(e, ZoneEffect::Left { .. })), 3);
    assert_eq!(count(|e| matches!(e, ZoneEffect::ZoneStateSave { .. })), 1);
    assert!(matches!(all.last(), Some((ZoneEffect::Closed, _))));

    let mut again = 0;
    assert!(r.drain_final(&mut buf, |_, _| again += 1));
    assert_eq!(again, 0, "a finished room owes nothing");
}

#[test]
fn drain_final_keeps_room_for_closing_after_the_drain_saves() {
    let mut r = room(1, 1_000, 0);
    let mut keep = Vec::new();
    for id in 1..=2 {
        let (j, tx, o) = join(id, 4, u64::from(id));
        o.discard();
        r.join(j).map_err(|(e, _)| e).unwrap();
        keep.push(tx);
    }
    // Two `Entered`, two saves a step, and six `Seen` (each avatar every `SEEN_EVERY` ticks
    // while the list is under half full): 508 of the 512, so the two `Drain` saves and their
    // `Left` take the rest.
    for _ in 0..250 {
        r.step(0, 1_000);
        r.publish();
    }
    let mut buf = *record(0, 0);
    let mut all = Vec::new();
    assert!(r.drain_final(&mut buf, |e, _| all.push(e)));
    // The list was exactly that full: the drain saves took its last four places.
    let seen = all
        .iter()
        .filter(|e| matches!(e, ZoneEffect::Seen { .. }))
        .count();
    assert_eq!(seen, 6);
    let drain = |e: &ZoneEffect| matches!(e, ZoneEffect::Save(t) if t.reason == SaveReason::Drain);
    assert_eq!(all.iter().position(drain), Some(508));
    let states = all
        .iter()
        .filter(|e| matches!(e, ZoneEffect::ZoneStateSave { .. }))
        .count();
    assert_eq!(states, 1, "the zone state is saved");
    assert!(matches!(all.last(), Some(ZoneEffect::Closed)));
    assert_eq!(
        all.len(),
        514,
        "508, two drain saves, two `Left`, state, closed"
    );
}

#[test]
fn keeping_record_copies_does_not_allocate() {
    // A save of every avatar each tick, and nobody forwards them: every step copies every
    // record, the first copy of each slot included.
    let mut r = room(1, 100, 0);
    let mut keep = Vec::new();
    for id in 1..=3 {
        let (j, tx, o) = join(id, 4, u64::from(id));
        o.discard();
        r.join(j).map_err(|(e, _)| e).unwrap();
        keep.push(tx);
    }
    let info = measure(|| {
        for _ in 0..40 {
            r.step(0, 1_000);
        }
    });
    assert_eq!(info.count_total, 0, "{info:?}");
    // The copies were made: they are all that a panicked room could write.
    let mut buf = *record(0, 0);
    assert_eq!(r.drain_committed(&mut buf, |_, _| {}), (120, 0));
}
