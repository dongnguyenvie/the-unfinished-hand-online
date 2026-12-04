// Shapes from Brushwild (MIT) src/game/content/{classes,skills,effects,statuses,boons}.ts — see THIRD_PARTY_NOTICES.md
//! Classes, skills, passives, statuses, boons and effects: the data form of the reference's
//! `content/{classes,skills,effects,statuses,boons}.ts`. Names and descriptions are text keys
//! (`skill.<id>.name`, `skill.<id>.desc`, …), not fields.

use serde::{Deserialize, Serialize};

use crate::common::{Attr, Cluster, Element, Rgb, SkillCategory, SkillTag, closed};
use crate::ids::{BranchId, ClassId, ItemBaseId, ParamId, PetId, SkillId, StatId, StatusId};
use crate::num::{Num, Params};

closed!(TriggerOn {
    Cast,
    Hit,
    Crit,
    Kill,
    Hurt,
    Evade
});
closed!(When {
    ResourceHigh,
    ResourceLow,
    Healthy,
    Injured,
    Barrier,
    // At its max: a fill that overflows is held there (Overheated, #261).
    ResourceFull,
    // The companions may not be drawn yet: the pack is down, or the beast fell in its owner's
    // place (mmo.md §15.17).
    PetsGone,
    // Within a few paces of the great beast (Side by Side).
    BesideBeast
});
closed!(ParamOp { Add, Mul, Set });
/// Who a trigger's status lands on.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    #[serde(rename = "self")]
    Own,
    Target,
}

/// What a trigger does (the reference's `TriggerAction`).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum TriggerAction {
    Status {
        status: StatusId,
        duration: Num,
        #[serde(default)]
        potency: Num,
        #[serde(default = "one")]
        stacks: u8,
        to: Target,
    },
    Resource {
        amount: Num,
    },
    Heal {
        pct: Num,
    },
    Refund,
    Explode {
        radius: f32,
        coef: Num,
        element: Element,
    },
    Cooldowns {
        seconds: Num,
    },
    Barrier {
        pct: Num,
        duration: Num,
    },
    /// Draws weak sketch soldiers (#189): `count` of `pet` (a [`PetPool::Sketch`] kind), at
    /// `power` of their own life and damage, for `duration` seconds, at most `cap` of them at
    /// once from triggers.
    Sketch {
        pet: PetId,
        #[serde(default = "one")]
        count: u8,
        cap: u8,
        power: Num,
        duration: Num,
        /// Above 0, only for a foe killed within this many metres of one of the owner's
        /// soldiers; the new soldier is drawn where the foe fell (Pentimento).
        #[serde(default)]
        near: f32,
    },
    /// `on: kill` only: when the foe that died held `status`, copies it (its full length and
    /// potency) onto the `count` foes nearest within `radius` (Bloodrage).
    Spread {
        status: StatusId,
        count: u8,
        radius: f32,
    },
    /// Casts `skill` for free at what the triggering cast aimed at: no cost, no cooldown and
    /// no cast triggers, with the owner's ranks in it if any (The Red Pen).
    Cast {
        skill: SkillId,
    },
}

const fn one() -> u8 {
    1
}

/// The reference's `Effect`: a stat, a skill parameter, skill ranks, an on-hit status or a trigger.
/// `skill` and `tag` narrow what it applies to; neither means every skill.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Effect {
    Stat {
        stat: StatId,
        value: Num,
        #[serde(default)]
        more: bool,
        #[serde(default)]
        when: Option<When>,
    },
    Param {
        #[serde(default)]
        skill: Option<SkillId>,
        #[serde(default)]
        tag: Option<SkillTag>,
        key: ParamId,
        op: ParamOp,
        value: Num,
    },
    Ranks {
        #[serde(default)]
        skill: Option<SkillId>,
        #[serde(default)]
        category: Option<SkillCategory>,
        value: Num,
    },
    OnHit {
        #[serde(default)]
        skill: Option<SkillId>,
        #[serde(default)]
        tag: Option<SkillTag>,
        status: StatusId,
        #[serde(default)]
        chance: Option<f32>,
        duration: Num,
        #[serde(default)]
        potency: Num,
        #[serde(default)]
        stacks: Option<u8>,
    },
    Trigger {
        on: TriggerOn,
        #[serde(default)]
        skill: Option<SkillId>,
        #[serde(default)]
        tag: Option<SkillTag>,
        #[serde(default)]
        chance: Option<f32>,
        #[serde(default)]
        icd: Option<f32>,
        #[serde(default)]
        when: Option<When>,
        actions: Vec<TriggerAction>,
    },
    /// `skill` deals `element` instead of its own: its hits, its marks and its element tag.
    Element { skill: SkillId, element: Element },
}

closed!(
    /// The 22 skill behaviours (mmo.md M4). Code, with data parameters. The tamer's three
    /// (`summon`, `command`, `rally`) act on its companions (`docs/content/variety.md`);
    /// `swap` trades places with a companion, a soldier or a monster; `inscribe` writes glyphs
    /// on the ground (`classes.md` §2.2); `brace` takes less from the front and shoves at its end;
    /// `place` lays a mark on the ground (mmo.md §15.14); `tether` ties a line from the caster to
    /// a foe or a companion, or turns a held foe on its neighbours.
    Behavior { Melee, Projectile, Nova, Blast, Zone, Dash, Leap, Buff, Heal, Barrier, Chain, Trap, Mark, Beam, Summon, Command, Rally, Swap, Inscribe, Brace, Place, Tether }
);
closed!(Anim {
    Swing,
    Cast,
    Lunge,
    Shoot
});
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Targeting {
    Enemy,
    Ground,
    Direction,
    #[serde(rename = "self")]
    Own,
}

/// An enhancement (text `skill.<id>.enhance`).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Power {
    pub effects: Vec<Effect>,
}

/// One of a skill's two upgrades (text `skill.<id>.upgrade.<n>.name` / `.desc`).
pub type Upgrade = Power;

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkillDef {
    #[serde(rename = "id")]
    pub key: String,
    pub class: ClassId,
    /// The branch it belongs to; without one it is the class's trunk.
    #[serde(default)]
    pub branch: Option<BranchId>,
    pub category: SkillCategory,
    pub tags: Vec<SkillTag>,
    pub element: Element,
    pub icon: String,
    pub behavior: Behavior,
    pub anim: Anim,
    pub targeting: Targeting,
    pub range: f32,
    pub params: Params,
    #[serde(default)]
    pub status: Option<StatusId>,
    /// The companion a `summon` skill sketches to life.
    #[serde(default)]
    pub pet: Option<PetId>,
    /// A second kind a `summon` skill of sketch soldiers draws beside `pet` (its `escorts`
    /// parameter says how many).
    #[serde(default)]
    pub escort: Option<PetId>,
    /// Its statuses land on players it may hurt too, capped ([`PvpRules`], mmo.md §15.13), and a
    /// `dash`, `trap` or `mark` finds players. Without it a player takes a hit's damage only.
    #[serde(default)]
    pub players: bool,
    /// The share of the run speed the stick walk keeps while it is cast (Quick Shot of the Wind-Bow). Without
    /// it a cast slows the walk to a fifth.
    #[serde(default)]
    pub cast_run: Option<f32>,
    pub enhance: Power,
    pub upgrades: [Upgrade; 2],
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PassiveDef {
    #[serde(rename = "id")]
    pub key: String,
    pub class: ClassId,
    /// The branch it belongs to; without one it is the class's trunk.
    #[serde(default)]
    pub branch: Option<BranchId>,
    pub cluster: SkillCategory,
    pub max: u8,
    pub effects: Vec<Effect>,
    pub icon: String,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyPassiveDef {
    #[serde(rename = "id")]
    pub key: String,
    pub class: ClassId,
    /// The branch it belongs to; without one it is the class's trunk.
    #[serde(default)]
    pub branch: Option<BranchId>,
    pub effects: Vec<Effect>,
    pub icon: String,
}

/// How a class resource fills (`docs/content/classes.md` §2.1).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResourceKind {
    /// Starts full (or empty, `start_full`); casts spend it with `cost` (the mana of old).
    #[default]
    Pool,
    /// Starts at 0; casts add to it (`fill`) and some skills empty it (`vent`, `consume`).
    Fill,
}

/// Which quiet a [`ResourceRule::Decay`] counts from.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Idle {
    /// Seconds without damage taken; a cast caps them at 2 (the Warden's out-of-combat decay).
    #[default]
    Calm,
    /// Seconds since the last cast (Heat, Wet Ink drying).
    Cast,
}

/// One rule of a class resource: a closed list, data parameters (`classes.md` §2.1).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ResourceRule {
    /// Regenerates `per_s` a second (the class base of the `resourceRegen` stat).
    Regen { per_s: f32 },
    /// Each % of life lost to a hit gives `per_pct`.
    OnHurt { per_pct: f32 },
    /// After `after` seconds of quiet (`idle`), loses `per_s` a second.
    Decay {
        after: f32,
        per_s: f32,
        #[serde(default)]
        idle: Idle,
    },
    /// Regen is multiplied by `mul` after `after` seconds without damage taken.
    Unhurt { after: f32, mul: f32 },
    /// Each hit taken (not damage over time) removes `amount`.
    HurtLoss { amount: f32 },
    /// A companion's (or soldier's) hit gives `amount`, at most once every `icd` seconds.
    OnPetHit { amount: f32, icd: f32 },
    /// Each point spent (`cost`, `consume`) gives Barrier worth `barrier` of max life for
    /// `duration` seconds.
    OnSpend { barrier: f32, duration: f32 },
    /// Reaching the max applies `status` for `seconds`: nothing is gained, nothing decays and
    /// each cast burns `burn` of max life; then the resource empties. A vent or consume ends it.
    Overflow {
        status: StatusId,
        seconds: f32,
        #[serde(default)]
        burn: f32,
    },
    /// Under `below` of the max, casts take `slow` longer (1 + slow).
    Throttle { below: f32, slow: f32 },
    /// A cast of `element` gets `per_point` crit chance for each point held when it starts
    /// (Heat: storm leaves it alone and reads it).
    PointCrit { element: Element, per_point: f32 },
    /// Steady: at `above` of the max when a cast starts, or while `status` holds (a skill gave
    /// it), the cast gets `crit` crit chance and a core projectile goes through `pierce` more
    /// foes.
    Steady {
        above: f32,
        crit: f32,
        pierce: u8,
        status: StatusId,
    },
    /// Each % of max life a Barrier soaks of a blow (not of damage over time) gives `per_pct`.
    OnSoak { per_pct: f32 },
    /// A blow of the basic attack on a foe the avatar holds with a tether gives `amount`, at most
    /// once every `icd` seconds.
    OnTetherHit {
        amount: f32,
        #[serde(default)]
        icd: f32,
    },
    /// Drying resource (`Decay`) soaks into the oldest written Word: `per_point` per point lost,
    /// up to `max` (0.5 = +50 %).
    DrySoak { per_point: f32, max: f32 },
    /// Each laid trap (or `laid` zone) reserves `reserve` of max resource, at most `max` at
    /// once (the oldest goes), and returns `spring_gen` when a trap springs.
    ReserveTrap {
        reserve: f32,
        spring_gen: f32,
        max: u8,
    },
    /// Each standing sketch soldier reserves `reserve` of max resource; `hold_decay` holds decay
    /// while at least one stands.
    ReserveSoldier {
        reserve: f32,
        #[serde(default)]
        hold_decay: bool,
    },
    /// Overheat holds until a skill opens it or life falls to `end_at_hp` of max life; each cast
    /// adds `burn_step` to the burn share and healing is reduced by `heal_less`.
    OverheatHold {
        end_at_hp: f32,
        burn_step: f32,
        heal_less: f32,
    },
    /// The branch never enters Overheat.
    NeverOverheat,
    /// The next cast of another element gains `per_point` per point just vented, up to `max`.
    VentBoost { per_point: f32, max: f32 },
    /// Each metre run on foot (not dashed or ridden) gives `per_m`, at most `max_per_s` a second.
    Run { per_m: f32, max_per_s: f32 },
    /// Each opening taken (`zone::systems::openings`) gives `amount`.
    OnOpening { amount: f32 },
    /// The basic attacks are cast keeping `share` of the run speed (as a skill's `cast_run`) and
    /// give nothing: the resource comes from elsewhere (`run`).
    BasicRun { share: f32 },
    /// A Tandem blow (the owner and a companion on one foe close together) gives `amount`.
    /// With this rule casts, hits and companions generate nothing else.
    OnTandem { amount: f32 },
}

/// A class resource (text `class.<id>.resource`).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceDef {
    pub max: f32,
    #[serde(default)]
    pub kind: ResourceKind,
    pub start_full: bool,
    #[serde(default)]
    pub rules: Vec<ResourceRule>,
    pub color: Rgb,
}

/// The `regen` rate of a rule list, 0 without one.
pub fn regen_of(rules: &[ResourceRule]) -> f32 {
    rules
        .iter()
        .find_map(|r| match *r {
            ResourceRule::Regen { per_s } => Some(per_s),
            _ => None,
        })
        .unwrap_or(0.0)
}

/// A class (text `class.<id>.name`, `.tagline`, `.about`). Skills, passives and keys name their
/// class, so one file per table stays flat and P2 can port class by class.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClassDef {
    #[serde(rename = "id")]
    pub key: String,
    pub primary: Attr,
    pub resource: ResourceDef,
    pub weapons: Vec<String>,
    pub offhands: Vec<String>,
    pub kit: u8,
    pub pencils: [Rgb; 3],
    pub start: Vec<SkillId>,
    pub gear: Vec<ItemBaseId>,
    /// Not creatable at launch (the Cyborg, mmo.md §20.1): an account unlock.
    #[serde(default)]
    pub unlock: Option<crate::quests::Condition>,
    #[serde(default)]
    pub start_level: Option<u8>,
    #[serde(default)]
    pub bar: Vec<SkillId>,
}

/// One of a class's three branches (text `branch.<id>.name`, `.line`, and `.rule` with
/// `resource_rules`). Skills, passives and key passives name the branch they belong to.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BranchDef {
    #[serde(rename = "id")]
    pub key: String,
    pub class: ClassId,
    /// The basic attack a character of this main branch gets at rank 1 for free: one of the
    /// branch's own skills, or one of the trunk's.
    pub basic: SkillId,
    /// The skill of the branch that is open with the basic before the choice.
    pub first: SkillId,
    /// The whole rule list that replaces the class's `resource.rules` for a character of this
    /// main branch. The maximum, the kind and the colour stay the class's.
    #[serde(default)]
    pub resource_rules: Option<Vec<ResourceRule>>,
    /// Effects that hold for a character of this main branch from the choice on, gathered
    /// into the build like a key passive's.
    #[serde(default)]
    pub effects: Vec<Effect>,
    /// How the branch is tuned against players, without touching monsters.
    #[serde(default)]
    pub pvp: BranchPvp,
}

/// What a fight with players does to a hero of one main branch, on top of `pvp.json`.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BranchPvp {
    /// The share of what it lands on another player that gets through: its blows, damage over
    /// time, payouts and companions, taken before the cap on one blow.
    #[serde(default = "whole")]
    pub dealt: f32,
    /// The share of what another player lands on it that it takes, after that cap.
    #[serde(default = "whole")]
    pub taken: f32,
}

impl Default for BranchPvp {
    fn default() -> Self {
        Self {
            dealt: 1.0,
            taken: 1.0,
        }
    }
}

/// A passive-tree cluster and the points it needs (text `cluster.<id>.name`).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClusterDef {
    pub id: Cluster,
    pub req: u8,
}

closed!(StatusKind { Debuff, Buff });
closed!(Stacking { Refresh, Stack });
closed!(Cc { Stop, Slow, Taunt });

/// A stat change while a status holds: `value` is a [`Num`] of potency (`x`) or stacks.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatMod {
    pub stat: StatId,
    pub value: Num,
    #[serde(default)]
    pub more: bool,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CastBonus {
    #[serde(default)]
    pub tag: Option<SkillTag>,
    #[serde(default)]
    pub more: Option<f32>,
    #[serde(default)]
    pub crit: Option<f32>,
    /// The missiles go through this many more foes. A bonus with `pierce` is only for a
    /// `projectile` cast: no other cast uses it up.
    #[serde(default)]
    pub pierce: Option<u8>,
    /// Only for this skill (Longdraw).
    #[serde(default)]
    pub skill: Option<SkillId>,
    /// `more` is for each stack, and a cast that consumes takes them all.
    #[serde(default)]
    pub stacks: bool,
    pub consume: bool,
}

/// The share of the run speed kept while casting a skill with `tag`, or any skill without one.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CastRun {
    #[serde(default)]
    pub tag: Option<SkillTag>,
    pub share: f32,
}

/// Every `every` metres the holder runs, at most `max` times: a free shot of `cast` at the nearest foe in that skill's
/// range, and a stack of `gives`. One of them at least.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stride {
    pub every: f32,
    pub max: u8,
    /// A `projectile` skill.
    #[serde(default)]
    pub cast: Option<SkillId>,
    #[serde(default)]
    pub gives: Option<StrideStatus>,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StrideStatus {
    pub status: StatusId,
    pub duration: f32,
}

/// A status (text `status.<id>.name`, `.desc`).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatusDef {
    #[serde(rename = "id")]
    pub key: String,
    pub kind: StatusKind,
    pub stacking: Stacking,
    #[serde(default)]
    pub max_stacks: Option<u8>,
    #[serde(default)]
    pub dot: Option<Element>,
    #[serde(default)]
    pub cc: Option<Cc>,
    #[serde(default)]
    pub mods: Vec<StatMod>,
    #[serde(default)]
    pub cast_bonus: Option<CastBonus>,
    /// Whoever holds it casts running (Run the Wind). The highest share counts, a skill's own too.
    #[serde(default)]
    pub cast_run: Option<CastRun>,
    /// What running pays while it holds (Wind Step).
    #[serde(default)]
    pub stride: Option<Stride>,
    /// Effects that hold while the status does, gathered into the build like a passive's
    /// (The Red Pen). A [`Num`] reads the status's potency (`x`).
    #[serde(default)]
    pub effects: Vec<Effect>,
    #[serde(default)]
    pub tint: Option<Rgb>,
}

/// What a fight between players does to numbers made for monsters (`content/pvp.json`, mmo.md
/// §15.13). The caps on slows, roots and stuns are the sim's (`zone::systems::riders`).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PvpRules {
    /// The share of a status's damage over time a player takes from another player.
    pub dot: f32,
    /// The share of a payout (what a blow cashes in of statuses the target holds) a player takes.
    pub payout: f32,
    /// Healing a player in a fight with players receives is halved.
    pub halve_healing: bool,
    /// The share of a companion's or soldier's hit a player takes.
    #[serde(default = "pet_pvp")]
    pub pet: f32,
    /// How much wider than its own `radius` a player's missile finds another player, in paces. A
    /// player is aimed at by a point, where it stood when the cast began, and nobody can lead it.
    #[serde(default)]
    pub reach: f32,
}

const fn pet_pvp() -> f32 {
    0.17
}

impl Default for PvpRules {
    fn default() -> Self {
        Self {
            dot: 0.5,
            payout: 0.5,
            halve_healing: false,
            pet: pet_pvp(),
            reach: 0.0,
        }
    }
}

/// A timed boon from a shrine or quest (text `boon.<id>.name`, `.desc`).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoonDef {
    #[serde(rename = "id")]
    pub key: String,
    pub seconds: u32,
    pub effects: Vec<Effect>,
}

/// A stat id of `content/stats.json` (the reference's `STAT_IDS`).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatDef {
    #[serde(rename = "id")]
    pub key: String,
}

/// A parameter name of `content/params.json`.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParamDef {
    #[serde(rename = "id")]
    pub key: String,
}

/// The most companion kinds `content/pets.json` holds (the sim keeps per-kind arrays).
pub const MAX_PET_KINDS: usize = 8;

closed!(
    /// How a companion fights: `melee` bites in reach, `ranged` spits from range, `mend` heals
    /// its owner and the other companions between weak hits.
    PetAttack { Melee, Ranged, Mend }
);

closed!(
    /// What a companion kind does with its Tamer aspect (#203), read from the owner's totals:
    /// `cleave` (`petCleave`: a bite also hits the foes around its target), `pierce`
    /// (`petPierce`: a shot goes on through the foes behind its target), `burst` (`petBurst`: a
    /// burst of its element where it falls) and `shield` (`petShield`: a mend also shields).
    PetPerk { Cleave, Pierce, Burst, Shield }
);

/// Which pool a companion kind is drawn into.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PetPool {
    /// A Tamer companion: a roster entry of the keeper, re-sketched on a timer, bonded and saved.
    #[default]
    Pet,
    /// A sketch soldier (#189): its own cap, apart from the Tamer's slots; it fades after
    /// `fade` seconds or on a fall, never comes back on its own and is never saved.
    Sketch,
}

const fn whole() -> f32 {
    1.0
}

/// A companion or sketch soldier (text `pet.<id>.name`, `.desc`; `docs/content/variety.md`).
/// Numbers at level 1 and per owner level: `value = base + per_level · (level − 1)`.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PetDef {
    #[serde(rename = "id")]
    pub key: String,
    pub attack: PetAttack,
    pub element: Element,
    /// `[base, per level]` life.
    pub life: [f32; 2],
    /// `[base, per level]` damage of one attack.
    pub damage: [f32; 2],
    /// `[base, per level]` armor.
    pub armor: [f32; 2],
    /// Walk speed, units per second.
    pub speed: f32,
    /// Attack reach from the body's edge.
    pub range: f32,
    pub radius: f32,
    /// Seconds of the attack; it lands halfway.
    pub attack_time: f32,
    /// Seconds between attacks.
    pub cooldown: f32,
    /// Threat its damage draws onto itself, as a multiple of the damage.
    pub taunt: f32,
    /// Seconds before a fallen companion is sketched again (`pet` pool only).
    #[serde(default)]
    pub resummon: f32,
    /// The most of this kind one owner keeps at once: a Tamer's companions (the build's slots
    /// cap them too) or a skill's sketch soldiers (an ultimate draws outside it).
    pub cap: u8,
    #[serde(default)]
    pub pool: PetPool,
    /// Seconds a sketch soldier lasts (`sketch` pool only).
    #[serde(default)]
    pub fade: f32,
    /// The share of the minion weapon share (`minions::WEAPON_SHARE`) each of its hits adds.
    #[serde(default = "whole")]
    pub weapon_share: f32,
    /// The pencil look: the archetype draws these three colours.
    pub pencils: [Rgb; 3],
    pub scale: f32,
    /// What its Tamer aspect makes it do, if any (#203).
    #[serde(default)]
    pub perk: Option<PetPerk>,
}

/// Roles of the story companion (`content/companions.json`, one row each, mmo.md §13.10).
pub const COMPANION_ROLES: usize = 3;
/// Tree nodes one role has at most (a save keeps the picks as bits).
pub const COMPANION_NODES: usize = 5;

closed!(
    /// What one node of a companion's tree adds. `Cleave`, `Pierce` and `Shield` are the
    /// Tamer aspects' perks with the node's value as their share.
    CompanionEffect { Life, Damage, Armor, Haste, Taunt, Mend, Cleave, Pierce, Shield }
);

/// One node of a role's tree.
#[derive(Clone, PartialEq, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CompanionNodeDef {
    /// The key a save names it by.
    #[serde(rename = "id")]
    pub key: String,
    pub effect: CompanionEffect,
    /// A fraction: +20 % is 0.2.
    pub value: f32,
    /// Indices of earlier nodes, any one of which opens this one; empty for a root.
    #[serde(default)]
    pub requires: Vec<u8>,
}

/// One role of the story companion: how it fights, and its tree.
#[derive(Clone, PartialEq, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CompanionDef {
    #[serde(rename = "id")]
    pub key: String,
    /// The body the companion runtime drives (`cap`, `perk` and `pencils` are not used).
    pub body: PetDef,
    pub nodes: Vec<CompanionNodeDef>,
}
