// Ported from Brushwild (MIT) src/game/systems/player.ts (respawn) — see THIRD_PARTY_NOTICES.md
//! Respawn (`docs/specs/mmo.md` §8.3 step 9): dead avatars come back at their waystone, monster
//! corpses are cleared.

use crate::zone::state::NONE;
use crate::zone::systems::{combat, pvp, skills, spawner};
use crate::zone::world::{ZoneEvent, ZoneEventKind, ZoneWorld};

/// Seconds a monster corpse stays before its slot is freed.
pub const CORPSE_TIME: f32 = 0.4;
/// Avatars respawn this far east of their waystone.
pub const RESPAWN_OFFSET: f32 = 2.4;
/// Invulnerability after a respawn.
pub const RESPAWN_INVULN: f32 = 2.0;

fn start_full(w: &ZoneWorld, a: usize) -> bool {
    w.db.classes
        .get(w.avatars.sheet[a].class_id.index())
        .is_some_and(|c| c.resource.start_full)
}

/// Full health and the class's starting resource (a join).
pub(crate) fn fill_up(w: &mut ZoneWorld, a: usize) {
    let full = start_full(w, a);
    let max_res = w.avatars.build[a].derived.max_resource as f32;
    let l = &mut w.avatars.life[a];
    l.hp = l.max_hp;
    l.resource = if full { max_res } else { 0.0 };
    l.calm = 10.0;
    l.hurt_t = 10.0;
    l.cast_t = 10.0;
    l.overflow = 0.0;
    l.no_burn = 0.0;
}

/// The respawn system.
pub fn run(w: &mut ZoneWorld) {
    let dt = w.dt;
    for a in 0..w.avatars.used.len() {
        // One life in an arena match (§15.8).
        if !w.avatars.used[a] || !w.avatars.life[a].dead || w.cfg.arena {
            continue;
        }
        w.avatars.life[a].respawn -= dt;
        if w.avatars.life[a].respawn <= 0.0 {
            revive(w, a);
        }
    }
    for m in 0..w.monsters.used.len() {
        if w.monsters.used[m] && w.monsters.life[m].dead && w.monsters.life[m].death_t > CORPSE_TIME
        {
            spawner::free_monster(w, m);
        }
    }
}

fn revive(w: &mut ZoneWorld, a: usize) {
    let (hx, hz) = w.avatars.home[a];
    let (x, z) = if w.terrain.is_walkable(hx + RESPAWN_OFFSET, hz) {
        (hx + RESPAWN_OFFSET, hz)
    } else {
        (hx, hz)
    };
    revive_at(w, a, x, z);
}

/// The debug kit's revive: where the avatar fell, at once.
#[cfg(feature = "debug-tools")]
pub(crate) fn revive_here(w: &mut ZoneWorld, a: usize) {
    let mv = w.avatars.mv[a];
    revive_at(w, a, mv.x, mv.z);
}

fn revive_at(w: &mut ZoneWorld, a: usize, x: f32, z: f32) {
    {
        let mv = &mut w.avatars.mv[a];
        mv.x = x;
        mv.z = z;
    }
    w.avatars.statuses[a].clear();
    w.avatars.act[a] = Default::default();
    skills::interrupt(w, a);
    {
        let l = &mut w.avatars.life[a];
        l.dead = false;
        l.barrier = 0.0;
        l.respawn = 0.0;
    }
    w.avatars.dirty[a] = true;
    combat::recompile(w, a, true);
    let full = start_full(w, a);
    let max_res = w.avatars.build[a].derived.max_resource as f32;
    let l = &mut w.avatars.life[a];
    l.hp = l.max_hp;
    l.resource = if full { max_res * 0.5 } else { 0.0 };
    l.invuln = RESPAWN_INVULN;
    l.calm = 10.0;
    l.hurt_t = 10.0;
    l.cast_t = 10.0;
    l.overflow = 0.0;
    l.no_burn = 0.0;
    skills::waystone_refill(w, a);
    pvp::revived(w, a);
    w.events
        .push(ZoneEvent::new(ZoneEventKind::AvatarRespawned, a as u16, NONE).at(x, z));
}
