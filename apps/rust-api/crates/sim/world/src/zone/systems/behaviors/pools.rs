// Ported from Brushwild (MIT) src/game/systems/behaviors.ts and skills.ts (missiles, blasts,
// areas, traps) — see THIRD_PARTY_NOTICES.md

use rb_sim_content::common::Element;

use crate::zone::state::MonsterRef;
use crate::zone::systems::glyphs::Wording;
use crate::zone::systems::skills::{CastCtx, MAX_AREAS, MAX_BLASTS, MAX_PENDING, ticks};
use crate::zone::world::ZoneWorld;

use super::*;

/// What a pending action does when it is due.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum PendingKind {
    /// The second cut of a swing with `strokeJump`.
    Flick { first: MonsterRef },
    /// The last strikes of a `melee` with `finals`.
    Finals,
    /// The end of a finisher that took more than one tick (`kindClear`).
    Wipe,
    /// A further melee swing, at `mult` damage.
    Swing { mult: f32 },
    /// A further volley of missiles.
    Volley { mult: f32 },
    /// A further nova pulse.
    Pulse { mult: f32 },
    /// One jump of a chain, from `x, z` to `target`.
    Hop {
        target: MonsterRef,
        mult: f32,
        x: f32,
        z: f32,
        /// A jump from one foe to another, not the first strike.
        jumped: bool,
    },
    /// One more tick of a beam.
    Beam,
    /// One more tick of a `rime` beam, `left` of them to go, this one counted.
    Rime { left: u32 },
    /// A chain's arc to or between rods, as the clients see it.
    Arc { from: (f32, f32), to: (f32, f32) },
    /// The lightning between a caster and two rods ([`rods::triangle`]).
    Triangle,
    /// A Barrier that broke bursts ([`shell::burst`]).
    Burst,
    /// A missile that passed through a Frozen foe splits (`frozenSplit`).
    Split {
        at: (f32, f32),
        dir: (f32, f32),
        foe: u16,
        mult: f32,
    },
    /// A mark laid again under a foe is armed ([`placed::catch`]).
    Catch {
        mark: u16,
        seq: u32,
        foe: MonsterRef,
    },
}

/// An entry of the pending-action queue (§8.1): due tick, kind, caster and its cast.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pending {
    pub due: u64,
    pub kind: PendingKind,
    pub ctx: CastCtx,
}

/// An avatar's missile.
#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vz: f32,
    /// Seconds of flight left.
    pub left: f32,
    pub radius: f32,
    pub element: Element,
    /// An arrow flies in an arc; other missiles are straight bolts.
    pub arrow: bool,
    pub(super) y0: f32,
    pub(super) life: f32,
    /// How far behind its start the first step still looks: a missile leaves ahead of its archer, and
    /// a foe on the archer's own spot is not past it.
    pub(super) lead: f32,
    pub(super) pierce: i32,
    pub(super) mult: f32,
    /// No statuses, explosion or chain.
    pub(super) plain: bool,
    pub(super) hit: MonsterSet,
    /// Avatars it already hit (PvP, P27), by slot bit.
    pub(super) hit_av: u128,
    /// Enemy companions it already hit (PvP), by pet slot bit.
    pub(super) hit_pet: [u64; PET_WORDS],
    pub(crate) ctx: CastCtx,
    /// Its way back (`returnAfter`).
    pub(crate) back: Back,
}

/// A blast on its way down.
#[derive(Clone, Copy, Debug)]
pub struct Blast {
    pub x: f32,
    pub z: f32,
    pub r: f32,
    /// Seconds since the cast; it lands at `delay`.
    pub t: f32,
    pub delay: f32,
    pub(crate) mult: f32,
    pub(super) echo: bool,
    /// It lands on a foe (`onFoes`): on `prey`, or another when that fell.
    pub(super) seeks: bool,
    pub(super) prey: Option<MonsterRef>,
    /// It is a written Word going off ([`glyphs::land`]).
    pub(crate) word: Option<Wording>,
    pub(crate) ctx: CastCtx,
}

impl Blast {
    /// A circle `(x, z, r)` that lands after `delay` seconds.
    pub(crate) fn plain((x, z, r): (f32, f32, f32), delay: f32, ctx: CastCtx) -> Self {
        Self {
            x,
            z,
            r,
            t: 0.0,
            delay,
            mult: 1.0,
            echo: false,
            seeks: false,
            prey: None,
            word: None,
            ctx,
        }
    }

    /// A Word going off at `mult` of its damage.
    pub(crate) fn worded(
        circle: (f32, f32, f32),
        delay: f32,
        mult: f32,
        wording: Wording,
        ctx: CastCtx,
    ) -> Self {
        Self {
            mult,
            word: Some(wording),
            ..Self::plain(circle, delay, ctx)
        }
    }
}

/// A lingering area (the reference's `Zone`).
#[derive(Clone, Copy, Debug)]
pub struct Area {
    pub x: f32,
    pub z: f32,
    pub r: f32,
    /// Seconds left.
    pub left: f32,
    pub element: Element,
    /// It moves with its caster.
    pub follow: bool,
    pub(super) tick: f32,
    pub(super) next: f32,
    pub(super) damage: bool,
    pub(super) slow: f32,
    /// It shoots one foe inside it per tick instead of hurting all of them.
    pub(super) volley: bool,
    /// Volleys fired so far (which drone shoots next).
    pub(super) fired: u32,
    /// A patch of a movement trail: it hits with `trailCoef`.
    pub(crate) trail: bool,
    /// The resource a channel (`drain`) has taken from its caster so far.
    pub(super) drained: f32,
    pub(crate) ctx: CastCtx,
}

/// A trap waiting for a foe.
#[derive(Clone, Copy, Debug)]
pub struct Trap {
    pub x: f32,
    pub z: f32,
    pub r: f32,
    /// Seconds until it is armed.
    pub arm: f32,
    /// Seconds until it fades.
    pub left: f32,
    pub(crate) ctx: CastCtx,
}

macro_rules! owned {
    ($($t:ty),+) => {
        $(impl $t {
            /// The avatar slot that cast it.
            #[inline]
            pub fn owner(&self) -> u16 {
                self.ctx.owner
            }
        })+
    };
}

owned!(Shot, Blast, Area, Trap);

/// Pushes into a fixed pool; a full pool drops the entry and counts it.
pub(crate) fn push<T>(list: &mut Vec<T>, cap: usize, dropped: &mut u32, item: T) {
    if list.len() < cap {
        list.push(item);
    } else {
        *dropped = dropped.saturating_add(1);
    }
}

pub(crate) fn later(w: &mut ZoneWorld, seconds: f32, ctx: &CastCtx, kind: PendingKind) {
    let due = w.tick + ticks(w, seconds);
    let s = &mut w.skills;
    push(
        &mut s.pending,
        MAX_PENDING,
        &mut s.dropped,
        Pending {
            due,
            kind,
            ctx: *ctx,
        },
    );
}

pub(crate) fn add_blast(w: &mut ZoneWorld, blast: Blast) {
    let s = &mut w.skills;
    push(&mut s.blasts, MAX_BLASTS, &mut s.dropped, blast);
}

pub(super) fn add_area(w: &mut ZoneWorld, area: Area) {
    let s = &mut w.skills;
    push(&mut s.areas, MAX_AREAS, &mut s.dropped, area);
}
