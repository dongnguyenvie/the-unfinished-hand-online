//! Zone tick systems (`docs/specs/mmo.md` §8.1, §8.3), each a function over `&mut ZoneWorld`.

pub mod ai;
pub mod behaviors;
pub mod combat;
pub mod crafting;
pub mod discover;
pub mod hazards;
pub mod loot;
pub mod movement;
pub mod progression;
pub mod respawn;
pub mod skills;
pub mod spawner;
pub mod specials;
pub mod stakes;
pub mod status;
pub mod trade;
pub mod vendors;

use crate::zone::state::MonsterRef;
use crate::zone::world::ZoneWorld;

/// `r` names a live monster (slot used, same generation, not dead).
#[inline]
pub(crate) fn monster_ref_live(w: &ZoneWorld, r: MonsterRef) -> bool {
    let i = r.slot as usize;
    i < w.monsters.used.len()
        && w.monsters.used[i]
        && w.monsters.generation[i] == r.generation
        && !w.monsters.life[i].dead
}

/// Monsters may fight avatar `a`: present, alive and outside a safe area (`fair` in `ai.ts`).
#[inline]
pub(crate) fn avatar_fair(w: &ZoneWorld, a: usize) -> bool {
    a < w.avatars.used.len()
        && w.avatars.used[a]
        && !w.avatars.life[a].dead
        && !w.avatars.life[a].safe
}
