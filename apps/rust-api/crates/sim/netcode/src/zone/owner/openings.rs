//! The openings block of the `PURSUIT` section (§15.14), after the tally and only there when the
//! tally's counts byte has [`FOLLOWS`]: `head u8` (bit 7 a shot loaded by running, bits 0–3 how
//! many foes) and a wire id u16 for each. An avatar with neither sends nothing of it.

use rb_sim_world::zone::ZoneWorld;
use rb_sim_world::zone::systems::openings::SEEN;
use rb_sim_world::zone::systems::tally::Debtor;

use super::{Cursor, Reader};
use crate::error::DecodeError;
use crate::zone::avatar_wire;
use crate::zone::entity::monster_wire;

/// The bit of the tally's counts byte that says the block follows.
pub(super) const FOLLOWS: u8 = 1 << 3;
const LOADED: u8 = 1 << 7;

/// What the own client sees of openings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OwnerOpenings {
    /// A shot loaded by running waits to be fired (`loadRun`).
    pub loaded: bool,
    /// The wire ids of the foes whose opening the avatar could take now.
    pub foes: [u16; SEEN],
    pub len: u8,
}

impl OwnerOpenings {
    pub(super) fn fill(w: &ZoneWorld, slot: u16) -> Self {
        let mut s = Self {
            loaded: w.loaded_shot(slot),
            ..Self::default()
        };
        for (out, who) in s.foes.iter_mut().zip(w.openings_of(slot).as_slice()) {
            *out = match *who {
                Debtor::Monster(m) => monster_wire(m.slot),
                Debtor::Avatar(b) => avatar_wire(b),
            };
            s.len += 1;
        }
        s
    }

    pub fn foes(&self) -> &[u16] {
        &self.foes[..usize::from(self.len)]
    }

    pub(super) fn any(&self) -> bool {
        self.loaded || self.len > 0
    }

    pub(super) fn bytes(&self) -> usize {
        if self.any() {
            1 + usize::from(self.len) * 2
        } else {
            0
        }
    }

    pub(super) fn write(&self, c: &mut Cursor<'_>) {
        if !self.any() {
            return;
        }
        c.u8(self.len | if self.loaded { LOADED } else { 0 });
        for &id in self.foes() {
            c.u16(id);
        }
    }

    pub(super) fn read(r: &mut Reader<'_>) -> Result<Self, DecodeError> {
        let head = r.u8()?;
        let mut s = Self {
            loaded: head & LOADED != 0,
            len: head & !LOADED,
            ..Self::default()
        };
        let n = usize::from(s.len);
        if n > SEEN {
            return Err(DecodeError::BadValue);
        }
        for id in &mut s.foes[..n] {
            *id = r.u16()?;
        }
        Ok(s)
    }
}
