// Ported from Brushwild (MIT) src/game/rules/items.ts — see THIRD_PARTY_NOTICES.md
//! Fixed-size [`ItemInstance`], affix/aspect scaling, Sacred/Ancestral quality and greater
//! affixes (`mmo.md` §4.2, §13.4, §14.1), equip checks, sell/salvage values, and item generation.

use core::ops::Deref;

use rb_sim_content::ContentDb;
use rb_sim_content::combat::{ClassDef, Effect, ParamOp, Target, TriggerAction, TriggerOn, When};
use rb_sim_content::common::{
    BaseSlot, Element, ItemKind, MonsterRank, Rarity, SkillCategory, SkillTag, SlotGroup,
};
use rb_sim_content::ids::{
    AffixId, AspectId, ClassId, GemId, ItemBaseId, MaterialId, MonsterId, ParamId, PetId, SkillId,
    StatusId, UniqueId, ZoneId,
};
use rb_sim_content::items::{AffixDef, AffixScale, ItemBaseDef, UniqueDef, ValueFormat};
use rb_sim_rng::Pcg32;

use crate::rpg::stats::{LEVEL_CAP, StatId, Weapon};
use crate::rpg::{rng_chance, rng_int_u32};

/// Maximum rolled affixes on an item (`rare` and `unique` cap at 4).
pub const MAX_ITEM_AFFIXES: usize = 4;

/// Maximum sockets on an item (`mmo.md` §4.2, §13.6).
pub const MAX_SOCKETS: usize = 3;

/// Maximum upgrade level (`+0..=+10`, `mmo.md` §13.6).
pub const MAX_UPGRADE: u8 = 10;

/// Base stat bonus per upgrade level (`+5%`, `mmo.md` §13.6).
pub const UPGRADE_STAT_PCT: f32 = 0.05;

/// Maximum concrete effects resolved from a single item.
pub const MAX_ITEM_EFFECTS: usize = 20;

/// Maximum actions inside a single trigger rule.
pub const MAX_TRIGGER_ACTIONS: usize = 4;

/// Maximum encoded roll (`0..=65535`, `mmo.md` §4.2, §13.4).
pub const ROLL_MAX: u16 = u16::MAX;

/// Midpoint roll (`~0.5`) used when a constructed unique omits an explicit power roll.
pub const ROLL_HALF: u16 = 32_768;

/// Minimum roll for a unique's fixed affixes (`0.25` of `65535`, matching `rng.range(0.25, 1)`).
pub const UNIQUE_AFFIX_ROLL_MIN: u16 = 16_384;

/// Multiplier applied to greater affixes (`× 1.5`, `mmo.md` §13.4).
pub const GREATER_AFFIX_MULT: f32 = 1.5;

/// Converts a quantized `0..=65535` roll into `[0.0, 1.0]`.
#[inline]
pub fn roll_unit(roll: u16) -> f32 {
    f32::from(roll) / 65_535.0
}

/// Quantizes a `[0.0, 1.0]` roll into `0..=65535`.
#[inline]
pub fn roll_from_unit(unit: f32) -> u16 {
    (unit.clamp(0.0, 1.0) * 65_535.0).round() as u16
}

/// MMO item quality tier (`mmo.md` §4.2, §13.4, §14.1).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
#[repr(u8)]
pub enum ItemQuality {
    #[default]
    Normal = 0,
    /// Dropped at World Tier III (Nightmare): higher item-level band and greater-affix chance.
    Sacred = 1,
    /// Dropped at World Tier IV (Torment): top item-level band and highest greater-affix chance.
    Ancestral = 2,
}

impl ItemQuality {
    /// Item-level band bonus added when an item rolls this quality (`mmo.md` §13.4).
    #[inline]
    pub const fn ilvl_bonus(self) -> u16 {
        match self {
            ItemQuality::Normal => 0,
            ItemQuality::Sacred => 5,
            ItemQuality::Ancestral => 10,
        }
    }

    /// Per-affix probability of rolling as a greater affix (`× 1.5` value, Tier III+ only).
    #[inline]
    pub const fn greater_affix_chance(self) -> f32 {
        match self {
            ItemQuality::Normal => 0.0,
            ItemQuality::Sacred => 0.15,
            ItemQuality::Ancestral => 0.25,
        }
    }
}

/// Instance world tier (`mmo.md` M14, §14.1).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
#[repr(u8)]
pub enum WorldTier {
    #[default]
    I = 1,
    II = 2,
    III = 3,
    IV = 4,
}

impl WorldTier {
    /// Default [`ItemQuality`] for drops in this world tier (`mmo.md` §13.4, §14.1).
    #[inline]
    pub const fn item_quality(self) -> ItemQuality {
        match self {
            WorldTier::I | WorldTier::II => ItemQuality::Normal,
            WorldTier::III => ItemQuality::Sacred,
            WorldTier::IV => ItemQuality::Ancestral,
        }
    }

    /// Whether drops in this tier may roll greater affixes (`mmo.md` §13.4: Tier III+ only).
    #[inline]
    pub const fn allows_greater_affixes(self) -> bool {
        matches!(self, WorldTier::III | WorldTier::IV)
    }

    /// Rarity-weight multiplier (`mmo.md` §14.1: Tier II `× 1.25`).
    #[inline]
    pub const fn rarity_weight_mul(self) -> f32 {
        match self {
            WorldTier::I => 1.0,
            WorldTier::II | WorldTier::III => 1.25,
            WorldTier::IV => 1.5,
        }
    }

    /// Extra legendary weight multiplier (`mmo.md` §14.1: Tier III+ `aspects × 2`).
    #[inline]
    pub const fn legendary_weight_mul(self) -> f32 {
        match self {
            WorldTier::I | WorldTier::II => 1.0,
            WorldTier::III | WorldTier::IV => 2.0,
        }
    }

    /// Extra unique weight multiplier (`mmo.md` §14.1: Tier IV `uniques × 2`).
    #[inline]
    pub const fn unique_weight_mul(self) -> f32 {
        match self {
            WorldTier::I | WorldTier::II | WorldTier::III => 1.0,
            WorldTier::IV => 2.0,
        }
    }

    /// Kill XP multiplier for the tier (`mmo.md` §14.1).
    #[inline]
    pub const fn xp_mul(self) -> f32 {
        match self {
            WorldTier::I => 1.0,
            WorldTier::II => 1.2,
            WorldTier::III => 2.0,
            WorldTier::IV => 3.0,
        }
    }
}

/// Source rank for rarity and loot rolls (`MonsterRank` plus `Chest`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DropRank {
    Normal,
    Elite,
    Boss,
    Chest,
}

impl From<MonsterRank> for DropRank {
    #[inline]
    fn from(rank: MonsterRank) -> Self {
        match rank {
            MonsterRank::Normal => DropRank::Normal,
            MonsterRank::Elite => DropRank::Elite,
            MonsterRank::Boss => DropRank::Boss,
        }
    }
}

/// One rolled affix on an [`ItemInstance`] (`mmo.md` §4.2).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RolledAffix {
    pub id: AffixId,
    pub roll: u16,
    pub greater: bool,
    pub skill: Option<SkillId>,
}

impl RolledAffix {
    pub const EMPTY: RolledAffix = RolledAffix {
        id: AffixId(0),
        roll: 0,
        greater: false,
        skill: None,
    };

    #[inline]
    pub const fn new(id: AffixId, roll: u16) -> Self {
        Self {
            id,
            roll,
            greater: false,
            skill: None,
        }
    }

    #[inline]
    pub const fn new_greater(id: AffixId, roll: u16) -> Self {
        Self {
            id,
            roll,
            greater: true,
            skill: None,
        }
    }

    #[inline]
    pub const fn with_skill(id: AffixId, roll: u16, skill: SkillId) -> Self {
        Self {
            id,
            roll,
            greater: false,
            skill: Some(skill),
        }
    }
}

/// Legendary aspect rolled onto an [`ItemInstance`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RolledAspect {
    pub id: AspectId,
    pub roll: u16,
}

/// Durability points of a new item (§13.5).
pub const MAX_DURABILITY: u8 = 100;

/// Where an item came from (`items.source`, `mmo.md` §4.2). Set when the sim makes the item;
/// a stored row keeps its own source.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
#[repr(u8)]
pub enum ItemOrigin {
    #[default]
    Drop = 0,
    /// Bought from vendor stock or gambled at the tinker.
    Vendor = 1,
    Quest = 2,
    Starter = 3,
    Craft = 7,
}

/// Fixed-size, heap-free item instance (`mmo.md` §8.1, §8.2).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ItemInstance {
    pub uid: u64,
    pub base: ItemBaseId,
    pub rarity: Rarity,
    pub quality: ItemQuality,
    pub ilvl: u16,
    affixes: [RolledAffix; MAX_ITEM_AFFIXES],
    affix_len: u8,
    pub aspect: Option<RolledAspect>,
    pub unique: Option<UniqueId>,
    /// Roll (`0..=65535`) for a unique's inherent power; defaults to [`ROLL_HALF`].
    pub power_roll: u16,
    /// Indices `[first, second]` into `rare.first.<n>` and `rare.<slot>.<n>` for rare items.
    pub rare_name: Option<[u16; 2]>,
    pub class_id: Option<ClassId>,
    pub junk: bool,
    pub fresh: bool,
    pub bound: bool,
    /// Durability left (§13.5), [`MAX_DURABILITY`] when new; at 0 the item gives no stats
    /// while worn, until repaired.
    pub durability: u8,
    pub origin: ItemOrigin,
    /// Upgrade level `+0..=+10` (§13.6).
    pub upgrade: u8,
    /// Carved socket count (`0..=max_sockets_for`).
    pub socket_count: u8,
    /// Gems inserted into sockets `0..socket_count`.
    pub sockets: [Option<GemId>; MAX_SOCKETS],
    /// Affix slot locked by the first reroll/enchant (§13.6).
    pub reroll_slot: Option<u8>,
    /// Number of rerolls performed on this item (cost doubles per reroll).
    pub reroll_count: u8,
}

impl ItemInstance {
    #[inline]
    pub const fn new(uid: u64, base: ItemBaseId, rarity: Rarity, ilvl: u16) -> Self {
        Self {
            uid,
            base,
            rarity,
            quality: ItemQuality::Normal,
            ilvl,
            affixes: [RolledAffix::EMPTY; MAX_ITEM_AFFIXES],
            affix_len: 0,
            aspect: None,
            unique: None,
            power_roll: ROLL_HALF,
            rare_name: None,
            class_id: None,
            junk: false,
            fresh: false,
            bound: false,
            durability: MAX_DURABILITY,
            origin: ItemOrigin::Drop,
            upgrade: 0,
            socket_count: 0,
            sockets: [None; MAX_SOCKETS],
            reroll_slot: None,
            reroll_count: 0,
        }
    }

    #[inline]
    pub const fn upgrade_mult(&self) -> f32 {
        1.0 + UPGRADE_STAT_PCT * (self.upgrade as f32)
    }

    #[inline]
    pub fn set_affix(&mut self, idx: usize, affix: RolledAffix) -> bool {
        if idx >= self.affix_len as usize {
            return false;
        }
        self.affixes[idx] = affix;
        true
    }

    #[inline]
    pub fn affixes(&self) -> &[RolledAffix] {
        &self.affixes[..self.affix_len as usize]
    }

    #[inline]
    pub fn push_affix(&mut self, affix: RolledAffix) -> bool {
        let idx = self.affix_len as usize;
        if idx >= MAX_ITEM_AFFIXES {
            return false;
        }
        self.affixes[idx] = affix;
        self.affix_len += 1;
        true
    }

    pub fn with_affixes(mut self, list: &[RolledAffix]) -> Self {
        self.affix_len = 0;
        for &a in list {
            let _ = self.push_affix(a);
        }
        self
    }

    #[inline]
    pub fn greater_affix_count(&self) -> u8 {
        let mut n = 0u8;
        for a in self.affixes() {
            if a.greater {
                n += 1;
            }
        }
        n
    }
}

/// Concrete trigger action with all [`rb_sim_content::num::Num`] formulas evaluated.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ResolvedTriggerAction {
    Status {
        status: StatusId,
        duration: f32,
        potency: f32,
        stacks: u8,
        to: Target,
    },
    Resource {
        amount: f32,
    },
    Heal {
        pct: f32,
    },
    Refund,
    Explode {
        radius: f32,
        coef: f32,
        element: Element,
    },
    Cooldowns {
        seconds: f32,
    },
    Barrier {
        pct: f32,
        duration: f32,
    },
    Sketch {
        pet: PetId,
        count: u8,
        cap: u8,
        power: f32,
        duration: f32,
        near: f32,
    },
    Cast {
        skill: SkillId,
    },
    Spread {
        status: StatusId,
        count: u8,
        radius: f32,
    },
}

impl ResolvedTriggerAction {
    pub fn from_content(action: &TriggerAction, x: f32) -> Self {
        match *action {
            TriggerAction::Status {
                status,
                duration,
                potency,
                stacks,
                to,
            } => Self::Status {
                status,
                duration: duration.eval(x, 1.0),
                potency: potency.eval(x, 1.0),
                stacks,
                to,
            },
            TriggerAction::Resource { amount } => Self::Resource {
                amount: amount.eval(x, 1.0),
            },
            TriggerAction::Heal { pct } => Self::Heal {
                pct: pct.eval(x, 1.0),
            },
            TriggerAction::Refund => Self::Refund,
            TriggerAction::Explode {
                radius,
                coef,
                element,
            } => Self::Explode {
                radius,
                coef: coef.eval(x, 1.0),
                element,
            },
            TriggerAction::Cooldowns { seconds } => Self::Cooldowns {
                seconds: seconds.eval(x, 1.0),
            },
            TriggerAction::Barrier { pct, duration } => Self::Barrier {
                pct: pct.eval(x, 1.0),
                duration: duration.eval(x, 1.0),
            },
            TriggerAction::Sketch {
                pet,
                count,
                cap,
                power,
                duration,
                near,
            } => Self::Sketch {
                pet,
                count,
                cap,
                power: power.eval(x, 1.0),
                duration: duration.eval(x, 1.0),
                near,
            },
            TriggerAction::Spread {
                status,
                count,
                radius,
            } => Self::Spread {
                status,
                count,
                radius,
            },
            TriggerAction::Cast { skill } => Self::Cast { skill },
        }
    }
}

/// Fixed-capacity list of [`ResolvedTriggerAction`]s (zero heap allocation).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct TriggerActions {
    items: [ResolvedTriggerAction; MAX_TRIGGER_ACTIONS],
    len: u8,
}

impl TriggerActions {
    #[inline]
    pub const fn new() -> Self {
        Self {
            items: [ResolvedTriggerAction::Refund; MAX_TRIGGER_ACTIONS],
            len: 0,
        }
    }

    #[inline]
    pub fn push(&mut self, action: ResolvedTriggerAction) {
        let idx = self.len as usize;
        if idx < MAX_TRIGGER_ACTIONS {
            self.items[idx] = action;
            self.len += 1;
        }
    }

    #[inline]
    pub fn as_slice(&self) -> &[ResolvedTriggerAction] {
        &self.items[..self.len as usize]
    }
}

impl Default for TriggerActions {
    fn default() -> Self {
        Self::new()
    }
}

impl Deref for TriggerActions {
    type Target = [ResolvedTriggerAction];

    #[inline]
    fn deref(&self) -> &[ResolvedTriggerAction] {
        self.as_slice()
    }
}

/// Concrete effect with [`StatId`] resolved and [`rb_sim_content::num::Num`] evaluated.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ResolvedEffect {
    Stat {
        stat: StatId,
        value: f32,
        more: bool,
        when: Option<When>,
    },
    Param {
        skill: Option<SkillId>,
        tag: Option<SkillTag>,
        key: ParamId,
        op: ParamOp,
        value: f32,
    },
    Ranks {
        skill: Option<SkillId>,
        category: Option<SkillCategory>,
        value: f32,
    },
    OnHit {
        skill: Option<SkillId>,
        tag: Option<SkillTag>,
        status: StatusId,
        chance: f32,
        duration: f32,
        potency: f32,
        stacks: u8,
    },
    Trigger {
        on: TriggerOn,
        skill: Option<SkillId>,
        tag: Option<SkillTag>,
        chance: f32,
        icd: f32,
        when: Option<When>,
        actions: TriggerActions,
    },
    Element {
        skill: SkillId,
        element: Element,
    },
}

/// Evaluates a content [`Effect`] with runtime roll/potency `x`.
pub fn resolve_effect(db: &ContentDb, effect: &Effect, x: f32) -> Option<ResolvedEffect> {
    match effect {
        Effect::Stat {
            stat,
            value,
            more,
            when,
        } => Some(ResolvedEffect::Stat {
            stat: StatId::from_content(db, *stat)?,
            value: value.eval(x, 1.0),
            more: *more,
            when: *when,
        }),
        Effect::Param {
            skill,
            tag,
            key,
            op,
            value,
        } => Some(ResolvedEffect::Param {
            skill: *skill,
            tag: *tag,
            key: *key,
            op: *op,
            value: value.eval(x, 1.0),
        }),
        Effect::Ranks {
            skill,
            category,
            value,
        } => Some(ResolvedEffect::Ranks {
            skill: *skill,
            category: *category,
            value: value.eval(x, 1.0),
        }),
        Effect::OnHit {
            skill,
            tag,
            status,
            chance,
            duration,
            potency,
            stacks,
        } => Some(ResolvedEffect::OnHit {
            skill: *skill,
            tag: *tag,
            status: *status,
            chance: chance.unwrap_or(1.0),
            duration: duration.eval(x, 1.0),
            potency: potency.eval(x, 1.0),
            stacks: stacks.unwrap_or(1),
        }),
        Effect::Trigger {
            on,
            skill,
            tag,
            chance,
            icd,
            when,
            actions,
        } => {
            let mut resolved_actions = TriggerActions::new();
            for a in actions {
                resolved_actions.push(ResolvedTriggerAction::from_content(a, x));
            }
            Some(ResolvedEffect::Trigger {
                on: *on,
                skill: *skill,
                tag: *tag,
                chance: chance.unwrap_or(1.0),
                icd: icd.unwrap_or(0.0),
                when: *when,
                actions: resolved_actions,
            })
        }
        &Effect::Element { skill, element } => Some(ResolvedEffect::Element { skill, element }),
    }
}

/// Fixed-capacity list of [`ResolvedEffect`]s produced by [`item_effects`].
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ItemEffectList {
    items: [ResolvedEffect; MAX_ITEM_EFFECTS],
    len: u8,
}

impl ItemEffectList {
    const PLACEHOLDER: ResolvedEffect = ResolvedEffect::Ranks {
        skill: None,
        category: None,
        value: 0.0,
    };

    #[inline]
    const fn new() -> Self {
        Self {
            items: [Self::PLACEHOLDER; MAX_ITEM_EFFECTS],
            len: 0,
        }
    }

    #[inline]
    fn push(&mut self, effect: ResolvedEffect) {
        let idx = self.len as usize;
        if idx < MAX_ITEM_EFFECTS {
            self.items[idx] = effect;
            self.len += 1;
        }
    }

    #[inline]
    pub fn as_slice(&self) -> &[ResolvedEffect] {
        &self.items[..self.len as usize]
    }
}

impl Deref for ItemEffectList {
    type Target = [ResolvedEffect];

    #[inline]
    fn deref(&self) -> &[ResolvedEffect] {
        self.as_slice()
    }
}

/// Item-power bonus per [`Rarity`] (`RARITY_BONUS` in `items.ts`).
#[inline]
pub const fn rarity_bonus(rarity: Rarity) -> u32 {
    match rarity {
        Rarity::Common => 0,
        Rarity::Magic => 5,
        Rarity::Rare => 10,
        Rarity::Legendary => 20,
        Rarity::Unique => 25,
    }
}

/// Numeric rank `0..=4` of a [`Rarity`] (`rarityRank` in `items.ts`).
#[inline]
pub const fn rarity_rank(rarity: Rarity) -> u8 {
    match rarity {
        Rarity::Common => 0,
        Rarity::Magic => 1,
        Rarity::Rare => 2,
        Rarity::Legendary => 3,
        Rarity::Unique => 4,
    }
}

/// Item power (`ilvl * 10 + RARITY_BONUS`, `mmo.md` §13.4).
#[inline]
pub const fn item_power(item: &ItemInstance) -> u32 {
    (item.ilvl as u32) * 10 + rarity_bonus(item.rarity)
}

/// Minimum character level to equip `item` (`clamp(ilvl - 2, 1, LEVEL_CAP)`).
#[inline]
pub fn required_level(item: &ItemInstance) -> u8 {
    let raw = i32::from(item.ilvl) - 2;
    raw.clamp(1, i32::from(LEVEL_CAP)) as u8
}

#[inline]
fn growth(ilvl: u16, per: f32) -> f32 {
    1.0 + per * f32::from(ilvl.saturating_sub(1))
}

/// Scaled weapon damage and speed if `item` is a weapon (`weaponOf` in `items.ts`).
pub fn weapon_of(db: &ContentDb, item: Option<&ItemInstance>) -> Option<Weapon> {
    let it = item?;
    let base = db.item_bases.get(it.base.index())?;
    let dmg = base.dmg?;
    let g = growth(it.ilvl, 0.28) * it.upgrade_mult();
    Some(Weapon {
        min: (dmg[0] * g).round(),
        max: (dmg[1] * g).round(),
        speed: base.speed.unwrap_or(1.2),
    })
}

/// Scaled armor value of `item` (`armorOf` in `items.ts`).
pub fn armor_of(db: &ContentDb, item: &ItemInstance) -> i32 {
    let Some(base) = db.item_bases.get(item.base.index()) else {
        return 0;
    };
    let Some(armor) = base.armor else {
        return 0;
    };
    (armor * growth(item.ilvl, 0.22) * item.upgrade_mult()).round() as i32
}

/// Evaluates an affix value for a `[0.0, 1.0]` float `unit_roll`, `ilvl`, and `greater` flag.
pub fn affix_value_unit(def: &AffixDef, unit_roll: f32, ilvl: u16, greater: bool) -> f32 {
    let [lo, hi] = def.range;
    let mut v = lo + (hi - lo) * unit_roll;
    let k = f32::from(ilvl.saturating_sub(1));
    match def.scale {
        AffixScale::Flat => v *= 1.0 + 0.2 * k,
        AffixScale::Attr => v *= 1.0 + 0.12 * k,
        AffixScale::Pct => v *= 1.0 + 0.008 * k,
        AffixScale::None => {}
    }
    if greater {
        v *= GREATER_AFFIX_MULT;
    }
    if def.whole {
        v = v.round().max(1.0);
    }
    v
}

/// Evaluates an affix value from a quantized `0..=65535` `roll`.
#[inline]
pub fn affix_value(def: &AffixDef, roll: u16, ilvl: u16, greater: bool) -> f32 {
    affix_value_unit(def, roll_unit(roll), ilvl, greater)
}

/// Evaluates an aspect or unique power value for a `[0.0, 1.0]` `unit_roll` (`aspectValue` in `items.ts`).
#[inline]
pub fn aspect_value_unit(range: [f32; 2], format: ValueFormat, unit_roll: f32, ilvl: u16) -> f32 {
    let [lo, hi] = range;
    let v = lo + (hi - lo) * unit_roll;
    if format == ValueFormat::Int {
        v.round()
    } else {
        v * (1.0 + 0.004 * f32::from(ilvl.saturating_sub(1)))
    }
}

/// Evaluates an aspect or unique power value from a quantized `0..=65535` `roll`.
#[inline]
pub fn aspect_value(range: [f32; 2], format: ValueFormat, roll: u16, ilvl: u16) -> f32 {
    aspect_value_unit(range, format, roll_unit(roll), ilvl)
}

/// Resolves the active legendary aspect or unique power `(effects, rolled_value)` on `item`.
pub fn power_of<'a>(db: &'a ContentDb, item: &ItemInstance) -> Option<(&'a [Effect], f32)> {
    if let Some(uid) = item.unique {
        let u = db.uniques.get(uid.index())?;
        let val = aspect_value(u.power.range, u.power.format, item.power_roll, item.ilvl);
        return Some((&u.power.effects, val));
    }
    if let Some(asp) = item.aspect {
        let a = db.aspects.get(asp.id.index())?;
        let val = aspect_value(a.range, a.format, asp.roll, item.ilvl);
        return Some((&a.effects, val));
    }
    None
}

/// Collects every resolved effect contributed by `item` (`itemEffects` in `items.ts`).
pub fn item_effects(db: &ContentDb, item: &ItemInstance) -> ItemEffectList {
    let mut out = ItemEffectList::new();
    let Some(base) = db.item_bases.get(item.base.index()) else {
        return out;
    };
    // A mount never adds a combat stat (`mmo.md` §13.3): its speed is applied by the movement.
    if base.kind == ItemKind::Mount {
        return out;
    }

    let upg = item.upgrade_mult();
    for imp in &base.implicit {
        if let Some(stat) = StatId::from_content(db, imp.stat) {
            out.push(ResolvedEffect::Stat {
                stat,
                value: imp.value * upg,
                more: false,
                when: None,
            });
        }
    }

    let armor = armor_of(db, item);
    if armor != 0 {
        out.push(ResolvedEffect::Stat {
            stat: StatId::Armor,
            value: armor as f32,
            more: false,
            when: None,
        });
    }

    for r in item.affixes() {
        let Some(a) = db.affixes.get(r.id.index()) else {
            continue;
        };
        let v = affix_value(a, r.roll, item.ilvl, r.greater);
        let is_ranks = db
            .stats
            .get(a.stat.index())
            .is_some_and(|s| s.key == "ranks");
        if is_ranks {
            out.push(ResolvedEffect::Ranks {
                skill: r.skill,
                category: a.category,
                value: v,
            });
        } else if let Some(stat) = StatId::from_content(db, a.stat) {
            out.push(ResolvedEffect::Stat {
                stat,
                value: v,
                more: false,
                when: None,
            });
        }
    }

    if let Some((effects, val)) = power_of(db, item) {
        for e in effects {
            if let Some(resolved) = resolve_effect(db, e, val) {
                out.push(resolved);
            }
        }
    }

    for i in 0..usize::from(item.socket_count).min(MAX_SOCKETS) {
        if let Some(gem_id) = item.sockets[i]
            && let Some(gem) = db.gems.get(gem_id.index())
        {
            let m = match base.kind {
                ItemKind::Weapon | ItemKind::Offhand => &gem.weapon,
                ItemKind::Armor => &gem.armor,
                ItemKind::Jewelry => &gem.jewelry,
                ItemKind::Mount => continue,
            };
            if let Some(stat) = StatId::from_content(db, m.stat) {
                out.push(ResolvedEffect::Stat {
                    stat,
                    value: m.value,
                    more: m.more,
                    when: None,
                });
            }
        }
    }

    out
}

/// Maximum number of sockets an item base can hold (`mmo.md` §13.6, `SOCKETS_MAX = 3`).
#[inline]
pub fn max_sockets_for(db: &ContentDb, base_id: ItemBaseId) -> u8 {
    let Some(base) = db.item_bases.get(base_id.index()) else {
        return 0;
    };
    sockets_for_slot(base.slot, base.hands == Some(2))
}

/// The socket cap of a slot (`mmo.md` §13.4); a two-handed weapon holds one more.
#[inline]
pub const fn sockets_for_slot(slot: BaseSlot, two_handed: bool) -> u8 {
    match slot {
        BaseSlot::Chest => 3,
        BaseSlot::Weapon => {
            if two_handed {
                3
            } else {
                2
            }
        }
        BaseSlot::Helm | BaseSlot::Legs | BaseSlot::Offhand => 2,
        BaseSlot::Gloves | BaseSlot::Boots | BaseSlot::Amulet | BaseSlot::Ring => 1,
        BaseSlot::Mount => 0,
    }
}

/// Whether `slot` is covered by any [`SlotGroup`] in `groups`.
#[inline]
pub fn slot_in_groups(slot: BaseSlot, groups: &[SlotGroup]) -> bool {
    // No affix, aspect or gem ever lands on a mount, not even an `any` one.
    if matches!(slot, BaseSlot::Mount) {
        return false;
    }
    groups.iter().any(|&g| match g {
        SlotGroup::Any => true,
        SlotGroup::Armor => matches!(
            slot,
            BaseSlot::Helm | BaseSlot::Chest | BaseSlot::Gloves | BaseSlot::Legs | BaseSlot::Boots
        ),
        SlotGroup::Jewelry => matches!(slot, BaseSlot::Amulet | BaseSlot::Ring),
        SlotGroup::Helm => slot == BaseSlot::Helm,
        SlotGroup::Chest => slot == BaseSlot::Chest,
        SlotGroup::Gloves => slot == BaseSlot::Gloves,
        SlotGroup::Legs => slot == BaseSlot::Legs,
        SlotGroup::Boots => slot == BaseSlot::Boots,
        SlotGroup::Amulet => slot == BaseSlot::Amulet,
        SlotGroup::Ring => slot == BaseSlot::Ring,
        SlotGroup::Weapon => slot == BaseSlot::Weapon,
        SlotGroup::Offhand => slot == BaseSlot::Offhand,
    })
}

/// Item tier index (`0..tiers.len()`) for `ilvl` (`tierName` in `items.ts`).
pub fn tier_index(db: &ContentDb, ilvl: u16) -> u8 {
    let mut best = 0u8;
    for (i, t) in db.item_rules.tiers.iter().enumerate() {
        if ilvl >= u16::from(t.min_ilvl) {
            best = i as u8;
        }
    }
    best
}

/// Vendor sell price in gold (`sellValue` in `items.ts`).
pub fn sell_value(db: &ContentDb, item: &ItemInstance) -> u32 {
    let sell_mul = db
        .item_rules
        .rarities
        .iter()
        .find(|r| r.rarity == item.rarity)
        .map_or(1.0, |r| r.sell);
    ((4.0 + f32::from(item.ilvl) * 2.2) * sell_mul).round() as u32
}

/// Fixed-capacity salvage material yield (`salvageYield` in `items.ts`, at most 2 materials).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SalvageYield {
    items: [(MaterialId, u16); 2],
    len: u8,
}

impl SalvageYield {
    #[inline]
    const fn new() -> Self {
        Self {
            items: [(MaterialId(0), 0); 2],
            len: 0,
        }
    }

    #[inline]
    fn push(&mut self, id: Option<usize>, count: u16) {
        if let Some(raw) = id {
            let idx = self.len as usize;
            if idx < 2 {
                self.items[idx] = (MaterialId(raw as u16), count);
                self.len += 1;
            }
        }
    }

    #[inline]
    pub fn as_slice(&self) -> &[(MaterialId, u16)] {
        &self.items[..self.len as usize]
    }
}

impl Deref for SalvageYield {
    type Target = [(MaterialId, u16)];

    #[inline]
    fn deref(&self) -> &[(MaterialId, u16)] {
        self.as_slice()
    }
}

/// Materials yielded by salvaging `item` (`salvageYield` in `items.ts`).
pub fn salvage_yield(db: &ContentDb, item: &ItemInstance) -> SalvageYield {
    let n = 1 + item.ilvl / 15;
    let mut out = SalvageYield::new();
    match item.rarity {
        // One soot each: the +1 to +4 re-ink needs it from level 1, so it may not wait for the
        // level 38 monsters (mmo.md §13.6).
        Rarity::Common => {
            out.push(db.materials.find("scrap"), n);
            out.push(db.materials.find("soot"), 1);
        }
        Rarity::Magic => {
            out.push(db.materials.find("scrap"), n + 1);
            out.push(db.materials.find("soot"), 1);
        }
        Rarity::Rare => {
            out.push(db.materials.find("scrap"), n + 1);
            out.push(db.materials.find("thread"), n);
        }
        Rarity::Legendary | Rarity::Unique => {
            out.push(db.materials.find("thread"), n + 1);
            out.push(db.materials.find("inkstone"), 1);
        }
    }
    out
}

/// Why [`can_equip`] rejected an item.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EquipError {
    UnknownItem,
    WrongWeapon,
    WrongOffhand,
    LevelTooLow { required: u8 },
}

/// Checks class weapon/offhand restrictions and level requirement (`canEquip` in `items.ts`).
pub fn can_equip(
    db: &ContentDb,
    cls: &ClassDef,
    item: &ItemInstance,
    level: u8,
) -> Result<(), EquipError> {
    let Some(base) = db.item_bases.get(item.base.index()) else {
        return Err(EquipError::UnknownItem);
    };
    if base.kind == ItemKind::Weapon
        && !base
            .weapon_type
            .as_ref()
            .is_some_and(|wt| cls.weapons.iter().any(|w| w == wt))
    {
        return Err(EquipError::WrongWeapon);
    }
    if base.kind == ItemKind::Offhand
        && !base
            .weapon_type
            .as_ref()
            .is_some_and(|wt| cls.offhands.iter().any(|w| w == wt))
    {
        return Err(EquipError::WrongOffhand);
    }
    let req = required_level(item);
    if level < req {
        return Err(EquipError::LevelTooLow { required: req });
    }
    Ok(())
}

/// Whether `cls` can naturally roll and equip `base` (`usableBy` in `items.ts`).
pub fn usable_by(cls: &ClassDef, base_id: ItemBaseId, base: &ItemBaseDef) -> bool {
    let allowed_special = !base.special || cls.gear.contains(&base_id);
    let allowed_kind = match base.kind {
        ItemKind::Weapon => base
            .weapon_type
            .as_ref()
            .is_some_and(|wt| cls.weapons.iter().any(|w| w == wt)),
        ItemKind::Offhand => base
            .weapon_type
            .as_ref()
            .is_some_and(|wt| cls.offhands.iter().any(|w| w == wt)),
        ItemKind::Armor | ItemKind::Jewelry => true,
        // Mounts never roll as gear: they drop by their own roll (`mount_drop`).
        ItemKind::Mount => false,
    };
    allowed_special && allowed_kind
}

/// Whether an affix or aspect with `groups` fits on `base` (`fits` in `items.ts`).
pub fn fits_slot_groups(groups: &[SlotGroup], base: &ItemBaseDef) -> bool {
    if base.kind == ItemKind::Mount {
        return false;
    }
    groups.iter().any(|g| match g {
        SlotGroup::Any => true,
        SlotGroup::Armor => base.kind == ItemKind::Armor,
        SlotGroup::Jewelry => base.kind == ItemKind::Jewelry,
        SlotGroup::Offhand => base.slot == BaseSlot::Offhand || base.kind == ItemKind::Offhand,
        SlotGroup::Helm => base.slot == BaseSlot::Helm,
        SlotGroup::Chest => base.slot == BaseSlot::Chest,
        SlotGroup::Gloves => base.slot == BaseSlot::Gloves,
        SlotGroup::Legs => base.slot == BaseSlot::Legs,
        SlotGroup::Boots => base.slot == BaseSlot::Boots,
        SlotGroup::Amulet => base.slot == BaseSlot::Amulet,
        SlotGroup::Ring => base.slot == BaseSlot::Ring,
        SlotGroup::Weapon => base.slot == BaseSlot::Weapon,
    })
}

/// Context for [`roll_rarity`].
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct RarityOdds {
    pub magic_find: f32,
    pub rank: DropRank,
    pub ilvl: u16,
    pub tier: WorldTier,
}

impl RarityOdds {
    #[inline]
    pub const fn new(magic_find: f32, rank: DropRank, ilvl: u16) -> Self {
        Self {
            magic_find,
            rank,
            ilvl,
            tier: WorldTier::I,
        }
    }
}

/// The relative weight of each rarity for one drop (`mmo.md` §13.4, §14.1); [`roll_rarity`] picks
/// from these. The site's rates page prints them (`rb_bin_site_rates`).
pub fn rarity_weights(odds: &RarityOdds) -> [(Rarity, f32); 5] {
    let rank_mul = match odds.rank {
        DropRank::Boss => 3.0,
        DropRank::Chest => 2.0,
        DropRank::Elite => 1.8,
        DropRank::Normal => 1.0,
    };
    let lift = odds.magic_find * rank_mul * odds.tier.rarity_weight_mul();
    [
        (
            Rarity::Common,
            if odds.rank == DropRank::Normal {
                50.0
            } else {
                18.0
            },
        ),
        (Rarity::Magic, 34.0),
        (Rarity::Rare, 13.0 * lift),
        (
            Rarity::Legendary,
            (if odds.ilvl >= 5 { 2.2 } else { 0.8 }) * lift * odds.tier.legendary_weight_mul(),
        ),
        (
            Rarity::Unique,
            if odds.ilvl >= 5 {
                0.35 * lift * odds.tier.unique_weight_mul()
            } else {
                0.0
            },
        ),
    ]
}

/// Rolls an item [`Rarity`] (`rollRarity` in `items.ts` + world-tier multipliers of `mmo.md` §14.1).
pub fn roll_rarity(rng: &mut Pcg32, odds: &RarityOdds) -> Rarity {
    let weights = rarity_weights(odds);
    let mut total = 0.0f32;
    for &(_, w) in &weights {
        total += w.max(0.0);
    }
    let mut roll = rng.next_f32() * total;
    for &(r, w) in &weights {
        roll -= w.max(0.0);
        if roll < 0.0 {
            return r;
        }
    }
    Rarity::Unique
}

/// Where a random item came from: the content zone and the monster, when there is one. Regional
/// bases and sourced uniques only roll there.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct DropSource {
    pub zone: Option<ZoneId>,
    pub monster: Option<MonsterId>,
}

/// Weight of a regional base, in its own zones, against one that drops anywhere.
pub const REGIONAL_WEIGHT: f32 = 1.5;

/// Weight of a unique with its own sources, when it rolls at one of them.
pub const SOURCED_UNIQUE_WEIGHT: f32 = 3.0;

/// Whether `base` can come up at random at `ilvl` from `source` (its level band and zones).
#[inline]
pub fn base_drops(base: &ItemBaseDef, ilvl: u16, source: DropSource) -> bool {
    // A level past the cap still rolls what the cap rolls.
    let ilvl = ilvl.min(u16::from(LEVEL_CAP));
    ilvl >= u16::from(base.levels[0])
        && ilvl <= u16::from(base.levels[1])
        && (base.zones.is_empty() || source.zone.is_some_and(|z| base.zones.contains(&z)))
}

/// The weight of unique `u` in a random roll at `ilvl` (the item's own level) from `source`;
/// 0 when it cannot come up there. A unique without sources rolls anywhere.
#[inline]
pub fn unique_weight(u: &UniqueDef, ilvl: u16, source: DropSource) -> f32 {
    if ilvl < u16::from(u.min_ilvl) || ilvl.min(u16::from(LEVEL_CAP)) > u16::from(u.max_ilvl) {
        return 0.0;
    }
    if u.zones.is_empty() && u.monsters.is_empty() {
        return 1.0;
    }
    let here = source.zone.is_some_and(|z| u.zones.contains(&z))
        || source.monster.is_some_and(|m| u.monsters.contains(&m));
    if here { SOURCED_UNIQUE_WEIGHT } else { 0.0 }
}

/// Options for [`generate_item`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RollOptions {
    pub ilvl: u16,
    pub rarity: Option<Rarity>,
    pub base: Option<ItemBaseId>,
    pub class_id: Option<ClassId>,
    pub unique: Option<UniqueId>,
    pub tier: WorldTier,
    pub quality: Option<ItemQuality>,
    /// Where it drops; a `base` or `unique` given here ignores it.
    pub source: DropSource,
}

impl Default for RollOptions {
    fn default() -> Self {
        Self {
            ilvl: 1,
            rarity: None,
            base: None,
            class_id: None,
            unique: None,
            tier: WorldTier::I,
            quality: None,
            source: DropSource {
                zone: None,
                monster: None,
            },
        }
    }
}

#[inline]
fn roll_u16(rng: &mut Pcg32) -> u16 {
    rng.below(65_536) as u16
}

#[inline]
fn roll_unique_affix_u16(rng: &mut Pcg32) -> u16 {
    UNIQUE_AFFIX_ROLL_MIN + rng.below(65_536 - u32::from(UNIQUE_AFFIX_ROLL_MIN)) as u16
}

#[inline]
fn pick_nth_index<T>(
    rows: &[T],
    rng: &mut Pcg32,
    mut pred: impl FnMut(usize, &T) -> bool,
) -> Option<usize> {
    let mut count = 0u32;
    for (i, row) in rows.iter().enumerate() {
        if pred(i, row) {
            count += 1;
        }
    }
    if count == 0 {
        return None;
    }
    let mut target = rng.below(count);
    for (i, row) in rows.iter().enumerate() {
        if pred(i, row) {
            if target == 0 {
                return Some(i);
            }
            target -= 1;
        }
    }
    None
}

#[inline]
fn pick_weighted_index<T>(
    rows: &[T],
    rng: &mut Pcg32,
    mut weight_fn: impl FnMut(usize, &T) -> f32,
) -> Option<usize> {
    let mut total = 0.0f32;
    let mut last = None;
    for (i, row) in rows.iter().enumerate() {
        let w = weight_fn(i, row);
        if w > 0.0 {
            total += w;
            last = Some(i);
        }
    }
    if total <= 0.0 {
        return None;
    }
    let mut roll = rng.next_f32() * total;
    for (i, row) in rows.iter().enumerate() {
        let w = weight_fn(i, row);
        if w > 0.0 {
            roll -= w;
            if roll < 0.0 {
                return Some(i);
            }
        }
    }
    last
}

/// Generates an [`ItemInstance`] (`generateItem` in `items.ts` + quality & greater affixes of `mmo.md` §13.4).
pub fn generate_item(
    db: &ContentDb,
    rng: &mut Pcg32,
    uid: u64,
    opts: &RollOptions,
) -> ItemInstance {
    let quality = opts.quality.unwrap_or_else(|| opts.tier.item_quality());
    let ilvl = opts.ilvl.max(1).saturating_add(quality.ilvl_bonus());
    let greater_chance = if opts.tier.allows_greater_affixes() || quality != ItemQuality::Normal {
        quality.greater_affix_chance()
    } else {
        0.0
    };
    let cls_def = opts.class_id.and_then(|c| db.classes.get(c.index()));

    let mut rarity = opts.rarity.unwrap_or(Rarity::Magic);
    if let Some(b) = opts.base
        && is_mount(db, b)
    {
        return mount_item(uid, b, rarity, ilvl);
    }
    if rarity == Rarity::Unique || opts.unique.is_some() {
        let picked = pick_weighted_index(db.uniques.rows(), rng, |idx, u| {
            if let Some(want) = opts.unique {
                if idx == want.index() { 1.0 } else { 0.0 }
            } else if opts.class_id.is_none()
                || u.classes.is_empty()
                || opts.class_id.is_some_and(|c| u.classes.contains(&c))
            {
                unique_weight(u, ilvl, opts.source)
            } else {
                0.0
            }
        });
        if let Some(u_idx) = picked
            && let Some(u) = db.uniques.get(u_idx)
        {
            let mut item = ItemInstance::new(uid, u.base, Rarity::Unique, ilvl);
            item.quality = quality;
            item.unique = Some(UniqueId(u_idx as u16));
            item.class_id = opts.class_id;
            item.fresh = true;
            for &affix_id in &u.affixes {
                let roll = roll_unique_affix_u16(rng);
                let greater = greater_chance > 0.0 && rng_chance(rng, greater_chance);
                let _ = item.push_affix(RolledAffix {
                    id: affix_id,
                    roll,
                    greater,
                    skill: None,
                });
            }
            item.power_roll = roll_u16(rng);
            item.socket_count = roll_sockets(db, &item);
            return item;
        }
        rarity = Rarity::Legendary;
    }

    let base_id = if let Some(b_id) = opts.base
        && db.item_bases.get(b_id.index()).is_some()
    {
        b_id
    } else {
        // The band is against the source's level, not the quality-raised item level.
        let level = opts.ilvl.max(1);
        let source = opts.source;
        let has_usable = cls_def.is_some_and(|cls| {
            db.item_bases.rows().iter().enumerate().any(|(i, b)| {
                !b.special
                    && usable_by(cls, ItemBaseId(i as u16), b)
                    && base_drops(b, level, source)
            })
        });
        let prefer_usable = cls_def.is_some() && has_usable && rng_chance(rng, 0.75);
        let picked_base = pick_weighted_index(db.item_bases.rows(), rng, |i, b| {
            if b.special || !base_drops(b, level, source) {
                return 0.0;
            }
            if prefer_usable
                && let Some(cls) = cls_def
                && !usable_by(cls, ItemBaseId(i as u16), b)
            {
                return 0.0;
            }
            let kind = match b.kind {
                ItemKind::Weapon => 0.7,
                ItemKind::Offhand => 0.6,
                ItemKind::Armor | ItemKind::Jewelry => 1.0,
                ItemKind::Mount => 0.0,
            };
            let region = if b.zones.is_empty() {
                1.0
            } else {
                REGIONAL_WEIGHT
            };
            kind * region
        })
        .unwrap_or(0);
        ItemBaseId(picked_base as u16)
    };

    let mut item = ItemInstance::new(uid, base_id, rarity, ilvl);
    item.quality = quality;
    item.class_id = opts.class_id;
    item.fresh = true;
    item.socket_count = roll_sockets(db, &item);

    let Some(base_def) = db.item_bases.get(base_id.index()) else {
        return item;
    };

    let [lo, hi] = db
        .item_rules
        .rarities
        .iter()
        .find(|r| r.rarity == rarity)
        .map_or([0, 0], |r| r.affixes);
    let count = if rarity == Rarity::Rare && ilvl >= 30 {
        4
    } else {
        rng_int_u32(rng, u32::from(lo), u32::from(hi)) as usize
    };

    let mut taken = [AffixId(0); MAX_ITEM_AFFIXES];

    for taken_len in 0..count.min(MAX_ITEM_AFFIXES) {
        let picked_affix = pick_weighted_index(db.affixes.rows(), rng, |idx, a| {
            let a_id = AffixId(idx as u16);
            if taken[..taken_len].contains(&a_id) {
                return 0.0;
            }
            if let Some(grp) = a.group.as_deref() {
                let dup_group = taken[..taken_len].iter().any(|prev| {
                    db.affixes
                        .get(prev.index())
                        .and_then(|pa| pa.group.as_deref())
                        == Some(grp)
                });
                if dup_group {
                    return 0.0;
                }
            }
            if !fits_slot_groups(&a.slots, base_def) {
                return 0.0;
            }
            if u16::from(a.min_ilvl.unwrap_or(0)) > ilvl {
                return 0.0;
            }
            if !a.classes.is_empty() && opts.class_id.is_some_and(|c| !a.classes.contains(&c)) {
                return 0.0;
            }
            if a.key == "rank" && opts.class_id.is_none() {
                return 0.0;
            }
            f32::from(a.weight)
        });

        let Some(a_idx) = picked_affix else {
            break;
        };
        let Some(a_def) = db.affixes.get(a_idx) else {
            break;
        };
        let a_id = AffixId(a_idx as u16);
        taken[taken_len] = a_id;

        let roll = roll_u16(rng);
        let greater = greater_chance > 0.0 && rng_chance(rng, greater_chance);
        let skill = if a_def.key == "rank"
            && let Some(c_id) = opts.class_id
        {
            pick_nth_index(db.skills.rows(), rng, |_, s| {
                s.class == c_id && s.category != SkillCategory::Ultimate
            })
            .map(|s_idx| SkillId(s_idx as u16))
        } else {
            None
        };

        let _ = item.push_affix(RolledAffix {
            id: a_id,
            roll,
            greater,
            skill,
        });
    }

    if rarity == Rarity::Legendary {
        let aspect_idx = pick_nth_index(db.aspects.rows(), rng, |_, a| {
            fits_slot_groups(&a.slots, base_def)
                && (a.classes.is_empty() || opts.class_id.is_some_and(|c| a.classes.contains(&c)))
        })
        .or_else(|| pick_nth_index(db.aspects.rows(), rng, |_, a| a.classes.is_empty()));
        if let Some(idx) = aspect_idx {
            item.aspect = Some(RolledAspect {
                id: AspectId(idx as u16),
                roll: roll_u16(rng),
            });
        }
    }

    if rarity == Rarity::Rare {
        let first_count = u32::from(db.item_rules.rare_first);
        let second_count = db
            .item_rules
            .rare_second
            .iter()
            .find(|(slot, _)| *slot == base_def.slot)
            .map_or(0, |(_, n)| u32::from(*n));
        if first_count > 0 && second_count > 0 {
            let first = rng.below(first_count) as u16;
            let second = rng.below(second_count) as u16;
            item.rare_name = Some([first, second]);
        }
    }

    item
}

/// Stream of the socket roll: a fresh item's sockets come from its uid, not from the loot stream,
/// so adding them left every other roll of the loot stream where it was.
const SOCKET_STREAM: u64 = 0x050C_7E75;

/// Sockets a fresh `item` rolls: the rarity's `sockets` range (`item_rules.json`), capped by the
/// base (mmo.md §13.4).
fn roll_sockets(db: &ContentDb, item: &ItemInstance) -> u8 {
    let [lo, hi] = db
        .item_rules
        .rarities
        .iter()
        .find(|r| r.rarity == item.rarity)
        .map_or([0, 0], |r| r.sockets);
    let cap = max_sockets_for(db, item.base).min(MAX_SOCKETS as u8);
    if hi == 0 || cap == 0 {
        return 0;
    }
    let mut rng = Pcg32::new(item.uid, SOCKET_STREAM);
    (rng_int_u32(&mut rng, u32::from(lo), u32::from(hi.max(lo))) as u8).min(cap)
}

/// Whether `base` is a mount (`mmo.md` §13.3).
#[inline]
pub fn is_mount(db: &ContentDb, base: ItemBaseId) -> bool {
    db.item_bases
        .get(base.index())
        .is_some_and(|b| b.kind == ItemKind::Mount)
}

/// A mount of `rarity` (`mmo.md` §13.3): no affix, aspect, socket or quality. Its rarity is its
/// only roll and sets its speed (`item_rules.mount.speed`).
pub fn mount_item(uid: u64, base: ItemBaseId, rarity: Rarity, ilvl: u16) -> ItemInstance {
    let mut item = ItemInstance::new(uid, base, rarity, ilvl);
    item.fresh = true;
    item
}

/// The move speed bonus of a worn mount: `0` for anything that is not a mount.
#[inline]
pub fn mount_bonus(db: &ContentDb, item: &ItemInstance) -> f32 {
    if is_mount(db, item.base) {
        db.item_rules.mount.bonus(item.rarity)
    } else {
        0.0
    }
}

/// Creates a plain level-1 common starter item (`starterItem` in `items.ts`).
#[inline]
pub const fn starter_item(uid: u64, base: ItemBaseId, class_id: ClassId) -> ItemInstance {
    let mut item = ItemInstance::new(uid, base, Rarity::Common, 1);
    item.class_id = Some(class_id);
    item.origin = ItemOrigin::Starter;
    item
}

/// Rolls a replacement affix for `slot_idx` on `item`, avoiding affix ids and groups already
/// present on the other slots of `item` (`mmo.md` §13.6).
pub fn roll_replacement_affix(
    db: &ContentDb,
    rng: &mut Pcg32,
    item: &ItemInstance,
    slot_idx: usize,
    class_id: Option<ClassId>,
) -> Option<RolledAffix> {
    let base_def = db.item_bases.get(item.base.index())?;
    let others = item.affixes();
    if slot_idx >= others.len() {
        return None;
    }
    let ilvl = item.ilvl.max(1);
    let greater_chance = item.quality.greater_affix_chance();
    let picked = pick_weighted_index(db.affixes.rows(), rng, |idx, a| {
        let a_id = AffixId(idx as u16);
        if others
            .iter()
            .enumerate()
            .any(|(i, o)| i != slot_idx && o.id == a_id)
        {
            return 0.0;
        }
        if let Some(grp) = a.group.as_deref() {
            let dup_group = others.iter().enumerate().any(|(i, o)| {
                i != slot_idx
                    && db
                        .affixes
                        .get(o.id.index())
                        .and_then(|pa| pa.group.as_deref())
                        == Some(grp)
            });
            if dup_group {
                return 0.0;
            }
        }
        if !fits_slot_groups(&a.slots, base_def) {
            return 0.0;
        }
        if u16::from(a.min_ilvl.unwrap_or(0)) > ilvl {
            return 0.0;
        }
        if !a.classes.is_empty() && class_id.is_some_and(|c| !a.classes.contains(&c)) {
            return 0.0;
        }
        if a.key == "rank" && class_id.is_none() {
            return 0.0;
        }
        f32::from(a.weight)
    })?;
    let a_def = db.affixes.get(picked)?;
    let a_id = AffixId(picked as u16);
    let roll = roll_u16(rng);
    let greater = greater_chance > 0.0 && rng_chance(rng, greater_chance);
    let skill = if a_def.key == "rank"
        && let Some(c_id) = class_id
    {
        pick_nth_index(db.skills.rows(), rng, |_, s| {
            s.class == c_id && s.category != SkillCategory::Ultimate
        })
        .map(|s_idx| SkillId(s_idx as u16))
    } else {
        None
    };
    Some(RolledAffix {
        id: a_id,
        roll,
        greater,
        skill,
    })
}
