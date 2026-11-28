// Ported from Brushwild (MIT) src/game/systems/hazards.ts — see THIRD_PARTY_NOTICES.md
//! Environment hazards (`docs/specs/mmo.md` §8.3 step 9): burning ground, poison spills and
//! traps that hurt every avatar standing in them, with no monster behind them. They share the
//! hazard pool and the step of the monster clouds and shots (`specials::run_hazards`, which
//! ports `hazards.ts`); the source is [`NONE`], so nothing is credited with the hit.
//!
//! Nothing in the content spawns one yet: quests (P15) and arena hazards (P24, `bosses.json`)
//! call [`ground`].

use rb_sim_content::common::Element;

use crate::zone::state::{Hazard, HazardKind, MonsterRef, NONE};
use crate::zone::world::{MAX_HAZARDS, ZoneEvent, ZoneEventKind, ZoneWorld};

/// Default tick of a ground hazard (`patch`: 0.5 s).
pub const PATCH_TICK: f32 = 0.5;

/// The hazard has no source monster: an environment hazard.
#[inline]
pub fn is_ground(h: &Hazard) -> bool {
    h.src.slot == NONE
}

/// Spawns a ground hazard of radius `r` at `(x, z)` for `life` seconds. Every `tick` seconds it
/// hits each avatar inside for `damage` (before armour and the night factor), as an attacker of
/// `level` with `element`. `false` when the hazard pool is full.
#[allow(clippy::too_many_arguments)]
pub fn ground(
    w: &mut ZoneWorld,
    x: f32,
    z: f32,
    r: f32,
    life: f32,
    damage: f32,
    tick: f32,
    element: Element,
    level: u8,
) -> bool {
    if w.hazards.list.len() >= MAX_HAZARDS {
        w.hazards.dropped = w.hazards.dropped.saturating_add(1);
        w.events
            .push(ZoneEvent::new(ZoneEventKind::HazardDropped, NONE, NONE).at(x, z));
        return false;
    }
    let tick = if tick > 0.0 { tick } else { PATCH_TICK };
    w.hazards.push(Hazard {
        id: 0,
        kind: HazardKind::Cloud,
        src: MonsterRef {
            slot: NONE,
            generation: 0,
        },
        atk: damage,
        level,
        affix_mask: 0,
        x,
        y: w.terrain.surface_at(x, z),
        z,
        vx: 0.0,
        vz: 0.0,
        r,
        left: life,
        mult: 1.0,
        tick,
        next: tick * 0.5,
        element,
    });
    true
}

/// Removes every ground hazard (a zone change, `g.hazards.clear()`).
pub fn clear(w: &mut ZoneWorld) {
    w.hazards.list.retain(|h| !is_ground(h));
}
