// Ported from Brushwild (MIT) src/game/rules/stats.ts — see THIRD_PARTY_NOTICES.md
//! Character stats, additive/multiplicative totals, allocated attribute points (`mmo.md` §13.3),
//! derived combat numbers, experience curves, and hit damage buckets.

use core::ops::Deref;

use rb_sim_content::ContentDb;
use rb_sim_content::combat::{ClassDef, ResourceRule, regen_of};
use rb_sim_content::common::{Attr, Element, SkillTag};
use rb_sim_content::ids::StatId as ContentStatId;
use rb_sim_math::powf;

/// Number of real character stats in [`StatId`] (excludes the content pseudo-stat `ranks`).
pub const STAT_COUNT: usize = 119;

/// Character level cap before mastery (`mmo.md` §13.1).
pub const LEVEL_CAP: u8 = 99;

/// Elemental resistance cap (`0.70` = 70%).
pub const RESIST_CAP: f32 = 0.7;

/// Stat points granted per level-up (`mmo.md` §13.3: 5 points per level above 1).
pub const STAT_POINTS_PER_LEVEL: u16 = 5;
/// Tonics a belt holds before any `PotionCharges` bonus.
pub const POTION_BASE_CHARGES: i32 = 4;
/// The most tonics a belt holds, whatever the `PotionCharges` bonus: a bottle saves a mistake, a belt of
/// them must not replace dodging (decisions.md, tonic rebalance).
pub const POTION_MAX_CHARGES: i32 = 6;

/// Fallback unarmed weapon numbers (`stats.ts`: `{ min: 2, max: 4, speed: 1.2 }`).
pub const UNARMED_WEAPON: Weapon = Weapon {
    min: 2.0,
    max: 4.0,
    speed: 1.2,
};

const MAX_DAMAGE_STATS: usize = 24;

/// Every stat id from Brushwild's `STAT_IDS`, in exact declaration order.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u8)]
pub enum StatId {
    Might = 0,
    Grace = 1,
    Vigor = 2,
    Mind = 3,
    AllAttrs = 4,
    Life = 5,
    LifePct = 6,
    LifeRegen = 7,
    LifeOnHit = 8,
    LifeOnKill = 9,
    Healing = 10,
    PotionHeal = 11,
    PotionCharges = 12,
    Armor = 13,
    ArmorPct = 14,
    ResistAll = 15,
    ResistFire = 16,
    ResistFrost = 17,
    ResistStorm = 18,
    ResistPoison = 19,
    ResistShadow = 20,
    Dodge = 21,
    Block = 22,
    DamageTaken = 23,
    Thorns = 24,
    BarrierGen = 25,
    CcDuration = 26,
    Damage = 27,
    DmgPhysical = 28,
    DmgFire = 29,
    DmgFrost = 30,
    DmgStorm = 31,
    DmgPoison = 32,
    DmgShadow = 33,
    DmgBasic = 34,
    DmgCore = 35,
    DmgDefensive = 36,
    DmgMobility = 37,
    DmgMastery = 38,
    DmgUltimate = 39,
    DmgMelee = 40,
    DmgRanged = 41,
    DmgArea = 42,
    DmgDot = 43,
    DmgVsElite = 44,
    DmgVsVulnerable = 45,
    DmgVsCC = 46,
    DmgVsBurning = 47,
    DmgVsChilled = 48,
    DmgVsPoisoned = 49,
    DmgVsBleeding = 50,
    DmgVsClose = 51,
    DmgVsDistant = 52,
    DmgVsInjured = 53,
    DmgWhileHealthy = 54,
    DmgVsMarked = 55,
    CritChance = 56,
    CritDamage = 57,
    AttackSpeed = 58,
    MoveSpeed = 59,
    Cdr = 60,
    ResourceMax = 61,
    ResourceRegen = 62,
    ResourceGen = 63,
    CostReduction = 64,
    ResourceOnKill = 65,
    GoldFind = 66,
    MagicFind = 67,
    XpPct = 68,
    StatusDuration = 69,
    /// Tamer companions (`docs/content/variety.md`).
    PetDamage = 70,
    PetLife = 71,
    PetSlots = 72,
    PetHaste = 73,
    PetSolo = 74,
    /// Tamer items (#203): crit chance of minion hits, and the four companion aspects
    /// (`content/pets.json` `perk`).
    PetCrit = 75,
    PetCleave = 76,
    PetPierce = 77,
    PetBurst = 78,
    PetShield = 79,
    /// Warden (#260, Unbroken): while above 0 the class resource does not decay.
    HoldDecay = 80,
    /// Warden (#260, Unbroken): a Taunted monster deals this much less to the avatar.
    TauntedLess = 81,
    /// Emberwright (#261, Conflagration): an overflow lasts this much longer.
    OverflowSeconds = 82,
    /// Conflagration: this share of the overflow's self-burn is gone.
    OverflowBurnLess = 83,
    /// Permafrost: a cast that takes `ventFreezeAt` from the resource or more Freezes this long.
    VentFreeze = 84,
    VentFreezeAt = 85,
    /// Permafrost: damage against a Frozen foe.
    DmgVsFrozen = 86,
    /// Living Storm: more crit a point on the class's `point_crit` element.
    PointCrit = 87,
    /// Emberwright Overflow key: at the max, this much is vented as a nova; no overflow.
    VentAtFull = 88,
    /// The weapon share of that nova.
    VentNova = 89,
    /// Kiln-Heart: an overflow starts with a nova of this weapon share.
    OverflowNova = 90,
    /// Strider (#262, Precision): the crits of a cast made Steady hit this much harder.
    SteadyCritMore = 91,
    /// Precision: the cast is Steady from this share of the resource.
    SteadyAt = 92,
    /// Fletcher's Patience: the Steady line is this share lower.
    SteadyLess = 93,
    /// Venomous: the avatar's Poison stacks this many higher.
    PoisonStacks = 94,
    /// Tamer (#263, Pack Leader): commands cost this share less per companion out.
    CommandThrift = 95,
    /// Great Beast: while only one companion is out, its hits make the foe Pointed.
    SoloPoint = 96,
    /// Bonded Hand: you and a companion hitting one foe close together lands a Tandem strike of
    /// this weapon share.
    Tandem = 97,
    /// Unbroken: Barriers add up and do not time out, up to this share of max life.
    BarrierAdds = 98,
    /// With `barrierAdds`: the cap in a fight with players.
    BarrierPvp = 99,
    /// Life regeneration, life on hit and tonics heal this share less.
    HealLess = 100,
    /// What the avatar wrote on a foe within this many metres does not lapse (`tally`).
    TallyHold = 101,
    /// When a foe dies, what the avatar wrote on it moves to the nearest foe this near.
    TallyMove = 102,
    /// Every Word both mends and strikes at full value, whatever its ink.
    FullWords = 103,
    /// Above 0: reading Words reaches only those within this many metres.
    ReadReach = 104,
    /// Above 0: `inscribe` Words without a fixed ink take Night, Fire and Iron in turn.
    WordCycle = 105,
    /// The avatar never enters Overheat.
    NeverOverheat = 106,
    /// Time limit in seconds for an element change to count toward alternating element.
    AlternateWindow = 107,
    /// Number of element changes needed to trigger the alternating-element payoff.
    AlternateTarget = 108,
    /// Seconds of Freeze applied by the alternating-element payoff.
    AlternateFreeze = 109,
    /// Cooldown in seconds between alternating-element payoffs.
    AlternateIcd = 110,
    /// Drafted sketch soldiers do not fade with time while this is above 0.
    SoldiersHold = 111,
    /// Above 0 the roster shares one life bar; at zero all fall for this many seconds.
    SharedLife = 112,
    /// Above 0 the roster is one great beast, of a kind whose summon skill has `greatSize`.
    GreatBeast = 113,
    /// A blow that would kill the avatar fells its first companion instead, which is then gone
    /// this many seconds.
    BeastInstead = 114,
    /// A `decay` rule waits this many seconds longer (Frost-Ink's Pendulum).
    DecayWait = 115,
    /// Drying ink grows the oldest Word this share faster (`dry_soak`).
    DrySoak = 116,
    /// Foes stay open to the avatar this many seconds longer (`openings`).
    OpenLonger = 117,
    /// Above 0 the roster holds at most this many companions, whatever opens places.
    PetMost = 118,
}

impl StatId {
    pub const ALL: [StatId; STAT_COUNT] = [
        StatId::Might,
        StatId::Grace,
        StatId::Vigor,
        StatId::Mind,
        StatId::AllAttrs,
        StatId::Life,
        StatId::LifePct,
        StatId::LifeRegen,
        StatId::LifeOnHit,
        StatId::LifeOnKill,
        StatId::Healing,
        StatId::PotionHeal,
        StatId::PotionCharges,
        StatId::Armor,
        StatId::ArmorPct,
        StatId::ResistAll,
        StatId::ResistFire,
        StatId::ResistFrost,
        StatId::ResistStorm,
        StatId::ResistPoison,
        StatId::ResistShadow,
        StatId::Dodge,
        StatId::Block,
        StatId::DamageTaken,
        StatId::Thorns,
        StatId::BarrierGen,
        StatId::CcDuration,
        StatId::Damage,
        StatId::DmgPhysical,
        StatId::DmgFire,
        StatId::DmgFrost,
        StatId::DmgStorm,
        StatId::DmgPoison,
        StatId::DmgShadow,
        StatId::DmgBasic,
        StatId::DmgCore,
        StatId::DmgDefensive,
        StatId::DmgMobility,
        StatId::DmgMastery,
        StatId::DmgUltimate,
        StatId::DmgMelee,
        StatId::DmgRanged,
        StatId::DmgArea,
        StatId::DmgDot,
        StatId::DmgVsElite,
        StatId::DmgVsVulnerable,
        StatId::DmgVsCC,
        StatId::DmgVsBurning,
        StatId::DmgVsChilled,
        StatId::DmgVsPoisoned,
        StatId::DmgVsBleeding,
        StatId::DmgVsClose,
        StatId::DmgVsDistant,
        StatId::DmgVsInjured,
        StatId::DmgWhileHealthy,
        StatId::DmgVsMarked,
        StatId::CritChance,
        StatId::CritDamage,
        StatId::AttackSpeed,
        StatId::MoveSpeed,
        StatId::Cdr,
        StatId::ResourceMax,
        StatId::ResourceRegen,
        StatId::ResourceGen,
        StatId::CostReduction,
        StatId::ResourceOnKill,
        StatId::GoldFind,
        StatId::MagicFind,
        StatId::XpPct,
        StatId::StatusDuration,
        StatId::PetDamage,
        StatId::PetLife,
        StatId::PetSlots,
        StatId::PetHaste,
        StatId::PetSolo,
        StatId::PetCrit,
        StatId::PetCleave,
        StatId::PetPierce,
        StatId::PetBurst,
        StatId::PetShield,
        StatId::HoldDecay,
        StatId::TauntedLess,
        StatId::OverflowSeconds,
        StatId::OverflowBurnLess,
        StatId::VentFreeze,
        StatId::VentFreezeAt,
        StatId::DmgVsFrozen,
        StatId::PointCrit,
        StatId::VentAtFull,
        StatId::VentNova,
        StatId::OverflowNova,
        StatId::SteadyCritMore,
        StatId::SteadyAt,
        StatId::SteadyLess,
        StatId::PoisonStacks,
        StatId::CommandThrift,
        StatId::SoloPoint,
        StatId::Tandem,
        StatId::BarrierAdds,
        StatId::BarrierPvp,
        StatId::HealLess,
        StatId::TallyHold,
        StatId::TallyMove,
        StatId::FullWords,
        StatId::ReadReach,
        StatId::WordCycle,
        StatId::NeverOverheat,
        StatId::AlternateWindow,
        StatId::AlternateTarget,
        StatId::AlternateFreeze,
        StatId::AlternateIcd,
        StatId::SoldiersHold,
        StatId::SharedLife,
        StatId::GreatBeast,
        StatId::BeastInstead,
        StatId::DecayWait,
        StatId::DrySoak,
        StatId::OpenLonger,
        StatId::PetMost,
    ];

    #[inline]
    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn key(self) -> &'static str {
        match self {
            StatId::Might => "might",
            StatId::Grace => "grace",
            StatId::Vigor => "vigor",
            StatId::Mind => "mind",
            StatId::AllAttrs => "allAttrs",
            StatId::Life => "life",
            StatId::LifePct => "lifePct",
            StatId::LifeRegen => "lifeRegen",
            StatId::LifeOnHit => "lifeOnHit",
            StatId::LifeOnKill => "lifeOnKill",
            StatId::Healing => "healing",
            StatId::PotionHeal => "potionHeal",
            StatId::PotionCharges => "potionCharges",
            StatId::Armor => "armor",
            StatId::ArmorPct => "armorPct",
            StatId::ResistAll => "resistAll",
            StatId::ResistFire => "resistFire",
            StatId::ResistFrost => "resistFrost",
            StatId::ResistStorm => "resistStorm",
            StatId::ResistPoison => "resistPoison",
            StatId::ResistShadow => "resistShadow",
            StatId::Dodge => "dodge",
            StatId::Block => "block",
            StatId::DamageTaken => "damageTaken",
            StatId::Thorns => "thorns",
            StatId::BarrierGen => "barrierGen",
            StatId::CcDuration => "ccDuration",
            StatId::Damage => "damage",
            StatId::DmgPhysical => "dmgPhysical",
            StatId::DmgFire => "dmgFire",
            StatId::DmgFrost => "dmgFrost",
            StatId::DmgStorm => "dmgStorm",
            StatId::DmgPoison => "dmgPoison",
            StatId::DmgShadow => "dmgShadow",
            StatId::DmgBasic => "dmgBasic",
            StatId::DmgCore => "dmgCore",
            StatId::DmgDefensive => "dmgDefensive",
            StatId::DmgMobility => "dmgMobility",
            StatId::DmgMastery => "dmgMastery",
            StatId::DmgUltimate => "dmgUltimate",
            StatId::DmgMelee => "dmgMelee",
            StatId::DmgRanged => "dmgRanged",
            StatId::DmgArea => "dmgArea",
            StatId::DmgDot => "dmgDot",
            StatId::DmgVsElite => "dmgVsElite",
            StatId::DmgVsVulnerable => "dmgVsVulnerable",
            StatId::DmgVsCC => "dmgVsCC",
            StatId::DmgVsBurning => "dmgVsBurning",
            StatId::DmgVsChilled => "dmgVsChilled",
            StatId::DmgVsPoisoned => "dmgVsPoisoned",
            StatId::DmgVsBleeding => "dmgVsBleeding",
            StatId::DmgVsClose => "dmgVsClose",
            StatId::DmgVsDistant => "dmgVsDistant",
            StatId::DmgVsInjured => "dmgVsInjured",
            StatId::DmgWhileHealthy => "dmgWhileHealthy",
            StatId::DmgVsMarked => "dmgVsMarked",
            StatId::CritChance => "critChance",
            StatId::CritDamage => "critDamage",
            StatId::AttackSpeed => "attackSpeed",
            StatId::MoveSpeed => "moveSpeed",
            StatId::Cdr => "cdr",
            StatId::ResourceMax => "resourceMax",
            StatId::ResourceRegen => "resourceRegen",
            StatId::ResourceGen => "resourceGen",
            StatId::CostReduction => "costReduction",
            StatId::ResourceOnKill => "resourceOnKill",
            StatId::GoldFind => "goldFind",
            StatId::MagicFind => "magicFind",
            StatId::XpPct => "xpPct",
            StatId::StatusDuration => "statusDuration",
            StatId::PetDamage => "petDamage",
            StatId::PetLife => "petLife",
            StatId::PetSlots => "petSlots",
            StatId::PetHaste => "petHaste",
            StatId::PetSolo => "petSolo",
            StatId::PetCrit => "petCrit",
            StatId::PetCleave => "petCleave",
            StatId::PetPierce => "petPierce",
            StatId::PetBurst => "petBurst",
            StatId::PetShield => "petShield",
            StatId::HoldDecay => "holdDecay",
            StatId::TauntedLess => "tauntedLess",
            StatId::OverflowSeconds => "overflowSeconds",
            StatId::OverflowBurnLess => "overflowBurnLess",
            StatId::VentFreeze => "ventFreeze",
            StatId::VentFreezeAt => "ventFreezeAt",
            StatId::DmgVsFrozen => "dmgVsFrozen",
            StatId::PointCrit => "pointCrit",
            StatId::VentAtFull => "ventAtFull",
            StatId::VentNova => "ventNova",
            StatId::OverflowNova => "overflowNova",
            StatId::SteadyCritMore => "steadyCritMore",
            StatId::SteadyAt => "steadyAt",
            StatId::SteadyLess => "steadyLess",
            StatId::PoisonStacks => "poisonStacks",
            StatId::CommandThrift => "commandThrift",
            StatId::SoloPoint => "soloPoint",
            StatId::Tandem => "tandem",
            StatId::BarrierAdds => "barrierAdds",
            StatId::BarrierPvp => "barrierPvp",
            StatId::HealLess => "healLess",
            StatId::TallyHold => "tallyHold",
            StatId::TallyMove => "tallyMove",
            StatId::FullWords => "fullWords",
            StatId::ReadReach => "readReach",
            StatId::WordCycle => "wordCycle",
            StatId::NeverOverheat => "neverOverheat",
            StatId::AlternateWindow => "alternateWindow",
            StatId::AlternateTarget => "alternateTarget",
            StatId::AlternateFreeze => "alternateFreeze",
            StatId::AlternateIcd => "alternateIcd",
            StatId::SoldiersHold => "soldiersHold",
            StatId::SharedLife => "sharedLife",
            StatId::GreatBeast => "greatBeast",
            StatId::BeastInstead => "beastInstead",
            StatId::DecayWait => "decayWait",
            StatId::DrySoak => "drySoak",
            StatId::OpenLonger => "openLonger",
            StatId::PetMost => "petMost",
        }
    }

    pub fn from_key(key: &str) -> Option<StatId> {
        match key {
            "might" => Some(StatId::Might),
            "grace" => Some(StatId::Grace),
            "vigor" => Some(StatId::Vigor),
            "mind" => Some(StatId::Mind),
            "allAttrs" => Some(StatId::AllAttrs),
            "life" => Some(StatId::Life),
            "lifePct" => Some(StatId::LifePct),
            "lifeRegen" => Some(StatId::LifeRegen),
            "lifeOnHit" => Some(StatId::LifeOnHit),
            "lifeOnKill" => Some(StatId::LifeOnKill),
            "healing" => Some(StatId::Healing),
            "potionHeal" => Some(StatId::PotionHeal),
            "potionCharges" => Some(StatId::PotionCharges),
            "armor" => Some(StatId::Armor),
            "armorPct" => Some(StatId::ArmorPct),
            "resistAll" => Some(StatId::ResistAll),
            "resistFire" => Some(StatId::ResistFire),
            "resistFrost" => Some(StatId::ResistFrost),
            "resistStorm" => Some(StatId::ResistStorm),
            "resistPoison" => Some(StatId::ResistPoison),
            "resistShadow" => Some(StatId::ResistShadow),
            "dodge" => Some(StatId::Dodge),
            "block" => Some(StatId::Block),
            "damageTaken" => Some(StatId::DamageTaken),
            "thorns" => Some(StatId::Thorns),
            "barrierGen" => Some(StatId::BarrierGen),
            "ccDuration" => Some(StatId::CcDuration),
            "damage" => Some(StatId::Damage),
            "dmgPhysical" => Some(StatId::DmgPhysical),
            "dmgFire" => Some(StatId::DmgFire),
            "dmgFrost" => Some(StatId::DmgFrost),
            "dmgStorm" => Some(StatId::DmgStorm),
            "dmgPoison" => Some(StatId::DmgPoison),
            "dmgShadow" => Some(StatId::DmgShadow),
            "dmgBasic" => Some(StatId::DmgBasic),
            "dmgCore" => Some(StatId::DmgCore),
            "dmgDefensive" => Some(StatId::DmgDefensive),
            "dmgMobility" => Some(StatId::DmgMobility),
            "dmgMastery" => Some(StatId::DmgMastery),
            "dmgUltimate" => Some(StatId::DmgUltimate),
            "dmgMelee" => Some(StatId::DmgMelee),
            "dmgRanged" => Some(StatId::DmgRanged),
            "dmgArea" => Some(StatId::DmgArea),
            "dmgDot" => Some(StatId::DmgDot),
            "dmgVsElite" => Some(StatId::DmgVsElite),
            "dmgVsVulnerable" => Some(StatId::DmgVsVulnerable),
            "dmgVsCC" => Some(StatId::DmgVsCC),
            "dmgVsBurning" => Some(StatId::DmgVsBurning),
            "dmgVsChilled" => Some(StatId::DmgVsChilled),
            "dmgVsPoisoned" => Some(StatId::DmgVsPoisoned),
            "dmgVsBleeding" => Some(StatId::DmgVsBleeding),
            "dmgVsClose" => Some(StatId::DmgVsClose),
            "dmgVsDistant" => Some(StatId::DmgVsDistant),
            "dmgVsInjured" => Some(StatId::DmgVsInjured),
            "dmgWhileHealthy" => Some(StatId::DmgWhileHealthy),
            "dmgVsMarked" => Some(StatId::DmgVsMarked),
            "critChance" => Some(StatId::CritChance),
            "critDamage" => Some(StatId::CritDamage),
            "attackSpeed" => Some(StatId::AttackSpeed),
            "moveSpeed" => Some(StatId::MoveSpeed),
            "cdr" => Some(StatId::Cdr),
            "resourceMax" => Some(StatId::ResourceMax),
            "resourceRegen" => Some(StatId::ResourceRegen),
            "resourceGen" => Some(StatId::ResourceGen),
            "costReduction" => Some(StatId::CostReduction),
            "resourceOnKill" => Some(StatId::ResourceOnKill),
            "goldFind" => Some(StatId::GoldFind),
            "magicFind" => Some(StatId::MagicFind),
            "xpPct" => Some(StatId::XpPct),
            "statusDuration" => Some(StatId::StatusDuration),
            "petDamage" => Some(StatId::PetDamage),
            "petLife" => Some(StatId::PetLife),
            "petSlots" => Some(StatId::PetSlots),
            "petHaste" => Some(StatId::PetHaste),
            "petSolo" => Some(StatId::PetSolo),
            "petCrit" => Some(StatId::PetCrit),
            "petCleave" => Some(StatId::PetCleave),
            "petPierce" => Some(StatId::PetPierce),
            "petBurst" => Some(StatId::PetBurst),
            "petShield" => Some(StatId::PetShield),
            "holdDecay" => Some(StatId::HoldDecay),
            "tauntedLess" => Some(StatId::TauntedLess),
            "overflowSeconds" => Some(StatId::OverflowSeconds),
            "overflowBurnLess" => Some(StatId::OverflowBurnLess),
            "ventFreeze" => Some(StatId::VentFreeze),
            "ventFreezeAt" => Some(StatId::VentFreezeAt),
            "dmgVsFrozen" => Some(StatId::DmgVsFrozen),
            "pointCrit" => Some(StatId::PointCrit),
            "ventAtFull" => Some(StatId::VentAtFull),
            "ventNova" => Some(StatId::VentNova),
            "overflowNova" => Some(StatId::OverflowNova),
            "steadyCritMore" => Some(StatId::SteadyCritMore),
            "steadyAt" => Some(StatId::SteadyAt),
            "steadyLess" => Some(StatId::SteadyLess),
            "poisonStacks" => Some(StatId::PoisonStacks),
            "commandThrift" => Some(StatId::CommandThrift),
            "soloPoint" => Some(StatId::SoloPoint),
            "tandem" => Some(StatId::Tandem),
            "barrierAdds" => Some(StatId::BarrierAdds),
            "barrierPvp" => Some(StatId::BarrierPvp),
            "healLess" => Some(StatId::HealLess),
            "tallyHold" => Some(StatId::TallyHold),
            "tallyMove" => Some(StatId::TallyMove),
            "fullWords" => Some(StatId::FullWords),
            "readReach" => Some(StatId::ReadReach),
            "wordCycle" => Some(StatId::WordCycle),
            "neverOverheat" => Some(StatId::NeverOverheat),
            "alternateWindow" => Some(StatId::AlternateWindow),
            "alternateTarget" => Some(StatId::AlternateTarget),
            "alternateFreeze" => Some(StatId::AlternateFreeze),
            "alternateIcd" => Some(StatId::AlternateIcd),
            "soldiersHold" => Some(StatId::SoldiersHold),
            "sharedLife" => Some(StatId::SharedLife),
            "greatBeast" => Some(StatId::GreatBeast),
            "beastInstead" => Some(StatId::BeastInstead),
            "decayWait" => Some(StatId::DecayWait),
            "drySoak" => Some(StatId::DrySoak),
            "openLonger" => Some(StatId::OpenLonger),
            "petMost" => Some(StatId::PetMost),
            _ => None,
        }
    }

    /// Maps a [`ContentStatId`] from `ContentDb::stats` to its [`StatId`], or `None` for `ranks`.
    #[inline]
    pub fn from_content(db: &ContentDb, id: ContentStatId) -> Option<StatId> {
        let row = db.stats.get(id.index())?;
        Self::from_key(&row.key)
    }

    #[inline]
    pub const fn from_attr(attr: Attr) -> StatId {
        match attr {
            Attr::Might => StatId::Might,
            Attr::Grace => StatId::Grace,
            Attr::Vigor => StatId::Vigor,
            Attr::Mind => StatId::Mind,
        }
    }

    #[inline]
    pub const fn resist_for(element: Element) -> Option<StatId> {
        match element {
            Element::Physical => None,
            Element::Fire => Some(StatId::ResistFire),
            Element::Frost => Some(StatId::ResistFrost),
            Element::Storm => Some(StatId::ResistStorm),
            Element::Poison => Some(StatId::ResistPoison),
            Element::Shadow => Some(StatId::ResistShadow),
        }
    }

    #[inline]
    pub const fn element_damage(element: Element) -> StatId {
        match element {
            Element::Physical => StatId::DmgPhysical,
            Element::Fire => StatId::DmgFire,
            Element::Frost => StatId::DmgFrost,
            Element::Storm => StatId::DmgStorm,
            Element::Poison => StatId::DmgPoison,
            Element::Shadow => StatId::DmgShadow,
        }
    }

    #[inline]
    pub const fn tag_damage(tag: SkillTag) -> Option<StatId> {
        match tag {
            SkillTag::Basic => Some(StatId::DmgBasic),
            SkillTag::Core => Some(StatId::DmgCore),
            SkillTag::Defensive => Some(StatId::DmgDefensive),
            SkillTag::Mobility => Some(StatId::DmgMobility),
            SkillTag::Mastery => Some(StatId::DmgMastery),
            SkillTag::Ultimate => Some(StatId::DmgUltimate),
            SkillTag::Melee => Some(StatId::DmgMelee),
            SkillTag::Ranged => Some(StatId::DmgRanged),
            SkillTag::Area => Some(StatId::DmgArea),
            SkillTag::Projectile
            | SkillTag::Movement
            | SkillTag::Shout
            | SkillTag::Trap
            | SkillTag::Buff
            | SkillTag::Heal
            | SkillTag::Physical
            | SkillTag::Fire
            | SkillTag::Frost
            | SkillTag::Storm
            | SkillTag::Poison
            | SkillTag::Shadow
            | SkillTag::Minion => None,
        }
    }
}

/// A single additive (`more = false`) or multiplicative (`more = true`) stat modifier.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mod {
    pub stat: StatId,
    pub value: f32,
    pub more: bool,
}

impl Mod {
    #[inline]
    pub const fn add(stat: StatId, value: f32) -> Self {
        Self {
            stat,
            value,
            more: false,
        }
    }

    #[inline]
    pub const fn more(stat: StatId, value: f32) -> Self {
        Self {
            stat,
            value,
            more: true,
        }
    }
}

/// Accumulated additive (`add`, starting at `0`) and multiplicative (`more`, starting at `1`) totals.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Totals {
    pub add: [f32; STAT_COUNT],
    pub more: [f32; STAT_COUNT],
}

impl Default for Totals {
    fn default() -> Self {
        Self::new()
    }
}

impl Totals {
    #[inline]
    pub const fn new() -> Self {
        Self {
            add: [0.0; STAT_COUNT],
            more: [1.0; STAT_COUNT],
        }
    }

    #[inline]
    pub fn reset(&mut self) {
        self.add = [0.0; STAT_COUNT];
        self.more = [1.0; STAT_COUNT];
    }

    #[inline]
    pub fn apply(&mut self, m: Mod, scale: f32) {
        let idx = m.stat.index();
        if m.more {
            self.more[idx] *= 1.0 + m.value * scale;
        } else {
            self.add[idx] += m.value * scale;
        }
    }

    #[inline]
    pub const fn add_of(&self, stat: StatId) -> f32 {
        self.add[stat.index()]
    }

    #[inline]
    pub const fn more_of(&self, stat: StatId) -> f32 {
        self.more[stat.index()]
    }
}

/// Player-allocated attribute points (`mmo.md` §13.3).
///
/// Applied to [`Totals`] as synthetic `add` modifiers so [`derive`] needs no change.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Attributes {
    pub might: u16,
    pub grace: u16,
    pub vigor: u16,
    pub mind: u16,
}

impl Attributes {
    pub const ZERO: Attributes = Attributes {
        might: 0,
        grace: 0,
        vigor: 0,
        mind: 0,
    };

    #[inline]
    pub const fn get(&self, attr: Attr) -> u16 {
        match attr {
            Attr::Might => self.might,
            Attr::Grace => self.grace,
            Attr::Vigor => self.vigor,
            Attr::Mind => self.mind,
        }
    }

    #[inline]
    pub fn set(&mut self, attr: Attr, points: u16) {
        match attr {
            Attr::Might => self.might = points,
            Attr::Grace => self.grace = points,
            Attr::Vigor => self.vigor = points,
            Attr::Mind => self.mind = points,
        }
    }

    #[inline]
    pub const fn spent(&self) -> u32 {
        self.might as u32 + self.grace as u32 + self.vigor as u32 + self.mind as u32
    }

    /// Synthetic `"attributes"` source modifiers (`mmo.md` §13.3).
    #[inline]
    pub const fn mods(&self) -> [Mod; 4] {
        [
            Mod::add(StatId::Might, self.might as f32),
            Mod::add(StatId::Grace, self.grace as f32),
            Mod::add(StatId::Vigor, self.vigor as f32),
            Mod::add(StatId::Mind, self.mind as f32),
        ]
    }

    /// Applies allocated attribute points as `add` mods on `totals`.
    #[inline]
    pub fn apply_to(&self, totals: &mut Totals) {
        for m in self.mods() {
            if m.value != 0.0 {
                totals.apply(m, 1.0);
            }
        }
    }
}

/// Total stat points earned from levels (`5` per level above 1, `mmo.md` §13.3).
#[inline]
pub const fn stat_points_earned(level: u8) -> u16 {
    (level.saturating_sub(1) as u16) * STAT_POINTS_PER_LEVEL
}

/// Final rounded values of the four core attributes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct AttrValues {
    pub might: i32,
    pub grace: i32,
    pub vigor: i32,
    pub mind: i32,
}

impl AttrValues {
    #[inline]
    pub const fn get(&self, attr: Attr) -> i32 {
        match attr {
            Attr::Might => self.might,
            Attr::Grace => self.grace,
            Attr::Vigor => self.vigor,
            Attr::Mind => self.mind,
        }
    }

    #[inline]
    pub fn set(&mut self, attr: Attr, val: i32) {
        match attr {
            Attr::Might => self.might = val,
            Attr::Grace => self.grace = val,
            Attr::Vigor => self.vigor = val,
            Attr::Mind => self.mind = val,
        }
    }
}

/// Base attributes at `level` for a class with primary attribute `primary`.
pub fn base_attributes(primary: Attr, level: u8) -> AttrValues {
    let lvl = i32::from(level) - 1;
    let mut out = AttrValues::default();
    for &a in Attr::ALL {
        let is_primary = a == primary;
        let v = 7 + if is_primary { 3 } else { 0 } + lvl * if is_primary { 2 } else { 1 };
        out.set(a, v);
    }
    out
}

/// Experience needed to advance from `level` to `level + 1` (`round(36 * level^1.55)`).
#[inline]
pub fn xp_to_next(level: u8) -> u32 {
    if level == 0 {
        return 0;
    }
    (36.0 * powf(f32::from(level), 1.55)).round() as u32
}

/// Level-difference multiplier on monster kill XP (`clamp(1 - (pl - ml - 2) * 0.2, 0.1, 1.2)`).
#[inline]
pub fn xp_factor(player_level: u8, monster_level: u8) -> f32 {
    let diff = f32::from(player_level) - f32::from(monster_level) - 2.0;
    (1.0 - diff * 0.2).clamp(0.1, 1.2)
}

/// Overworld monster level at radial distance `dist` from Hearthmere (`1 + floor(max(0, dist - 60) / 95)`).
#[inline]
pub fn level_at(dist: f32) -> u32 {
    1 + ((dist - 60.0).max(0.0) / 95.0).floor() as u32
}

/// Weapon damage range and attack rate.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Weapon {
    pub min: f32,
    pub max: f32,
    pub speed: f32,
}

/// Per-element resistances (`physical` is `0.0` in [`derive`]; armor mitigates physical hits).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct ElementResists {
    pub physical: f32,
    pub fire: f32,
    pub frost: f32,
    pub storm: f32,
    pub poison: f32,
    pub shadow: f32,
}

impl ElementResists {
    #[inline]
    pub const fn get(&self, element: Element) -> f32 {
        match element {
            Element::Physical => self.physical,
            Element::Fire => self.fire,
            Element::Frost => self.frost,
            Element::Storm => self.storm,
            Element::Poison => self.poison,
            Element::Shadow => self.shadow,
        }
    }

    #[inline]
    pub fn set(&mut self, element: Element, val: f32) {
        match element {
            Element::Physical => self.physical = val,
            Element::Fire => self.fire = val,
            Element::Frost => self.frost = val,
            Element::Storm => self.storm = val,
            Element::Poison => self.poison = val,
            Element::Shadow => self.shadow = val,
        }
    }

    #[inline]
    pub const fn with(mut self, element: Element, val: f32) -> Self {
        match element {
            Element::Physical => self.physical = val,
            Element::Fire => self.fire = val,
            Element::Frost => self.frost = val,
            Element::Storm => self.storm = val,
            Element::Poison => self.poison = val,
            Element::Shadow => self.shadow = val,
        }
        self
    }
}

/// Class numbers read by [`derive`].
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ClassNumbers {
    pub primary: Attr,
    pub resource_max: f32,
    pub resource_regen: f32,
}

impl ClassNumbers {
    #[inline]
    /// `rules`: the character's resource rules (`ContentDb::resource_rules`).
    pub fn new(cls: &ClassDef, rules: &[ResourceRule]) -> Self {
        Self {
            primary: cls.primary,
            resource_max: cls.resource.max,
            resource_regen: regen_of(rules),
        }
    }

    /// The numbers of a character without a main branch.
    #[inline]
    pub fn from_class(cls: &ClassDef) -> Self {
        Self::new(cls, &cls.resource.rules)
    }
}

/// Derived combat and utility numbers computed from [`Totals`], class, level, and main-hand weapon.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Derived {
    pub attrs: AttrValues,
    pub max_life: i32,
    pub life_regen: f32,
    pub armor: f32,
    pub resist: ElementResists,
    pub dodge: f32,
    pub block: f32,
    pub taken: f32,
    pub thorns: f32,
    pub weapon: Weapon,
    pub crit_chance: f32,
    pub crit_mult: f32,
    pub attack_speed: f32,
    pub move_speed: f32,
    pub cdr: f32,
    pub cost_mul: f32,
    pub gen_mul: f32,
    pub max_resource: i32,
    pub resource_regen: f32,
    pub main_mult: f32,
    /// Tonic strength multiplier, `1 + PotionHeal`; the base fractions are the `TONIC_*` constants in
    /// `zone/systems/skills.rs`.
    pub potion_power: f32,
    /// Tonics a full belt holds: `POTION_BASE_CHARGES + PotionCharges`, at most `POTION_MAX_CHARGES`.
    pub potion_charges: i32,
    pub gold_find: f32,
    pub magic_find: f32,
    pub xp_mul: f32,
    pub life_on_hit: f32,
    pub life_on_kill: f32,
    pub resource_on_kill: f32,
    pub status_duration: f32,
    pub cc_taken: f32,
    pub healing: f32,
    pub barrier_gen: f32,
}

/// Computes [`Derived`] stats from [`Totals`], matching Brushwild's `derive` (`stats.ts`).
pub fn derive(totals: &Totals, cls: ClassNumbers, level: u8, weapon: Option<Weapon>) -> Derived {
    let base = base_attributes(cls.primary, level);
    let all_attrs = totals.add_of(StatId::AllAttrs);
    let mut attrs = AttrValues::default();
    for &a in Attr::ALL {
        let s = StatId::from_attr(a);
        let raw = (base.get(a) as f32 + totals.add_of(s) + all_attrs) * totals.more_of(s);
        attrs.set(a, raw.round() as i32);
    }

    let mind_res = (attrs.mind as f32) * 0.0015;
    let res_all = totals.add_of(StatId::ResistAll);
    let mut resist = ElementResists::default();
    for &e in Element::ALL {
        if let Some(rs) = StatId::resist_for(e) {
            resist.set(e, (res_all + totals.add_of(rs) + mind_res).min(RESIST_CAP));
        }
    }

    let w = weapon.unwrap_or(UNARMED_WEAPON);
    let lvl = f32::from(level);
    let vigor = attrs.vigor as f32;
    let might = attrs.might as f32;
    let grace = attrs.grace as f32;

    let max_life = ((60.0 + lvl * 10.0 + vigor * 9.0 + totals.add_of(StatId::Life))
        * (1.0 + totals.add_of(StatId::LifePct))
        * totals.more_of(StatId::Life)
        * totals.more_of(StatId::LifePct))
    .round() as i32;

    Derived {
        attrs,
        max_life,
        life_regen: (0.5 + vigor * 0.08 + totals.add_of(StatId::LifeRegen))
            * totals.more_of(StatId::LifeRegen),
        armor: (totals.add_of(StatId::Armor) + might * 0.5 + lvl)
            * (1.0 + totals.add_of(StatId::ArmorPct))
            * totals.more_of(StatId::Armor),
        resist,
        dodge: (grace * 0.002 + totals.add_of(StatId::Dodge)).min(0.3),
        block: totals.add_of(StatId::Block).min(0.5),
        taken: (totals.more_of(StatId::DamageTaken) * (1.0 + totals.add_of(StatId::DamageTaken)))
            .max(0.2),
        thorns: totals.add_of(StatId::Thorns),
        weapon: w,
        crit_chance: (0.05 + grace * 0.0008 + totals.add_of(StatId::CritChance)).min(0.75),
        crit_mult: 1.5 + totals.add_of(StatId::CritDamage),
        attack_speed: ((1.0 + totals.add_of(StatId::AttackSpeed))
            * totals.more_of(StatId::AttackSpeed))
        .min(2.5),
        move_speed: ((1.0 + totals.add_of(StatId::MoveSpeed)) * totals.more_of(StatId::MoveSpeed))
            .clamp(0.35, 1.75),
        cdr: totals.add_of(StatId::Cdr).min(0.5),
        cost_mul: (1.0 - totals.add_of(StatId::CostReduction)).max(0.4),
        gen_mul: (1.0 + totals.add_of(StatId::ResourceGen)) * totals.more_of(StatId::ResourceGen),
        max_resource: (cls.resource_max + totals.add_of(StatId::ResourceMax)).round() as i32,
        resource_regen: cls.resource_regen * (1.0 + totals.add_of(StatId::ResourceRegen)),
        main_mult: 1.0 + (attrs.get(cls.primary) as f32) * 0.01,
        potion_power: 1.0 + totals.add_of(StatId::PotionHeal),
        potion_charges: (POTION_BASE_CHARGES + totals.add_of(StatId::PotionCharges).round() as i32)
            .min(POTION_MAX_CHARGES),
        gold_find: 1.0 + totals.add_of(StatId::GoldFind),
        magic_find: 1.0 + totals.add_of(StatId::MagicFind),
        xp_mul: 1.0 + totals.add_of(StatId::XpPct),
        life_on_hit: totals.add_of(StatId::LifeOnHit),
        life_on_kill: totals.add_of(StatId::LifeOnKill),
        resource_on_kill: totals.add_of(StatId::ResourceOnKill),
        status_duration: 1.0 + totals.add_of(StatId::StatusDuration),
        cc_taken: (1.0 + totals.add_of(StatId::CcDuration)).max(0.2),
        healing: (1.0 + totals.add_of(StatId::Healing)) * totals.more_of(StatId::Healing),
        barrier_gen: 1.0 + totals.add_of(StatId::BarrierGen),
    }
}

/// Situational flags active on a single hit (`stats.ts` `HitCircumstance`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct HitCircumstance {
    pub vs_elite: bool,
    pub vulnerable: bool,
    pub cc: bool,
    pub burning: bool,
    pub chilled: bool,
    pub frozen: bool,
    pub poisoned: bool,
    pub bleeding: bool,
    pub marked: bool,
    pub close: bool,
    pub distant: bool,
    pub injured: bool,
    pub healthy: bool,
    pub dot: bool,
}

/// Fixed-capacity list of [`StatId`]s contributing to a hit's damage buckets (zero heap allocation).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DamageStatList {
    items: [StatId; MAX_DAMAGE_STATS],
    len: u8,
}

impl DamageStatList {
    #[inline]
    const fn new() -> Self {
        Self {
            items: [StatId::Damage; MAX_DAMAGE_STATS],
            len: 0,
        }
    }

    #[inline]
    fn push(&mut self, stat: StatId) {
        let idx = self.len as usize;
        if idx < MAX_DAMAGE_STATS {
            self.items[idx] = stat;
            self.len += 1;
        }
    }

    #[inline]
    fn push_unique(&mut self, stat: StatId) {
        if !self.as_slice().contains(&stat) {
            self.push(stat);
        }
    }

    #[inline]
    pub fn as_slice(&self) -> &[StatId] {
        &self.items[..self.len as usize]
    }
}

impl Deref for DamageStatList {
    type Target = [StatId];

    #[inline]
    fn deref(&self) -> &[StatId] {
        self.as_slice()
    }
}

/// Collects every [`StatId`] whose `add` and `more` apply to a hit of `element`, `tags`, and `c`.
pub fn damage_stats(element: Element, tags: &[SkillTag], c: &HitCircumstance) -> DamageStatList {
    let mut out = DamageStatList::new();
    out.push(StatId::Damage);
    out.push(StatId::element_damage(element));
    for &tag in tags {
        if let Some(s) = StatId::tag_damage(tag) {
            out.push_unique(s);
        }
    }
    if c.dot {
        out.push(StatId::DmgDot);
    }
    if c.vs_elite {
        out.push(StatId::DmgVsElite);
    }
    if c.vulnerable {
        out.push(StatId::DmgVsVulnerable);
    }
    if c.cc {
        out.push(StatId::DmgVsCC);
    }
    if c.burning {
        out.push(StatId::DmgVsBurning);
    }
    if c.chilled {
        out.push(StatId::DmgVsChilled);
    }
    if c.frozen {
        out.push(StatId::DmgVsFrozen);
    }
    if c.poisoned {
        out.push(StatId::DmgVsPoisoned);
    }
    if c.bleeding {
        out.push(StatId::DmgVsBleeding);
    }
    if c.marked {
        out.push(StatId::DmgVsMarked);
    }
    if c.close {
        out.push(StatId::DmgVsClose);
    }
    if c.distant {
        out.push(StatId::DmgVsDistant);
    }
    if c.injured {
        out.push(StatId::DmgVsInjured);
    }
    if c.healthy {
        out.push(StatId::DmgWhileHealthy);
    }
    out
}

/// Summed additive (`inc`) and product multiplicative (`more`) damage buckets.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct DamageBuckets {
    pub inc: f32,
    pub more: f32,
}

/// Evaluates additive and multiplicative damage buckets across `stats`.
#[inline]
pub fn damage_buckets(totals: &Totals, stats: &[StatId]) -> DamageBuckets {
    let mut inc = 0.0;
    let mut more = 1.0;
    for &s in stats {
        inc += totals.add_of(s);
        more *= totals.more_of(s);
    }
    DamageBuckets { inc, more }
}
