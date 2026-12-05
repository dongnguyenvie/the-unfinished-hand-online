//! Tamer companions (`docs/content/variety.md`, Tamer): up to [`PET_SLOTS`] per avatar, drawn
//! by `summon` skills from `content/pets.json`. Server-authoritative AI (follow, attack the
//! owner's target, guard, heel), stats from the owner's level, attributes and pet stats, damage
//! both ways, a fall and a timed re-sketch, the leash, PvP through [`pvp::can_damage`] and a
//! save that rides along every zone transfer.
//!
//! The pool is a fixed array in three blocks. The first holds the Tamer's: avatar slot `a` owns
//! pet slots `a·3 .. a·3+3`. The second, after every avatar's first block, holds the **sketch
//! soldiers** (#189, `pool: sketch` in `content/pets.json`): [`SKETCH_SLOTS`] per avatar, drawn
//! by a skill or a trigger, apart from the Tamer's roster. A soldier has no entry, no bond and
//! no timer back: it fades after its time or on a fall and is never saved. The third, last,
//! holds one body per avatar for the story companion ([`super::companion`]); no pet cap counts
//! it. All blocks share the AI, the damage paths and the wire. Nothing is allocated after
//! [`Pets::new`]. A slot's generation moves on at every sketch, so the wire and the monster AI
//! tell one companion from the next.

mod ai;
mod companion;
pub mod orders;
mod pool;
mod summon;
#[cfg(test)]
pub(super) mod tests;

pub use ai::run;
pub use pool::{
    Bond, DraftSource, Pet, PetBoost, PetOrder, PetOwner, PetRush, PetSave, PetState, PetTarget,
    Pets, RosterEntry, Soldier, TandemMark, bond_to_next,
};

pub(crate) use ai::{
    area_hit, first_within, hit_by_avatar, hurt_by_monster, maul, monster_pet, note_foe,
    soldier_near,
};
pub(crate) use companion::{
    boost, follow_leap, mend_all, order, pet_strike, point, pointed, pounce, pounce_needs_target,
    recall, revive_all, rush, summon, tandem_mark, taunted_to, thrift, want_order,
};
pub(crate) use pool::{PetNumbers, hash, kind_param, live_count, numbers, perk, slots};
pub(crate) use summon::{draft, leave, on_kill, owner_fell, reset, restore, save};

pub(super) use ai::{hurt, land_attack, monster_ok, pick, range_of, step, target_pos};
pub(super) use companion::{pointed_target, show_strike};
pub(super) use pool::def;
pub(super) use summon::{despawn, spawn_body};

use ai::{hit_monster, near_owner, strike_monster};
use companion::{frac_of, redraw_at_side};
use pool::owner_stat;
use summon::{beside, fall, forget_pet, sketch, spot};

/// Companions one avatar keeps at most ([`BASE_SLOTS`] open, the build's `petSlots` the 3rd).
pub const PET_SLOTS: usize = 3;
/// Sketch soldiers one avatar has out at most: the skills' caps (3 swordsmen and 2 archers)
/// beside The First Draft's 6 outside them. A trigger's weak soldiers take what is free and
/// give way to a skill's.
pub const SKETCH_SLOTS: usize = 11;
/// Pool slots per avatar in the two pet blocks (the story companion's is not counted).
pub const POOL_PER_AVATAR: usize = PET_SLOTS + SKETCH_SLOTS;
/// Farther than this from the owner, a companion is drawn again at its side (the leash).
pub const LEASH: f32 = 26.0;
/// Farther than this, it drops the fight and runs back.
pub const RETURN: f32 = 15.0;
/// A foe this close to the owner may be attacked (the owner's target, an attacker).
pub const ASSIST: f32 = 13.0;
/// In `Guard`, only foes this close to the owner.
pub const GUARD: f32 = 6.0;
/// Sees a foe this close to itself on its own (`Attack` order only).
pub const NOTICE: f32 = 7.0;
/// Seconds a player who traded blows with the owner stays a companion target.
pub const FOE_MEMORY: f32 = 8.0;
/// Seconds a fallen companion stays on the ground before its slot is drawn empty.
pub const CORPSE_TIME: f32 = 0.6;
/// The bond level a companion kind reaches at most, and the bonus per level above 1.
pub const BOND_CAP: u8 = 20;
pub const BOND_STEP: f32 = 0.03;
/// Healing of a `mend` companion, as a multiple of its damage.
pub const MEND_MUL: f32 = 2.2;
/// Roster entries every keeper has open (#200); `petSlots` opens the rest, up to [`PET_SLOTS`].
pub const BASE_SLOTS: usize = 2;
/// A companion's resistances: this share of its owner's (#199).
pub const RESIST_SHARE: f32 = 0.75;
/// Tamer aspects (#203, `perk` in `content/pets.json`): a cleaving bite reaches the foes this
/// close to its target (plus their radius), at most [`CLEAVE_MAX`] of them.
pub const CLEAVE_RADIUS: f32 = 2.0;
pub const CLEAVE_MAX: usize = 3;
/// A piercing shot goes on this far behind its target, this wide (plus a foe's radius), through
/// at most [`PIERCE_MAX`] foes, nearest first.
pub const PIERCE_LENGTH: f32 = 5.0;
pub const PIERCE_WIDTH: f32 = 0.6;
pub const PIERCE_MAX: usize = 2;
/// A companion that bursts on its fall reaches the foes this close.
pub const BURST_RADIUS: f32 = 3.0;
/// Seconds the shield of a shielding mend lasts.
pub const SHIELD_SECONDS: f32 = 4.0;
/// Seconds a companion spends in town selling marked junk before returning (#194).
pub const TOWN_TIME: f32 = 60.0;
/// Call and Answer (#263): companions hit their owner's Pointed foe this much harder, and each
/// such hit gives this much more on-pet-hit resource.
pub const POINTED_MORE: f32 = 0.2;
pub const POINTED_RAPPORT: f32 = 1.0;
/// A Pointed foe renewed is told again after this many seconds.
const POINT_RETOLD: f32 = 0.5;
/// Seconds a foe stays Pointed by a `soloPoint` companion's hit (Lash names its own `point`).
pub const POINT_SECONDS: f32 = 3.0;
/// A blinding companion (Night Moth) blinds the foes this close to it, for this long.
pub const BLIND_RADIUS: f32 = 4.0;
pub const BLIND_SECONDS: f32 = 3.0;
/// A pet strike (Whipcrack) reaches a foe this far past the companion's own reach.
pub const PET_STRIKE_SLACK: f32 = 1.0;
/// Tandem (Bonded Hand): the owner's hit and a companion's on one foe this close together.
pub const TANDEM_WINDOW: f32 = 0.6;
/// Recent hits Tandem remembers on each side, per owner.
pub const TANDEM_MARKS: usize = 6;
