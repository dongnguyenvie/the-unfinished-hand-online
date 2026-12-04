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

use rb_sim_content::ContentDb;
use rb_sim_content::combat::{
    Behavior, MAX_PET_KINDS, PetAttack, PetDef, PetPerk, PetPool, SkillDef,
};
use rb_sim_content::common::Element;
use rb_sim_content::ids::{ParamId, PetId, SkillId};
use rb_sim_math::{len2, sin_cos, sqrt};

use crate::StateHasher;
use crate::rpg::build::CompiledParams;
use crate::rpg::damage::{AttackerView, DefenderView, HitSpec, resolve_hit};
use crate::rpg::stats::{ElementResists, StatId};
use crate::zone::state::{AiState, MonsterRef, NONE};
use crate::zone::systems::movement::{AVATAR_RADIUS, damp_angle, yaw_from_dir};
use crate::zone::systems::specials::Sector;
use crate::zone::systems::{
    behaviors, combat, companion, formations, minions, monster_ref_live, pvp, resource, riders,
    scrapers, skills, status, tether, vendors, zones,
};
use crate::zone::world::{ZoneEvent, ZoneEventKind, ZoneWorld, event_flags, miss, pack_sign};

pub mod orders;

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

/// What the owner told its companions (the HUD buttons, `sic`, `heel`, `town`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u8)]
pub enum PetOrder {
    /// Fight what the owner fights, the owner's attackers, and what comes near.
    #[default]
    Attack = 0,
    /// Stay close; only foes next to the owner.
    Guard = 1,
    /// Break off and come back, then guard.
    Heel = 2,
    /// Send the active companion to town for ~60 s to sell marked junk.
    Town = 3,
}

impl PetOrder {
    pub const fn from_u8(v: u8) -> Option<Self> {
        Some(match v {
            0 => Self::Attack,
            1 => Self::Guard,
            2 => Self::Heel,
            3 => Self::Town,
            _ => return None,
        })
    }
}

/// What a companion is doing.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u8)]
pub enum PetState {
    #[default]
    Follow = 0,
    Chase = 1,
    Attack = 2,
    /// Running back to the owner (heel, too far).
    Return = 3,
    /// Running down a ram's lane ([`orders`]).
    Charge = 4,
}

/// A companion's foe.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PetTarget {
    #[default]
    None,
    Monster(MonsterRef),
    /// An avatar slot (PvP, only while the owner may hurt it).
    Avatar(u16),
}

/// What drew a sketch soldier: it decides which cap it counts against.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DraftSource {
    /// A skill, under the kind's `cap`.
    Skill,
    /// A skill that draws outside the cap (The First Draft).
    Extra,
    /// A trigger (the Rough Sketch aspect), under the rule's own cap.
    Aspect,
    /// A rally's `escort` (Overflowing): a companion kind drawn as a soldier for the cast's
    /// time, with the kind's skill parameters and the companions' boosts.
    Guest,
}

/// What makes a pool companion a sketch soldier, fixed when it is drawn.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Soldier {
    pub source: DraftSource,
    /// Ticks until it fades.
    pub left: u32,
    /// Its share of a full soldier's life and damage (a weak draft is below 1).
    pub power: f32,
    /// Life and threat multipliers (Heavy Draft).
    pub life: f32,
    pub threat: f32,
    /// Attack reach multiplier (Long Bow).
    pub reach: f32,
    /// The slow its hits leave on monsters, and for how long (Smudged Arrows; 0: none).
    pub slow: f32,
    pub slow_dur: f32,
    /// It bursts in ink when it fades or falls, for this share of its hit (Rough Edges).
    pub burst: f32,
    /// Kept past its fade timer by `StatId::SoldiersHold`.
    pub held: bool,
    /// Drafted by `eraseSketch` (Drawn Over): counts against `eraseSketchCap` and yields no ink
    /// if erased.
    pub drawn_over: bool,
    pub no_erase_ink: bool,
}

impl Soldier {
    /// A full soldier with no upgrade.
    pub const fn plain(source: DraftSource) -> Self {
        Self {
            source,
            left: 0,
            power: 1.0,
            life: 1.0,
            threat: 1.0,
            reach: 1.0,
            slow: 0.0,
            slow_dur: 0.0,
            burst: 0.0,
            held: false,
            drawn_over: false,
            no_erase_ink: false,
        }
    }
}

/// One companion in the pool.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pet {
    pub used: bool,
    pub generation: u16,
    pub owner: u16,
    pub kind: PetId,
    /// Its bond level (the save's), for the plate.
    pub bond: u8,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub radius: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub barrier: f32,
    pub barrier_t: f32,
    pub dead: bool,
    pub death_t: f32,
    pub state: PetState,
    pub target: PetTarget,
    /// Seconds to the next attack.
    pub cd: f32,
    /// The attack in progress: `action_t` runs 0 → 1 over `action_dur`; it lands at 0.5.
    pub action: bool,
    pub action_t: f32,
    pub action_dur: f32,
    pub struck: bool,
    /// Seconds since it last moved (the walk blend on the wire comes from positions).
    pub idle: f32,
    /// Set for a sketch soldier, `None` for a Tamer's companion.
    pub soldier: Option<Soldier>,
}

impl Pet {
    pub const EMPTY: Pet = Pet {
        used: false,
        generation: 0,
        owner: NONE,
        kind: PetId(0),
        bond: 1,
        x: 0.0,
        z: 0.0,
        yaw: 0.0,
        radius: 0.4,
        hp: 0.0,
        max_hp: 1.0,
        barrier: 0.0,
        barrier_t: 0.0,
        dead: false,
        death_t: 0.0,
        state: PetState::Follow,
        target: PetTarget::None,
        cd: 0.0,
        action: false,
        action_t: 0.0,
        action_dur: 0.5,
        struck: false,
        idle: 0.0,
        soldier: None,
    };

    /// Alive and in the world.
    #[inline]
    pub const fn live(&self) -> bool {
        self.used && !self.dead
    }
}

/// One entry of an owner's roster: the companion it wants out and when it comes back.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct RosterEntry {
    /// The kind wanted in this entry, or `None` (an empty entry).
    pub kind: Option<PetId>,
    /// Ticks until a fallen companion is sketched again (0: now, when it is down).
    pub respawn: u32,
    /// Ticks until a companion sent to town returns (0: not in town).
    pub town: u32,
    /// The tick it was first sketched: the oldest gives way to a new kind.
    pub born: u64,
    /// The life fraction a restored save brings (1.0 at a fresh sketch).
    pub restore_hp: f32,
}

impl RosterEntry {
    pub const EMPTY: RosterEntry = RosterEntry {
        kind: None,
        respawn: 0,
        town: 0,
        born: 0,
        restore_hp: 1.0,
    };
}

/// A timed boost on the companions (Bold Strokes, Sic, the ultimates).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct PetBoost {
    /// Extra damage, as `more` (×(1 + more)).
    pub more: f32,
    /// Extra attack speed.
    pub haste: f32,
    pub left: f32,
}

/// Sic: a timed attack speed on every companion, and with Hamstring a slow on their hits.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct PetRush {
    /// Extra attack speed.
    pub haste: f32,
    /// A companion hit slows by this, for `slow_dur` seconds.
    pub slow: f32,
    pub slow_dur: f32,
    pub left: f32,
}

/// A recent hit on a foe that the other side may answer for a Tandem strike.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct TandemMark {
    pub foe: Option<MonsterRef>,
    pub left: f32,
}

/// A companion kind's bond: its level and the xp into it (saved).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Bond {
    pub level: u8,
    pub xp: u32,
}

impl Bond {
    pub const START: Bond = Bond { level: 1, xp: 0 };
}

/// One owner's companions.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PetOwner {
    pub roster: [RosterEntry; PET_SLOTS],
    pub order: PetOrder,
    /// The foe `sic` named (attack order).
    pub focus: Option<MonsterRef>,
    /// A player who traded blows with the owner, and for how long it stays one.
    pub foe: u16,
    pub foe_t: f32,
    /// Boost on every companion.
    pub boost: PetBoost,
    /// Boost on the first live companion only (The Great Sketch).
    pub solo: PetBoost,
    /// Sic's rush.
    pub rush: PetRush,
    /// The Pointed foe, and for how long: every companion goes for it.
    pub point: Option<MonsterRef>,
    /// The tick the Pointed foe was last told (`pack_sign::POINT`); no rule reads it.
    pub point_told: u64,
    pub point_t: f32,
    /// Tandem: the owner's recent hits, and the companions'.
    pub own_marks: [TandemMark; TANDEM_MARKS],
    pub pet_marks: [TandemMark; TANDEM_MARKS],
    pub bonds: [Bond; MAX_PET_KINDS],
    /// An order from the HUD, run at the next tick.
    pub wanted: Option<PetOrder>,
    /// Active soldier formation (P8).
    pub formation: formations::Formation,
    /// Extra life share for melee soldiers in Wall formation.
    pub wall_tough: f32,
    /// Soldiers walk this share faster to their place in the Wall (`formationHaste`).
    pub formation_haste: f32,
    /// Anchored Wall center `(cx, cz, ux, uz)` when `wallAnchor > 0`.
    pub wall_anchor: Option<(f32, f32, f32, f32)>,
    /// Break distance for an anchored Wall (`0`: never).
    pub wall_break: f32,
    /// Cooldown left until Wall formation can taunt again.
    pub wall_taunt_cd: f32,
    /// Shared fire interval (seconds) for ranged soldiers in Volley formation.
    pub volley_every: f32,
    /// Countdown to the next Volley shot.
    pub volley_t: f32,
    /// Volley targets the owner's last struck foe (`focus`).
    pub volley_focus: bool,
    /// Life share each Volley shot costs an archer, floored at `volley_min`.
    pub volley_cost: f32,
    pub volley_min: f32,
}

impl PetOwner {
    pub const NEW: PetOwner = PetOwner {
        roster: [RosterEntry::EMPTY; PET_SLOTS],
        order: PetOrder::Attack,
        focus: None,
        foe: NONE,
        foe_t: 0.0,
        boost: PetBoost {
            more: 0.0,
            haste: 0.0,
            left: 0.0,
        },
        solo: PetBoost {
            more: 0.0,
            haste: 0.0,
            left: 0.0,
        },
        rush: PetRush {
            haste: 0.0,
            slow: 0.0,
            slow_dur: 0.0,
            left: 0.0,
        },
        point: None,
        point_told: 0,
        point_t: 0.0,
        own_marks: [TandemMark {
            foe: None,
            left: 0.0,
        }; TANDEM_MARKS],
        pet_marks: [TandemMark {
            foe: None,
            left: 0.0,
        }; TANDEM_MARKS],
        bonds: [Bond::START; MAX_PET_KINDS],
        wanted: None,
        formation: formations::Formation::None,
        wall_tough: 0.0,
        formation_haste: 0.0,
        wall_anchor: None,
        wall_break: 0.0,
        wall_taunt_cd: 0.0,
        volley_every: 0.0,
        volley_t: 0.0,
        volley_focus: false,
        volley_cost: 0.0,
        volley_min: 0.0,
    };
}

/// What a save keeps of an avatar's companions (`JourneyDto.pets`): the roster with life and
/// timers, the order and every kind's bond. Restored on join, so companions follow their owner
/// through every zone transfer.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PetSave {
    /// `(kind, life fraction 0..=1 (0: fallen), seconds until it comes back)` per entry.
    pub roster: [Option<(PetId, f32, f32)>; PET_SLOTS],
    pub order: PetOrder,
    pub bonds: [Bond; MAX_PET_KINDS],
    /// The roster chosen for the Sketch button.
    pub picks: [Option<PetId>; PET_SLOTS],
    /// Seconds until a companion may be drawn again ([`orders::Squad::gone`]).
    pub gone_s: f32,
}

impl Default for PetSave {
    fn default() -> Self {
        Self::EMPTY
    }
}

impl PetSave {
    pub const EMPTY: PetSave = PetSave {
        roster: [None; PET_SLOTS],
        order: PetOrder::Attack,
        bonds: [Bond::START; MAX_PET_KINDS],
        picks: [None; PET_SLOTS],
        gone_s: 0.0,
    };
}

/// The companion pool of a zone.
#[derive(Clone, Debug)]
pub struct Pets {
    /// `owners.len() · POOL_PER_AVATAR` slots (avatar `a` owns the Tamer's `a·3 .. a·3+3`
    /// and, after every avatar's, its [`SKETCH_SLOTS`] soldiers, [`Pets::sketch_slot`]), then
    /// one story companion body per avatar ([`Pets::companion_slot`]).
    pub list: Vec<Pet>,
    pub owners: Vec<PetOwner>,
    /// Per avatar: its companion orders.
    orders: orders::Orders,
    /// Per avatar: the nearest monster attacking it this tick, or [`NONE`].
    attacker: Vec<u16>,
    /// Per class: whether it keeps companions, that is, has a skill that sketches one.
    keepers: Vec<bool>,
    /// Per companion kind: the skill that sketches it, whose parameters shape the kind.
    summon_of: [Option<SkillId>; MAX_PET_KINDS],
    /// Per avatar: its story companion.
    pub(super) hired: Vec<companion::Hired>,
    /// The Tamer's class row: it has no story companion. By key, not by `keepers`: another
    /// class that sketches something keeps its story companion.
    pub(super) tamer: Option<u16>,
    /// The flag that unlocks the story companion, if the content has one.
    pub(super) unlock_flag: Option<u16>,
}

impl Pets {
    pub(crate) fn new(db: &ContentDb, avatars: usize) -> Self {
        let sketches = |class| {
            db.skills.rows().iter().any(|s| {
                s.behavior == Behavior::Summon
                    && s.class.index() == class
                    && s.pet
                        .and_then(|k| db.pets.get(k.index()))
                        .is_some_and(|d| d.pool == PetPool::Pet)
            })
        };
        let mut summon_of = [None; MAX_PET_KINDS];
        for (i, s) in db.skills.rows().iter().enumerate() {
            let Some(k) = s.pet.map(|k| k.index()) else {
                continue;
            };
            if s.behavior == Behavior::Summon
                && db.pets.get(k).is_some_and(|d| d.pool == PetPool::Pet)
                && let Some(slot) = summon_of.get_mut(k)
            {
                *slot = Some(SkillId(i as u16));
            }
        }
        Self {
            keepers: (0..db.classes.len()).map(sketches).collect(),
            summon_of,
            list: vec![Pet::EMPTY; avatars * (POOL_PER_AVATAR + Self::COMPANIONS_PER_AVATAR)],
            hired: vec![companion::Hired::NEW; avatars],
            tamer: db.classes.find("tamer").map(|i| i as u16),
            unlock_flag: db
                .flags
                .find(companion::UNLOCK_FLAG)
                .filter(|_| !db.companions.is_empty())
                .map(|i| i as u16),
            owners: vec![PetOwner::NEW; avatars],
            orders: orders::Orders::new(avatars),
            attacker: vec![NONE; avatars],
        }
    }

    /// Story companion bodies per avatar.
    pub const COMPANIONS_PER_AVATAR: usize = 1;

    /// The pool slot of avatar `a`'s story companion.
    #[inline]
    pub fn companion_slot(&self, a: usize) -> usize {
        self.companion_base() + a
    }

    /// The first story companion slot: below it are the Tamer pets and the sketch soldiers.
    #[inline]
    pub fn companion_base(&self) -> usize {
        self.owners.len() * POOL_PER_AVATAR
    }

    /// Pool slot `p` holds a story companion.
    #[inline]
    pub fn is_companion(&self, p: usize) -> bool {
        p >= self.companion_base()
    }

    /// The pool slot of entry `i` of avatar `a`.
    #[inline]
    pub const fn slot_of(a: usize, i: usize) -> usize {
        a * PET_SLOTS + i
    }

    /// The pool slot of sketch soldier `j` of avatar `a`.
    #[inline]
    pub fn sketch_slot(&self, a: usize, j: usize) -> usize {
        self.owners.len() * PET_SLOTS + a * SKETCH_SLOTS + j
    }

    /// Pool slot `i` of avatar `a`, `0..POOL_PER_AVATAR`: its companions, then its soldiers.
    #[inline]
    pub fn owned_slot(&self, a: usize, i: usize) -> usize {
        if i < PET_SLOTS {
            Self::slot_of(a, i)
        } else {
            self.sketch_slot(a, i - PET_SLOTS)
        }
    }

    /// Companion `p`, live or a corpse.
    #[inline]
    pub fn get(&self, p: usize) -> Option<&Pet> {
        self.list.get(p).filter(|x| x.used)
    }
}

/// The numbers of one companion of avatar `a`, from its def, the owner and the boosts.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PetNumbers {
    pub max_hp: f32,
    pub damage: f32,
    pub armor: f32,
    pub haste: f32,
    /// The share of the minion weapon share its hits add ([`minions::base`]).
    pub weapon: f32,
}

// ---------------------------------------------------------------------------------------------
// Numbers

/// Companions avatar `a` may keep: none for a class that sketches none, else [`BASE_SLOTS`] +
/// `petSlots`, at most [`PET_SLOTS`] and `petMost`.
pub(crate) fn slots(w: &ZoneWorld, a: usize) -> usize {
    let class = w.avatars.sheet[a].class_id.index();
    if !w.pets.keepers.get(class).copied().unwrap_or(false) {
        return 0;
    }
    let t = &w.avatars.build[a].totals;
    let extra = (t.add_of(StatId::PetSlots) * t.more_of(StatId::PetSlots)).round();
    let slots = (BASE_SLOTS as f32 + extra.max(0.0)).min(PET_SLOTS as f32);
    let most = t.add_of(StatId::PetMost).round();
    if most > 0.0 {
        slots.min(most) as usize
    } else {
        slots as usize
    }
}

pub(super) fn def(w: &ZoneWorld, kind: PetId) -> Option<&'static PetDef> {
    match companion::role_of(kind) {
        Some(role) => w.db.companions.get(role).map(|c| &c.body),
        None => w.db.pets.get(kind.index()),
    }
}

/// How many companions of avatar `a` are alive.
pub(crate) fn live_count(w: &ZoneWorld, a: usize) -> usize {
    (0..PET_SLOTS)
        .filter(|&i| w.pets.list[Pets::slot_of(a, i)].live())
        .count()
}

/// The first live companion of `a` (The Great Sketch's), or `None`.
fn first_live(w: &ZoneWorld, a: usize) -> Option<usize> {
    (0..PET_SLOTS)
        .map(|i| Pets::slot_of(a, i))
        .find(|&p| w.pets.list[p].live())
}

pub(crate) fn numbers(w: &ZoneWorld, a: usize, p: usize, kind: PetId) -> Option<PetNumbers> {
    if let Some(role) = companion::role_of(kind) {
        return companion::numbers(w, a, role);
    }
    let d = def(w, kind)?;
    let level = f32::from(w.avatars.sheet[a].level.max(1)) - 1.0;
    let b = &w.avatars.build[a];
    let t = &b.totals;
    let o = &w.pets.owners[a];
    let soldier = w.pets.list.get(p).and_then(|x| x.soldier);
    let bond = o.bonds.get(kind.index()).map_or(1, |x| x.level);
    let bond_mul = 1.0 + BOND_STEP * f32::from(bond.saturating_sub(1));
    // A soldier takes the owner's minion stats, not what only a roster gets: the lone-companion
    // bonus and the Tamer's timed boosts.
    let (power, tough) = soldier.map_or((1.0, 1.0), |s| (s.power, s.life));
    let solo = if soldier.is_none() && live_count(w, a) <= 1 {
        1.0 + t.add_of(StatId::PetSolo) * t.more_of(StatId::PetSolo)
    } else {
        1.0
    };
    // A guest is a companion in all but the roster: its skill and the boosts shape it.
    let companion_like = soldier.is_none_or(|s| s.source == DraftSource::Guest);
    let (mut kin_tough, mut kin_more) = (1.0, 1.0);
    if companion_like {
        kin_tough += kind_param(w, a, kind, w.skills.keys.toughness);
        kin_more += kind_param(w, a, kind, w.skills.keys.pet_more);
    }
    let vigor = b.derived.attrs.vigor.max(0) as f32;
    let life = (d.life[0] + d.life[1] * level)
        * (1.0 + t.add_of(StatId::PetLife))
        * t.more_of(StatId::PetLife)
        * bond_mul
        * solo
        * (1.0 + vigor * 0.004)
        * power
        * tough
        * kin_tough
        * formations::wall_tough_mul(w, a, d, soldier);
    let (boost, rush) = if companion_like {
        (o.boost, o.rush.haste)
    } else {
        (PetBoost::default(), 0.0)
    };
    let mut more = 1.0 + boost.more;
    let mut haste = 1.0 + boost.haste + rush;
    if first_live(w, a) == Some(p) {
        more *= 1.0 + o.solo.more;
        haste += o.solo.haste;
    }
    let damage = (d.damage[0] + d.damage[1] * level)
        * (1.0 + t.add_of(StatId::PetDamage))
        * t.more_of(StatId::PetDamage)
        * bond_mul
        * solo
        * b.derived.main_mult
        * more
        * power
        * kin_more;
    let haste = (haste + t.add_of(StatId::PetHaste)) * t.more_of(StatId::PetHaste);
    Some(PetNumbers {
        max_hp: life.max(1.0),
        damage: damage.max(0.0),
        armor: d.armor[0] + d.armor[1] * level,
        haste: haste.clamp(0.3, 3.0),
        weapon: d.weapon_share * power,
    })
}

/// The value of companion kind `kind`'s Tamer aspect `want` on avatar `a` (#203): the owner's
/// total of the perk's stat when the kind has that `perk`, else 0.
pub(crate) fn perk(w: &ZoneWorld, a: usize, kind: PetId, want: PetPerk) -> f32 {
    if companion::role_of(kind).is_some() {
        return companion::perk(w, a, want);
    }
    if def(w, kind).and_then(|d| d.perk) != Some(want) {
        return 0.0;
    }
    let stat = match want {
        PetPerk::Cleave => StatId::PetCleave,
        PetPerk::Pierce => StatId::PetPierce,
        PetPerk::Burst => StatId::PetBurst,
        PetPerk::Shield => StatId::PetShield,
    };
    let t = &w.avatars.build[a].totals;
    (t.add_of(stat) * t.more_of(stat)).max(0.0)
}

/// Parameter `key` of the skill that sketches `kind`, as avatar `a`'s build has it: the kind's
/// forks (0 when the build has none).
pub(crate) fn kind_param(w: &ZoneWorld, a: usize, kind: PetId, key: ParamId) -> f32 {
    let Some(skill) = w.pets.summon_of.get(kind.index()).copied().flatten() else {
        return 0.0;
    };
    w.avatars.build[a]
        .skill(skill)
        .and_then(|s| s.params.get(key))
        .unwrap_or(0.0)
}

/// Avatar `a`'s total of Tamer stat `stat`.
fn owner_stat(w: &ZoneWorld, a: usize, stat: StatId) -> f32 {
    let t = &w.avatars.build[a].totals;
    (t.add_of(stat) * t.more_of(stat)).max(0.0)
}

/// Bond xp a kind needs to pass `level`.
#[inline]
pub const fn bond_to_next(level: u8) -> u32 {
    let l = level as u32;
    40 * l * l
}

// ---------------------------------------------------------------------------------------------
// Lifecycle hooks

/// A fresh avatar in slot `a`: no companions, default order, bonds from the save (set later).
pub(crate) fn reset(w: &mut ZoneWorld, a: usize) {
    for i in 0..POOL_PER_AVATAR {
        let p = w.pets.owned_slot(a, i);
        let g = w.pets.list[p].generation;
        w.pets.list[p] = Pet {
            generation: g,
            ..Pet::EMPTY
        };
    }
    let c = w.pets.companion_slot(a);
    // The story companion shares its wire id with the first roster slot (a class has one or
    // the other): both go on from the higher generation, so the next body in either is new.
    let first = Pets::slot_of(a, 0);
    let g = w.pets.list[c].generation.max(w.pets.list[first].generation);
    w.pets.list[first].generation = g;
    w.pets.list[c] = Pet {
        generation: g,
        ..Pet::EMPTY
    };
    w.pets.owners[a] = PetOwner::NEW;
    orders::reset(w, a);
    companion::reset(w, a);
}

/// Avatar `a` left: its companions go with it.
pub(crate) fn leave(w: &mut ZoneWorld, a: usize) {
    for i in 0..POOL_PER_AVATAR {
        let p = w.pets.owned_slot(a, i);
        despawn(w, p);
    }
    despawn(w, w.pets.companion_slot(a));
    w.pets.owners[a] = PetOwner::NEW;
    orders::reset(w, a);
    companion::reset(w, a);
    // Nobody keeps fighting what is gone.
    forget_owner(w, a as u16);
}

/// Avatar `a` fell: its companions fall with it and come back on their timers; its sketch
/// soldiers are gone.
pub(crate) fn owner_fell(w: &mut ZoneWorld, a: usize) {
    for i in 0..POOL_PER_AVATAR {
        let p = w.pets.owned_slot(a, i);
        if w.pets.list[p].live() {
            fall(w, p, false);
        }
    }
    // The story companion falls with its avatar too.
    fall(w, w.pets.companion_slot(a), false);
    orders::owner_fell(w, a);
}

/// Restores a save onto joined avatar `a` (§4.3): companions are drawn at its side at once
/// (those that were down come back on their timers).
pub(crate) fn restore(w: &mut ZoneWorld, a: usize, save: &PetSave) {
    let n = w.pets.owners.len();
    if a >= n {
        return;
    }
    let ticks = |s: f32| skills::ticks(w, s.max(0.0)) as u32;
    let mut owner = PetOwner::NEW;
    owner.order = save.order;
    owner.bonds = save.bonds;
    for (e, s) in owner.roster.iter_mut().zip(save.roster.iter()) {
        if let Some((kind, hp, left)) = *s
            && def(w, kind).is_some()
        {
            *e = RosterEntry {
                kind: Some(kind),
                respawn: if hp > 0.0 { 0 } else { ticks(left).max(1) },
                town: 0,
                born: w.tick,
                restore_hp: if hp > 0.0 { hp.clamp(0.01, 1.0) } else { 1.0 },
            };
        }
    }
    w.pets.owners[a] = owner;
    for i in 0..PET_SLOTS {
        despawn(w, Pets::slot_of(a, i));
    }
    orders::restore(w, a, save);
    for i in 0..slots(w, a) {
        if w.pets.owners[a].roster[i].kind.is_some() && w.pets.owners[a].roster[i].respawn == 0 {
            sketch(w, a, i);
        }
    }
}

/// What a save keeps of avatar `a`'s companions.
pub(crate) fn save(w: &ZoneWorld, a: usize) -> PetSave {
    let Some(o) = w.pets.owners.get(a) else {
        return PetSave::EMPTY;
    };
    let mut s = PetSave {
        order: if o.order == PetOrder::Heel {
            PetOrder::Guard
        } else {
            o.order
        },
        bonds: o.bonds,
        ..PetSave::EMPTY
    };
    orders::save(w, a, &mut s);
    let open = slots(w, a);
    for (i, e) in o.roster.iter().enumerate() {
        let Some(kind) = e.kind else {
            continue;
        };
        let p = &w.pets.list[Pets::slot_of(a, i)];
        s.roster[i] = Some(if p.live() {
            (kind, (p.hp / p.max_hp.max(1.0)).clamp(0.01, 1.0), 0.0)
        } else if e.town > 0 || (i >= open && e.respawn == 0) {
            (kind, e.restore_hp.clamp(0.01, 1.0), 0.0)
        } else {
            (kind, 0.0, e.respawn as f32 * w.dt)
        });
    }
    s
}

/// Avatar `a` shares a kill of a monster of `level`: each kind it has out gains bond xp.
pub(crate) fn on_kill(w: &mut ZoneWorld, a: usize, level: u8) {
    if a >= w.pets.owners.len() {
        return;
    }
    let gain = 2 + u32::from(level) / 4;
    for i in 0..PET_SLOTS {
        let p = Pets::slot_of(a, i);
        if !w.pets.list[p].live() {
            continue;
        }
        let k = w.pets.list[p].kind.index();
        let Some(b) = w.pets.owners[a].bonds.get_mut(k) else {
            continue;
        };
        if b.level >= BOND_CAP {
            continue;
        }
        b.xp += gain;
        while b.level < BOND_CAP && b.xp >= bond_to_next(b.level) {
            b.xp -= bond_to_next(b.level);
            b.level += 1;
        }
        let level = b.level;
        w.pets.list[p].bond = level;
    }
}

/// Monsters fighting pet `p` drop it.
fn forget_pet(w: &mut ZoneWorld, p: usize) {
    let tag = p as u16 + 1;
    for m in 0..w.monsters.used.len() {
        if w.monsters.used[m] && w.monsters.ai[m].pet == tag {
            let ai = &mut w.monsters.ai[m];
            ai.pet = 0;
            ai.pet_threat = 0.0;
            ai.on_pet = false;
        }
    }
}

fn forget_owner(w: &mut ZoneWorld, a: u16) {
    for o in &mut w.pets.owners {
        if o.foe == a {
            o.foe = NONE;
            o.foe_t = 0.0;
        }
    }
}

/// Empties pool slot `p` (no corpse).
pub(super) fn despawn(w: &mut ZoneWorld, p: usize) {
    if p >= w.pets.list.len() {
        return;
    }
    if w.pets.list[p].used {
        forget_pet(w, p);
    }
    let g = w.pets.list[p].generation;
    w.pets.list[p] = Pet {
        generation: g,
        ..Pet::EMPTY
    };
}

/// Companion `p` falls (a soldier also when its time is up): a corpse for a moment; a
/// companion's entry starts its timer.
fn fall(w: &mut ZoneWorld, p: usize, event: bool) {
    let pet = w.pets.list[p];
    if !pet.live() {
        return;
    }
    let a = pet.owner as usize;
    // Its numbers while it still stands (a burst is a share of its own hit).
    let burst = if event {
        let v = match pet.soldier {
            Some(s) => s.burst,
            None => perk(w, a, pet.kind, PetPerk::Burst),
        };
        numbers(w, a, p, pet.kind)
            .filter(|_| v > 0.0)
            .map(|n| (v, n))
    } else {
        None
    };
    if pet.soldier.is_none() {
        let resummon = def(w, pet.kind).map_or(10.0, |d| d.resummon);
        let ticks = skills::ticks(w, resummon) as u32;
        if w.pets.is_companion(p) {
            companion::fell(w, a, ticks);
        } else if let Some(e) = w
            .pets
            .owners
            .get_mut(a)
            .and_then(|o| o.roster.get_mut(p - Pets::slot_of(a, 0)))
        {
            e.respawn = ticks.max(1);
            e.restore_hp = 1.0;
        }
    }
    let x = &mut w.pets.list[p];
    x.dead = true;
    x.death_t = 0.0;
    x.hp = 0.0;
    x.action = false;
    x.target = PetTarget::None;
    forget_pet(w, p);
    if event {
        w.events.push(
            ZoneEvent::new(ZoneEventKind::PetFell, a as u16, p as u16)
                .at(pet.x, pet.z)
                .value(u32::from(pet.kind.0)),
        );
    }
    if let Some((v, n)) = burst {
        burst_on_fall(w, p, a, &n, v);
    }
}

/// A fallen companion with the `burst` perk (#203), or a Rough Edges soldier that fades or
/// falls (#189), bursts in its element: every foe of its
/// owner within [`BURST_RADIUS`] takes a minion hit of `v` times its own hit (no threat: it is
/// gone). Monsters only.
fn burst_on_fall(w: &mut ZoneWorld, p: usize, a: usize, n: &PetNumbers, v: f32) {
    let pet = w.pets.list[p];
    let el = def(w, pet.kind).map_or(Element::Poison, |d| d.element);
    behaviors::blast_event(w, a as u16, pet.x, pet.z, BURST_RADIUS, el, 0);
    let base = minions::base(w, a, n.damage * v, n.weapon);
    for m in 0..w.monsters.used.len() {
        if behaviors::near(w, a as u16, m, pet.x, pet.z, BURST_RADIUS) {
            hit_monster(w, p, a, m, base, el, n.damage * 0.1, false);
        }
    }
}

/// Where pool slot `i` of an owner (`0..POOL_PER_AVATAR`) is drawn and waits, from behind the
/// owner: `(angle, distance)`. The soldiers fan out in two rows past the companions.
fn spot(i: usize) -> (f32, f32) {
    if i < PET_SLOTS {
        ((i as f32 - 1.0) * 0.8, 1.8 + 0.5 * i as f32)
    } else {
        let j = i - PET_SLOTS;
        let mid = (SKETCH_SLOTS - 1) as f32 * 0.5;
        ((j as f32 - mid) * 0.42, 2.3 + 0.8 * (j % 2) as f32)
    }
}

/// A free place at the owner's side for pool slot `i` of avatar `a`, `r` away.
fn beside(w: &ZoneWorld, a: usize, i: usize, r: f32, radius: f32) -> (f32, f32) {
    let mv = w.avatars.mv[a];
    let ang = mv.yaw + core::f32::consts::PI + spot(i).0;
    let (s, c) = sin_cos(ang);
    w.terrain
        .move_circle(mv.x, mv.z, -s * r, c * r, radius.min(AVATAR_RADIUS))
}

/// Draws entry `i` of avatar `a` into its pool slot, next to the owner.
fn sketch(w: &mut ZoneWorld, a: usize, i: usize) {
    let Some(kind) = w.pets.owners[a].roster[i].kind else {
        return;
    };
    if def(w, kind).is_none() || orders::held(w, a, i) {
        return;
    }
    let bond = w.pets.owners[a]
        .bonds
        .get(kind.index())
        .map_or(1, |b| b.level);
    let restore = w.pets.owners[a].roster[i].restore_hp;
    spawn_body(w, a, Pets::slot_of(a, i), kind, i, bond, restore);
    let e = &mut w.pets.owners[a].roster[i];
    e.respawn = 0;
    e.restore_hp = 1.0;
}

/// Puts a body of `kind` of avatar `a` into pool slot `p` behind it, in formation place `i`,
/// with `restore` of its life.
pub(super) fn spawn_body(
    w: &mut ZoneWorld,
    a: usize,
    p: usize,
    kind: PetId,
    i: usize,
    bond: u8,
    restore: f32,
) {
    appear(w, a, i, p, kind, bond, None, restore, None);
}

/// Puts a new `kind` into pool slot `p`, formation place `i`, with `hp_frac` of its life; at
/// `at`, or else beside its owner.
#[allow(clippy::too_many_arguments)]
fn appear(
    w: &mut ZoneWorld,
    a: usize,
    i: usize,
    p: usize,
    kind: PetId,
    bond: u8,
    soldier: Option<Soldier>,
    hp_frac: f32,
    at: Option<(f32, f32)>,
) {
    let Some(d) = def(w, kind) else {
        return;
    };
    let (x, z) = at.unwrap_or_else(|| beside(w, a, i, 1.6, d.radius));
    let generation = w.pets.list[p].generation.wrapping_add(1);
    let radius = d.radius * d.scale.max(0.5) * orders::bulk(w, a, kind);
    w.pets.list[p] = Pet {
        used: true,
        generation,
        owner: a as u16,
        kind,
        bond,
        x,
        z,
        yaw: w.avatars.mv[a].yaw,
        radius,
        hp: 1.0,
        max_hp: 1.0,
        cd: 0.4,
        soldier,
        ..Pet::EMPTY
    };
    if let Some(n) = numbers(w, a, p, kind) {
        let x = &mut w.pets.list[p];
        x.max_hp = n.max_hp;
        x.hp = (n.max_hp * hp_frac).max(1.0);
    }
    orders::joined(w, p);
    w.events.push(
        ZoneEvent::new(ZoneEventKind::PetSummoned, a as u16, p as u16)
            .at(x, z)
            .value(u32::from(kind.0)),
    );
}

// ---------------------------------------------------------------------------------------------
// Sketch soldiers (#189)

/// The pool slot a new soldier of `kind` from `source` takes. Under a cap (`source` other than
/// [`DraftSource::Extra`]) with `cap` of its kind and source out, the one nearest its fade is
/// drawn again. Else a free slot, then a corpse; a skill's soldier then takes a weak one's
/// place, or last the place of its own kind of draft nearest its fade. `None`: no room.
fn draft_slot(
    w: &ZoneWorld,
    a: usize,
    kind: PetId,
    cap: usize,
    source: DraftSource,
) -> Option<usize> {
    let slots = || (0..SKETCH_SLOTS).map(|j| w.pets.sketch_slot(a, j));
    let live = |p: usize, from: DraftSource| {
        let x = &w.pets.list[p];
        x.soldier.filter(|s| x.live() && s.source == from)
    };
    let oldest = |from: DraftSource, of: Option<PetId>| {
        slots()
            .filter_map(|p| {
                let s = live(p, from)?;
                of.is_none_or(|k| w.pets.list[p].kind == k)
                    .then_some((s.left, p))
            })
            .min()
            .map(|(_, p)| p)
    };
    if source != DraftSource::Extra {
        let same = slots()
            .filter(|&p| live(p, source).is_some() && w.pets.list[p].kind == kind)
            .count();
        if same >= cap {
            return oldest(source, Some(kind));
        }
    }
    slots()
        .find(|&p| !w.pets.list[p].used)
        .or_else(|| slots().find(|&p| w.pets.list[p].dead))
        .or_else(|| {
            (source != DraftSource::Aspect)
                .then(|| oldest(DraftSource::Aspect, None).or_else(|| oldest(source, None)))
                .flatten()
        })
}

/// Draws `count` sketch soldiers of `kind` for avatar `a`, as `soldier`, for `seconds` (0: the
/// kind's `fade`), at most `cap` of the kind from this source (a draft outside the cap takes
/// none). They appear at `at`, or else beside the avatar.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draft(
    w: &mut ZoneWorld,
    a: usize,
    kind: PetId,
    count: u32,
    cap: usize,
    seconds: f32,
    soldier: Soldier,
    at: Option<(f32, f32)>,
) {
    let guest = soldier.source == DraftSource::Guest;
    let Some(d) = def(w, kind).filter(|d| d.pool == PetPool::Sketch || guest) else {
        return;
    };
    if !w.avatars.used.get(a).copied().unwrap_or(false) || w.avatars.life[a].dead {
        return;
    }
    let seconds = if seconds > 0.0 { seconds } else { d.fade };
    let left = skills::ticks(w, seconds).max(1) as u32;
    for _ in 0..count.min(SKETCH_SLOTS as u32) {
        let Some(p) = draft_slot(w, a, kind, cap, soldier.source) else {
            return;
        };
        despawn(w, p);
        let i = PET_SLOTS + (p - w.pets.sketch_slot(a, 0));
        appear(
            w,
            a,
            i,
            p,
            kind,
            1,
            Some(Soldier { left, ..soldier }),
            1.0,
            at,
        );
    }
    super::switches::clamp_resource(w, a);
}

// ---------------------------------------------------------------------------------------------
// Skills

/// A `summon` skill: sketch `count` of `kind`. A kind at its cap re-sketches its weakest; a
/// full roster gives up its oldest entry of another kind.
pub(crate) fn summon(w: &mut ZoneWorld, a: usize, kind: PetId, count: u32) {
    let Some(d) = def(w, kind) else {
        return;
    };
    let cap = usize::from(d.cap).min(PET_SLOTS);
    let open = slots(w, a);
    let count = orders::make_room(w, a, kind, count);
    for _ in 0..count.min(PET_SLOTS as u32) {
        let o = &w.pets.owners[a];
        let same: usize = o.roster[..open]
            .iter()
            .filter(|e| e.kind == Some(kind))
            .count();
        let pick = if same >= cap {
            // The weakest of this kind (a fallen one first).
            (0..open)
                .filter(|&i| o.roster[i].kind == Some(kind))
                .min_by(|&x, &y| {
                    let hx = frac_of(w, Pets::slot_of(a, x));
                    let hy = frac_of(w, Pets::slot_of(a, y));
                    hx.total_cmp(&hy)
                })
        } else if let Some(i) = (0..open).find(|&i| o.roster[i].kind.is_none()) {
            Some(i)
        } else {
            (0..open)
                .filter(|&i| o.roster[i].kind != Some(kind))
                .min_by_key(|&i| o.roster[i].born)
        };
        let Some(i) = pick else {
            return;
        };
        despawn(w, Pets::slot_of(a, i));
        w.pets.owners[a].roster[i] = RosterEntry {
            kind: Some(kind),
            respawn: 0,
            town: 0,
            born: w.tick,
            restore_hp: 1.0,
        };
        sketch(w, a, i);
    }
}

fn frac_of(w: &ZoneWorld, p: usize) -> f32 {
    let x = &w.pets.list[p];
    if x.live() {
        x.hp / x.max_hp.max(1.0)
    } else {
        -1.0
    }
}

/// A `command` skill or a HUD order. `focus` is the cast's target (`Attack`).
pub(crate) fn order(w: &mut ZoneWorld, a: usize, order: PetOrder, focus: Option<MonsterRef>) {
    if order == PetOrder::Town {
        if w.pets.owners[a].roster.iter().any(|e| e.town > 0) || !vendors::has_junk(w, a) {
            return;
        }
        let Some(i) = (0..PET_SLOTS).find(|&i| w.pets.list[Pets::slot_of(a, i)].live()) else {
            return;
        };
        let p = Pets::slot_of(a, i);
        let pet = w.pets.list[p];
        let hp_frac = (pet.hp / pet.max_hp.max(1.0)).clamp(0.01, 1.0);
        let ticks = skills::ticks(w, TOWN_TIME).max(1) as u32;
        w.pets.owners[a].roster[i].restore_hp = hp_frac;
        w.pets.owners[a].roster[i].town = ticks;
        despawn(w, p);
        w.events.push(
            ZoneEvent::new(ZoneEventKind::PetOrder, a as u16, NONE)
                .at(w.avatars.mv[a].x, w.avatars.mv[a].z)
                .value(order as u32),
        );
        return;
    }
    let o = &mut w.pets.owners[a];
    o.order = order;
    match order {
        PetOrder::Attack => {
            o.focus = focus.or(w.avatars.act[a].target);
            let f = o.focus;
            for i in 0..POOL_PER_AVATAR {
                let p = w.pets.owned_slot(a, i);
                let x = &mut w.pets.list[p];
                if x.live()
                    && let Some(t) = f
                {
                    x.target = PetTarget::Monster(t);
                    x.state = PetState::Chase;
                }
            }
        }
        PetOrder::Guard | PetOrder::Heel => {
            o.focus = None;
            for i in 0..POOL_PER_AVATAR {
                let p = w.pets.owned_slot(a, i);
                let x = &mut w.pets.list[p];
                if x.live() {
                    x.target = PetTarget::None;
                    x.action = false;
                    if order == PetOrder::Heel {
                        x.state = PetState::Return;
                    }
                }
            }
        }
        PetOrder::Town => {}
    }
    w.events.push(
        ZoneEvent::new(ZoneEventKind::PetOrder, a as u16, NONE)
            .at(w.avatars.mv[a].x, w.avatars.mv[a].z)
            .value(order as u32),
    );
}

/// Latches a HUD order for the next tick.
pub(crate) fn want_order(w: &mut ZoneWorld, a: usize, o: PetOrder) {
    if let Some(x) = w.pets.owners.get_mut(a) {
        x.wanted = Some(o);
    }
}

/// Heals every live companion of `a` by `pct` of its life; with `barrier_pct`, a barrier.
pub(crate) fn mend_all(w: &mut ZoneWorld, a: usize, pct: f32, barrier_pct: f32, barrier_s: f32) {
    let heal_mul = w.avatars.build[a].derived.healing;
    for i in 0..PET_SLOTS {
        let x = &mut w.pets.list[Pets::slot_of(a, i)];
        if !x.live() {
            continue;
        }
        if pct > 0.0 {
            x.hp = (x.hp + x.max_hp * pct * heal_mul).min(x.max_hp);
        }
        if barrier_pct > 0.0 {
            x.barrier = x.barrier.max(x.max_hp * barrier_pct);
            x.barrier_t = x.barrier_t.max(barrier_s.max(1.0));
        }
    }
}

/// Monster `m` fights companion `p`, which taunted it.
pub(crate) fn taunted_to(w: &mut ZoneWorld, m: usize, p: usize) -> Option<(f32, f32, f32)> {
    let pet = w.pets.list.get(p).copied()?;
    let ai = &mut w.monsters.ai[m];
    ai.pet = p as u16 + 1;
    ai.pet_gen = pet.generation;
    Some((pet.x, pet.z, pet.radius))
}

/// Draws live companion `p` (pool slot `i` of avatar `a`) again at its owner's side.
fn redraw_at_side(w: &mut ZoneWorld, a: usize, i: usize, p: usize) {
    let (x, z) = beside(w, a, i, 1.6, w.pets.list[p].radius);
    let q = &mut w.pets.list[p];
    q.x = x;
    q.z = z;
    q.target = PetTarget::None;
    q.state = PetState::Follow;
    q.action = false;
    forget_pet(w, p);
}

/// Every live companion of `a` jumps to its side (`recall`). With `taunt` seconds, the foes
/// within `radius` of where one arrives attack that companion.
pub(crate) fn recall(w: &mut ZoneWorld, a: usize, taunt: f32, radius: f32) {
    for i in 0..POOL_PER_AVATAR {
        let p = w.pets.owned_slot(a, i);
        if !w.pets.list[p].live() {
            continue;
        }
        redraw_at_side(w, a, i, p);
        if taunt <= 0.0 {
            continue;
        }
        let pet = w.pets.list[p];
        for m in 0..w.monsters.used.len() {
            if behaviors::near(w, a as u16, m, pet.x, pet.z, radius) {
                status::taunt(w, m, a as u16, Some(p), taunt);
            }
        }
    }
}

/// Sketches every fallen companion of `a` at once (Redraw, Crowded Margin).
pub(crate) fn revive_all(w: &mut ZoneWorld, a: usize) {
    for i in 0..slots(w, a) {
        let e = w.pets.owners[a].roster[i];
        if e.kind.is_some() && e.town == 0 && !w.pets.list[Pets::slot_of(a, i)].live() {
            sketch(w, a, i);
        }
    }
}

/// A timed boost (`solo`: the first live companion only).
pub(crate) fn boost(w: &mut ZoneWorld, a: usize, more: f32, haste: f32, seconds: f32, solo: bool) {
    if seconds <= 0.0 {
        return;
    }
    let o = &mut w.pets.owners[a];
    let b = if solo { &mut o.solo } else { &mut o.boost };
    b.more = b.more.max(more);
    b.haste = b.haste.max(haste);
    b.left = b.left.max(seconds);
}

/// Sic's rush on every companion: `haste` attack speed, and with `slow` a slow on their hits.
pub(crate) fn rush(
    w: &mut ZoneWorld,
    a: usize,
    haste: f32,
    slow: f32,
    slow_dur: f32,
    seconds: f32,
) {
    if seconds <= 0.0 {
        return;
    }
    let r = &mut w.pets.owners[a].rush;
    r.haste = r.haste.max(haste);
    r.slow = r.slow.max(slow);
    r.slow_dur = r.slow_dur.max(slow_dur);
    r.left = r.left.max(seconds);
}

// ---------------------------------------------------------------------------------------------
// Call and Answer (#263)

/// Makes monster `m` avatar `a`'s Pointed foe for `seconds`: every companion switches to it,
/// hits it [`POINTED_MORE`] harder and earns [`POINTED_RAPPORT`] more resource a hit.
pub(crate) fn point(w: &mut ZoneWorld, a: usize, m: usize, seconds: f32) {
    if seconds <= 0.0 {
        return;
    }
    let Some(r) = w.monster_ref(m as u16) else {
        return;
    };
    let id = w.keys.s.pointed;
    let o = &mut w.pets.owners[a];
    let old = o.point;
    if old == Some(r) {
        o.point_t = o.point_t.max(seconds);
    } else {
        o.point = Some(r);
        o.point_t = seconds;
    }
    // One Pointed foe an owner: the mark leaves the last one, unless another Tamer set it since.
    if let Some(old) = old.filter(|&t| t != r && monster_ref_live(w, t)) {
        let list = &mut w.monsters.statuses[usize::from(old.slot)];
        if list.get(id).is_some_and(|s| s.src == Some(a as u16)) {
            list.remove(id);
        }
    }
    status::apply_monster(w, m, id, seconds, 0.0, 1, Some(a as u16));
    let again = skills::ticks(w, POINT_RETOLD);
    if old != Some(r) || w.tick >= w.pets.owners[a].point_told + again {
        w.pets.owners[a].point_told = w.tick;
        let at = w.monsters.pos[m];
        w.events.push(
            ZoneEvent::new(ZoneEventKind::PackSign, a as u16, m as u16)
                .at(at.x, at.z)
                .ab(w.pets.owners[a].point_t, 0.0)
                .value(pack_sign::POINT),
        );
    }
}

/// Monster `m` is avatar `a`'s Pointed foe.
pub(crate) fn pointed(w: &ZoneWorld, a: usize, m: usize) -> bool {
    let o = &w.pets.owners[a];
    o.point_t > 0.0
        && o.point
            .is_some_and(|r| usize::from(r.slot) == m && monster_ref_live(w, r))
}

/// The Pointed foe pet `p` of owner `a` goes for: while it may fight at all, and the foe is in
/// the order's reach of the owner.
pub(super) fn pointed_target(w: &ZoneWorld, a: usize, p: usize) -> Option<MonsterRef> {
    let o = &w.pets.owners[a];
    if w.pets.is_companion(p) || !matches!(o.order, PetOrder::Attack | PetOrder::Guard) {
        return None;
    }
    let range = if o.order == PetOrder::Guard {
        GUARD
    } else {
        ASSIST
    };
    o.point.filter(|&t| {
        o.point_t > 0.0 && monster_ok(w, a, t) && {
            let mp = &w.monsters.pos[t.slot as usize];
            near_owner(w, a, mp.x, mp.z, range)
        }
    })
}

/// Pack Leader (`commandThrift`): a cast's `cost` is this much less per companion out.
pub(crate) fn thrift(w: &ZoneWorld, a: usize, params: &mut CompiledParams, cost: ParamId) {
    let per = owner_stat(w, a, StatId::CommandThrift);
    let base = params.get(cost).unwrap_or(0.0);
    if per > 0.0 && base > 0.0 {
        let less = (per * live_count(w, a) as f32).min(0.9);
        params.set(cost, base * (1.0 - less));
    }
}

/// Companions and sketch soldiers of `a` that are out.
fn live_owned(w: &ZoneWorld, a: usize) -> usize {
    (0..POOL_PER_AVATAR)
        .filter(|&i| w.pets.list[w.pets.owned_slot(a, i)].live())
        .count()
}

/// A pounce (`command`, `order` 2) with no foe in its range or no companion to leap.
pub(crate) fn pounce_needs_target(
    w: &ZoneWorld,
    a: usize,
    def: &SkillDef,
    params: &CompiledParams,
    aim: &skills::Aim,
) -> bool {
    let k = w.skills.keys;
    if def.behavior != Behavior::Command
        || !(1.5..2.5).contains(&params.get(k.order).unwrap_or(0.0))
    {
        return false;
    }
    let Some(t) = aim.target.filter(|&t| monster_ok(w, a, t)) else {
        return true;
    };
    let m = t.slot as usize;
    let mp = &w.monsters.pos[m];
    let reach = def.range + w.monsters.info[m].radius + 1.0;
    !near_owner(w, a, mp.x, mp.z, reach) || live_owned(w, a) == 0
}

/// Starts the strike animation of companion `p`, for a blow that has already landed.
pub(super) fn show_strike(w: &mut ZoneWorld, p: usize, d: &PetDef, haste: f32) {
    let x = &mut w.pets.list[p];
    if !x.action {
        x.action = true;
        x.struck = true;
        x.action_t = 0.0;
        x.action_dur = (d.attack_time / haste.max(0.3)).max(0.15);
    }
}

/// Pounce: every companion and soldier leaps to monster `m` and strikes it for `coef` of a hit,
/// `pile_on` more for each one beside the first. A kind with `pounceStun` stuns it.
pub(crate) fn pounce(w: &mut ZoneWorld, a: usize, t: MonsterRef, coef: f32, pile_on: f32) {
    order(w, a, PetOrder::Attack, Some(t));
    let count = live_owned(w, a);
    if count == 0 {
        return;
    }
    let mult = coef * (1.0 + pile_on * (count - 1) as f32);
    let m = t.slot as usize;
    let mut j = 0;
    for i in 0..POOL_PER_AVATAR {
        let p = w.pets.owned_slot(a, i);
        let pet = w.pets.list[p];
        if !pet.live() || !monster_ok(w, a, t) {
            continue;
        }
        let (Some(d), Some(n)) = (def(w, pet.kind), numbers(w, a, p, pet.kind)) else {
            continue;
        };
        // Around the foe, evenly, each at its own side of it.
        let (s, c) = sin_cos(core::f32::consts::TAU * j as f32 / count as f32);
        j += 1;
        let mp = w.monsters.pos[m];
        let off = w.monsters.info[m].radius + pet.radius + 0.2;
        let (nx, nz) =
            w.terrain
                .move_circle(mp.x, mp.z, c * off, s * off, pet.radius.min(AVATAR_RADIUS));
        let x = &mut w.pets.list[p];
        x.x = nx;
        x.z = nz;
        x.yaw = yaw_from_dir(mp.x - nx, mp.z - nz);
        x.target = PetTarget::Monster(t);
        x.state = PetState::Chase;
        x.action = false;
        show_strike(w, p, d, n.haste);
        strike_monster(w, p, a, m, &n, d.element, mult);
        let stun = kind_param(w, a, pet.kind, w.skills.keys.pounce_stun);
        if stun > 0.0 && monster_ok(w, a, t) {
            let id = w.keys.s.stun;
            status::apply_monster(w, m, id, stun, 0.0, 1, Some(a as u16));
        }
    }
}

/// `petStrike` (Whipcrack): each companion and soldier with a struck foe in its reach (the
/// first one before the nearest) strikes it for `coef` of a hit. Returns how many struck.
pub(crate) fn pet_strike(
    w: &mut ZoneWorld,
    a: usize,
    struck: &behaviors::MonsterSet,
    first: usize,
    coef: f32,
) -> u32 {
    let mut count = 0;
    for i in 0..POOL_PER_AVATAR {
        let p = w.pets.owned_slot(a, i);
        let pet = w.pets.list[p];
        if !pet.live() {
            continue;
        }
        let (Some(d), Some(n)) = (def(w, pet.kind), numbers(w, a, p, pet.kind)) else {
            continue;
        };
        let reach = range_of(d, &pet) + pet.radius + PET_STRIKE_SLACK;
        // The squared distance to a struck foe in this one's reach.
        let in_reach = |w: &ZoneWorld, m: usize| {
            if !struck.has(m) || !skills::foe(w, a as u16, m) {
                return None;
            }
            let mp = &w.monsters.pos[m];
            let d2 = len2(mp.x - pet.x, mp.z - pet.z);
            let r = reach + w.monsters.info[m].radius;
            (d2 <= r * r).then_some(d2)
        };
        let target = if in_reach(w, first).is_some() {
            Some(first)
        } else {
            let mut best = None;
            let mut best_d = f32::MAX;
            for m in 0..w.monsters.used.len() {
                if let Some(d2) = in_reach(w, m)
                    && d2 < best_d
                {
                    best = Some(m);
                    best_d = d2;
                }
            }
            best
        };
        let Some(m) = target else {
            continue;
        };
        let mp = w.monsters.pos[m];
        w.pets.list[p].yaw = yaw_from_dir(mp.x - pet.x, mp.z - pet.z);
        show_strike(w, p, d, n.haste);
        strike_monster(w, p, a, m, &n, d.element, coef);
        count += 1;
    }
    count
}

/// `petFollow` on a leap (Bound): every companion and soldier lands at the owner's side. Unlike
/// a recall it keeps the foes it holds.
pub(crate) fn follow_leap(w: &mut ZoneWorld, a: usize) {
    for i in 0..POOL_PER_AVATAR {
        let p = w.pets.owned_slot(a, i);
        let pet = w.pets.list[p];
        if !pet.live() {
            continue;
        }
        let (x, z) = beside(w, a, i, 1.6, pet.radius);
        let q = &mut w.pets.list[p];
        q.x = x;
        q.z = z;
        q.state = if q.target == PetTarget::None {
            PetState::Follow
        } else {
            PetState::Chase
        };
        q.action = false;
    }
}

/// Records a hit on monster `m` by the owner, or with `by_pet` by a companion. True when the
/// other side hit it within [`TANDEM_WINDOW`]: both marks are spent on a Tandem strike.
pub(crate) fn tandem_mark(w: &mut ZoneWorld, a: usize, m: usize, by_pet: bool) -> bool {
    let Some(r) = w.monster_ref(m as u16) else {
        return false;
    };
    let o = &mut w.pets.owners[a];
    let (mine, other) = if by_pet {
        (&mut o.pet_marks, &mut o.own_marks)
    } else {
        (&mut o.own_marks, &mut o.pet_marks)
    };
    if let Some(x) = other.iter_mut().find(|x| x.foe == Some(r)) {
        *x = TandemMark::default();
        if let Some(y) = mine.iter_mut().find(|y| y.foe == Some(r)) {
            *y = TandemMark::default();
        }
        return true;
    }
    // This foe's mark again, else the one that runs out first.
    let slot = mine
        .iter()
        .position(|x| x.foe == Some(r))
        .or_else(|| (0..TANDEM_MARKS).min_by(|&x, &y| mine[x].left.total_cmp(&mine[y].left)));
    if let Some(i) = slot {
        mine[i] = TandemMark {
            foe: Some(r),
            left: TANDEM_WINDOW,
        };
    }
    false
}

// ---------------------------------------------------------------------------------------------
// Damage

/// `PetHurt` from a monster (`src` its slot) or an avatar (`FROM_AVATAR`).
pub(super) fn hurt(w: &mut ZoneWorld, p: usize, amount: u32, src: u16, flags: u8, el: Element) {
    let pet = w.pets.list[p];
    if !pet.live() {
        return;
    }
    let mut amount = amount as f32;
    let x = &mut w.pets.list[p];
    let mut soak = 0.0;
    if x.barrier > 0.0 {
        soak = x.barrier.min(amount);
        x.barrier -= soak;
        amount -= soak;
    }
    w.events.push(
        ZoneEvent::new(ZoneEventKind::PetHurt, src, p as u16)
            .at(pet.x, pet.z)
            .value(amount as u32)
            .ab(combat::element_index(el), soak)
            .flags(flags),
    );
    if orders::shared_hurt(w, p, amount) {
        return;
    }
    let x = &mut w.pets.list[p];
    x.hp = (x.hp - amount).max(0.0);
    if x.hp <= 0.0 {
        fall(w, p, true);
    }
}

fn defender(w: &ZoneWorld, p: usize, distance: f32) -> DefenderView<'static> {
    let x = &w.pets.list[p];
    let level = w.avatars.sheet.get(x.owner as usize).map_or(1, |s| s.level);
    let armor = numbers(w, x.owner as usize, p, x.kind).map_or(0.0, |n| n.armor);
    let mut resist = ElementResists::default();
    if let Some(b) = w.avatars.build.get(x.owner as usize) {
        for &e in Element::ALL {
            resist.set(e, b.derived.resist.get(e) * RESIST_SHARE);
        }
    }
    DefenderView {
        level,
        armor,
        resist,
        taken: 1.0,
        dodge: 0.0,
        block: 0.0,
        statuses: &[],
        hp_frac: x.hp / x.max_hp.max(1.0),
        elite: false,
        is_player: false,
        distance,
    }
}

/// The monster basic attack on pet `p` (`maul` when its target is a companion).
pub(crate) fn maul(w: &mut ZoneWorld, m: usize, p: usize) {
    if p >= w.pets.list.len() || !w.pets.list[p].live() {
        return;
    }
    let s = combat::striker(w, m);
    let pet = w.pets.list[p];
    let range =
        w.db.monsters
            .get(w.monsters.info[m].def.index())
            .map_or(1.0, |d| d.range);
    let reach = range + w.monsters.info[m].radius + pet.radius + 0.4;
    let distance = sqrt(len2(pet.x - s.x, pet.z - s.z));
    if distance > reach || combat::blinded(w, m) {
        return;
    }
    let night = 1.0 + 0.2 * w.night;
    let roll = 0.85 + w.rng_combat.next_f32() * 0.3;
    let res = {
        let att = AttackerView {
            level: s.level,
            totals: None,
            main_mult: 1.0,
            crit_chance: 0.0,
            crit_mult: 1.0,
            hp_frac: s.hp_frac,
            is_player: false,
        };
        let dv = defender(w, p, distance);
        let spec = HitSpec::new(s.atk * night * roll, Element::Physical, &[], false);
        resolve_hit(w.db, &att, &dv, &spec, &mut w.rng_combat)
    };
    let (el, flags) = (Element::Physical, event_flags::FROM_MONSTER);
    let amount = tether::share_pet(w, p, res.amount, m as u16, el, flags);
    hurt(w, p, amount, m as u16, flags, el);
}

/// A companion monsters may hit: alive, its owner outside a safe area, and the monster (when it
/// is still alive) not another avatar's quest spawn.
pub(crate) fn fair(w: &ZoneWorld, p: usize, m: u16) -> bool {
    let Some(x) = w.pets.list.get(p).filter(|x| x.live()) else {
        return false;
    };
    let o = x.owner as usize;
    o < w.avatars.used.len()
        && !w.avatars.life[o].safe
        && (m == NONE
            || (usize::from(m) < w.monsters.used.len()
                && w.monsters.used[usize::from(m)]
                && crate::zone::systems::may_engage(w, usize::from(m), o)))
}

/// A monster hit on pet `p` from striker `s` (a special's area or charge, a cloud tick, a shot):
/// resolved against the companion's armor. True when it landed.
pub(crate) fn hurt_by_monster(
    w: &mut ZoneWorld,
    s: combat::Striker,
    p: usize,
    mult: f32,
    quiet: bool,
    el: Element,
) -> bool {
    if !fair(w, p, s.slot) {
        return false;
    }
    let pet = w.pets.list[p];
    let distance = sqrt(len2(pet.x - s.x, pet.z - s.z));
    let night = 1.0 + 0.2 * w.night;
    let roll = 0.85 + w.rng_combat.next_f32() * 0.3;
    let res = {
        let att = AttackerView {
            level: s.level,
            totals: None,
            main_mult: 1.0,
            crit_chance: 0.0,
            crit_mult: 1.0,
            hp_frac: s.hp_frac,
            is_player: false,
        };
        let dv = defender(w, p, distance);
        let spec = HitSpec::new(s.atk * mult * night * roll, el, &[], false);
        resolve_hit(w.db, &att, &dv, &spec, &mut w.rng_combat)
    };
    let mut flags = event_flags::FROM_MONSTER;
    if quiet {
        flags |= event_flags::QUIET;
    }
    // A cloud tick (`quiet`) is no blow to share.
    let amount = if quiet {
        res.amount
    } else {
        tether::share_pet(w, p, res.amount, s.slot, el, flags)
    };
    hurt(w, p, amount, s.slot, flags, el);
    true
}

/// Every companion monsters may hit within `r` of `(x, z)` (a special's area, a cloud tick).
#[allow(clippy::too_many_arguments)]
pub(crate) fn area_hit(
    w: &mut ZoneWorld,
    s: combat::Striker,
    x: f32,
    z: f32,
    r: f32,
    mult: f32,
    quiet: bool,
    el: Element,
    sector: Option<Sector>,
) {
    for p in 0..w.pets.list.len() {
        let pet = &w.pets.list[p];
        if !pet.live() {
            continue;
        }
        let reach = r + pet.radius;
        let (dx, dz) = (pet.x - x, pet.z - z);
        if len2(dx, dz) < reach * reach && sector.is_none_or(|c| c.holds(dx, dz)) {
            hurt_by_monster(w, s, p, mult, quiet, el);
        }
    }
}

/// The first companion monsters may hit within `r` of `(x, z)` (a charge, a shot), or `None`.
pub(crate) fn first_within(w: &ZoneWorld, x: f32, z: f32, r: f32, m: u16) -> Option<usize> {
    (0..w.pets.list.len()).find(|&p| {
        let pet = &w.pets.list[p];
        let reach = r + pet.radius;
        pet.live() && len2(pet.x - x, pet.z - z) < reach * reach && fair(w, p, m)
    })
}

/// One hit of avatar `a`'s skill on enemy companion `p` (PvP): damage only.
pub(crate) fn hit_by_avatar(w: &mut ZoneWorld, a: usize, p: usize, base: f32, el: Element) {
    let pet = w.pets.list[p];
    // A story companion takes no part in player fights, either way.
    if base <= 0.0
        || !pet.live()
        || w.pets.is_companion(p)
        || !pvp::can_damage(w, a, pet.owner as usize)
    {
        return;
    }
    let mv = w.avatars.mv[a];
    let distance = sqrt(len2(pet.x - mv.x, pet.z - mv.z));
    let res = {
        let b = &w.avatars.build[a];
        let att = AttackerView {
            level: w.avatars.sheet[a].level,
            totals: Some(&b.totals),
            main_mult: b.derived.main_mult,
            crit_chance: b.derived.crit_chance,
            crit_mult: b.derived.crit_mult,
            hp_frac: 1.0,
            is_player: true,
        };
        let dv = defender(w, p, distance);
        let base = base * scrapers::share(w, a, pet.owner as usize);
        let spec = HitSpec::new(base, el, &[], true);
        resolve_hit(w.db, &att, &dv, &spec, &mut w.rng_combat)
    };
    note_foe(w, pet.owner as usize, a as u16);
    let flags = event_flags::FROM_AVATAR;
    let amount = tether::share_pet(w, p, res.amount, a as u16, el, flags);
    hurt(w, p, amount, a as u16, flags, el);
}

/// Avatars `a` and `b` traded blows: each one's companions may answer the other.
pub(crate) fn note_foe(w: &mut ZoneWorld, a: usize, b: u16) {
    if let Some(o) = w.pets.owners.get_mut(a) {
        o.foe = b;
        o.foe_t = FOE_MEMORY;
    }
}

/// Pet `p` of owner `a` hits monster `m`: the shared minion hit ([`minions`]), with the owner's
/// totals, crit, Marked and a share of its weapon.
/// Returns the hit's base, for the cleave and the pierce.
fn strike_monster(
    w: &mut ZoneWorld,
    p: usize,
    a: usize,
    m: usize,
    n: &PetNumbers,
    el: Element,
    mult: f32,
) -> f32 {
    let roll = 0.9 + w.rng_combat.next_f32() * 0.2;
    let base = minions::base(w, a, n.damage * roll, n.weapon) * mult;
    hit_monster(w, p, a, m, base, el, n.damage * 0.1, true);
    base
}

/// One minion hit of pet `p` of owner `a` on monster `m` with base `base`; a poison hit leaves
/// `poison` a second. With `threat`, the companion draws the monster's threat onto itself.
#[allow(clippy::too_many_arguments)]
fn hit_monster(
    w: &mut ZoneWorld,
    p: usize,
    a: usize,
    m: usize,
    base: f32,
    el: Element,
    poison: f32,
    threat: bool,
) {
    let pet = w.pets.list[p];
    let mp = w.monsters.pos[m];
    let distance = sqrt(len2(mp.x - pet.x, mp.z - pet.z));
    let hp_frac = pet.hp / pet.max_hp.max(1.0);
    let keeper = !w.pets.is_companion(p);
    let on_point = keeper && pointed(w, a, m);
    let base = if on_point {
        base * (1.0 + POINTED_MORE)
    } else {
        base
    };
    let base = if keeper {
        base * orders::hit_mul(w, a)
    } else {
        base
    };
    let res = minions::hit_monster(w, a, m, base, el, hp_frac, distance);
    if threat {
        let taunt =
            def(w, pet.kind).map_or(1.0, |d| d.taunt) * pet.soldier.map_or(1.0, |s| s.threat);
        // The companion draws threat onto itself; the owner gets the credit (xp, loot, quests).
        let ai = &mut w.monsters.ai[m];
        let tag = p as u16 + 1;
        if ai.pet == tag {
            ai.pet_threat += res.amount as f32 * taunt;
        } else if res.amount as f32 * taunt >= ai.pet_threat {
            ai.pet = tag;
            ai.pet_gen = pet.generation;
            ai.pet_threat = res.amount as f32 * taunt;
        }
    }
    let mut flags = if res.crit { event_flags::CRIT } else { 0 };
    if !keeper {
        flags |= event_flags::BY_COMPANION;
    }
    combat::damage_monster(w, m, res.amount, Some(a as u16), el, flags);
    // `on_pet_hit` is for the companions a class keeps, not for the story companion.
    if res.amount > 0 && keeper {
        resource::pet_hit(w, a, if on_point { POINTED_RAPPORT } else { 0.0 });
    }
    if el == Element::Poison && !w.monsters.life[m].dead {
        let k = w.keys.s.poison;
        status::apply_monster(w, m, k, 3.0, poison, 1, Some(a as u16));
    }
    if let Some(s) = pet.soldier
        && s.slow > 0.0
        && !w.monsters.life[m].dead
    {
        let k = w.keys.s.slow;
        status::apply_monster(w, m, k, s.slow_dur, s.slow, 1, Some(a as u16));
    }
    if !keeper {
        return;
    }
    // Heavy Ink: its bite holds the foe on it.
    if pet.soldier.is_none_or(|s| s.source == DraftSource::Guest) && !w.monsters.life[m].dead {
        let t = kind_param(w, a, pet.kind, w.keys.p.taunt);
        if t > 0.0 {
            status::taunt(w, m, a as u16, Some(p), t);
        }
    }
    // Hamstring: while Sic's rush lasts, their hits slow.
    let r = w.pets.owners[a].rush;
    if r.slow > 0.0 && !w.monsters.life[m].dead {
        let k = w.keys.s.slow;
        status::apply_monster(w, m, k, r.slow_dur, r.slow, 1, Some(a as u16));
    }
    // Great Beast: a lone companion's hits Point too.
    if pet.soldier.is_none()
        && !w.monsters.life[m].dead
        && owner_stat(w, a, StatId::SoloPoint) > 0.0
        && live_count(w, a) <= 1
    {
        point(w, a, m, POINT_SECONDS);
    }
    // Bonded Hand: the owner and a companion on one foe at once.
    if res.amount > 0 && !w.monsters.life[m].dead {
        let share = orders::tandem(w, a, m, true);
        if share > 0.0 {
            combat::tandem_strike(w, a, m, share);
        }
    }
}

/// A cleaving bite (#203): up to [`CLEAVE_MAX`] other foes within [`CLEAVE_RADIUS`] of the
/// target at `(x, z)` take `share` of the bite's base.
#[allow(clippy::too_many_arguments)]
fn cleave(
    w: &mut ZoneWorld,
    p: usize,
    a: usize,
    m: usize,
    (x, z): (f32, f32),
    base: f32,
    share: f32,
    n: &PetNumbers,
    el: Element,
) {
    let mut left = CLEAVE_MAX;
    for o in 0..w.monsters.used.len() {
        if left == 0 {
            break;
        }
        if o != m && behaviors::near(w, a as u16, o, x, z, CLEAVE_RADIUS) {
            hit_monster(w, p, a, o, base * share, el, n.damage * 0.1 * share, true);
            left -= 1;
        }
    }
}

/// A piercing shot (#203): it flies on from the target at `(x, z)`, away from the companion,
/// for [`PIERCE_LENGTH`]; the nearest [`PIERCE_MAX`] other foes in its lane take `share` of
/// its base.
#[allow(clippy::too_many_arguments)]
fn pierce(
    w: &mut ZoneWorld,
    p: usize,
    a: usize,
    m: usize,
    (x, z): (f32, f32),
    base: f32,
    share: f32,
    n: &PetNumbers,
    el: Element,
) {
    let pet = w.pets.list[p];
    let (dx, dz) = (x - pet.x, z - pet.z);
    let len = sqrt(len2(dx, dz));
    if len <= 1e-4 {
        return;
    }
    let (ux, uz) = (dx / len, dz / len);
    // The nearest foes along the lane, by distance past the target.
    let mut lane = [(NONE as usize, f32::MAX); PIERCE_MAX];
    for o in 0..w.monsters.used.len() {
        if o == m || !skills::foe(w, a as u16, o) {
            continue;
        }
        let q = &w.monsters.pos[o];
        let (ox, oz) = (q.x - x, q.z - z);
        let along = ox * ux + oz * uz;
        let side = (ox * uz - oz * ux).abs();
        let r = w.monsters.info[o].radius;
        if along <= 0.0 || along > PIERCE_LENGTH + r || side > PIERCE_WIDTH + r {
            continue;
        }
        if let Some(i) = (0..PIERCE_MAX).find(|&i| along < lane[i].1) {
            for j in (i + 1..PIERCE_MAX).rev() {
                lane[j] = lane[j - 1];
            }
            lane[i] = (o, along);
        }
    }
    for (o, along) in lane {
        if along < f32::MAX && skills::foe(w, a as u16, o) {
            hit_monster(w, p, a, o, base * share, el, n.damage * 0.1 * share, true);
        }
    }
}

/// Pet `p` of owner `a` hits avatar `b` (PvP, only while `a` may hurt `b`).
fn strike_avatar(w: &mut ZoneWorld, p: usize, a: usize, b: usize, n: &PetNumbers, el: Element) {
    let pet = w.pets.list[p];
    if !pvp::can_damage(w, a, b) {
        return;
    }
    let base = minions::base(w, a, n.damage, n.weapon) * w.db.pvp.pet * orders::hit_mul(w, a);
    let hp_frac = pet.hp / pet.max_hp.max(1.0);
    // A roster companion of a class with branches; the story companion hits as ever.
    let cap = if w.pets.is_companion(p) {
        u32::MAX
    } else {
        riders::companion_max(w, a, b)
    };
    pvp::pet_hit_avatar(w, a, b, base, el, pet.x, pet.z, hp_frac, cap);
}

/// A `mend` companion heals the most hurt of its owner and its kin in reach, if any is hurt.
fn mend(w: &mut ZoneWorld, p: usize, a: usize, n: &PetNumbers, reach: f32) -> bool {
    let pet = w.pets.list[p];
    let heal = n.damage * MEND_MUL * w.avatars.build[a].derived.healing;
    let mut best: Option<(bool, usize, f32)> = None;
    let l = &w.avatars.life[a];
    let mv = &w.avatars.mv[a];
    if !l.dead && l.max_hp > 0.0 && len2(mv.x - pet.x, mv.z - pet.z) <= reach * reach {
        let f = l.hp / l.max_hp;
        if f < 0.9 {
            best = Some((true, a, f));
        }
    }
    let kin = (0..PET_SLOTS)
        .map(|i| Pets::slot_of(a, i))
        .chain([w.pets.companion_slot(a)]);
    for q in kin {
        let x = &w.pets.list[q];
        if !x.live() || len2(x.x - pet.x, x.z - pet.z) > reach * reach {
            continue;
        }
        let f = x.hp / x.max_hp.max(1.0);
        if f < 0.9 && best.is_none_or(|b| f < b.2) {
            best = Some((false, q, f));
        }
    }
    let Some((avatar, who, _)) = best else {
        return false;
    };
    // A shielding mend (#203): a barrier of `shield` times the heal as well.
    let shield = heal * perk(w, a, pet.kind, PetPerk::Shield);
    let (tx, tz) = if avatar {
        combat::heal_avatar(w, who, heal, true);
        let max_hp = w.avatars.life[who].max_hp;
        if shield > 0.0 && max_hp > 0.0 {
            combat::barrier_avatar(w, who, shield / max_hp, SHIELD_SECONDS);
        }
        (w.avatars.mv[who].x, w.avatars.mv[who].z)
    } else {
        let x = &mut w.pets.list[who];
        x.hp = (x.hp + heal).min(x.max_hp);
        if shield > 0.0 {
            x.barrier = x.barrier.max(shield);
            x.barrier_t = x.barrier_t.max(SHIELD_SECONDS);
        }
        (x.x, x.z)
    };
    w.events.push(
        ZoneEvent::new(ZoneEventKind::PetMend, p as u16, NONE)
            .at(tx, tz)
            .value(heal.round() as u32),
    );
    true
}

// ---------------------------------------------------------------------------------------------
// Targets

/// A monster pet `p` of owner `a` may fight: a live foe of the owner.
#[inline]
pub(super) fn monster_ok(w: &ZoneWorld, a: usize, t: MonsterRef) -> bool {
    monster_ref_live(w, t) && skills::foe(w, a as u16, t.slot as usize)
}

fn near_owner(w: &ZoneWorld, a: usize, x: f32, z: f32, r: f32) -> bool {
    let mv = &w.avatars.mv[a];
    len2(mv.x - x, mv.z - z) <= r * r
}

/// Where target `t` stands and how wide it is, while it is still a valid target.
pub(super) fn target_pos(w: &ZoneWorld, a: usize, t: PetTarget) -> Option<(f32, f32, f32)> {
    match t {
        PetTarget::None => None,
        PetTarget::Monster(r) => monster_ok(w, a, r).then(|| {
            let p = &w.monsters.pos[r.slot as usize];
            (p.x, p.z, w.monsters.info[r.slot as usize].radius)
        }),
        PetTarget::Avatar(b) => {
            let o = &w.pets.owners[a];
            (o.foe == b && o.foe_t > 0.0 && pvp::can_damage(w, a, b as usize)).then(|| {
                let v = &w.avatars.mv[b as usize];
                (v.x, v.z, v.radius)
            })
        }
    }
}

/// A new target for pet `p` of owner `a`, by the order: the focus, the owner's target, the
/// owner's attacker, the pet's attacker, a PvP foe, then (attack order) a foe near the pet.
pub(super) fn pick(w: &ZoneWorld, a: usize, p: usize) -> PetTarget {
    let o = &w.pets.owners[a];
    let range = if o.order == PetOrder::Guard {
        GUARD
    } else {
        ASSIST
    };
    let ok = |t: MonsterRef| {
        monster_ok(w, a, t) && {
            let mp = &w.monsters.pos[t.slot as usize];
            near_owner(w, a, mp.x, mp.z, range)
        }
    };
    if let Some(t) = pointed_target(w, a, p) {
        return PetTarget::Monster(t);
    }
    if o.order == PetOrder::Attack {
        if let Some(t) = o.focus.filter(|&t| ok(t)) {
            return PetTarget::Monster(t);
        }
        if let Some(t) = w.avatars.act[a].target.filter(|&t| ok(t)) {
            return PetTarget::Monster(t);
        }
    }
    let att = w.pets.attacker[a];
    if att != NONE
        && let Some(t) = w.monster_ref(att).filter(|&t| ok(t))
    {
        return PetTarget::Monster(t);
    }
    // A monster already fighting this companion.
    let tag = p as u16 + 1;
    let pet = &w.pets.list[p];
    let mut best = None;
    let mut best_d = f32::MAX;
    for m in 0..w.monsters.used.len() {
        if !w.monsters.used[m] || w.monsters.life[m].dead {
            continue;
        }
        let mine = w.monsters.ai[m].pet == tag;
        let mp = &w.monsters.pos[m];
        let d = len2(mp.x - pet.x, mp.z - pet.z);
        let notice = o.order == PetOrder::Attack
            && d < NOTICE * NOTICE
            && w.monsters.ai[m].state != AiState::Idle;
        if (mine || notice)
            && d < best_d
            && let Some(t) = w.monster_ref(m as u16).filter(|&t| ok(t))
        {
            best = Some(t);
            best_d = d;
        }
    }
    if let Some(t) = best {
        return PetTarget::Monster(t);
    }
    if !w.pets.is_companion(p)
        && o.foe != NONE
        && o.foe_t > 0.0
        && pvp::can_damage(w, a, o.foe as usize)
    {
        let v = &w.avatars.mv[o.foe as usize];
        if near_owner(w, a, v.x, v.z, range) {
            return PetTarget::Avatar(o.foe);
        }
    }
    PetTarget::None
}

// ---------------------------------------------------------------------------------------------
// The tick

/// The nearest monster fighting each avatar (one pass over the monsters).
fn find_attackers(w: &mut ZoneWorld) {
    w.pets.attacker.fill(NONE);
    let n = w.pets.attacker.len();
    for m in 0..w.monsters.used.len() {
        if !w.monsters.used[m] || w.monsters.life[m].dead {
            continue;
        }
        let ai = &w.monsters.ai[m];
        let t = ai.target as usize;
        if ai.target == NONE
            || t >= n
            || !matches!(
                ai.state,
                AiState::Chase | AiState::Attack | AiState::Special
            )
        {
            continue;
        }
        let mp = &w.monsters.pos[m];
        let v = &w.avatars.mv[t];
        let d = len2(mp.x - v.x, mp.z - v.z);
        let cur = w.pets.attacker[t];
        let closer = cur == NONE || {
            let c = &w.monsters.pos[cur as usize];
            d < len2(c.x - v.x, c.z - v.z)
        };
        if closer {
            w.pets.attacker[t] = m as u16;
        }
    }
}

/// The companion system: orders, timers, roster upkeep, then every companion's AI.
pub fn run(w: &mut ZoneWorld) {
    let dt = w.dt;
    find_attackers(w);
    for a in 0..w.pets.owners.len() {
        if !w.avatars.used[a] {
            continue;
        }
        if let Some(o) = w.pets.owners[a].wanted.take()
            && !w.avatars.life[a].dead
        {
            order(w, a, o, None);
        }
        let o = &mut w.pets.owners[a];
        for b in [&mut o.boost, &mut o.solo] {
            b.left -= dt;
            if b.left <= 0.0 {
                *b = PetBoost::default();
            }
        }
        o.rush.left -= dt;
        if o.rush.left <= 0.0 {
            o.rush = PetRush::default();
        }
        o.point_t = (o.point_t - dt).max(0.0);
        for x in o.own_marks.iter_mut().chain(&mut o.pet_marks) {
            x.left -= dt;
            if x.left <= 0.0 {
                *x = TandemMark::default();
            }
        }
        o.foe_t = (o.foe_t - dt).max(0.0);
        if o.foe_t <= 0.0 {
            o.foe = NONE;
        }
        if o.focus.is_some_and(|t| !monster_ref_live(w, t)) {
            w.pets.owners[a].focus = None;
        }
        let o = &w.pets.owners[a];
        if o.point
            .is_some_and(|t| o.point_t <= 0.0 || !monster_ref_live(w, t))
        {
            let o = &mut w.pets.owners[a];
            o.point = None;
            o.point_t = 0.0;
        }
        orders::run(w, a);
        upkeep(w, a);
        formations::tick_volley(w, a);
        for i in 0..POOL_PER_AVATAR {
            let p = w.pets.owned_slot(a, i);
            if !w.pets.list[p].used {
                continue;
            }
            if w.pets.list[p].dead {
                w.pets.list[p].death_t += dt;
                if w.pets.list[p].death_t > CORPSE_TIME {
                    despawn(w, p);
                }
                continue;
            }
            if w.pets.list[p].soldier.is_some() {
                match formations::check_soldier_fade(w, a, p) {
                    formations::FadeOutcome::Keep => {}
                    formations::FadeOutcome::NormalFade => {
                        // Its time is up: it smudges away.
                        fall(w, p, true);
                        continue;
                    }
                    formations::FadeOutcome::RuleLost => {
                        despawn(w, p);
                        continue;
                    }
                }
            }
            step(w, a, i, p);
        }
    }
}

/// Entries past the build's slots wait on the bench; fallen companions count down and come back.
fn upkeep(w: &mut ZoneWorld, a: usize) {
    let open = slots(w, a);
    let owner_ok = !w.avatars.life[a].dead && !zones::leaving(w, a);
    for i in 0..PET_SLOTS {
        let p = Pets::slot_of(a, i);
        if i >= open {
            if w.pets.list[p].used {
                bench(w, a, i);
            }
            continue;
        }
        let e = w.pets.owners[a].roster[i];
        let Some(kind) = e.kind else {
            continue;
        };
        if w.pets.list[p].used {
            continue;
        }
        // Back from the bench: its kind may have been drawn into a lower entry meanwhile.
        let kin = w.pets.owners[a].roster[..i]
            .iter()
            .filter(|x| x.kind == Some(kind))
            .count();
        if def(w, kind).is_some_and(|d| kin >= usize::from(d.cap)) {
            w.pets.owners[a].roster[i] = RosterEntry::EMPTY;
            continue;
        }
        if e.town > 0 {
            if e.town > 1 {
                w.pets.owners[a].roster[i].town -= 1;
            } else if owner_ok {
                w.pets.owners[a].roster[i].town = 0;
                let (res, gold) = vendors::pet_sell_junk(w, a);
                if gold > 0 {
                    w.events.push(
                        ZoneEvent::new(ZoneEventKind::OpResult, a as u16, NONE)
                            .value(u32::from(vendors::VendorOp::SellJunk.code()))
                            .ab(gold as f32, 0.0)
                            .flags(res as u8),
                    );
                }
                sketch(w, a, i);
            }
            continue;
        }
        if e.respawn > 1 {
            w.pets.owners[a].roster[i].respawn -= 1;
        } else if owner_ok {
            sketch(w, a, i);
        }
    }
}

/// Takes the companion of entry `i` off the field without losing it: the build has no place for it
/// now (the points came back, or its branch keeps fewer). It comes back with the place.
fn bench(w: &mut ZoneWorld, a: usize, i: usize) {
    let p = Pets::slot_of(a, i);
    let x = w.pets.list[p];
    if x.live() {
        let e = &mut w.pets.owners[a].roster[i];
        e.respawn = 0;
        e.restore_hp = (x.hp / x.max_hp.max(1.0)).clamp(0.01, 1.0);
    }
    despawn(w, p);
}

/// A live sketch soldier of avatar `a` stands within `r` of `(x, z)`.
pub(crate) fn soldier_near(w: &ZoneWorld, a: usize, x: f32, z: f32, r: f32) -> bool {
    (0..SKETCH_SLOTS).any(|j| {
        let pet = &w.pets.list[w.pets.sketch_slot(a, j)];
        pet.live() && pet.soldier.is_some() && len2(pet.x - x, pet.z - z) <= r * r
    })
}

/// A companion's attack reach from its body's edge (Long Bow stretches a soldier's).
pub(super) fn range_of(d: &PetDef, pet: &Pet) -> f32 {
    d.range * pet.soldier.map_or(1.0, |s| s.reach)
}

/// One companion's tick.
pub(super) fn step(w: &mut ZoneWorld, a: usize, i: usize, p: usize) {
    let dt = w.dt;
    let kind = w.pets.list[p].kind;
    let (Some(d), Some(n)) = (def(w, kind), numbers(w, a, p, kind)) else {
        despawn(w, p);
        return;
    };
    // Life follows the owner's build; the fraction is kept. So does a great beast's size.
    {
        let radius = d.radius * d.scale.max(0.5) * orders::bulk(w, a, kind);
        let x = &mut w.pets.list[p];
        x.radius = radius;
        if (x.max_hp - n.max_hp).abs() > 0.01 {
            let f = x.hp / x.max_hp.max(1.0);
            x.max_hp = n.max_hp;
            x.hp = (n.max_hp * f).clamp(1.0, n.max_hp);
        }
        x.barrier_t -= dt;
        if x.barrier_t <= 0.0 {
            x.barrier = 0.0;
        }
        x.cd -= dt * n.haste;
    }
    if orders::charge(w, a, p) {
        return;
    }
    let mv = w.avatars.mv[a];
    let pet = w.pets.list[p];
    let to_owner = sqrt(len2(mv.x - pet.x, mv.z - pet.z));
    if to_owner > LEASH {
        // The leash: drawn again at the owner's side.
        redraw_at_side(w, a, i, p);
        return;
    }
    if pet.state != PetState::Return && to_owner > RETURN {
        let q = &mut w.pets.list[p];
        q.state = PetState::Return;
        q.target = PetTarget::None;
        q.action = false;
    }

    // The attack in progress.
    if pet.action {
        let t = target_pos(w, a, pet.target);
        let q = &mut w.pets.list[p];
        q.action_t += dt / q.action_dur.max(0.05);
        if let Some((tx, tz, _)) = t {
            q.yaw = damp_angle(q.yaw, yaw_from_dir(tx - q.x, tz - q.z), 12.0, dt);
        }
        let land = !q.struck && q.action_t >= 0.5;
        if land {
            q.struck = true;
        }
        let end = q.action_t >= 1.0;
        if end {
            q.action = false;
            q.action_t = 0.0;
            q.cd = d.cooldown;
            q.state = PetState::Chase;
        }
        if land {
            land_attack(w, a, p, d, &n);
        }
        return;
    }

    let mut goal: Option<(f32, f32, f32)> = None;
    match w.pets.list[p].state {
        PetState::Return => {
            if to_owner < 2.5 {
                let q = &mut w.pets.list[p];
                q.state = PetState::Follow;
                if w.pets.owners[a].order == PetOrder::Heel {
                    w.pets.owners[a].order = PetOrder::Guard;
                }
            } else {
                goal = Some((mv.x, mv.z, 2.0));
            }
        }
        _ => {
            let mut t = w.pets.list[p].target;
            if target_pos(w, a, t).is_none() {
                t = PetTarget::None;
            }
            // Fanned out it takes its own foe; else, Call and Answer, the Pointed foe comes
            // before the one it fights.
            if let Some(r) = orders::fan_target(w, a, p).or_else(|| pointed_target(w, a, p)) {
                t = PetTarget::Monster(r);
            }
            if t == PetTarget::None && w.pets.owners[a].order != PetOrder::Heel {
                t = pick(w, a, p);
            }
            w.pets.list[p].target = t;
            let wall = formations::wall_goal(w, a, p);
            if let Some((tx, tz, tr)) = target_pos(w, a, t) {
                let reach = range_of(d, &w.pets.list[p]) + tr + w.pets.list[p].radius;
                let q = w.pets.list[p];
                let dist = sqrt(len2(tx - q.x, tz - q.z));
                if dist <= reach {
                    let volley = formations::is_volley_controlled(w, a, d, &q);
                    let q = &mut w.pets.list[p];
                    q.state = PetState::Attack;
                    q.yaw = damp_angle(q.yaw, yaw_from_dir(tx - q.x, tz - q.z), 12.0, dt);
                    if q.cd <= 0.0 && !volley {
                        q.action = true;
                        q.action_t = 0.0;
                        q.action_dur = (d.attack_time / n.haste).max(0.15);
                        q.struck = false;
                    }
                } else {
                    w.pets.list[p].state = PetState::Chase;
                    goal = wall.or(Some((tx, tz, reach * 0.85)));
                }
            } else if let Some(wg) = wall {
                w.pets.list[p].state = PetState::Follow;
                if len2(wg.0 - pet.x, wg.1 - pet.z) > 0.25 * 0.25 {
                    goal = Some(wg);
                }
            } else {
                // Follow: a spot behind the owner, fanned out by entry.
                w.pets.list[p].state = PetState::Follow;
                let (off, r) = spot(i);
                let (s, c) = sin_cos(mv.yaw + core::f32::consts::PI + off);
                let (fx, fz) = (mv.x - s * r, mv.z + c * r);
                if len2(fx - pet.x, fz - pet.z) > 1.0 {
                    goal = Some((fx, fz, 0.3));
                }
            }
        }
    }
    // `formationHaste`: a soldier on its way to its place in the Wall is that much faster.
    let to_wall = goal.is_some() && goal == formations::wall_goal(w, a, p);
    let haste = if to_wall {
        w.pets.owners[a].formation_haste
    } else {
        0.0
    };
    walk(w, a, p, d.speed * (1.0 + haste), goal);
}

/// Moves pet `p` toward `goal` (`(x, z, stop distance)`), apart from its kin.
fn walk(w: &mut ZoneWorld, a: usize, p: usize, speed: f32, goal: Option<(f32, f32, f32)>) {
    let dt = w.dt;
    let pet = w.pets.list[p];
    let (mut dx, mut dz) = (0.0, 0.0);
    let mut moving = false;
    if let Some((gx, gz, stop)) = goal {
        let (vx, vz) = (gx - pet.x, gz - pet.z);
        let d = sqrt(len2(vx, vz));
        if d > stop && d > 1.0e-4 {
            // Faster when far behind, so it keeps up with a running owner.
            let run = if d > 6.0 { 1.35 } else { 1.0 };
            let step = (speed * run * dt).min(d - stop);
            dx = vx / d * step;
            dz = vz / d * step;
            moving = true;
        }
    }
    // Apart from the owner's other companions and off the owner's body.
    let kin = (0..POOL_PER_AVATAR)
        .map(|j| w.pets.owned_slot(a, j))
        .chain([w.pets.companion_slot(a)]);
    for q in kin {
        if q == p || !w.pets.list[q].live() {
            continue;
        }
        let o = &w.pets.list[q];
        let (sx, sz) = (pet.x - o.x, pet.z - o.z);
        let min = pet.radius + o.radius;
        let d2 = len2(sx, sz);
        if d2 < min * min && d2 > 1.0e-8 {
            let d = sqrt(d2);
            let f = (min - d) * 4.0 * dt / d;
            dx += sx * f;
            dz += sz * f;
        }
    }
    let v = w.avatars.mv[a];
    let (sx, sz) = (pet.x - v.x, pet.z - v.z);
    let min = pet.radius + v.radius;
    let d2 = len2(sx, sz);
    if d2 < min * min && d2 > 1.0e-8 {
        let d = sqrt(d2);
        let f = (min - d) * 4.0 * dt / d;
        dx += sx * f;
        dz += sz * f;
    }
    if dx == 0.0 && dz == 0.0 {
        w.pets.list[p].idle += dt;
        return;
    }
    // Terrain collision at the avatar's size: a companion goes where its owner went.
    let (nx, nz) = w
        .terrain
        .move_circle(pet.x, pet.z, dx, dz, pet.radius.min(AVATAR_RADIUS));
    let q = &mut w.pets.list[p];
    q.x = nx;
    q.z = nz;
    if moving {
        q.yaw = damp_angle(q.yaw, yaw_from_dir(dx, dz), 10.0, dt);
        q.idle = 0.0;
    }
}

/// The attack of pet `p` lands (halfway through its action).
pub(super) fn land_attack(w: &mut ZoneWorld, a: usize, p: usize, d: &PetDef, n: &PetNumbers) {
    let pet = w.pets.list[p];
    blind_around(w, p, a);
    if d.attack == PetAttack::Mend && mend(w, p, a, n, d.range + 4.0) {
        return;
    }
    let Some((tx, tz, tr)) = target_pos(w, a, pet.target) else {
        return;
    };
    // A melee bite misses a foe that stepped out of reach; a shot does not.
    let reach = range_of(d, &pet) + tr + pet.radius + 0.5;
    if d.attack == PetAttack::Melee && len2(tx - pet.x, tz - pet.z) > reach * reach {
        if let PetTarget::Avatar(b) = pet.target {
            combat::miss_avatar(w, b as usize, miss::DODGED);
        }
        return;
    }
    match pet.target {
        PetTarget::Monster(t) => {
            let m = t.slot as usize;
            let at = (w.monsters.pos[m].x, w.monsters.pos[m].z);
            let base = strike_monster(w, p, a, m, n, d.element, 1.0);
            let share = perk(w, a, pet.kind, PetPerk::Cleave);
            if share > 0.0 && d.attack == PetAttack::Melee {
                cleave(w, p, a, m, at, base, share, n, d.element);
            }
            let share = perk(w, a, pet.kind, PetPerk::Pierce);
            if share > 0.0 && d.attack == PetAttack::Ranged {
                pierce(w, p, a, m, at, base, share, n, d.element);
            }
        }
        PetTarget::Avatar(b) => strike_avatar(w, p, a, b as usize, n, d.element),
        PetTarget::None => {}
    }
}

/// Night Moth (`blind` on its skill): each time pet `p` acts, the foes close to it are Blinded.
fn blind_around(w: &mut ZoneWorld, p: usize, a: usize) {
    let pet = w.pets.list[p];
    if w.pets.is_companion(p) || pet.soldier.is_some() {
        return;
    }
    let chance = kind_param(w, a, pet.kind, w.skills.keys.blind);
    if chance <= 0.0 {
        return;
    }
    let id = w.keys.s.blinded;
    for m in 0..w.monsters.used.len() {
        if behaviors::near(w, a as u16, m, pet.x, pet.z, BLIND_RADIUS) {
            status::apply_monster(w, m, id, BLIND_SECONDS, chance, 1, Some(a as u16));
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Monster side

/// The companion monster `m` fights instead of its avatar `target`: its pet threat beats the
/// avatar's threat (or there is no avatar). `(x, z, radius, slot)`.
pub(crate) fn monster_pet(w: &mut ZoneWorld, m: usize, target: u16) -> Option<(f32, f32, f32)> {
    let ai = w.monsters.ai[m];
    if ai.pet == 0 {
        return None;
    }
    let p = usize::from(ai.pet - 1);
    let live = w
        .pets
        .list
        .get(p)
        .is_some_and(|x| x.live() && x.generation == ai.pet_gen);
    let leash = w.cfg.leash();
    let pet = w.pets.list.get(p).copied().unwrap_or(Pet::EMPTY);
    let near_home = len2(pet.x - ai.hx, pet.z - ai.hz) <= leash * leash;
    if !live || !near_home || !crate::zone::systems::may_engage(w, m, pet.owner as usize) {
        let x = &mut w.monsters.ai[m];
        x.pet = 0;
        x.pet_threat = 0.0;
        x.on_pet = false;
        return None;
    }
    let avatar_threat = if target == NONE {
        -1.0
    } else {
        w.monsters.threat[m].get(target)
    };
    (ai.pet_threat > avatar_threat).then_some((pet.x, pet.z, pet.radius))
}

// ---------------------------------------------------------------------------------------------
// Read side and hash

impl ZoneWorld {
    /// The companion pool.
    #[inline]
    pub fn pets(&self) -> &Pets {
        &self.pets
    }

    /// Avatar `slot`'s companions, order and bonds.
    pub fn pet_owner(&self, slot: u16) -> Option<&PetOwner> {
        self.avatars
            .used
            .get(usize::from(slot))
            .copied()
            .unwrap_or(false)
            .then(|| self.pets.owners.get(usize::from(slot)))
            .flatten()
    }

    /// What a save keeps of avatar `slot`'s companions.
    pub fn pet_save(&self, slot: u16) -> PetSave {
        save(self, usize::from(slot))
    }

    /// Restores a save's companions onto joined avatar `slot`.
    pub fn set_pets(&mut self, slot: u16, s: &PetSave) {
        let a = usize::from(slot);
        if self.avatars.used.get(a).copied().unwrap_or(false) {
            restore(self, a, s);
        }
    }

    /// Companions avatar `slot` may keep now.
    pub fn pet_slots(&self, slot: u16) -> usize {
        let a = usize::from(slot);
        if self.avatars.used.get(a).copied().unwrap_or(false) {
            slots(self, a)
        } else {
            0
        }
    }
}

pub(crate) fn hash(h: &mut StateHasher, w: &ZoneWorld) {
    for (a, o) in w.pets.owners.iter().enumerate() {
        if !w.avatars.used.get(a).copied().unwrap_or(false) {
            continue;
        }
        h.u32(o.order as u32);
        h.u32(o.point.map_or(u32::MAX, |r| {
            u32::from(r.slot) | u32::from(r.generation) << 16
        }));
        h.f32(o.point_t);
        orders::hash(h, w, a);
        h.f32(o.rush.haste);
        h.f32(o.rush.slow);
        h.f32(o.rush.slow_dur);
        h.f32(o.rush.left);
        for x in o.own_marks.iter().chain(&o.pet_marks) {
            h.u32(x.foe.map_or(u32::MAX, |r| {
                u32::from(r.slot) | u32::from(r.generation) << 16
            }));
            h.f32(x.left);
        }
        for e in &o.roster {
            h.u32(e.kind.map_or(u32::MAX, |k| u32::from(k.0)));
            h.u32(e.respawn);
            h.u32(e.town);
        }
        for i in 0..POOL_PER_AVATAR {
            let x = &w.pets.list[w.pets.owned_slot(a, i)];
            if x.used {
                h.f32(x.x);
                h.f32(x.z);
                h.f32(x.hp);
                h.u32(u32::from(x.generation));
                if let Some(s) = x.soldier {
                    h.u32(s.left);
                }
            }
        }
    }
}

#[cfg(test)]
pub(super) mod tests;
