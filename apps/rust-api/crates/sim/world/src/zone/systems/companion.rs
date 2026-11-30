//! The story companion (`docs/specs/mmo.md` §13.10): one per avatar, unlocked by a quest, in one
//! of three roles (`content/companions.json`). Its body is a companion of the Tamer runtime
//! ([`pets`]): the same AI, damage, monster targeting, fall and timer. This module holds what is
//! its own: when it is out (only while the avatar is solo), its role, tree and two gear slots,
//! and its save.
//!
//! The bodies sit in their own block after the Tamer pool, one per avatar
//! ([`Pets::companion_slot`]), so they take none of a pet's slots or caps. A body's
//! [`Pet::kind`] is [`COMPANION_KIND`] plus the role. A Tamer has no story companion: its pets
//! are its company (docs/decisions.md).

use rb_sim_content::ContentDb;
use rb_sim_content::combat::{COMPANION_ROLES, CompanionDef, CompanionEffect, PetPerk};
use rb_sim_content::common::BaseSlot;
use rb_sim_content::ids::PetId;

use crate::StateHasher;
use crate::rpg::inventory::{BAG_SIZE, COMPANION_SLOTS};
use crate::rpg::items::{ItemInstance, rarity_rank, required_level};
use crate::zone::systems::pets::{self, PetNumbers};
use crate::zone::systems::pvp::DuelPhase;
use crate::zone::systems::vendors::OpResult;
use crate::zone::systems::{skills, zones};
use crate::zone::world::ZoneWorld;

/// A companion body's [`Pet::kind`](pets::Pet::kind) is this plus its role: above every
/// `pets.json` row, so a client and a monster tell the two apart.
pub const COMPANION_KIND: u16 = 0x100;
/// The character flag the unlock quest sets.
pub const UNLOCK_FLAG: &str = "companion_corvin";
/// The avatar level each tree point comes at; the first with the unlock.
pub const POINT_LEVELS: [u8; 4] = [1, 18, 28, 40];
/// Gear slot of the weapon in [`inventory::Inventory::companion`].
pub const WEAPON: usize = 0;
/// Gear slot of the relic (an amulet or a ring).
pub const RELIC: usize = 1;
/// A gear slot's bonus: this much, plus a step per rarity rank and per upgrade level.
pub const GEAR_BASE: f32 = 0.10;
pub const GEAR_PER_RARITY: f32 = 0.05;
pub const GEAR_PER_UPGRADE: f32 = 0.02;
/// The formation entry the body walks in: right behind the avatar.
const FORMATION: usize = 1;

/// The role of a body of `kind`, or `None` for a Tamer pet.
#[inline]
pub const fn role_of(kind: PetId) -> Option<usize> {
    match kind.0.checked_sub(COMPANION_KIND) {
        Some(r) if (r as usize) < COMPANION_ROLES => Some(r as usize),
        _ => None,
    }
}

/// The body kind of `role`.
#[inline]
pub const fn kind_of(role: u8) -> PetId {
    PetId(COMPANION_KIND + role as u16)
}

/// One avatar's story companion.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Hired {
    pub role: u8,
    /// Per role: bit `n` is tree node `n` taken.
    pub picks: [u8; COMPANION_ROLES],
    /// Ticks until a fallen companion gets up (0: it may be out).
    pub down: u32,
    /// The life fraction it comes back with (it stepped back, changed role or was loaded).
    pub restore_hp: f32,
}

impl Hired {
    pub const NEW: Hired = Hired {
        role: 0,
        picks: [0; COMPANION_ROLES],
        down: 0,
        restore_hp: 1.0,
    };
}

/// What a save keeps of the story companion beside its gear (which is the inventory's).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CompanionSave {
    pub role: u8,
    pub picks: [u8; COMPANION_ROLES],
    /// Seconds until a fallen one gets up.
    pub down_s: f32,
    /// Its life fraction while it is not down.
    pub hp: f32,
}

impl CompanionSave {
    pub const EMPTY: CompanionSave = CompanionSave {
        role: 0,
        picks: [0; COMPANION_ROLES],
        down_s: 0.0,
        hp: 1.0,
    };
}

impl Default for CompanionSave {
    fn default() -> Self {
        Self::EMPTY
    }
}

/// Tree points a companion of an avatar of `level` has.
#[inline]
pub fn points(level: u8) -> u32 {
    POINT_LEVELS.iter().filter(|&&l| level >= l).count() as u32
}

/// `picks` with every node dropped that the tree or the points no longer allow: nodes are
/// taken in row order, each needing one of the nodes it `requires`.
pub fn legal_picks(def: &CompanionDef, picks: u8, points: u32) -> u8 {
    let mut out = 0u8;
    for (n, node) in def.nodes.iter().enumerate().take(8) {
        let open = node.requires.is_empty() || node.requires.iter().any(|&r| out & (1 << r) != 0);
        if picks & (1 << n) != 0 && open && out.count_ones() < points {
            out |= 1 << n;
        }
    }
    out
}

fn role_def(db: &'static ContentDb, role: usize) -> Option<&'static CompanionDef> {
    db.companions.get(role)
}

/// What the avatar's taken nodes of its role add for `effect`.
pub(crate) fn effect(w: &ZoneWorld, a: usize, effect: CompanionEffect) -> f32 {
    let Some(h) = w.pets.hired.get(a) else {
        return 0.0;
    };
    let Some(def) = role_def(w.db, usize::from(h.role)) else {
        return 0.0;
    };
    let picks = h.picks[usize::from(h.role) % COMPANION_ROLES];
    def.nodes
        .iter()
        .enumerate()
        .filter(|(n, node)| picks & (1 << n) != 0 && node.effect == effect)
        .map(|(_, node)| node.value)
        .sum()
}

/// The perk share of the avatar's tree (the Tamer aspects' runtime).
pub(crate) fn perk(w: &ZoneWorld, a: usize, want: PetPerk) -> f32 {
    match want {
        PetPerk::Cleave => effect(w, a, CompanionEffect::Cleave),
        PetPerk::Pierce => effect(w, a, CompanionEffect::Pierce),
        PetPerk::Shield => effect(w, a, CompanionEffect::Shield),
        PetPerk::Burst => 0.0,
    }
}

/// The bonus of the item in gear slot `slot`, as a fraction: by rarity and upgrade, scaled
/// down for an item below the avatar's level.
pub fn gear_bonus(item: Option<&ItemInstance>, level: u8) -> f32 {
    let Some(it) = item else {
        return 0.0;
    };
    let full = GEAR_BASE
        + GEAR_PER_RARITY * f32::from(rarity_rank(it.rarity))
        + GEAR_PER_UPGRADE * f32::from(it.upgrade);
    full * (f32::from(it.ilvl) / f32::from(level.max(1))).min(1.0)
}

fn bonus_of(w: &ZoneWorld, a: usize, slot: usize) -> f32 {
    let s = &w.avatars.sheet[a];
    gear_bonus(s.inventory.companion[slot].as_ref(), s.level)
}

/// The numbers of avatar `a`'s companion in `role`: the role's body at the avatar's level and
/// main attribute, the tree, and the gear (the weapon is damage, the relic life and armor).
pub(crate) fn numbers(w: &ZoneWorld, a: usize, role: usize) -> Option<PetNumbers> {
    let d = &role_def(w.db, role)?.body;
    let level = f32::from(w.avatars.sheet[a].level.max(1)) - 1.0;
    let b = &w.avatars.build[a];
    let relic = 1.0 + bonus_of(w, a, RELIC);
    let vigor = b.derived.attrs.vigor.max(0) as f32;
    let life = (d.life[0] + d.life[1] * level)
        * (1.0 + effect(w, a, CompanionEffect::Life))
        * relic
        * (1.0 + vigor * 0.004);
    let damage = (d.damage[0] + d.damage[1] * level)
        * (1.0 + effect(w, a, CompanionEffect::Damage))
        * (1.0 + bonus_of(w, a, WEAPON))
        * b.derived.main_mult;
    let armor =
        (d.armor[0] + d.armor[1] * level) * (1.0 + effect(w, a, CompanionEffect::Armor)) * relic;
    Some(PetNumbers {
        max_hp: life.max(1.0),
        damage: damage.max(0.0),
        armor,
        haste: (1.0 + effect(w, a, CompanionEffect::Haste)).clamp(0.3, 3.0),
        weapon: d.weapon_share,
    })
}

/// The Tamer has its pets and no story companion.
fn tamer(w: &ZoneWorld, a: usize) -> bool {
    w.pets.tamer == Some(w.avatars.sheet[a].class_id.0)
}

/// Whether avatar `a` has a story companion at all: the quest is done and it is no Tamer.
pub(crate) fn unlocked(w: &ZoneWorld, a: usize) -> bool {
    !tamer(w, a)
        && w.pets.unlock_flag.is_some_and(|f| {
            w.quests
                .logs
                .get(a)
                .is_some_and(|l| l.flags.has(usize::from(f)))
        })
}

/// Whether the companion keeps out of it: the avatar is in a party, in a duel, or the room is
/// an arena (no companion fights beside or against other players).
pub(crate) fn stepped_back(w: &ZoneWorld, a: usize) -> bool {
    let duel = w.pvp.per[a].duel.phase;
    w.avatars.party[a] != 0 || w.cfg.arena || !matches!(duel, DuelPhase::None | DuelPhase::Invited)
}

/// A fresh avatar in slot `a` (its body is emptied by [`pets::reset`]).
pub(crate) fn reset(w: &mut ZoneWorld, a: usize) {
    if let Some(h) = w.pets.hired.get_mut(a) {
        *h = Hired::NEW;
    }
}

/// The body fell: it gets up after `ticks`, whole.
pub(crate) fn fell(w: &mut ZoneWorld, a: usize, ticks: u32) {
    if let Some(h) = w.pets.hired.get_mut(a) {
        h.down = ticks.max(1);
        h.restore_hp = 1.0;
    }
}

/// Takes a live body off the field, keeping its life for when it comes back.
fn withdraw(w: &mut ZoneWorld, a: usize) {
    let p = w.pets.companion_slot(a);
    let x = &w.pets.list[p];
    if x.live() {
        w.pets.hired[a].restore_hp = (x.hp / x.max_hp.max(1.0)).clamp(0.01, 1.0);
    }
    pets::despawn(w, p);
}

/// The companion system, run right after the pet system: timers, stepping back and
/// returning, then the body's AI.
pub fn run(w: &mut ZoneWorld) {
    let dt = w.dt;
    for a in 0..w.pets.hired.len() {
        if !w.avatars.used[a] {
            continue;
        }
        let p = w.pets.companion_slot(a);
        w.pets.hired[a].down = w.pets.hired[a].down.saturating_sub(1);
        if !unlocked(w, a) {
            if w.pets.list[p].used {
                pets::despawn(w, p);
            }
            continue;
        }
        if w.pets.list[p].used && w.pets.list[p].dead {
            w.pets.list[p].death_t += dt;
            if w.pets.list[p].death_t > pets::CORPSE_TIME {
                pets::despawn(w, p);
            }
            continue;
        }
        if stepped_back(w, a) {
            if w.pets.list[p].used {
                withdraw(w, a);
            }
            continue;
        }
        if w.pets.list[p].used {
            pets::step(w, a, FORMATION, p);
        } else if w.pets.hired[a].down == 0 && !w.avatars.life[a].dead && !zones::leaving(w, a) {
            let h = w.pets.hired[a];
            pets::spawn_body(w, a, p, kind_of(h.role), FORMATION, 1, h.restore_hp);
            w.pets.hired[a].restore_hp = 1.0;
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The avatar's operations (`InvOp`, run by the vendor step)

/// Takes role `role`. The body changes on the next tick and keeps its life fraction.
pub(crate) fn set_role(w: &mut ZoneWorld, a: usize, role: u8) -> OpResult {
    if !unlocked(w, a) {
        return OpResult::Disabled;
    }
    if usize::from(role) >= w.db.companions.len().min(COMPANION_ROLES) {
        return OpResult::NothingThere;
    }
    if w.pets.hired[a].role != role {
        let p = w.pets.companion_slot(a);
        if w.pets.list[p].live() {
            withdraw(w, a);
        }
        w.pets.hired[a].role = role;
    }
    OpResult::Ok
}

/// Takes node `node` of the current role's tree.
pub(crate) fn learn(w: &mut ZoneWorld, a: usize, node: u8) -> OpResult {
    if !unlocked(w, a) {
        return OpResult::Disabled;
    }
    let role = usize::from(w.pets.hired[a].role) % COMPANION_ROLES;
    let Some(def) = role_def(w.db, role) else {
        return OpResult::NothingThere;
    };
    let Some(n) = def.nodes.get(usize::from(node)).filter(|_| node < 8) else {
        return OpResult::NothingThere;
    };
    let picks = w.pets.hired[a].picks[role];
    if picks & (1 << node) != 0 {
        return OpResult::MaxRank;
    }
    if picks.count_ones() >= points(w.avatars.sheet[a].level) {
        return OpResult::NoPoints;
    }
    if !n.requires.is_empty() && !n.requires.iter().any(|&r| picks & (1 << r) != 0) {
        return OpResult::Locked;
    }
    w.pets.hired[a].picks[role] = picks | (1 << node);
    OpResult::Ok
}

/// Gives back every point of the current role's tree. Free.
pub(crate) fn reset_tree(w: &mut ZoneWorld, a: usize) -> OpResult {
    if !unlocked(w, a) {
        return OpResult::Disabled;
    }
    let role = usize::from(w.pets.hired[a].role) % COMPANION_ROLES;
    if w.pets.hired[a].picks[role] == 0 {
        return OpResult::NothingToRefund;
    }
    w.pets.hired[a].picks[role] = 0;
    OpResult::Ok
}

/// The gear slot `item` goes into: any weapon, or an amulet or ring as the relic.
pub fn gear_slot_of(db: &ContentDb, item: &ItemInstance) -> Option<usize> {
    match db.item_bases.get(item.base.index())?.slot {
        BaseSlot::Weapon => Some(WEAPON),
        BaseSlot::Amulet | BaseSlot::Ring => Some(RELIC),
        _ => None,
    }
}

/// Gives the companion the bag item; what it held takes the item's place in the bag. The
/// avatar's level must allow the item; its class does not matter.
pub(crate) fn equip(w: &mut ZoneWorld, a: usize, bag: u16) -> OpResult {
    if !unlocked(w, a) {
        return OpResult::Disabled;
    }
    let db = w.db;
    let sheet = &mut w.avatars.sheet[a];
    let b = usize::from(bag);
    let Some(mut item) = sheet.inventory.bag.get(b).copied().flatten() else {
        return OpResult::NothingThere;
    };
    let Some(slot) = gear_slot_of(db, &item) else {
        return OpResult::WrongSlot;
    };
    if sheet.level < required_level(&item) {
        return OpResult::CannotEquip;
    }
    item.fresh = false;
    item.junk = false;
    sheet.inventory.bag[b] = sheet.inventory.companion[slot].replace(item);
    OpResult::Ok
}

/// Puts the companion's item of gear slot `slot` back into the bag.
pub(crate) fn unequip(w: &mut ZoneWorld, a: usize, slot: u8) -> OpResult {
    let s = usize::from(slot);
    if s >= COMPANION_SLOTS {
        return OpResult::NothingThere;
    }
    let inv = &mut w.avatars.sheet[a].inventory;
    let Some(item) = inv.companion[s] else {
        return OpResult::NothingThere;
    };
    let Some(free) = (0..BAG_SIZE).find(|&i| inv.bag[i].is_none()) else {
        return OpResult::BagFull;
    };
    inv.bag[free] = Some(item);
    inv.companion[s] = None;
    OpResult::Ok
}

// ---------------------------------------------------------------------------------------------
// Save, read side and hash

/// What a save keeps of avatar `a`'s companion.
pub(crate) fn save(w: &ZoneWorld, a: usize) -> CompanionSave {
    let Some(h) = w.pets.hired.get(a) else {
        return CompanionSave::EMPTY;
    };
    let x = &w.pets.list[w.pets.companion_slot(a)];
    CompanionSave {
        role: h.role,
        picks: h.picks,
        down_s: h.down as f32 * w.dt,
        hp: if x.live() {
            (x.hp / x.max_hp.max(1.0)).clamp(0.01, 1.0)
        } else {
            h.restore_hp
        },
    }
}

/// Restores a save onto joined avatar `a` (§4.3). Values the content no longer allows are
/// brought back into range: the body comes on a later tick, once it may.
pub(crate) fn restore(w: &mut ZoneWorld, a: usize, s: &CompanionSave) {
    if a >= w.pets.hired.len() {
        return;
    }
    let p = w.pets.companion_slot(a);
    pets::despawn(w, p);
    let have = points(w.avatars.sheet[a].level);
    let mut picks = [0; COMPANION_ROLES];
    for (role, out) in picks.iter_mut().enumerate() {
        if let Some(def) = role_def(w.db, role) {
            *out = legal_picks(def, s.picks[role], have);
        }
    }
    let down = if s.down_s > 0.0 {
        skills::ticks(w, s.down_s.min(600.0)) as u32
    } else {
        0
    };
    w.pets.hired[a] = Hired {
        role: if usize::from(s.role) < COMPANION_ROLES {
            s.role
        } else {
            0
        },
        picks,
        down,
        restore_hp: if s.hp > 0.0 {
            s.hp.clamp(0.01, 1.0)
        } else {
            1.0
        },
    };
}

/// What the owner's client shows of its companion.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CompanionView {
    pub role: u8,
    /// The current role's taken nodes.
    pub picks: u8,
    /// Points not spent in the current role.
    pub free: u8,
    pub stepped_back: bool,
    /// Its life fraction: 0 while it is down.
    pub hp: f32,
    /// Ticks until a fallen one gets up.
    pub down: u32,
    /// The weapon's and the relic's bonus, as fractions.
    pub bonus: [f32; COMPANION_SLOTS],
}

impl ZoneWorld {
    /// What a save keeps of avatar `slot`'s story companion.
    pub fn companion_save(&self, slot: u16) -> CompanionSave {
        save(self, usize::from(slot))
    }

    /// Restores a save's story companion onto joined avatar `slot`.
    pub fn set_companion(&mut self, slot: u16, s: &CompanionSave) {
        let a = usize::from(slot);
        if self.avatars.used.get(a).copied().unwrap_or(false) {
            restore(self, a, s);
        }
    }

    /// Avatar `slot`'s story companion, or `None` while it has none.
    pub fn companion_view(&self, slot: u16) -> Option<CompanionView> {
        let a = usize::from(slot);
        if !self.avatars.used.get(a).copied().unwrap_or(false) || !unlocked(self, a) {
            return None;
        }
        let h = self.pets.hired[a];
        let picks = h.picks[usize::from(h.role) % COMPANION_ROLES];
        let x = &self.pets.list[self.pets.companion_slot(a)];
        let hp = if h.down > 0 {
            0.0
        } else if x.live() {
            (x.hp / x.max_hp.max(1.0)).clamp(0.0, 1.0)
        } else {
            h.restore_hp
        };
        Some(CompanionView {
            role: h.role,
            picks,
            free: points(self.avatars.sheet[a].level).saturating_sub(picks.count_ones()) as u8,
            stepped_back: stepped_back(self, a),
            hp,
            down: h.down,
            bonus: [bonus_of(self, a, WEAPON), bonus_of(self, a, RELIC)],
        })
    }
}

pub(crate) fn hash(h: &mut StateHasher, w: &ZoneWorld) {
    for (a, c) in w.pets.hired.iter().enumerate() {
        if !w.avatars.used.get(a).copied().unwrap_or(false) {
            continue;
        }
        h.u32(u32::from(c.role));
        h.u32(u32::from_le_bytes([c.picks[0], c.picks[1], c.picks[2], 0]));
        h.u32(c.down);
        let x = &w.pets.list[w.pets.companion_slot(a)];
        if x.used {
            h.f32(x.x);
            h.f32(x.z);
            h.f32(x.hp);
            h.u32(u32::from(x.generation));
        }
        for it in &w.avatars.sheet[a].inventory.companion {
            h.u32(it.map_or(0, |i| i.uid as u32));
        }
    }
}

#[cfg(test)]
#[path = "companion_tests.rs"]
mod tests;
