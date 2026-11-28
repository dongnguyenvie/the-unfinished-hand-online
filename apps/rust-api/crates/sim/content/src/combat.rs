// Shapes from Brushwild (MIT) src/game/content/{classes,skills,effects,statuses,boons}.ts — see THIRD_PARTY_NOTICES.md
//! Classes, skills, passives, statuses, boons and effects: the data form of the reference's
//! `content/{classes,skills,effects,statuses,boons}.ts`. Names and descriptions are text keys
//! (`skill.<id>.name`, `skill.<id>.desc`, …), not fields.

use serde::{Deserialize, Serialize};

use crate::common::{Attr, Cluster, Element, Rgb, SkillCategory, SkillTag, closed};
use crate::ids::{ClassId, ItemBaseId, ParamId, SkillId, StatId, StatusId};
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
    Barrier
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
}

closed!(
    /// The 14 skill behaviours (mmo.md M4). Code, with data parameters.
    Behavior { Melee, Projectile, Nova, Blast, Zone, Dash, Leap, Buff, Heal, Barrier, Chain, Trap, Mark, Beam }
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
    pub enhance: Power,
    pub upgrades: [Upgrade; 2],
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PassiveDef {
    #[serde(rename = "id")]
    pub key: String,
    pub class: ClassId,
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
    pub effects: Vec<Effect>,
    pub icon: String,
}

/// A class resource (text `class.<id>.resource`).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceDef {
    pub max: f32,
    pub regen: f32,
    pub start_full: bool,
    #[serde(default)]
    pub on_hurt: Option<f32>,
    /// `[after seconds, per second]`.
    #[serde(default)]
    pub decay: Option<[f32; 2]>,
    pub color: Rgb,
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

/// A passive-tree cluster and the points it needs (text `cluster.<id>.name`).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClusterDef {
    pub id: Cluster,
    pub req: u8,
}

closed!(StatusKind { Debuff, Buff });
closed!(Stacking { Refresh, Stack });
closed!(Cc { Stop, Slow });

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
    pub consume: bool,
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
    #[serde(default)]
    pub tint: Option<Rgb>,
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
