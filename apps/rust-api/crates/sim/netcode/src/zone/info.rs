//! `EntityInfo` (S→C, `docs/specs/mmo.md` §9.1): what a client needs once per entity per
//! interest entry, batched. `tag · count u8 · count × (21 fixed bytes · name)`.
//!
//! Field use per kind:
//!
//! | kind | def | level | rank | affix_mask | look | value |
//! |---|---|---|---|---|---|---|
//! | avatar | class id | level | — | — | look (tunic, hair `LookId`s) | party id |
//! | monster | monster def | level | `MonsterRank` | affix mask | — | personal-to slot |
//! | npc | npc def | — | role | — | — | site |
//! | drop | item base, material or tonic tier | item level | rarity | 1: a satchel | gold or count | drop id |
//! | missile, area | element | level | `HazardKind` | affix mask | — | — |
//! | pet | `pets.json` row | owner's level | bond level | — | — | owner's wire id |
//!
//! Guild tag, faction, PK colour and title come with their phases (P13, P27): the record has no
//! room for them yet and grows with a `ZONE_WIRE_FINGERPRINT` bump.

use crate::error::{DecodeError, EncodeError};
use crate::msg::MsgTag;
use crate::zone::ENTITY_INFO_MAX;
use crate::zone::entity::NAME_MAX;

const FIXED: usize = 21;
/// One record at most.
pub const INFO_BYTES_MAX: usize = FIXED + NAME_MAX;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EntityInfo {
    pub id: u16,
    pub generation: u8,
    pub kind: u8,
    pub def: u16,
    pub level: u8,
    pub rank: u8,
    pub affix_mask: u8,
    pub look: u32,
    pub value: u32,
    /// Collision radius, 1/64 unit.
    pub radius_q: u16,
    pub name: [u8; NAME_MAX],
    pub name_len: u8,
}

impl EntityInfo {
    pub fn name(&self) -> &[u8] {
        &self.name[..(self.name_len as usize).min(NAME_MAX)]
    }

    #[inline]
    pub fn encoded_len(&self) -> usize {
        FIXED + (self.name_len as usize).min(NAME_MAX)
    }
}

/// Appends records to one `EntityInfo` message.
pub struct EntityInfoWriter<'a> {
    out: &'a mut [u8],
    at: usize,
    count: u8,
}

impl<'a> EntityInfoWriter<'a> {
    pub fn new(out: &'a mut [u8]) -> Self {
        let n = out.len().min(ENTITY_INFO_MAX);
        Self {
            out: &mut out[..n],
            at: 2,
            count: 0,
        }
    }

    /// False, nothing written, when the record does not fit.
    pub fn push(&mut self, e: &EntityInfo) -> bool {
        let n = e.encoded_len();
        if self.count == u8::MAX || self.at + n > self.out.len() {
            return false;
        }
        let o = &mut self.out[self.at..self.at + n];
        o[0..2].copy_from_slice(&e.id.to_le_bytes());
        o[2] = e.generation;
        o[3] = e.kind;
        o[4..6].copy_from_slice(&e.def.to_le_bytes());
        o[6] = e.level;
        o[7] = e.rank;
        o[8] = e.affix_mask;
        o[9..13].copy_from_slice(&e.look.to_le_bytes());
        o[13..17].copy_from_slice(&e.value.to_le_bytes());
        o[17..19].copy_from_slice(&e.radius_q.to_le_bytes());
        let name = e.name();
        o[19] = name.len() as u8;
        o[20] = 0;
        o[FIXED..].copy_from_slice(name);
        self.at += n;
        self.count += 1;
        true
    }

    pub fn count(&self) -> u8 {
        self.count
    }

    /// The message length. Err when nothing was written or the buffer is too short.
    pub fn finish(self) -> Result<usize, EncodeError> {
        if self.out.len() < 2 || self.count == 0 {
            return Err(EncodeError::Overflow);
        }
        self.out[0] = MsgTag::EntityInfo as u8;
        self.out[1] = self.count;
        Ok(self.at)
    }
}

pub struct EntityInfoReader<'a> {
    msg: &'a [u8],
    at: usize,
    left: u8,
}

impl<'a> EntityInfoReader<'a> {
    pub fn new(msg: &'a [u8]) -> Result<Self, DecodeError> {
        if msg.len() < 2 {
            return Err(DecodeError::Truncated);
        }
        if msg[0] != MsgTag::EntityInfo as u8 {
            return Err(DecodeError::BadTag);
        }
        if msg.len() > ENTITY_INFO_MAX {
            return Err(DecodeError::BadLength);
        }
        Ok(Self {
            msg,
            at: 2,
            left: msg[1],
        })
    }

    pub fn next_info(&mut self) -> Result<Option<EntityInfo>, DecodeError> {
        if self.left == 0 {
            return if self.at == self.msg.len() {
                Ok(None)
            } else {
                Err(DecodeError::BadLength)
            };
        }
        self.left -= 1;
        let m = self.msg;
        let a = self.at;
        if a + FIXED > m.len() {
            return Err(DecodeError::Truncated);
        }
        let n = m[a + 19] as usize;
        if n > NAME_MAX {
            return Err(DecodeError::BadValue);
        }
        if a + FIXED + n > m.len() {
            return Err(DecodeError::Truncated);
        }
        let half = |i: usize| u16::from_le_bytes([m[a + i], m[a + i + 1]]);
        let word =
            |i: usize| u32::from_le_bytes([m[a + i], m[a + i + 1], m[a + i + 2], m[a + i + 3]]);
        let mut e = EntityInfo {
            id: half(0),
            generation: m[a + 2],
            kind: m[a + 3],
            def: half(4),
            level: m[a + 6],
            rank: m[a + 7],
            affix_mask: m[a + 8],
            look: word(9),
            value: word(13),
            radius_q: half(17),
            name: [0; NAME_MAX],
            name_len: n as u8,
        };
        e.name[..n].copy_from_slice(&m[a + FIXED..a + FIXED + n]);
        self.at = a + FIXED + n;
        Ok(Some(e))
    }
}
