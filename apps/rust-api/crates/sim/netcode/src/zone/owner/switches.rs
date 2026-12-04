//! The switches block of the `PURSUIT` section (mmo.md §15.14, issue #403), after the running cast and
//! only there when its byte has [`FOLLOWS`]: `hot casts u8 · count | target << 4 (u8) · beat element |
//! vent element << 4 (u8) · window ticks left u8 · freeze ticks left u8 · vented points u8`. An avatar
//! without an Overheat that holds, an element count or vented points sends nothing of it.

use rb_sim_content::common::Element;
use rb_sim_world::zone::ZoneWorld;

use super::{Cursor, Reader};
use crate::error::DecodeError;

/// The bit of the running cast's byte that says the block follows (a share is at most 100).
pub(super) const FOLLOWS: u8 = 1 << 7;
const BYTES: usize = 6;
/// The highest element nibble: 0 is none, else the element's number and 1.
const ELEMENTS: u8 = Element::ALL.len() as u8;

/// What the own client sees of its resource switches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OwnerSwitches {
    /// 0 without an Overheat that holds, else the casts that burned in it, and 1.
    pub hot_casts: u8,
    /// The element changes it takes to Freeze; 0 without the count.
    pub target: u8,
    /// The changes counted.
    pub count: u8,
    /// The element of the last cast that counted: 0 none, else its number and 1.
    pub element: u8,
    /// The element that vented the waiting points, written as `element`.
    pub vent_element: u8,
    /// The tick the count is lost at, 0 without one.
    pub window_end: u32,
    /// The tick the Freeze may fall again, 0 when it may.
    pub ready_end: u32,
    /// Vented points waiting for a cast of another element.
    pub vent: u8,
}

const fn nibble(e: Option<Element>) -> u8 {
    match e {
        Some(e) => e as u8 + 1,
        None => 0,
    }
}

const fn end(tick: u32, left: u8) -> u32 {
    if left == 0 {
        0
    } else {
        tick.saturating_add(left as u32)
    }
}

impl OwnerSwitches {
    pub(super) fn fill(w: &ZoneWorld, slot: u16, tick: u32) -> Self {
        let s = w.switch_view(slot);
        Self {
            hot_casts: s.hot_casts,
            target: s.target,
            count: s.count,
            element: nibble(s.element),
            vent_element: nibble(s.vent_element),
            window_end: end(tick, s.window),
            ready_end: end(tick, s.icd),
            vent: s.vent,
        }
    }

    pub(super) fn any(&self) -> bool {
        self.hot_casts > 0 || self.target > 0 || self.vent > 0
    }

    pub(super) fn bytes(&self) -> usize {
        if self.any() { BYTES } else { 0 }
    }

    pub(super) fn write(&self, c: &mut Cursor<'_>, tick: u32) {
        if !self.any() {
            return;
        }
        let left = |end: u32| end.saturating_sub(tick).min(255) as u8;
        c.u8(self.hot_casts);
        c.u8((self.count & 0x0f) | (self.target << 4));
        c.u8((self.element & 0x0f) | (self.vent_element << 4));
        c.u8(left(self.window_end));
        c.u8(left(self.ready_end));
        c.u8(self.vent);
    }

    pub(super) fn read(r: &mut Reader<'_>, tick: u32) -> Result<Self, DecodeError> {
        let hot_casts = r.u8()?;
        let counts = r.u8()?;
        let elements = r.u8()?;
        let (element, vent_element) = (elements & 0x0f, elements >> 4);
        if element > ELEMENTS || vent_element > ELEMENTS {
            return Err(DecodeError::BadValue);
        }
        Ok(Self {
            hot_casts,
            target: counts >> 4,
            count: counts & 0x0f,
            element,
            vent_element,
            window_end: end(tick, r.u8()?),
            ready_end: end(tick, r.u8()?),
            vent: r.u8()?,
        })
    }
}
