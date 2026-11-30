//! Mounts (`docs/specs/mmo.md` §13.3): a worn mount multiplies the move speed by `1 + bonus`
//! (`item_rules.mount.speed`, by rarity) while its rider is out of combat. Casting, attacking or
//! taking damage dismounts at once; the mount comes back by itself after
//! [`OUT_OF_COMBAT_S`] seconds without any of them (the loadout switch's rule). It never rides in
//! a dungeon, rift or arena, nor while its rider is flagged for PvP. No button: the state is
//! worked out every tick by [`update`], with no allocation.

use crate::rpg::inventory::EquipSlot;
use crate::rpg::items::mount_bonus;
use crate::zone::systems::progression::{OUT_OF_COMBAT_S, in_combat};
use crate::zone::systems::{pvp, quests};
use crate::zone::world::{ZoneKind, ZoneWorld};

/// The bonus of avatar `a`'s worn mount, whether or not it rides: `0` without one.
#[inline]
pub fn worn_bonus(w: &ZoneWorld, a: usize) -> f32 {
    w.avatars.sheet[a]
        .inventory
        .equipment
        .get(EquipSlot::Mount)
        .map_or(0.0, |m| mount_bonus(w.db, m))
}

/// Whether this zone lets anyone ride: towns and open zones do; dungeons, rifts, arenas and the
/// jail do not.
#[inline]
pub fn zone_allows(w: &ZoneWorld) -> bool {
    !(w.cfg.kind == ZoneKind::Dungeon
        || w.cfg.arena
        || w.cfg.rift.is_some()
        || w.cfg.jail
        || quests::arena_instance(w))
}

/// Whether avatar `a` cast or attacked in the last [`OUT_OF_COMBAT_S`] seconds.
#[inline]
fn acted_lately(w: &ZoneWorld, a: usize) -> bool {
    let window = OUT_OF_COMBAT_S * u64::from(w.cfg.tick_hz);
    w.progress.acted[a].is_some_and(|t| w.tick.saturating_sub(t) < window)
}

/// Avatar `a` started a cast or an attack: it dismounts now.
#[inline]
pub(crate) fn mark_acted(w: &mut ZoneWorld, a: usize) {
    if let Some(t) = w.progress.acted.get_mut(a) {
        *t = Some(w.tick);
    }
    dismount(w, a);
}

/// Avatar `a` gets off its mount now (a hit, a cast, death).
#[inline]
pub(crate) fn dismount(w: &mut ZoneWorld, a: usize) {
    if let Some(r) = w.progress.riding.get_mut(a) {
        *r = false;
    }
}

/// Works out whether avatar `a` rides this tick and returns the speed bonus it gets (`0` on
/// foot). The movement multiplies the derived move speed by `1 + bonus`.
pub(crate) fn update(w: &mut ZoneWorld, a: usize) -> f32 {
    let bonus = worn_bonus(w, a);
    let ride = bonus > 0.0
        && !w.avatars.life[a].dead
        && zone_allows(w)
        && !pvp::flagged(w, a)
        && !in_combat(w, a)
        && !acted_lately(w, a)
        && w.avatars.act[a].cast.is_none();
    w.progress.riding[a] = ride;
    if ride { bonus } else { 0.0 }
}

/// Whether avatar `slot` rides its mount (the `MOUNTED` zone flag).
#[inline]
pub fn riding(w: &ZoneWorld, slot: u16) -> bool {
    w.progress
        .riding
        .get(usize::from(slot))
        .copied()
        .unwrap_or(false)
}
