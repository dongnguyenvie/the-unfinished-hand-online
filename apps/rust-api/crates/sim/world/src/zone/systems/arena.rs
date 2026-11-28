//! Arena matches (`docs/specs/mmo.md` §15.8, P28): two teams in an arena zone room (mode 8–10).
//! The room waits for its players, counts down, and the fight ends when one side has nobody
//! standing. Worn gear fights at the arena's item level. Nothing here is saved: the room takes a
//! copy of each character and only the result leaves it. Heap-free after [`ArenaState::new`].

use rb_sim_content::world::ArenaRules;

use crate::rpg::inventory::EquipSlot;
use crate::rpg::items::MAX_DURABILITY;
use crate::zone::systems::zones::walkable_near;
use crate::zone::systems::{combat, discover, respawn};
use crate::zone::terrain::DungeonRoomKind;
use crate::zone::world::ZoneWorld;

/// The two sides.
pub const TEAMS: usize = 2;
/// Not on a side.
pub const NO_TEAM: u8 = 0xFF;
/// The two sides start this far either way of the middle of the arena's room.
const SIDE: f32 = 8.0;
/// Avatars of a side stand this far apart.
const RANK: f32 = 1.5;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ArenaPhase {
    /// For the rostered players.
    #[default]
    Waiting,
    Countdown,
    Fight,
    Done,
}

/// How a match ended.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ArenaResult {
    /// The winning side; `None` is a draw (or a match that never started).
    pub winner: Option<u8>,
    /// The fight started: ratings move.
    pub rated: bool,
}

/// The match of an arena world; empty everywhere else.
#[derive(Clone, Debug)]
pub(crate) struct ArenaState {
    rules: ArenaRules,
    phase: ArenaPhase,
    /// Seconds left of the phase.
    left: f32,
    team: Vec<u8>,
    result: Option<ArenaResult>,
}

impl ArenaState {
    pub(crate) fn new(rules: ArenaRules, na: usize) -> Self {
        Self {
            rules,
            phase: ArenaPhase::Waiting,
            left: f32::from(rules.wait_s),
            team: vec![NO_TEAM; na],
            result: None,
        }
    }
}

/// Puts avatar `a` on side `team`: its place, its normalised gear and a full bar. Called by the
/// room after the character was restored.
pub(crate) fn enlist(w: &mut ZoneWorld, a: usize, team: u8) {
    if !w.cfg.arena
        || usize::from(team) >= TEAMS
        || !w.avatars.used.get(a).copied().unwrap_or(false)
    {
        return;
    }
    let rank = (0..a).filter(|b| w.arena.team[*b] == team).count();
    w.arena.team[a] = team;
    // A side is a party: no friendly fire, shared sight.
    w.avatars.party[a] = u16::from(team) + 1;

    let ilvl = w.arena.rules.ilvl;
    let eq = &mut w.avatars.sheet[a].inventory.equipment;
    for slot in EquipSlot::ALL {
        if let Some(mut it) = eq.take(slot) {
            it.ilvl = ilvl;
            it.upgrade = 0;
            it.durability = MAX_DURABILITY;
            eq.set(slot, Some(it));
        }
    }
    // No shrine boon or status comes along.
    discover::reset(w, a);
    w.avatars.statuses[a].clear();

    let (x, z) = spawn_point(w, team, rank);
    w.avatars.mv[a].x = x;
    w.avatars.mv[a].z = z;
    w.avatars.home[a] = (x, z);
    w.avatars.dirty[a] = true;
    combat::recompile(w, a, true);
    respawn::fill_up(w, a);
}

fn spawn_point(w: &ZoneWorld, team: u8, rank: usize) -> (f32, f32) {
    let rooms = w.terrain.dungeon_rooms();
    // The biggest room of the layout holds the fight.
    let room = rooms
        .iter()
        .find(|r| r.kind == DungeonRoomKind::Boss)
        .or_else(|| rooms.first());
    let (cx, cz) = room.map_or((0.0, 0.0), |r| (r.x, r.z));
    let side = if team == 0 { -SIDE } else { SIDE };
    walkable_near(&w.terrain, cx + side, cz + rank as f32 * RANK)
}

/// The side of avatar `a`, or [`NO_TEAM`].
pub(crate) fn team(w: &ZoneWorld, a: usize) -> u8 {
    w.arena.team.get(a).copied().unwrap_or(NO_TEAM)
}

/// Avatar `a` may hit avatar `b`: the fight is on and they stand on two sides.
pub(crate) fn opponents(w: &ZoneWorld, a: usize, b: usize) -> bool {
    let (ta, tb) = (team(w, a), team(w, b));
    w.arena.phase == ArenaPhase::Fight && ta != NO_TEAM && tb != NO_TEAM && ta != tb
}

pub(crate) fn forget(w: &mut ZoneWorld, a: usize) {
    if let Some(t) = w.arena.team.get_mut(a) {
        *t = NO_TEAM;
    }
}

/// Players on side `t`, and how many of them still stand.
fn count(w: &ZoneWorld, t: u8) -> (u32, u32, f32) {
    let (mut here, mut standing, mut life) = (0, 0, 0.0);
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] || w.arena.team[a] != t {
            continue;
        }
        here += 1;
        let l = &w.avatars.life[a];
        if !l.dead {
            standing += 1;
            life += (l.hp / l.max_hp.max(1.0)).clamp(0.0, 1.0);
        }
    }
    (here, standing, life)
}

fn finish(w: &mut ZoneWorld, winner: Option<u8>, rated: bool) {
    w.arena.phase = ArenaPhase::Done;
    w.arena.left = 0.0;
    w.arena.result = Some(ArenaResult { winner, rated });
}

fn side(a: u32, b: u32) -> Option<u8> {
    match a.cmp(&b) {
        core::cmp::Ordering::Greater => Some(0),
        core::cmp::Ordering::Less => Some(1),
        core::cmp::Ordering::Equal => None,
    }
}

/// The arena step.
pub(crate) fn run(w: &mut ZoneWorld) {
    if !w.cfg.arena || w.arena.phase == ArenaPhase::Done {
        return;
    }
    w.arena.left -= w.dt;
    let size = (w.cfg.max_avatars / TEAMS as u16).max(1);
    let (here0, up0, life0) = count(w, 0);
    let (here1, up1, life1) = count(w, 1);
    match w.arena.phase {
        ArenaPhase::Waiting => {
            let full = here0 >= u32::from(size) && here1 >= u32::from(size);
            if full || (w.arena.left <= 0.0 && here0 > 0 && here1 > 0) {
                w.arena.phase = ArenaPhase::Countdown;
                w.arena.left = f32::from(w.arena.rules.countdown_s);
            } else if w.arena.left <= 0.0 {
                // A side never came: no match, no rating.
                finish(w, None, false);
            }
        }
        ArenaPhase::Countdown => {
            if w.arena.left <= 0.0 {
                w.arena.phase = ArenaPhase::Fight;
                w.arena.left = f32::from(w.arena.rules.fight_s);
            }
        }
        ArenaPhase::Fight => {
            if up0 == 0 || up1 == 0 {
                finish(w, side(up0, up1), true);
            } else if w.arena.left <= 0.0 {
                // More standing, else more life left.
                let by_life = if life0 > life1 + 1e-3 {
                    Some(0)
                } else if life1 > life0 + 1e-3 {
                    Some(1)
                } else {
                    None
                };
                finish(w, side(up0, up1).or(by_life), true);
            }
        }
        ArenaPhase::Done => {}
    }
}

pub(crate) fn phase(w: &ZoneWorld) -> Option<ArenaPhase> {
    w.cfg.arena.then_some(w.arena.phase)
}

pub(crate) fn result(w: &ZoneWorld) -> Option<ArenaResult> {
    w.arena.result
}

pub(crate) fn hash_state(h: &mut crate::StateHasher, w: &ZoneWorld) {
    if !w.cfg.arena {
        return;
    }
    h.u32(w.arena.phase as u32);
    h.f32(w.arena.left);
    for t in &w.arena.team {
        h.u32(u32::from(*t));
    }
}

#[cfg(test)]
mod tests;
