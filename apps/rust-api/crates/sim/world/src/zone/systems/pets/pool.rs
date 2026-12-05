use rb_sim_content::ContentDb;
use rb_sim_content::combat::{Behavior, MAX_PET_KINDS, PetDef, PetPerk, PetPool};
use rb_sim_content::ids::{ParamId, PetId, SkillId};

use crate::StateHasher;
use crate::rpg::stats::StatId;
use crate::zone::state::{MonsterRef, NONE};
use crate::zone::systems::{companion, formations};
use crate::zone::world::ZoneWorld;

use super::*;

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
    pub(super) orders: orders::Orders,
    /// Per avatar: the nearest monster attacking it this tick, or [`NONE`].
    pub(in crate::zone::systems) attacker: Vec<u16>,
    /// Per class: whether it keeps companions, that is, has a skill that sketches one.
    pub(in crate::zone::systems) keepers: Vec<bool>,
    /// Per companion kind: the skill that sketches it, whose parameters shape the kind.
    pub(in crate::zone::systems) summon_of: [Option<SkillId>; MAX_PET_KINDS],
    /// Per avatar: its story companion.
    pub(in crate::zone::systems) hired: Vec<companion::Hired>,
    /// The Tamer's class row: it has no story companion. By key, not by `keepers`: another
    /// class that sketches something keeps its story companion.
    pub(in crate::zone::systems) tamer: Option<u16>,
    /// The flag that unlocks the story companion, if the content has one.
    pub(in crate::zone::systems) unlock_flag: Option<u16>,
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

pub(in crate::zone::systems) fn def(w: &ZoneWorld, kind: PetId) -> Option<&'static PetDef> {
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
pub(in crate::zone::systems) fn first_live(w: &ZoneWorld, a: usize) -> Option<usize> {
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
pub(in crate::zone::systems) fn owner_stat(w: &ZoneWorld, a: usize, stat: StatId) -> f32 {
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
