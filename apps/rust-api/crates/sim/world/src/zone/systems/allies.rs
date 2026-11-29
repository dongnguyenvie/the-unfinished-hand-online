//! Ally NPCs (mmo.md §12.4): a quest spawns them for its owner (the cellar companions). They keep
//! beside the owner, strike what comes near and take no damage. A blow counts as the owner's, so
//! the kill, its experience and the quest credit are theirs. Heap-free per tick.

use rb_sim_content::common::Element;
use rb_sim_math::{atan2, len2, sqrt};

use crate::zone::state::NONE;
use crate::zone::systems::{combat, may_engage};
use crate::zone::world::{MAX_NPCS, ZoneWorld};

/// Walking speed (units per second): a little under a hero's, so a running hero leads.
const SPEED: f32 = 5.8;
/// An ally closer to its owner than this stands.
const HEEL: f32 = 2.2;
/// Farther from its owner than this, it is brought back to the owner's side.
const LEASH: f32 = 16.0;
/// Monsters within this of the owner are fought.
const GUARD: f32 = 8.0;
const RADIUS: f32 = 0.35;
/// How far to its side of the owner an ally stands.
const SIDE: f32 = 1.4;
/// Seconds a blow shows.
pub const SWING_S: f32 = 0.4;

/// What one NPC slot holds while an ally stands in it.
#[derive(Clone, Copy, Debug)]
struct State {
    /// The NPC content id the numbers belong to ([`NONE`]: nobody).
    npc: u16,
    cooldown: f32,
    swing: f32,
}

const IDLE: State = State {
    npc: NONE,
    cooldown: 0.0,
    swing: 0.0,
};

/// Ally state per NPC slot.
#[derive(Clone, Debug)]
pub struct Allies([State; MAX_NPCS]);

impl Default for Allies {
    fn default() -> Self {
        Self([IDLE; MAX_NPCS])
    }
}

/// How far through its blow the ally in NPC slot `i` is (0..1), or `None` when it is not striking.
pub fn swing(w: &ZoneWorld, i: usize) -> Option<f32> {
    let s = w.allies.0.get(i)?;
    (s.swing > 0.0).then(|| 1.0 - s.swing / SWING_S)
}

/// The monster nearest `(x, z)` that fights within [`GUARD`] of owner `a`.
fn foe(w: &ZoneWorld, a: usize, x: f32, z: f32) -> Option<usize> {
    let (ox, oz) = (w.avatars.mv[a].x, w.avatars.mv[a].z);
    let mut best: Option<(f32, usize)> = None;
    for m in 0..w.monsters.used.len() {
        if !w.monsters.used[m] || w.monsters.life[m].dead || w.monsters.life[m].under {
            continue;
        }
        let p = &w.monsters.pos[m];
        if len2(p.x - ox, p.z - oz) > GUARD * GUARD || !may_engage(w, m, a) {
            continue;
        }
        let d = len2(p.x - x, p.z - z);
        if best.is_none_or(|(bd, _)| d < bd) {
            best = Some((d, m));
        }
    }
    best.map(|(_, m)| m)
}

/// Moves NPC slot `i` up to `step` units toward `(tx, tz)`, facing the way it goes.
fn walk(w: &mut ZoneWorld, i: usize, tx: f32, tz: f32, step: f32) {
    let (x, z) = (w.npcs.list[i].x, w.npcs.list[i].z);
    let (dx, dz) = (tx - x, tz - z);
    let d = sqrt(len2(dx, dz));
    if d <= 1.0e-3 {
        return;
    }
    let k = step.min(d) / d;
    let (nx, nz) = w.terrain.move_circle(x, z, dx * k, dz * k, RADIUS);
    let n = &mut w.npcs.list[i];
    n.x = nx;
    n.z = nz;
    n.yaw = atan2(dx, -dz);
}

/// One tick of every ally.
pub(crate) fn run(w: &mut ZoneWorld) {
    let dt = w.dt;
    for i in 0..w.npcs.list.len().min(MAX_NPCS) {
        let slot = w.npcs.list[i];
        let Some(id) = slot.npc else {
            w.allies.0[i] = IDLE;
            continue;
        };
        let Some(ally) = w.db.npcs.get(id.index()).and_then(|d| d.ally) else {
            w.allies.0[i] = IDLE;
            continue;
        };
        let a = usize::from(slot.owner);
        if slot.owner == NONE || !w.avatars.used.get(a).copied().unwrap_or(false) {
            continue;
        }
        let mut s = w.allies.0[i];
        if s.npc != id.0 {
            s = State { npc: id.0, ..IDLE };
        }
        s.cooldown = (s.cooldown - dt).max(0.0);
        s.swing = (s.swing - dt).max(0.0);
        if w.avatars.life[a].dead {
            w.allies.0[i] = s;
            continue;
        }
        // The two allies of a pair keep to either side.
        let second = w.npcs.list[..i].iter().any(|n| {
            n.owner == slot.owner
                && n.npc
                    .and_then(|id| w.db.npcs.get(id.index()))
                    .is_some_and(|d| d.ally.is_some())
        });
        let side = if second { -SIDE } else { SIDE };
        let (ox, oz) = (w.avatars.mv[a].x, w.avatars.mv[a].z);
        if len2(slot.x - ox, slot.z - oz) > LEASH * LEASH {
            let (x, z) = w.terrain.move_circle(ox, oz, side, 0.8, RADIUS);
            w.npcs.list[i].x = x;
            w.npcs.list[i].z = z;
        }
        if let Some(m) = foe(w, a, w.npcs.list[i].x, w.npcs.list[i].z) {
            let (mx, mz) = (w.monsters.pos[m].x, w.monsters.pos[m].z);
            let reach = ally.reach + w.monsters.info[m].radius;
            let (x, z) = (w.npcs.list[i].x, w.npcs.list[i].z);
            let d = sqrt(len2(mx - x, mz - z));
            if d > reach {
                // Each closes from its own side, so the pair does not stand on one point.
                walk(w, i, mx + side * 0.5, mz, (SPEED * dt).min(d - reach + 0.1));
            } else {
                w.npcs.list[i].yaw = atan2(mx - x, -(mz - z));
                if s.cooldown <= 0.0 {
                    s.cooldown = ally.every_s;
                    s.swing = SWING_S;
                    let level = f32::from(w.avatars.sheet[a].level);
                    let blow = (ally.damage * level).round().max(1.0) as u32;
                    combat::damage_monster(w, m, blow, Some(slot.owner), Element::Physical, 0);
                }
            }
        } else if len2(w.npcs.list[i].x - ox, w.npcs.list[i].z - oz) > HEEL * HEEL {
            walk(w, i, ox + side, oz + 0.8, SPEED * dt);
        }
        w.allies.0[i] = s;
    }
}

pub(crate) fn hash_state(h: &mut crate::StateHasher, w: &ZoneWorld) {
    for (i, n) in w.npcs.list.iter().enumerate().take(MAX_NPCS) {
        if n.npc.is_none() {
            continue;
        }
        h.f32(n.x);
        h.f32(n.z);
        h.f32(w.allies.0[i].cooldown);
    }
}
