//! Zone tick systems (`docs/specs/mmo.md` §8.1, §8.3), each a function over `&mut ZoneWorld`.

pub mod ai;
pub mod allies;
pub(crate) mod ally_effects;
pub mod arena;
pub mod behaviors;
pub mod book;
pub mod combat;
pub mod companion;
pub mod crafting;
#[cfg(feature = "debug-tools")]
pub mod debug;
pub mod discover;
pub mod economy;
pub(crate) mod ember;
pub mod endgame;
pub mod flood;
pub(crate) mod footwork;
pub(crate) mod formations;
pub mod glyphs;
pub mod golden_hour;
pub mod hazards;
pub(crate) mod laid;
pub mod loot;
pub mod mail;
pub mod market;
pub mod minions;
pub mod mounts;
pub mod movement;
pub mod nemesis;
pub mod news;
pub mod openings;
pub mod pets;
pub mod placed;
pub mod progression;
pub mod pvp;
pub(crate) mod quarry;
pub mod quests;
pub mod register;
pub mod resource;
pub mod respawn;
pub mod riders;
pub mod rift;
pub(crate) mod rods;
pub mod run_cast;
pub mod scrapers;
pub(crate) mod shell;
pub mod skills;
pub(crate) mod soak;
pub mod spawner;
pub mod specials;
pub mod spots;
pub mod stakes;
pub mod status;
pub(crate) mod stride;
pub mod switches;
pub mod tally;
pub mod tether;
pub mod trade;
pub mod typing;
pub mod vendors;
pub(crate) mod wave;
pub mod zones;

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

/// Avatar `a` and monster `m` may fight: the monster is nobody's quest spawn, or `a` owns it,
/// or `a` is in the party it was spawned for (§12.4).
#[inline]
pub(crate) fn may_engage(w: &ZoneWorld, m: usize, a: usize) -> bool {
    let info = &w.monsters.info[m];
    info.personal_to == crate::zone::state::NONE
        || info.personal_to as usize == a
        || (info.party_to != 0 && w.avatars.party.get(a).copied() == Some(info.party_to))
}
