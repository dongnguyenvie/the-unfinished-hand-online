//! `ZoneEvents` (S→C, `docs/specs/mmo.md` §9.1): the sim events of one tick a client may see.
//! `tag · tick u32 · count u8 · count × 22 bytes`. Each record is `kind u8 · flags u8 ·
//! actor u16 · other u16 · x u16 · z u16 · a f32 · b f32 · value u32`, with `actor` and `other`
//! as wire ids (`NO_WIRE` for none) where the kind names an entity, and `x, z` zone-local at
//! 1/16 unit.

use rb_sim_world::zone::systems::tether::end_kind;
use rb_sim_world::zone::{NONE, ZoneEvent, ZoneEventKind, event_flags, pack_sign};

use crate::error::{DecodeError, EncodeError};
use crate::msg::MsgTag;
use crate::zone::entity::{MAX_AVATARS_U16, ZoneFrame, avatar_wire, monster_wire};
use crate::zone::{MAX_EVENTS_PER_TICK, ZONE_EVENTS_MAX};

pub const EVENT_BYTES: usize = 22;
const HEADER: usize = 6;
/// `WireEvent.actor` / `other` naming no entity.
pub const NO_WIRE: u16 = 0xFFFF;
const EVENT_POS_SCALE: f32 = 16.0;
/// How far a [`Scope::Near`] event is sent: what a client sees of the zone.
pub const NEAR_RANGE: f32 = 64.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WireEvent {
    pub kind: u8,
    pub flags: u8,
    pub actor: u16,
    pub other: u16,
    pub x: u16,
    pub z: u16,
    pub a: f32,
    pub b: f32,
    pub value: u32,
}

impl WireEvent {
    /// Zone-local position in world units relative to the zone origin.
    pub fn local_pos(&self) -> (f32, f32) {
        (
            f32::from(self.x) / EVENT_POS_SCALE,
            f32::from(self.z) / EVENT_POS_SCALE,
        )
    }
}

/// Who may receive an event.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scope {
    /// Clients that hold either wire id (or are one of them); `NO_WIRE` matches nobody.
    Interest(u16, u16),
    /// Only the avatar slot.
    Owner(u16),
    /// Clients whose avatar is within [`NEAR_RANGE`] of the point (world units from the zone origin).
    Near(f32, f32),
    /// Only these two avatar slots (a trade step); `u16::MAX` is nobody.
    Pair(u16, u16),
    Global,
    Skip,
}

#[inline]
fn avatar(raw: u16) -> u16 {
    if raw < MAX_AVATARS_U16 {
        avatar_wire(raw)
    } else {
        NO_WIRE
    }
}

#[inline]
fn monster(raw: u16) -> u16 {
    if raw == NONE {
        NO_WIRE
    } else {
        monster_wire(raw)
    }
}

#[inline]
fn pet(frame: &ZoneFrame, pool: u16) -> u16 {
    frame.pet_pool_wire(pool).unwrap_or(NO_WIRE)
}

#[inline]
fn quant(v: f32, origin: f32) -> u16 {
    (((v - origin) * EVENT_POS_SCALE).round() as i32).clamp(0, i32::from(u16::MAX)) as u16
}

/// The wire form of `e` and who may see it.
pub fn event_scope(e: &ZoneEvent, frame: &ZoneFrame) -> (WireEvent, Scope) {
    use ZoneEventKind as K;
    let o = frame.quant.origin;
    let mut w = WireEvent {
        kind: e.kind as u8,
        flags: e.flags,
        actor: NO_WIRE,
        other: NO_WIRE,
        x: quant(e.x, o[0]),
        z: quant(e.z, o[1]),
        a: e.a,
        b: e.b,
        value: e.value,
    };
    let scope = match e.kind {
        K::Telegraph => {
            w.actor = monster(e.actor);
            // `other` is the avatar slot aimed at; `flags` a lane's half-width or a sector's
            // half-angle (`telegraph_shape`).
            w.other = e.other;
            Scope::Interest(w.actor, NO_WIRE)
        }
        K::Damage | K::Miss => {
            w.actor = if e.flags & event_flags::FROM_MONSTER != 0 {
                monster(e.actor)
            } else {
                avatar(e.actor)
            };
            w.other = if e.flags & event_flags::TO_MONSTER != 0 {
                monster(e.other)
            } else {
                avatar(e.other)
            };
            Scope::Interest(w.actor, w.other)
        }
        K::MonsterDied | K::Alert => {
            w.actor = monster(e.actor);
            w.other = avatar(e.other);
            Scope::Interest(w.actor, w.other)
        }
        K::MonsterSpawned => {
            w.actor = monster(e.actor);
            // `other` is the rank.
            w.other = e.other;
            Scope::Interest(w.actor, NO_WIRE)
        }
        K::Special | K::Enraged => {
            w.actor = monster(e.actor);
            Scope::Interest(w.actor, w.other)
        }
        K::AvatarDied => {
            w.actor = avatar(e.actor);
            w.other = if e.flags & event_flags::FROM_AVATAR != 0 {
                avatar(e.other)
            } else {
                monster(e.other)
            };
            Scope::Interest(w.actor, w.other)
        }
        K::PkKill => {
            w.actor = avatar(e.actor);
            w.other = avatar(e.other);
            Scope::Interest(w.actor, w.other)
        }
        K::PkMode | K::PvpRefused => {
            w.actor = avatar(e.actor);
            Scope::Owner(e.actor)
        }
        K::Duel | K::Vendetta => {
            w.actor = avatar(e.actor);
            w.other = avatar(e.other);
            Scope::Pair(e.actor, e.other)
        }
        // `other` is the skill: whoever holds the caster sees its missile come back.
        K::TurnedBack => {
            w.actor = avatar(e.actor);
            w.other = e.other;
            Scope::Interest(w.actor, NO_WIRE)
        }
        K::Strike | K::SkillCast | K::Chain => {
            w.actor = avatar(e.actor);
            w.other = monster(e.other);
            Scope::Interest(w.actor, w.other)
        }
        K::LevelUp
        | K::AvatarRespawned
        | K::Fallen
        | K::Evade
        | K::Tonic
        | K::Blast
        | K::Pickup
        | K::Meditation
        | K::Typing
        | K::TransferOut => {
            w.actor = avatar(e.actor);
            Scope::Interest(w.actor, w.other)
        }
        K::LootDropped => {
            w.actor = avatar(e.actor);
            w.other = frame.drop_wire(e.value).unwrap_or(NO_WIRE);
            if (e.actor as usize) < MAX_AVATARS_U16 as usize {
                Scope::Owner(e.actor)
            } else {
                Scope::Interest(w.actor, w.other)
            }
        }
        K::Kill => {
            w.actor = avatar(e.actor);
            w.other = monster(e.other);
            Scope::Owner(e.actor)
        }
        K::Xp
        | K::Attuned
        | K::BagFull
        | K::OpResult
        | K::Found
        | K::Boon
        | K::Recovered
        | K::MasteryUp
        | K::TransferRefused
        | K::Recall
        | K::DoorWait => {
            w.actor = avatar(e.actor);
            Scope::Owner(e.actor)
        }
        K::Trade | K::Hunt => {
            w.actor = avatar(e.actor);
            w.other = avatar(e.other);
            Scope::Pair(e.actor, e.other)
        }
        K::Nightfall | K::Daybreak => Scope::Global,
        // `other` is a quest or event id, not an entity.
        K::Quest => {
            w.other = e.other;
            if (e.actor as usize) < MAX_AVATARS_U16 as usize {
                w.actor = avatar(e.actor);
                Scope::Owner(e.actor)
            } else {
                Scope::Global
            }
        }
        K::HazardDropped => Scope::Skip,
        // Tamer companions: `other` (`actor` for a mend) is the pet pool slot.
        K::PetSummoned | K::PetFell => {
            w.actor = avatar(e.actor);
            w.other = pet(frame, e.other);
            Scope::Interest(w.actor, w.other)
        }
        K::PetHurt => {
            w.actor = if e.flags & event_flags::FROM_MONSTER != 0 {
                monster(e.actor)
            } else {
                avatar(e.actor)
            };
            w.other = pet(frame, e.other);
            Scope::Interest(w.actor, w.other)
        }
        K::PetMend => {
            w.actor = pet(frame, e.actor);
            Scope::Interest(w.actor, NO_WIRE)
        }
        // `other` is the skill. A client may come near long after its owner left its sight.
        K::Placed => {
            w.actor = avatar(e.actor);
            w.other = e.other;
            Scope::Near(e.x - o[0], e.z - o[1])
        }
        K::PetOrder => {
            w.actor = avatar(e.actor);
            Scope::Owner(e.actor)
        }
        // `value`'s kind says what `other` is; a turn's quarry in it is a monster too.
        K::PackSign => {
            w.actor = avatar(e.actor);
            let kind = e.value & 0xff;
            w.other = match kind {
                pack_sign::INSTEAD => pet(frame, e.other),
                pack_sign::STANCE => NO_WIRE,
                _ => monster(e.other),
            };
            if kind == pack_sign::TURN {
                w.value = kind | u32::from(monster((e.value >> 8) as u16)) << 8;
            }
            Scope::Interest(w.actor, w.other)
        }
        // `other` is what `value` says the far end is (`tether`). Everybody near the holder sees it.
        K::Tether => {
            w.actor = avatar(e.actor);
            w.other = match (e.value >> 21 & 3) as u8 {
                end_kind::MONSTER => monster(e.other),
                end_kind::AVATAR => avatar(e.other),
                _ => pet(frame, e.other),
            };
            Scope::Near(e.x - o[0], e.z - o[1])
        }
    };
    (w, scope)
}

pub struct ZoneEventsWriter<'a> {
    out: &'a mut [u8],
    at: usize,
    count: u8,
}

impl<'a> ZoneEventsWriter<'a> {
    pub fn new(out: &'a mut [u8], tick: u32) -> Self {
        let n = out.len().min(ZONE_EVENTS_MAX);
        let out = &mut out[..n];
        if out.len() >= HEADER {
            out[0] = MsgTag::ZoneEvents as u8;
            out[1..5].copy_from_slice(&tick.to_le_bytes());
        }
        Self {
            out,
            at: HEADER,
            count: 0,
        }
    }

    pub fn push(&mut self, e: &WireEvent) -> bool {
        if self.count as usize >= MAX_EVENTS_PER_TICK || self.at + EVENT_BYTES > self.out.len() {
            return false;
        }
        let o = &mut self.out[self.at..self.at + EVENT_BYTES];
        o[0] = e.kind;
        o[1] = e.flags;
        o[2..4].copy_from_slice(&e.actor.to_le_bytes());
        o[4..6].copy_from_slice(&e.other.to_le_bytes());
        o[6..8].copy_from_slice(&e.x.to_le_bytes());
        o[8..10].copy_from_slice(&e.z.to_le_bytes());
        o[10..14].copy_from_slice(&e.a.to_le_bytes());
        o[14..18].copy_from_slice(&e.b.to_le_bytes());
        o[18..22].copy_from_slice(&e.value.to_le_bytes());
        self.at += EVENT_BYTES;
        self.count += 1;
        true
    }

    pub fn count(&self) -> u8 {
        self.count
    }

    pub fn finish(self) -> Result<usize, EncodeError> {
        if self.out.len() < HEADER || self.count == 0 {
            return Err(EncodeError::Overflow);
        }
        self.out[5] = self.count;
        Ok(self.at)
    }
}

pub struct ZoneEventsReader<'a> {
    msg: &'a [u8],
    at: usize,
    left: u8,
    pub tick: u32,
}

impl<'a> ZoneEventsReader<'a> {
    pub fn new(msg: &'a [u8]) -> Result<Self, DecodeError> {
        if msg.len() < HEADER {
            return Err(DecodeError::Truncated);
        }
        if msg[0] != MsgTag::ZoneEvents as u8 {
            return Err(DecodeError::BadTag);
        }
        let count = msg[5];
        if count as usize > MAX_EVENTS_PER_TICK
            || msg.len() != HEADER + count as usize * EVENT_BYTES
        {
            return Err(DecodeError::BadLength);
        }
        Ok(Self {
            msg,
            at: HEADER,
            left: count,
            tick: u32::from_le_bytes([msg[1], msg[2], msg[3], msg[4]]),
        })
    }

    pub fn len(&self) -> usize {
        self.left as usize
    }

    pub fn is_empty(&self) -> bool {
        self.left == 0
    }
}

impl Iterator for ZoneEventsReader<'_> {
    type Item = WireEvent;

    fn next(&mut self) -> Option<WireEvent> {
        if self.left == 0 {
            return None;
        }
        self.left -= 1;
        let m = &self.msg[self.at..self.at + EVENT_BYTES];
        self.at += EVENT_BYTES;
        let half = |i: usize| u16::from_le_bytes([m[i], m[i + 1]]);
        let word = |i: usize| [m[i], m[i + 1], m[i + 2], m[i + 3]];
        Some(WireEvent {
            kind: m[0],
            flags: m[1],
            actor: half(2),
            other: half(4),
            x: half(6),
            z: half(8),
            a: f32::from_le_bytes(word(10)),
            b: f32::from_le_bytes(word(14)),
            value: u32::from_le_bytes(word(18)),
        })
    }
}
