// Ported from Brushwild (MIT) src/game/rules/build.ts — see THIRD_PARTY_NOTICES.md
//! Build compiler: gathers tree passives/upgrades, allocated stat points (`mmo.md` §13.3),
//! worn gear, shrine boons, and active status modifiers into [`Totals`], [`Derived`],
//! compiled [`SkillState`]s, [`OnHitRule`]s, and [`TriggerRule`]s (zero heap allocation).

use core::ops::Deref;

use rb_sim_content::ContentDb;
use rb_sim_content::combat::{ParamOp, SkillDef, TriggerOn, When};
use rb_sim_content::common::{Element, Rarity, SkillCategory, SkillTag};
use rb_sim_content::ids::{BoonId, BranchId, ClassId, ParamId, SkillId, StatusId};
use rb_sim_content::items::MAX_ITEM_SETS;
use rb_sim_content::num::Params;
use rb_sim_rng::Pcg32;

use crate::rpg::branch::Branches;
use crate::rpg::damage::StatusInstance;
use crate::rpg::inventory::{EQUIP_SLOT_COUNT, Equipment, Inventory, slots_for};
use crate::rpg::items::{
    ResolvedEffect, RollOptions, TriggerActions, generate_item, item_effects, resolve_effect,
    starter_item, weapon_of,
};
use crate::rpg::mastery::MasteryAlloc;
use crate::rpg::stats::{Attributes, ClassNumbers, Derived, Mod, Totals, derive};
use crate::rpg::tree::{
    BAR_SIZE, NodeKind, NodeSource, PASSIVE_RANK_STEP, Tree, TreeAllocation, build_tree,
    points_earned, points_spent,
};

/// Maximum parameters on a compiled skill.
pub const MAX_SKILL_PARAMS: usize = 32;

/// Maximum learned skills on a character build.
pub const MAX_COMPILED_SKILLS: usize = 24;

/// Maximum active on-hit status rules on a build.
pub const MAX_ON_HIT_RULES: usize = 32;

/// Maximum active trigger rules on a build.
pub const MAX_TRIGGER_RULES: usize = 32;

const MAX_GATHERED_EFFECTS: usize = 192;

#[inline]
const fn when_bit(when: When) -> u8 {
    match when {
        When::ResourceHigh => 1 << 0,
        When::ResourceLow => 1 << 1,
        When::Healthy => 1 << 2,
        When::Injured => 1 << 3,
        When::Barrier => 1 << 4,
        When::ResourceFull => 1 << 5,
        When::PetsGone => 1 << 6,
        When::BesideBeast => 1 << 7,
    }
}

/// Bitset of [`When`] conditions referenced by a compiled [`Build`].
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct WhenMask(u8);

impl WhenMask {
    #[inline]
    pub const fn empty() -> Self {
        Self(0)
    }

    #[inline]
    pub fn insert(&mut self, when: When) {
        self.0 |= when_bit(when);
    }

    #[inline]
    pub const fn contains(self, when: When) -> bool {
        (self.0 & when_bit(when)) != 0
    }

    #[inline]
    pub const fn bits(self) -> u8 {
        self.0
    }
}

/// Active boolean state of every [`When`] condition (`NO_WHEN` in `build.ts` has `healthy = true`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WhenState(u8);

impl Default for WhenState {
    /// Matches Brushwild's `NO_WHEN`: `healthy: true`, all other conditions `false`.
    #[inline]
    fn default() -> Self {
        Self(when_bit(When::Healthy))
    }
}

impl WhenState {
    #[inline]
    pub const fn get(self, when: When) -> bool {
        (self.0 & when_bit(when)) != 0
    }

    #[inline]
    pub fn set(&mut self, when: When, active: bool) {
        if active {
            self.0 |= when_bit(when);
        } else {
            self.0 &= !when_bit(when);
        }
    }

    #[inline]
    pub const fn with(mut self, when: When, active: bool) -> Self {
        if active {
            self.0 |= when_bit(when);
        } else {
            self.0 &= !when_bit(when);
        }
        self
    }

    #[inline]
    pub const fn bits(self) -> u8 {
        self.0
    }
}

/// Fixed-size compiled parameter map for one skill (sorted by [`ParamId`], zero heap allocation).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CompiledParams {
    entries: [(ParamId, f32); MAX_SKILL_PARAMS],
    len: u8,
}

impl Default for CompiledParams {
    fn default() -> Self {
        Self::new()
    }
}

impl CompiledParams {
    #[inline]
    pub const fn new() -> Self {
        Self {
            entries: [(ParamId(0), 0.0); MAX_SKILL_PARAMS],
            len: 0,
        }
    }

    pub fn from_params(params: &Params) -> Self {
        let mut out = Self::new();
        for (id, val) in params.iter() {
            out.set(id, val);
        }
        out
    }

    #[inline]
    pub fn as_slice(&self) -> &[(ParamId, f32)] {
        &self.entries[..self.len as usize]
    }

    #[inline]
    pub fn get(&self, key: ParamId) -> Option<f32> {
        let slice = self.as_slice();
        slice
            .binary_search_by_key(&key, |(k, _)| *k)
            .ok()
            .map(|i| slice[i].1)
    }

    /// Looks up a parameter by string key (`"coef"`, `"count"`, `"cost"`, …).
    pub fn get_by_key(&self, db: &ContentDb, key: &str) -> Option<f32> {
        let id = ParamId(db.params.find(key)? as u16);
        self.get(id)
    }

    pub fn set(&mut self, key: ParamId, value: f32) {
        let len = self.len as usize;
        match self.entries[..len].binary_search_by_key(&key, |(k, _)| *k) {
            Ok(pos) => self.entries[pos].1 = value,
            Err(pos) => {
                if len >= MAX_SKILL_PARAMS {
                    return;
                }
                for i in (pos..len).rev() {
                    self.entries[i + 1] = self.entries[i];
                }
                self.entries[pos] = (key, value);
                self.len += 1;
            }
        }
    }
}

/// Compiled skill entry on a [`Build`] (`SkillState` in `build.ts`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SkillState {
    pub skill: SkillId,
    pub rank: u16,
    /// The upgrade fork taken in the tree: 0 none, 1 the first (`:a`), 2 the second (`:b`).
    pub fork: u8,
    /// The element it deals: its own, or the one an `element` effect gave it.
    pub element: Element,
    pub params: CompiledParams,
}

impl SkillState {
    const EMPTY: SkillState = SkillState {
        skill: SkillId(0),
        rank: 0,
        fork: 0,
        element: Element::Physical,
        params: CompiledParams::new(),
    };
}

/// Compiled on-hit status proc (`OnHitRule` in `build.ts`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct OnHitRule {
    pub skill: Option<SkillId>,
    pub tag: Option<SkillTag>,
    pub status: StatusId,
    pub chance: f32,
    pub duration: f32,
    pub potency: f32,
    pub stacks: u8,
}

impl OnHitRule {
    const EMPTY: OnHitRule = OnHitRule {
        skill: None,
        tag: None,
        status: StatusId(0),
        chance: 0.0,
        duration: 0.0,
        potency: 0.0,
        stacks: 0,
    };
}

/// Compiled event trigger (`TriggerRule` in `build.ts`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct TriggerRule {
    pub id: u16,
    pub on: TriggerOn,
    pub skill: Option<SkillId>,
    pub tag: Option<SkillTag>,
    pub chance: f32,
    pub icd: f32,
    pub when: Option<When>,
    pub actions: TriggerActions,
}

impl TriggerRule {
    const EMPTY: TriggerRule = TriggerRule {
        id: 0,
        on: TriggerOn::Cast,
        skill: None,
        tag: None,
        chance: 0.0,
        icd: 0.0,
        when: None,
        actions: TriggerActions::new(),
    };
}

/// Fixed-capacity list of `(ResolvedEffect, scale)` pairs returned by [`gather_effects`].
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct GatheredEffects {
    items: [(ResolvedEffect, f32); MAX_GATHERED_EFFECTS],
    len: u16,
}

impl GatheredEffects {
    const PLACEHOLDER: (ResolvedEffect, f32) = (
        ResolvedEffect::Ranks {
            skill: None,
            category: None,
            value: 0.0,
        },
        1.0,
    );

    #[inline]
    const fn new() -> Self {
        Self {
            items: [Self::PLACEHOLDER; MAX_GATHERED_EFFECTS],
            len: 0,
        }
    }

    #[inline]
    fn push(&mut self, effect: ResolvedEffect, scale: f32) {
        let idx = self.len as usize;
        if idx < MAX_GATHERED_EFFECTS {
            self.items[idx] = (effect, scale);
            self.len += 1;
        }
    }

    #[inline]
    pub fn as_slice(&self) -> &[(ResolvedEffect, f32)] {
        &self.items[..self.len as usize]
    }
}

impl Deref for GatheredEffects {
    type Target = [(ResolvedEffect, f32)];

    #[inline]
    fn deref(&self) -> &[(ResolvedEffect, f32)] {
        self.as_slice()
    }
}

/// Character state snapshot consumed by [`gather_effects`] and [`compile_build`].
#[derive(Clone, Copy, Debug)]
pub struct BuildInput<'a> {
    pub class_id: ClassId,
    pub level: u8,
    pub tree: &'a TreeAllocation,
    /// Allocated stat points (`mmo.md` §13.3 synthetic `"attributes"` source).
    pub attributes: Attributes,
    /// Mastery board ranks (`mmo.md` §13.3).
    pub mastery: MasteryAlloc,
    pub equipment: &'a Equipment,
    pub boon: Option<BoonId>,
    /// The main branch, whose resource rules count.
    pub main: Option<BranchId>,
    pub statuses: &'a [StatusInstance],
    pub when: WhenState,
}

impl<'a> BuildInput<'a> {
    #[inline]
    pub fn new(
        class_id: ClassId,
        level: u8,
        tree: &'a TreeAllocation,
        equipment: &'a Equipment,
    ) -> Self {
        Self {
            class_id,
            level,
            tree,
            attributes: Attributes::ZERO,
            mastery: MasteryAlloc::new(),
            equipment,
            boon: None,
            main: None,
            statuses: &[],
            when: WhenState::default(),
        }
    }
}

/// Fixed-size, heap-free character sheet mirroring Brushwild's `Character` (`character.ts`)
/// for starter creation, build compilation, and parity testing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CharacterSheet {
    pub class_id: ClassId,
    pub level: u8,
    pub bonus_points: u16,
    pub stat_points: u16,
    pub attributes: Attributes,
    /// Mastery levels past the cap, one board point each.
    pub mastery_level: u16,
    pub mastery: MasteryAlloc,
    pub tree: TreeAllocation,
    pub branches: Branches,
    pub bar: [Option<SkillId>; BAR_SIZE],
    pub inventory: Inventory,
    pub boon: Option<BoonId>,
}

impl CharacterSheet {
    /// Creates a new character matching Brushwild's `newCharacter(classId, name, seed)` (`character.ts`).
    pub fn new_starter(
        db: &ContentDb,
        class_id: ClassId,
        rng: &mut Pcg32,
        next_uid: &mut u64,
    ) -> Self {
        let cls_tree = build_tree(db, class_id);
        let Some(cls) = db.classes.get(class_id.index()) else {
            return Self {
                class_id,
                level: 1,
                bonus_points: 0,
                stat_points: 0,
                attributes: Attributes::ZERO,
                mastery_level: 0,
                mastery: MasteryAlloc::new(),
                tree: TreeAllocation::new(),
                branches: Branches::default(),
                bar: [None; BAR_SIZE],
                inventory: Inventory::new(),
                boon: None,
            };
        };

        let level = cls.start_level.unwrap_or(1);
        let tree = TreeAllocation::starter(db, class_id, &cls_tree);
        let spent = points_spent(&tree);
        let earned = points_earned(level, 0);
        let bonus_points = spent.saturating_sub(earned);

        let mut inventory = Inventory::new();
        for &base_id in &cls.gear {
            let Some(base_def) = db.item_bases.get(base_id.index()) else {
                continue;
            };
            let Some(&slot) = slots_for(base_def.slot).first() else {
                continue;
            };
            let uid = *next_uid;
            *next_uid = next_uid.wrapping_add(1);
            let mut item = if cls.start_level.is_some() {
                generate_item(
                    db,
                    rng,
                    uid,
                    &RollOptions {
                        ilvl: u16::from(level),
                        rarity: Some(Rarity::Legendary),
                        base: Some(base_id),
                        class_id: Some(class_id),
                        ..RollOptions::default()
                    },
                )
            } else {
                starter_item(uid, base_id, class_id)
            };
            item.fresh = false;
            inventory.equipment.set(slot, Some(item));
        }

        let mut bar = [None; BAR_SIZE];
        let bar_src = if cls.bar.is_empty() {
            cls.start.as_slice()
        } else {
            cls.bar.as_slice()
        };
        for (i, &skill_id) in bar_src.iter().take(BAR_SIZE).enumerate() {
            bar[i] = Some(skill_id);
        }

        Self {
            class_id,
            level,
            bonus_points,
            stat_points: 0,
            attributes: Attributes::ZERO,
            mastery_level: 0,
            mastery: MasteryAlloc::new(),
            tree,
            branches: Branches::default(),
            bar,
            inventory,
            boon: None,
        }
    }

    #[inline]
    pub fn build_input(&self) -> BuildInput<'_> {
        BuildInput {
            class_id: self.class_id,
            level: self.level,
            tree: &self.tree,
            attributes: self.attributes,
            mastery: self.mastery,
            equipment: &self.inventory.equipment,
            boon: self.boon,
            main: self.branches.main,
            statuses: &[],
            when: WhenState::default(),
        }
    }
}

/// Worn pieces of each item set (index: `item_sets.json` row). The same piece worn twice (two
/// rings) counts once.
pub fn set_pieces(db: &ContentDb, equipment: &Equipment) -> [u8; MAX_ITEM_SETS] {
    let mut out = [0u8; MAX_ITEM_SETS];
    let mut seen = [None; EQUIP_SLOT_COUNT];
    for (n, (_, item)) in equipment.iter().enumerate() {
        let Some(unique) = item.unique else {
            continue;
        };
        if seen.contains(&Some(unique)) {
            continue;
        }
        seen[n] = Some(unique);
        if let Some(set) = db.uniques.get(unique.index()).and_then(|u| u.set)
            && let Some(count) = out.get_mut(set.index())
        {
            *count += 1;
        }
    }
    out
}

/// Gathers every active `(effect, scale)` from the skill tree, synthetic `"attributes"` source
/// (`mmo.md` §13.3), worn gear, shrine boon, and active statuses (`gatherEffects` in `build.ts`).
pub fn gather_effects(db: &ContentDb, tree: &Tree, input: &BuildInput<'_>) -> GatheredEffects {
    let mut out = GatheredEffects::new();

    for node in tree.nodes() {
        let r = input.tree.rank(node.index);
        if r == 0 {
            continue;
        }
        let is_passive = node.kind() == NodeKind::Passive;
        for e in node.effects(db) {
            if let Some(resolved) = resolve_effect(db, e, 0.0) {
                let scale = if is_passive && matches!(resolved, ResolvedEffect::Stat { .. }) {
                    f32::from(r)
                } else {
                    1.0
                };
                out.push(resolved, scale);
            }
        }
    }

    // What the main branch itself brings.
    if let Some(branch) = input.main.and_then(|b| db.branches.get(b.index())) {
        for e in &branch.effects {
            if let Some(resolved) = resolve_effect(db, e, 0.0) {
                out.push(resolved, 1.0);
            }
        }
    }

    // Synthetic "attributes" source (`mmo.md` §13.3): allocated stat points as `add` mods.
    for m in input.attributes.mods() {
        if m.value != 0.0 {
            out.push(
                ResolvedEffect::Stat {
                    stat: m.stat,
                    value: m.value,
                    more: m.more,
                    when: None,
                },
                1.0,
            );
        }
    }

    // Mastery board nodes, each once per rank.
    for (i, (node, &rank)) in db
        .mastery_nodes
        .rows()
        .iter()
        .zip(&input.mastery.ranks)
        .enumerate()
    {
        // A class board's ranks count for its class only.
        if rank == 0 || !crate::rpg::mastery::node_open_to(db, i, input.class_id) {
            continue;
        }
        for e in &node.effects {
            if let Some(resolved) = resolve_effect(db, e, 0.0) {
                out.push(resolved, f32::from(rank));
            }
        }
    }

    for (_, item) in input.equipment.iter() {
        for &e in item_effects(db, item).as_slice() {
            out.push(e, 1.0);
        }
    }

    // Set bonuses (docs/content/variety.md): every bonus its worn pieces reach.
    let worn = set_pieces(db, input.equipment);
    for (set, &pieces) in db.item_sets.rows().iter().zip(&worn) {
        for bonus in set.bonuses.iter().filter(|b| b.pieces <= pieces) {
            for e in &bonus.effects {
                if let Some(resolved) = resolve_effect(db, e, 1.0) {
                    out.push(resolved, 1.0);
                }
            }
        }
    }

    if let Some(boon_id) = input.boon
        && let Some(boon) = db.boons.get(boon_id.index())
    {
        for e in &boon.effects {
            if let Some(resolved) = resolve_effect(db, e, 0.0) {
                out.push(resolved, 1.0);
            }
        }
    }

    for s in input.statuses {
        let Some(def) = db.statuses.get(s.id.index()) else {
            continue;
        };
        for m in &def.mods {
            if let Some(stat) = crate::rpg::stats::StatId::from_content(db, m.stat) {
                let val = m.value.eval(s.potency, f32::from(s.stacks));
                out.push(
                    ResolvedEffect::Stat {
                        stat,
                        value: val,
                        more: m.more,
                        when: None,
                    },
                    1.0,
                );
            }
        }
    }

    // Effects that hold while a status does (The Red Pen). Last, so that the trigger rules of
    // the sources above keep their ids (and with them their internal cooldowns) while it
    // comes and goes.
    for s in input.statuses {
        let Some(def) = db.statuses.get(s.id.index()) else {
            continue;
        };
        for e in &def.effects {
            if let Some(resolved) = resolve_effect(db, e, s.potency) {
                out.push(resolved, 1.0);
            }
        }
    }

    out
}

/// Compiled character build (`Build` in `build.ts`, fixed-size and heap-free).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Build {
    pub class_id: ClassId,
    pub totals: Totals,
    pub derived: Derived,
    skills: [SkillState; MAX_COMPILED_SKILLS],
    skill_len: u8,
    on_hit: [OnHitRule; MAX_ON_HIT_RULES],
    on_hit_len: u8,
    triggers: [TriggerRule; MAX_TRIGGER_RULES],
    trigger_len: u8,
    pub conds: WhenMask,
    pub when: WhenState,
}

impl Build {
    #[inline]
    pub fn skills(&self) -> &[SkillState] {
        &self.skills[..self.skill_len as usize]
    }

    #[inline]
    pub fn skill(&self, id: SkillId) -> Option<&SkillState> {
        self.skills().iter().find(|s| s.skill == id)
    }

    pub fn skill_by_key(&self, db: &ContentDb, key: &str) -> Option<&SkillState> {
        let id = SkillId(db.skills.find(key)? as u16);
        self.skill(id)
    }

    #[inline]
    pub fn on_hit(&self) -> &[OnHitRule] {
        &self.on_hit[..self.on_hit_len as usize]
    }

    #[inline]
    pub fn triggers(&self) -> &[TriggerRule] {
        &self.triggers[..self.trigger_len as usize]
    }
}

#[inline]
fn skill_matches(
    skill_id: SkillId,
    def: &SkillDef,
    want_skill: Option<SkillId>,
    want_tag: Option<SkillTag>,
) -> bool {
    want_skill.is_none_or(|s| s == skill_id) && want_tag.is_none_or(|t| def.tags.contains(&t))
}

#[inline]
fn is_rank_scaled_param(key: &str) -> bool {
    key.starts_with("coef") || key == "zoneCoef" || key == "explodeCoef"
}

/// Compiles a [`Build`] using a pre-built [`Tree`] (`compileBuild` in `build.ts`, zero heap allocation).
pub fn compile_build_with_tree(db: &ContentDb, tree: &Tree, input: &BuildInput<'_>) -> Build {
    let effects = gather_effects(db, tree, input);

    let mut totals = Totals::new();
    let mut conds = WhenMask::empty();
    let mut on_hit = [OnHitRule::EMPTY; MAX_ON_HIT_RULES];
    let mut on_hit_len = 0usize;
    let mut triggers = [TriggerRule::EMPTY; MAX_TRIGGER_RULES];
    let mut trigger_len = 0usize;

    let mut param_fx = [(
        Option::<SkillId>::None,
        Option::<SkillTag>::None,
        ParamId(0),
        ParamOp::Set,
        0.0f32,
    ); MAX_GATHERED_EFFECTS];
    let mut param_fx_len = 0usize;
    let mut rank_fx = [(
        Option::<SkillId>::None,
        Option::<SkillCategory>::None,
        0.0f32,
    ); MAX_GATHERED_EFFECTS];
    let mut rank_fx_len = 0usize;

    for &(effect, scale) in effects.as_slice() {
        match effect {
            ResolvedEffect::Stat {
                stat,
                value,
                more,
                when,
            } => {
                if let Some(w) = when {
                    conds.insert(w);
                    if !input.when.get(w) {
                        continue;
                    }
                }
                totals.apply(Mod { stat, value, more }, scale);
            }
            ResolvedEffect::Param {
                skill,
                tag,
                key,
                op,
                value,
            } => {
                if param_fx_len < MAX_GATHERED_EFFECTS {
                    param_fx[param_fx_len] = (skill, tag, key, op, value);
                    param_fx_len += 1;
                }
            }
            // Read per skill below.
            ResolvedEffect::Element { .. } => {}
            ResolvedEffect::Ranks {
                skill,
                category,
                value,
            } => {
                if rank_fx_len < MAX_GATHERED_EFFECTS {
                    rank_fx[rank_fx_len] = (skill, category, value);
                    rank_fx_len += 1;
                }
            }
            ResolvedEffect::OnHit {
                skill,
                tag,
                status,
                chance,
                duration,
                potency,
                stacks,
            } => {
                if on_hit_len < MAX_ON_HIT_RULES {
                    on_hit[on_hit_len] = OnHitRule {
                        skill,
                        tag,
                        status,
                        chance,
                        duration,
                        potency,
                        stacks,
                    };
                    on_hit_len += 1;
                }
            }
            ResolvedEffect::Trigger {
                on,
                skill,
                tag,
                chance,
                icd,
                when,
                actions,
            } => {
                if let Some(w) = when {
                    conds.insert(w);
                }
                if trigger_len < MAX_TRIGGER_RULES {
                    triggers[trigger_len] = TriggerRule {
                        id: trigger_len as u16,
                        on,
                        skill,
                        tag,
                        chance,
                        icd,
                        when,
                        actions,
                    };
                    trigger_len += 1;
                }
            }
        }
    }

    let cls_numbers = db.classes.get(input.class_id.index()).map_or(
        ClassNumbers {
            primary: rb_sim_content::common::Attr::Might,
            resource_max: 100.0,
            resource_regen: 0.0,
        },
        |cls| ClassNumbers::new(cls, db.resource_rules(input.class_id, input.main)),
    );
    let main_weapon = weapon_of(
        db,
        input
            .equipment
            .get(crate::rpg::inventory::EquipSlot::Mainhand),
    );
    let derived = derive(&totals, cls_numbers, input.level, main_weapon);

    let cooldown_id = db.params.find("cooldown").map(|i| ParamId(i as u16));
    let cost_id = db.params.find("cost").map(|i| ParamId(i as u16));

    let mut skills = [SkillState::EMPTY; MAX_COMPILED_SKILLS];
    let mut skill_len = 0usize;

    for (idx, def) in db.skills.rows().iter().enumerate() {
        if def.class != input.class_id {
            continue;
        }
        let skill_id = SkillId(idx as u16);
        let Some(node_idx) = tree.find_skill_node(skill_id) else {
            continue;
        };
        let base_rank = input.tree.rank(node_idx);
        if base_rank == 0 {
            continue;
        }

        let mut rank_f = f32::from(base_rank);
        for &(r_skill, r_cat, r_val) in &rank_fx[..rank_fx_len] {
            if r_skill.is_none_or(|s| s == skill_id) && r_cat.is_none_or(|c| c == def.category) {
                rank_f += r_val;
            }
        }
        let rank = rank_f.round().max(1.0) as u16;

        let mut params = CompiledParams::from_params(&def.params);
        for pass_op in [ParamOp::Set, ParamOp::Add, ParamOp::Mul] {
            for &(p_skill, p_tag, p_key, p_op, p_val) in &param_fx[..param_fx_len] {
                if p_op != pass_op || !skill_matches(skill_id, def, p_skill, p_tag) {
                    continue;
                }
                let default_cur = if pass_op == ParamOp::Mul { 1.0 } else { 0.0 };
                let cur = params.get(p_key).unwrap_or(default_cur);
                let next = match pass_op {
                    ParamOp::Set => p_val,
                    ParamOp::Add => cur + p_val,
                    ParamOp::Mul => cur * p_val,
                };
                params.set(p_key, next);
            }
        }

        let grow = 1.0 + PASSIVE_RANK_STEP * f32::from(rank.saturating_sub(1));
        for i in 0..(params.len as usize) {
            let (p_id, p_val) = params.entries[i];
            if db
                .params
                .get(p_id.index())
                .is_some_and(|pd| is_rank_scaled_param(&pd.key))
            {
                params.entries[i].1 = p_val * grow;
            }
        }

        if let Some(cd_id) = cooldown_id
            && let Some(cd) = params.get(cd_id)
            && cd != 0.0
        {
            params.set(cd_id, (cd * (1.0 - derived.cdr)).max(0.5));
        }
        if let Some(c_id) = cost_id
            && let Some(cost) = params.get(c_id)
            && cost != 0.0
        {
            params.set(c_id, (cost * derived.cost_mul).round());
        }

        let element = effects
            .iter()
            .rev()
            .find_map(|&(e, _)| match e {
                ResolvedEffect::Element { skill, element } if skill == skill_id => Some(element),
                _ => None,
            })
            .unwrap_or(def.element);

        if skill_len < MAX_COMPILED_SKILLS {
            skills[skill_len] = SkillState {
                skill: skill_id,
                rank,
                fork: upgrade_fork(tree, input.tree, skill_id),
                element,
                params,
            };
            skill_len += 1;
        }
    }

    Build {
        class_id: input.class_id,
        totals,
        derived,
        skills,
        skill_len: skill_len as u8,
        on_hit,
        on_hit_len: on_hit_len as u8,
        triggers,
        trigger_len: trigger_len as u8,
        conds,
        when: input.when,
    }
}

/// The fork of `skill` that `alloc` took (the two upgrades exclude each other), 0 for none.
fn upgrade_fork(tree: &Tree, alloc: &TreeAllocation, skill: SkillId) -> u8 {
    tree.nodes()
        .iter()
        .find_map(|n| match n.source {
            NodeSource::Upgrade { skill: s, branch } if s == skill && alloc.rank(n.index) > 0 => {
                Some(branch + 1)
            }
            _ => None,
        })
        .unwrap_or(0)
}

/// Compiles a [`Build`] from `input` (`compileBuild` in `build.ts`, zero heap allocation).
pub fn compile_build(db: &ContentDb, input: &BuildInput<'_>) -> Build {
    let tree = build_tree(db, input.class_id);
    compile_build_with_tree(db, &tree, input)
}

/// Whether any [`When`] condition referenced by `build` flipped (`condsChanged` in `build.ts`).
#[inline]
pub const fn conds_changed(build: &Build, now: WhenState) -> bool {
    ((build.when.bits() ^ now.bits()) & build.conds.bits()) != 0
}
