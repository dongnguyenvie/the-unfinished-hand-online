//! T1 (server.md §10): bit IO edge cases, message round trips, property tests of the decoders,
//! and the no-alloc rule of §7 for the shared encode/decode paths (the zone codec: zone_codec.rs).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::type_complexity)]

use allocation_counter::measure;
use proptest::prelude::*;
use rb_sim_netcode::{
    BitReader, BitWriter, DecodeError, EncodeError, Hello, INPUT_HEADER, InputFrame, Kick,
    KickReason, MatchEvent, MsgTag, NetMode, Ping, Pong, Reject, RejectCode, ResyncReason,
    ResyncRequest, RosterEntry, StateChunk, Welcome, decode_control, decode_input, encode_control,
    encode_input, peek_tag,
};

// ---- Bit IO -------------------------------------------------------------------------------------

#[test]
fn bits_round_trip_every_width_at_every_alignment() {
    for lead in 0..8u32 {
        for bits in 1..=32u32 {
            let mut buf = [0u8; 16];
            let max = if bits == 32 {
                u32::MAX
            } else {
                (1 << bits) - 1
            };
            let values = [0, 1, max, max / 3, max ^ 0x5555_5555 & max];
            for v in values {
                let mut w = BitWriter::new(&mut buf);
                if lead > 0 {
                    w.put(1, lead);
                }
                w.put(v, bits);
                w.put(1, 1);
                let n = w.finish().unwrap();
                assert_eq!(n, (lead + bits + 1).div_ceil(8) as usize);
                let mut r = BitReader::new(&buf[..n]);
                if lead > 0 {
                    assert_eq!(r.get(lead), 1);
                }
                assert_eq!(r.get(bits), v, "lead {lead} bits {bits}");
                assert!(r.get_bool());
                r.finish().unwrap();
            }
        }
    }
}

#[test]
fn bits_zigzag_covers_the_signed_range() {
    for bits in [2u32, 8, 12, 16, 32] {
        let half = if bits == 32 {
            i32::MAX
        } else {
            (1i32 << (bits - 1)) - 1
        };
        for v in [0, -1, 1, half, -half - 1, half / 2, -half / 2] {
            let mut buf = [0u8; 8];
            let mut w = BitWriter::new(&mut buf);
            w.put_zigzag(v, bits);
            let n = w.finish().unwrap();
            let mut r = BitReader::new(&buf[..n]);
            assert_eq!(r.get_zigzag(bits), v, "{v} in {bits} bits");
        }
    }
}

#[test]
fn bits_overflow_and_overrun_are_sticky_errors() {
    let mut buf = [0u8; 2];
    let mut w = BitWriter::new(&mut buf);
    w.put(0xFFFF, 16);
    w.put(1, 1);
    assert_eq!(w.finish(), Err(EncodeError::Overflow));

    let data = [0xAB];
    let mut r = BitReader::new(&data);
    assert_eq!(r.get(8), 0xAB);
    assert_eq!(r.get(1), 0);
    assert_eq!(r.get(8), 0);
    assert_eq!(r.finish(), Err(DecodeError::Truncated));
}

#[test]
fn bits_align_pads_and_skips_to_the_byte() {
    let mut buf = [0u8; 4];
    let mut w = BitWriter::new(&mut buf);
    w.put(0b101, 3);
    w.align();
    w.put(0x7F, 8);
    assert_eq!(w.bit_len(), 16);
    let n = w.finish().unwrap();
    assert_eq!(&buf[..n], &[0b101, 0x7F]);
    let mut r = BitReader::new(&buf[..n]);
    assert_eq!(r.get(3), 0b101);
    r.align();
    assert_eq!(r.byte_pos(), 1);
    assert_eq!(r.get(8), 0x7F);
}

// ---- Input --------------------------------------------------------------------------------------

#[test]
fn input_round_trip_sanitizes_and_validates() {
    let frames = [
        InputFrame {
            buttons: 0xFFFF,
            move_x: i16::MIN,
            move_y: 7,
            aim: 9,
        },
        InputFrame {
            buttons: 1,
            move_x: 32767,
            move_y: -32767,
            aim: u16::MAX,
        },
    ];
    let mut buf = [0u8; 80];
    let n = encode_input(&mut buf, 100, 90, &frames).unwrap();
    assert_eq!(n, INPUT_HEADER + 16);
    let p = decode_input(&buf[..n], 55).unwrap();
    assert_eq!(
        (p.newest_tick, p.ack_tick, p.count, p.recv_us),
        (100, 90, 2, 55)
    );
    assert_eq!(
        p.frames[0],
        InputFrame {
            buttons: 1,
            move_x: -32767,
            move_y: 7,
            aim: 9
        }
    );
    assert_eq!(p.frames[1], frames[1]);

    assert_eq!(
        decode_input(&buf[..n - 1], 0).unwrap_err(),
        DecodeError::BadLength
    );
    assert_eq!(
        decode_input(&buf[..5], 0).unwrap_err(),
        DecodeError::Truncated
    );
    let mut bad = buf;
    bad[0] = MsgTag::Relay as u8;
    assert_eq!(decode_input(&bad[..n], 0).unwrap_err(), DecodeError::BadTag);
    // count 2 at tick 0 would name tick -1.
    let n0 = encode_input(&mut buf, 0, 0, &frames).unwrap();
    assert_eq!(
        decode_input(&buf[..n0], 0).unwrap_err(),
        DecodeError::BadValue
    );
    let mut zero = [0u8; INPUT_HEADER];
    zero[0] = MsgTag::Input as u8;
    assert_eq!(decode_input(&zero, 0).unwrap_err(), DecodeError::BadLength);
    assert!(encode_input(&mut buf, 9, 0, &[]).is_err());
    assert!(encode_input(&mut buf, 9, 0, &[InputFrame::default(); 9]).is_err());
}

proptest! {
    #[test]
    fn decode_input_never_panics(bytes in prop::collection::vec(any::<u8>(), 0..100)) {
        let _ = decode_input(&bytes, 0);
    }

    #[test]
    fn decode_control_never_panics(bytes in prop::collection::vec(any::<u8>(), 0..64)) {
        let _ = decode_control::<Hello<'_>>(&bytes);
        let _ = decode_control::<Welcome>(&bytes);
        let _ = decode_control::<StateChunk<'_>>(&bytes);
        let _ = decode_control::<MatchEvent>(&bytes);
    }
}

// ---- Control messages and state transfer --------------------------------------------------------

fn round_trip<T>(msg: &T)
where
    T: rb_sim_netcode::Control
        + serde::Serialize
        + for<'a> serde::Deserialize<'a>
        + PartialEq
        + std::fmt::Debug,
{
    let mut buf = [0u8; 1024];
    let n = encode_control(msg, &mut buf).unwrap();
    assert!(n <= T::TAG.max_size(), "{:?} {n} bytes", T::TAG);
    assert_eq!(peek_tag(&buf[..n]).unwrap(), T::TAG);
    assert_eq!(&decode_control::<T>(&buf[..n]).unwrap(), msg);
}

pub fn full_welcome() -> Welcome {
    let mut roster = [RosterEntry::default(); 8];
    for (i, r) in roster.iter_mut().enumerate() {
        *r = RosterEntry {
            slot: i as u8,
            user_id: [0xEE; 16],
            connected: i % 2 == 0,
        };
    }
    Welcome {
        proto: u16::MAX,
        session: u64::MAX,
        slot: 7,
        mode: NetMode::StateSync,
        tick_hz: 60,
        server_tick: u32::MAX,
        state_tick: u32::MAX,
        state_len: u32::MAX,
        seed: u64::MAX,
        world_cfg: 3,
        input_redundancy: 2,
        max_predict: 16,
        hash_every: 30,
        roster_len: 8,
        roster,
    }
}

#[test]
fn control_messages_round_trip_within_their_max_size() {
    round_trip(&full_welcome());
    for code in RejectCode::ALL {
        round_trip(&Reject {
            code,
            retry_after_ms: u32::MAX,
        });
    }
    round_trip(&Ping {
        client_us: u32::MAX,
    });
    round_trip(&Pong {
        client_us: u32::MAX,
        server_tick_q8: u32::MAX,
    });
    round_trip(&rb_sim_netcode::Leave {});
    for reason in [
        KickReason::SlowConsumer,
        KickReason::Replaced,
        KickReason::Idle,
        KickReason::Protocol,
        KickReason::RateLimited,
        KickReason::MatchEnded,
        KickReason::RoomFailed,
        KickReason::ServerShutdown,
    ] {
        round_trip(&Kick { reason });
    }
    for reason in [
        ResyncReason::Desync,
        ResyncReason::Gap,
        ResyncReason::Decode,
    ] {
        round_trip(&ResyncRequest {
            reason,
            tick: u32::MAX,
            client_hash: u64::MAX,
        });
    }
    round_trip(&MatchEvent::PlayerConnected { slot: 7 });
    round_trip(&MatchEvent::PlayerDisconnected { slot: 7 });
    round_trip(&MatchEvent::Ended {
        tick: u32::MAX,
        winner: Some(7),
        scores: [u32::MAX; 8],
    });

    let ticket = [7u8; 300];
    let hello = Hello {
        proto: 1,
        fingerprint: u64::MAX,
        ticket: &ticket,
        resume_tick: Some(u32::MAX),
        build: u32::MAX,
    };
    let mut buf = [0u8; 1024];
    let n = encode_control(&hello, &mut buf).unwrap();
    assert_eq!(decode_control::<Hello<'_>>(&buf[..n]).unwrap(), hello);
}

#[test]
fn decode_control_checks_tag_and_size() {
    let mut buf = [0u8; 64];
    let n = encode_control(&Ping { client_us: 1 }, &mut buf).unwrap();
    assert_eq!(
        decode_control::<Pong>(&buf[..n]).err(),
        Some(DecodeError::BadTag)
    );
    assert_eq!(
        decode_control::<Ping>(&[]).err(),
        Some(DecodeError::Truncated)
    );
    assert_eq!(
        decode_control::<Ping>(&buf[..1]).err(),
        Some(DecodeError::Postcard)
    );
    let big = [MsgTag::Ping as u8; 17];
    assert_eq!(
        decode_control::<Ping>(&big).err(),
        Some(DecodeError::BadLength)
    );
    assert_eq!(peek_tag(&[0x77]).err(), Some(DecodeError::BadTag));
    let mut small = [0u8; 2];
    assert!(encode_control(&full_welcome(), &mut small).is_err());
}

// ---- §7: encode/decode never allocate -----------------------------------------------------------

#[test]
fn encode_and_decode_do_not_allocate() {
    assert!(measure(|| drop(std::hint::black_box(vec![1u8]))).count_total > 0);
    let mut input = [0u8; 80];
    let mut ctrl = [0u8; 1024];
    let f = InputFrame {
        buttons: 1,
        move_x: 2,
        move_y: 3,
        aim: 4,
    };
    let info = measure(|| {
        for _ in 0..100 {
            let n = encode_input(&mut input, 11, 10, &[f, f]).unwrap();
            let _ = decode_input(&input[..n], 0).unwrap();

            let n = encode_control(&full_welcome(), &mut ctrl).unwrap();
            let _ = decode_control::<Welcome>(&ctrl[..n]).unwrap();
            let n = encode_control(
                &Pong {
                    client_us: 1,
                    server_tick_q8: 2,
                },
                &mut ctrl,
            )
            .unwrap();
            let _ = decode_control::<Pong>(&ctrl[..n]).unwrap();
        }
    });
    assert_eq!(info.count_total, 0, "{info:?}");
}
