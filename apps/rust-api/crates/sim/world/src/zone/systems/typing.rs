//! The chat typing flag (`docs/specs/mmo.md` §11.1): an avatar tells the room that its player is typing a line, and
//! the avatars around it see a pencil bubble over its head. The client asks (`ZoneCommandKind::Typing`); this system
//! validates the ask, rate-limits it, times it out and sends [`ZoneEventKind::Typing`] to the interest set.
//! Heap-free after [`Typing::new`].

use crate::zone::state::NONE;
use crate::zone::world::{ZoneEvent, ZoneEventKind, ZoneWorld};

/// Seconds a typing flag lives without a refresh. The client refreshes it while the field keeps text.
pub const TYPING_TIMEOUT_S: f32 = 8.0;
/// Seconds between two flags of one avatar that start typing: an on/off flood turns into at most one bubble per gap.
pub const TYPING_GAP_S: f32 = 0.5;
/// Seconds between two repeats of an "on" event, so that an avatar that walks into view sees the bubble.
pub const TYPING_REPEAT_S: f32 = 3.0;

/// Per-avatar typing state, in ticks (0: unset).
#[derive(Clone, Debug)]
pub struct Typing {
    /// The tick the flag ends (0: not typing).
    until: Vec<u64>,
    /// The tick of the last "on" event (start or repeat).
    sent: Vec<u64>,
    /// The tick the flag last started, for [`TYPING_GAP_S`].
    started: Vec<u64>,
    /// The latched command: 0 none, [`WANT_ON`] or [`WANT_OFF`].
    want: Vec<u8>,
}

const WANT_ON: u8 = 1;
const WANT_OFF: u8 = 2;

impl Typing {
    pub fn new(avatars: usize) -> Self {
        Self {
            until: vec![0; avatars],
            sent: vec![0; avatars],
            started: vec![0; avatars],
            want: vec![0; avatars],
        }
    }

    /// Avatar `a` is typing now.
    pub fn is_typing(&self, a: usize) -> bool {
        self.until.get(a).is_some_and(|u| *u != 0)
    }
}

fn ticks(w: &ZoneWorld, s: f32) -> u64 {
    (s / w.dt).round().max(1.0) as u64
}

fn event(w: &mut ZoneWorld, a: usize, on: bool) {
    let mv = w.avatars.mv[a];
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Typing, a as u16, NONE)
            .at(mv.x, mv.z)
            .value(u32::from(on)),
    );
}

/// The command, latched for the next tick (events pushed between ticks would be cleared by it).
pub(crate) fn want(w: &mut ZoneWorld, a: usize, on: bool) {
    if let Some(x) = w.typing.want.get_mut(a) {
        *x = if on { WANT_ON } else { WANT_OFF };
    }
}

/// `on` starts or refreshes the flag, off clears it. A dead avatar cannot start typing; a start sooner than
/// [`TYPING_GAP_S`] after the last start is ignored (a refresh of a flag that is up is always taken).
fn apply(w: &mut ZoneWorld, a: usize, on: bool) {
    if !on {
        stop(w, a);
        return;
    }
    if w.avatars.life[a].dead {
        return;
    }
    let now = w.tick;
    let until = now + ticks(w, TYPING_TIMEOUT_S);
    if w.typing.until[a] != 0 {
        w.typing.until[a] = until;
        return;
    }
    if w.typing.started[a] != 0 && now < w.typing.started[a] + ticks(w, TYPING_GAP_S) {
        return;
    }
    w.typing.until[a] = until;
    w.typing.started[a] = now.max(1);
    w.typing.sent[a] = now;
    event(w, a, true);
}

/// Clears the flag of avatar `a` (a line sent, the field emptied or blurred, a death, the timeout).
pub(crate) fn stop(w: &mut ZoneWorld, a: usize) {
    if w.typing.until.get(a).is_some_and(|u| *u != 0) {
        w.typing.until[a] = 0;
        event(w, a, false);
    }
}

/// Avatar `a` left: no event, the entity is gone.
pub(crate) fn leave(w: &mut ZoneWorld, a: usize) {
    if a < w.typing.until.len() {
        w.typing.until[a] = 0;
        w.typing.started[a] = 0;
        w.typing.sent[a] = 0;
        w.typing.want[a] = 0;
    }
}

/// Times flags out, drops them on death and repeats the live ones.
pub(crate) fn run(w: &mut ZoneWorld) {
    let repeat = ticks(w, TYPING_REPEAT_S);
    for a in 0..w.typing.until.len() {
        let want = w.typing.want[a];
        if want != 0 {
            w.typing.want[a] = 0;
            if w.avatars.used[a] {
                apply(w, a, want == WANT_ON);
            }
        }
        let until = w.typing.until[a];
        if until == 0 {
            continue;
        }
        if !w.avatars.used[a] {
            w.typing.until[a] = 0;
        } else if w.tick >= until || w.avatars.life[a].dead {
            stop(w, a);
        } else if w.tick >= w.typing.sent[a] + repeat {
            w.typing.sent[a] = w.tick;
            event(w, a, true);
        }
    }
}
