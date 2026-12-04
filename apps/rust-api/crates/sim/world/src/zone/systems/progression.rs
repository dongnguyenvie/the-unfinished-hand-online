// Ported from Brushwild (MIT) src/game/systems/combat.ts (`grantXp`) — see THIRD_PARTY_NOTICES.md
//! Progression (MMO P17, `docs/specs/mmo.md` §13.1–§13.3): xp, level-up and mastery points,
//! skill and stat spending, respec at the sage, loadouts, the mastery boards, rested xp and the
//! optional AFK meditation. `apply` latches a [`ProgressOp`] with the other operations; the
//! vendor step runs it and reports one [`Outcome`](crate::zone::systems::vendors::Outcome).
//! [`run`] only counts meditation. Everything here is heap-free.

use crate::zone::systems::economy::{self, GoldReason};
use rb_sim_content::ContentDb;
use rb_sim_content::common::{Attr, NpcRole};
use rb_sim_content::ids::{BranchId, MasteryNodeId, PetId, SkillId};
use rb_sim_math::len2;

use crate::rpg::branch::{self, BranchLock, Branches, prune_bar};
use crate::rpg::build::CharacterSheet;
use crate::rpg::inventory::{
    EQUIP_SLOT_COUNT, EquipSlot, Inventory, InventoryError, equip_from_bag, slots_for,
};
use crate::rpg::mastery::{
    MasteryAlloc, MasteryError, can_allocate_mastery, mastery_valid, node_open_to,
};
use crate::rpg::sketch;
use crate::rpg::stats::{Attributes, LEVEL_CAP, stat_points_earned, xp_to_next};
use crate::rpg::tree::{
    BAR_SIZE, LockedNodes, NodeIndex, Tree, TreeAllocation, TreeError, can_allocate, can_refund,
    locked_nodes, points_earned, points_spent,
};
use crate::zone::state::NONE;
use crate::zone::systems::pets::{PET_SLOTS, orders};
use crate::zone::systems::vendors::{self, OP_PROGRESS, OpResult, VENDOR_RANGE};
use crate::zone::systems::{combat, golden_hour, mounts, quests, skills};
use crate::zone::terrain::ZoneAreaKind;
use crate::zone::world::{ZoneEvent, ZoneEventKind, ZoneWorld};

/// Saved builds per character (§13.3).
pub const LOADOUTS: usize = 2;
/// Seconds without damage dealt or taken before a loadout may be switched (§13.3).
pub const OUT_OF_COMBAT_S: u64 = 5;
/// The site NPC role (`SiteNpcRole::Warden`) that stands in for the sage: generated towns have
/// no sage of their own until content NPCs are placed.
const SITE_SAGE_ROLE: u8 = 1;
/// How far a meditating avatar may drift before it counts as getting up.
const SIT_DRIFT: f32 = 0.3;
const DAY_MS: u64 = 86_400_000;

/// A progression operation (`Action::Progress{op}`). The ones that undo a choice need the sage
/// NPC `npc` next to the avatar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProgressOp {
    /// Spends one skill point on a node of the class tree.
    LearnSkill { node: NodeIndex },
    /// Spends `points` stat points on one attribute.
    SpendStat { attr: Attr, points: u16 },
    /// Puts a learned skill on the bar (swapping it from another slot), or clears the slot.
    SetBar { slot: u8, skill: Option<SkillId> },
    /// Spends one mastery point on a board node.
    SpendMastery { node: MasteryNodeId },
    /// Sage: takes one rank back from a tree node.
    RefundSkill { npc: u16, node: NodeIndex },
    /// Sage: takes every skill point back; the class's starting skills stay.
    RespecSkills { npc: u16 },
    /// Sage: takes every stat point back.
    RespecStats { npc: u16 },
    /// Sage: takes every mastery point back.
    RespecMastery { npc: u16 },
    /// Stores the current skill bar and worn gear in loadout `slot`.
    SaveLoadout { slot: u8 },
    /// Switches to loadout `slot`, free, out of combat only.
    SwitchLoadout { slot: u8 },
    /// Sits down to meditate, or gets up (`MMO_AFK_XP`).
    Meditate { on: bool },
    /// Chooses the main branch and, or not, the second one. Filling an empty place is free and
    /// done anywhere; changing one that is taken needs the sage `npc` and costs a respec.
    ChooseBranch {
        npc: u16,
        main: BranchId,
        second: Option<BranchId>,
    },
    /// The companions the Sketch button draws (`pets::orders`).
    SetRoster { roster: [Option<PetId>; PET_SLOTS] },
}

impl ProgressOp {
    /// Code of the operation in `Outcome::op`.
    pub const fn code(&self) -> u16 {
        OP_PROGRESS
            | match self {
                Self::LearnSkill { .. } => 0,
                Self::SpendStat { .. } => 1,
                Self::SetBar { .. } => 2,
                Self::SpendMastery { .. } => 3,
                Self::RefundSkill { .. } => 4,
                Self::RespecSkills { .. } => 5,
                Self::RespecStats { .. } => 6,
                Self::RespecMastery { .. } => 7,
                Self::SaveLoadout { .. } => 8,
                Self::SwitchLoadout { .. } => 9,
                Self::Meditate { .. } => 10,
                Self::ChooseBranch { .. } => 11,
                Self::SetRoster { .. } => 12,
            }
    }
}

/// A saved skill bar and gear set. Skill, stat and mastery points belong to the character and
/// are the same in every loadout, so switching never takes a point back.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Loadout {
    pub bar: [Option<SkillId>; BAR_SIZE],
    /// The uid worn in each [`EquipSlot`]; 0 leaves the slot as it is.
    pub gear: [u64; EQUIP_SLOT_COUNT],
}

/// What progression keeps of a character beyond its sheet; saved with it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ProgressState {
    /// Xp into the current mastery level.
    pub mastery_xp: u64,
    /// The rested pool: kill xp is doubled while it lasts.
    pub rested_xp: u64,
    pub loadouts: [Option<Loadout>; LOADOUTS],
    /// UTC day of `meditation_s`.
    pub meditation_day: u32,
    /// Seconds meditated on that day.
    pub meditation_s: u32,
    /// The highest level of any character of the account in this realm (0 = unknown).
    pub account_max_level: u8,
    /// The skills changed since the character was saved and its points came back for free
    /// (`free_respec`): the skill panel says why until a skill is learned.
    pub tree_refunded: bool,
}

/// A meditating avatar.
#[derive(Clone, Copy, Debug)]
struct Sit {
    x: f32,
    z: f32,
    /// Ticks into the current second.
    ticks: u16,
    /// A command asked to get up. `apply` runs before the tick clears the events, so the next
    /// [`run`] reports it.
    stand: bool,
}

/// Progression state per avatar slot.
#[derive(Clone, Debug)]
pub struct Progress {
    state: Vec<ProgressState>,
    sit: Vec<Option<Sit>>,
    /// The tick the avatar last dealt or took damage.
    fought: Vec<Option<u64>>,
    /// The tick the avatar last started a cast or an attack (a mount's dismount, §13.3).
    pub(crate) acted: Vec<Option<u64>>,
    /// Whether the avatar rides its mount this tick (`mounts::run`).
    pub(crate) riding: Vec<bool>,
}

impl Progress {
    pub(crate) fn new(avatars: usize) -> Self {
        Self {
            state: vec![ProgressState::default(); avatars],
            sit: vec![None; avatars],
            fought: vec![None; avatars],
            acted: vec![None; avatars],
            riding: vec![false; avatars],
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Rules (pure)

/// The xp a character needs for its next level, or for its next mastery level at the cap; 0 when
/// there is nothing left to gain.
pub fn xp_needed(db: &ContentDb, level: u8, mastery_level: u16) -> u64 {
    if level < LEVEL_CAP {
        u64::from(xp_to_next(level))
    } else {
        db.progression.mastery_xp_to_next(mastery_level)
    }
}

/// The rested pool after `offline_ms` away (§13.1), for a character whose next level takes
/// `need` xp. The pool never shrinks here.
pub fn rested_after(db: &ContentDb, need: u64, rested: u64, offline_ms: u64) -> u64 {
    let r = &db.progression.rested;
    let period_ms = u128::from(r.period_s) * 1000;
    if period_ms == 0 {
        return rested;
    }
    let gain = u128::from(need) * u128::from(r.pct_per_period) * u128::from(offline_ms)
        / (100 * period_ms);
    let cap = u128::from(need) * u128::from(r.cap_pct) / 100;
    let total = (u128::from(rested) + gain).min(cap.max(u128::from(rested)));
    u64::try_from(total).unwrap_or(u64::MAX)
}

/// Gold for a full respec at `level`: free below the content's level, then `level² / div`.
pub fn respec_cost(db: &ContentDb, level: u8) -> u32 {
    let r = &db.progression.respec;
    if level < r.free_below_level {
        return 0;
    }
    (u32::from(level) * u32::from(level) / r.level_sq_div.max(1)).max(1)
}

/// Gold to take back one rank of one node.
pub fn node_refund_cost(db: &ContentDb, level: u8) -> u32 {
    match respec_cost(db, level) {
        0 => 0,
        full => (full / db.progression.respec.node_div.max(1)).max(1),
    }
}

/// Unspent skill points of `sheet`.
pub fn skill_points(sheet: &CharacterSheet) -> u16 {
    (points_earned(sheet.level, sheet.bonus_points) + sheet.branches.free_points())
        .saturating_sub(points_spent(&sheet.tree))
}

/// Takes every skill point back: only the class's starting skills and the main branch's basic
/// stay, at rank 1, and so does the choice of branches. The bar loses what is no longer learned
/// and the starting skills take its free slots.
pub fn reset_tree(db: &ContentDb, tree: &Tree, sheet: &mut CharacterSheet) {
    let Some(cls) = db.classes.get(sheet.class_id.index()) else {
        return;
    };
    let mut after = TreeAllocation::new();
    for &s in &cls.start {
        if let Some(n) = tree.find_skill_node(s) {
            after.set_rank(n, 1);
        }
    }
    branch::grant_basic(db, tree, sheet.branches, &mut after);
    sheet.tree = after;
    prune_bar(db, tree, &after, sheet.branches, &mut sheet.bar);
    branch::seat_basic(db, sheet.branches, &mut sheet.bar);
    for &s in &cls.start {
        if learned(tree, &after, s)
            && !sheet.bar.contains(&Some(s))
            && !sketch::taken(db, &sheet.bar, s)
            && let Some(free) = sheet.bar.iter_mut().find(|b| b.is_none())
        {
            *free = Some(s);
        }
    }
}

/// Unspent mastery points of `sheet`.
pub fn mastery_points(sheet: &CharacterSheet) -> u32 {
    u32::from(sheet.mastery_level).saturating_sub(sheet.mastery.spent())
}

/// Makes a loaded sheet legal: unspent stat points are what the level earned and the attributes
/// do not hold (more spent than earned takes them all back), and mastery exists only at the cap,
/// within the content's boards.
pub fn reconcile(db: &ContentDb, sheet: &mut CharacterSheet) {
    let earned = stat_points_earned(sheet.level);
    if sheet.attributes.spent() > u32::from(earned) {
        sheet.attributes = Attributes::ZERO;
    }
    sheet.stat_points = earned - sheet.attributes.spent() as u16;
    sheet.mastery_level = if sheet.level < LEVEL_CAP {
        0
    } else {
        sheet.mastery_level.min(db.progression.mastery.cap)
    };
    // Ranks on another class's board do not load.
    let class = sheet.class_id;
    for (i, r) in sheet.mastery.ranks.iter_mut().enumerate() {
        if !node_open_to(db, i, class) {
            *r = 0;
        }
    }
    if !mastery_valid(db, &sheet.mastery, sheet.mastery_level) {
        sheet.mastery = MasteryAlloc::new();
    }
}

/// Makes a loaded sheet legal for its branches (`rpg::branch`): branches of its own class and
/// not before the level of the choice, and no rank or bar slot they do not open. A class
/// without branches stays as it is.
pub fn reconcile_branches(db: &ContentDb, tree: &Tree, sheet: &mut CharacterSheet) {
    sheet.branches = if sheet.level < db.progression.branches.choose_level {
        Branches::default()
    } else {
        sheet.branches.of_class(db, sheet.class_id)
    };
    if branch::has_branches(tree) {
        settle_branches(db, tree, sheet);
    }
}

/// The tree and the bar after the choice of branches changed.
fn settle_branches(db: &ContentDb, tree: &Tree, sheet: &mut CharacterSheet) {
    branch::settle_tree(db, tree, sheet.branches, sheet.level, &mut sheet.tree);
    prune_bar(db, tree, &sheet.tree, sheet.branches, &mut sheet.bar);
    branch::seat_basic(db, sheet.branches, &mut sheet.bar);
}

fn learned(tree: &Tree, alloc: &TreeAllocation, skill: SkillId) -> bool {
    tree.find_skill_node(skill)
        .is_some_and(|n| alloc.rank(n) > 0)
}

// ---------------------------------------------------------------------------------------------
// Xp

/// Gives avatar `a` `n` xp (`grantXp`): levels up to the cap, each with its stat points and a
/// full heal, and past the cap mastery levels. `rested` is the part of `n` the rested pool paid,
/// reported in the event.
pub(crate) fn grant_xp(w: &mut ZoneWorld, a: usize, n: u64, rested: u64) {
    let level = w.avatars.sheet[a].level;
    if xp_needed(w.db, level, w.avatars.sheet[a].mastery_level) == 0 {
        return;
    }
    let mv = w.avatars.mv[a];
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Xp, a as u16, NONE)
            .at(mv.x, mv.z)
            .value(u32::try_from(n).unwrap_or(u32::MAX))
            .ab(rested as f32, 0.0),
    );
    let mut left = n;
    if level < LEVEL_CAP {
        let mut xp = u64::from(w.avatars.progress[a].xp).saturating_add(n);
        while w.avatars.sheet[a].level < LEVEL_CAP
            && xp >= u64::from(xp_to_next(w.avatars.sheet[a].level))
        {
            xp -= u64::from(xp_to_next(w.avatars.sheet[a].level));
            level_up(w, a);
        }
        if w.avatars.sheet[a].level < LEVEL_CAP {
            w.avatars.progress[a].xp = u32::try_from(xp).unwrap_or(u32::MAX);
            return;
        }
        // What is left over the cap starts the mastery bar.
        w.avatars.progress[a].xp = 0;
        left = xp;
    }
    let mut xp = w.progress.state[a].mastery_xp.saturating_add(left);
    loop {
        let need =
            w.db.progression
                .mastery_xp_to_next(w.avatars.sheet[a].mastery_level);
        if need == 0 {
            xp = 0;
            break;
        }
        if xp < need {
            break;
        }
        xp -= need;
        w.avatars.sheet[a].mastery_level += 1;
        refill(w, a);
        let m = w.avatars.sheet[a].mastery_level;
        w.events.push(
            ZoneEvent::new(ZoneEventKind::MasteryUp, a as u16, NONE)
                .at(mv.x, mv.z)
                .value(u32::from(m)),
        );
    }
    w.progress.state[a].mastery_xp = xp;
}

fn level_up(w: &mut ZoneWorld, a: usize) {
    let sheet = &mut w.avatars.sheet[a];
    let before = stat_points_earned(sheet.level);
    sheet.level += 1;
    sheet.stat_points = sheet
        .stat_points
        .saturating_add(stat_points_earned(sheet.level) - before);
    let level = sheet.level;
    combat::recompile(w, a, true);
    refill(w, a);
    let mv = w.avatars.mv[a];
    w.events.push(
        ZoneEvent::new(ZoneEventKind::LevelUp, a as u16, NONE)
            .at(mv.x, mv.z)
            .value(u32::from(level)),
    );
    crate::zone::systems::book::on_progress(w, a);
}

/// Debug kit: sets avatar `a`'s level directly, with the stat points of that level.
#[cfg(feature = "debug-tools")]
pub(crate) fn debug_set_level(w: &mut ZoneWorld, a: usize, level: u8) {
    let level = level.clamp(1, LEVEL_CAP);
    let sheet = &mut w.avatars.sheet[a];
    let (before, after) = (stat_points_earned(sheet.level), stat_points_earned(level));
    sheet.stat_points = if after >= before {
        sheet.stat_points.saturating_add(after - before)
    } else {
        sheet.stat_points.saturating_sub(before - after)
    };
    sheet.level = level;
    w.avatars.progress[a].xp = 0;
    combat::recompile(w, a, true);
    refill(w, a);
}

/// Debug kit: avatar `a` is out of combat at once.
#[cfg(feature = "debug-tools")]
pub(crate) fn debug_calm(w: &mut ZoneWorld, a: usize) {
    w.progress.fought[a] = None;
}

/// A level (or mastery level) fills life, and the resource of classes that start full. The dead
/// stay dead.
fn refill(w: &mut ZoneWorld, a: usize) {
    if w.avatars.life[a].dead {
        return;
    }
    let start_full =
        w.db.classes
            .get(w.avatars.sheet[a].class_id.index())
            .is_some_and(|c| c.resource.start_full);
    let max_res = w.avatars.build[a].derived.max_resource as f32;
    let l = &mut w.avatars.life[a];
    l.hp = l.max_hp;
    l.resource = l.resource.max(if start_full { max_res } else { 0.0 });
}

/// Kill xp with golden hour and rested bonuses (§13.1, §14.12):
/// golden hour multiplies base kill xp by `golden_hour.xp_mul`, and rested adds up to `n` drawn
/// 1:1 from `rested_xp`. The two bonuses are additive on base kill xp (1.5× + 1.0× = 2.5× total
/// rather than 3.0×), and golden hour does not drain the rested pool faster.
pub(crate) fn grant_kill_xp(w: &mut ZoneWorld, a: usize, n: u32) {
    let sheet = &w.avatars.sheet[a];
    if xp_needed(w.db, sheet.level, sheet.mastery_level) == 0 {
        return;
    }
    let mul = golden_hour::xp_mul_at(w.db, quests::now_ms(w));
    let scaled = if mul > 1.0 {
        (f64::from(n) * f64::from(mul)).round() as u64
    } else {
        u64::from(n)
    };
    let pool = &mut w.progress.state[a].rested_xp;
    let bonus = u64::from(n).min(*pool);
    *pool -= bonus;
    grant_xp(w, a, scaled + bonus, bonus);
}

// ---------------------------------------------------------------------------------------------
// Operations

/// The sage: a content NPC of that role, or a town's warden.
fn need_sage(w: &ZoneWorld, a: usize, npc: u16) -> Result<(), OpResult> {
    let Some(n) = w.npcs.list.get(npc as usize) else {
        return Err(OpResult::UnknownVendor);
    };
    let v = &w.avatars.mv[a];
    if len2(v.x - n.x, v.z - n.z) > VENDOR_RANGE * VENDOR_RANGE {
        return Err(OpResult::NotNearVendor);
    }
    let sage = match n.npc.and_then(|id| w.db.npcs.get(id.index())) {
        Some(def) => def.role == NpcRole::Sage,
        None => n.role == SITE_SAGE_ROLE,
    };
    if sage {
        Ok(())
    } else {
        Err(OpResult::WrongVendor)
    }
}

fn pay(w: &mut ZoneWorld, a: usize, price: u32) -> Result<(), OpResult> {
    let goods = vendors::goods_mut(w, a);
    goods.gold = goods.gold.checked_sub(price).ok_or(OpResult::NoGold)?;
    economy::note(w, a, GoldReason::Respec, -i64::from(price));
    Ok(())
}

fn tree_of(w: &ZoneWorld, a: usize) -> &Tree {
    let class = w.avatars.sheet[a].class_id.index();
    &w.trees[class.min(w.trees.len() - 1)]
}

fn tree_error(e: TreeError) -> OpResult {
    match e {
        TreeError::NoSuchSkill => OpResult::NothingThere,
        TreeError::NoPoints => OpResult::NoPoints,
        TreeError::MaxRank => OpResult::MaxRank,
        TreeError::NothingToRefund => OpResult::NothingToRefund,
        TreeError::ClusterLocked { .. }
        | TreeError::RequiresNode(_)
        | TreeError::ExclusiveChosen(_)
        | TreeError::RefundDependentFirst(_)
        | TreeError::KeepBasicSkill
        | TreeError::WouldStrandNode(_) => OpResult::Locked,
    }
}

/// The build changed: queued casts go and the build is compiled again.
fn changed(w: &mut ZoneWorld, a: usize) {
    skills::clear_queue(w, a);
    combat::recompile(w, a, true);
}

/// Runs one latched operation of a live avatar: the result and the gold it cost.
pub(crate) fn run_op(w: &mut ZoneWorld, a: usize, op: ProgressOp) -> (OpResult, u32) {
    match op_result(w, a, op) {
        Ok(gold) => (OpResult::Ok, gold),
        Err(e) => (e, 0),
    }
}

fn op_result(w: &mut ZoneWorld, a: usize, op: ProgressOp) -> Result<u32, OpResult> {
    let level = w.avatars.sheet[a].level;
    match op {
        ProgressOp::LearnSkill { node } => {
            let sheet = &w.avatars.sheet[a];
            let tree = tree_of(w, a);
            can_allocate(w.db, tree, &sheet.tree, node, skill_points(sheet)).map_err(tree_error)?;
            if let Some(n) = tree.get(node) {
                sheet
                    .branches
                    .node_open(w.db, n, level)
                    .map_err(branch_error)?;
            }
            let rank = sheet.tree.rank(node) + 1;
            // A newly learned skill takes a free bar slot.
            let new_skill = match tree.get(node).map(|n| n.source) {
                Some(crate::rpg::tree::NodeSource::Skill(s)) if rank == 1 => Some(s),
                _ => None,
            };
            let db = w.db;
            let sheet = &mut w.avatars.sheet[a];
            sheet.tree.set_rank(node, rank);
            if let Some(s) = new_skill
                && !sheet.bar.contains(&Some(s))
                && !sketch::taken(db, &sheet.bar, s)
                && branch::bar_has_room(db, sheet.branches, &sheet.bar, None, s)
                && let Some(free) = sheet.bar.iter_mut().find(|b| b.is_none())
            {
                *free = Some(s);
            }
            // The line about the free respec has been acted on.
            w.progress.state[a].tree_refunded = false;
            changed(w, a);
            Ok(0)
        }
        ProgressOp::SpendStat { attr, points } => {
            let sheet = &mut w.avatars.sheet[a];
            if points == 0 || points > sheet.stat_points {
                return Err(OpResult::NoPoints);
            }
            sheet.stat_points -= points;
            let have = sheet.attributes.get(attr);
            sheet.attributes.set(attr, have.saturating_add(points));
            combat::recompile(w, a, true);
            Ok(0)
        }
        ProgressOp::SetBar { slot, skill } => {
            let slot = usize::from(slot);
            if slot >= BAR_SIZE {
                return Err(OpResult::WrongSlot);
            }
            if skill.is_some_and(|s| !learned(tree_of(w, a), &w.avatars.sheet[a].tree, s)) {
                return Err(OpResult::Locked);
            }
            let sheet = &w.avatars.sheet[a];
            if skill.is_some_and(|s| {
                !branch::bar_has_room(w.db, sheet.branches, &sheet.bar, Some(slot), s)
            }) {
                return Err(OpResult::SecondFull);
            }
            let db = w.db;
            let bar = &mut w.avatars.sheet[a].bar;
            match skill.and_then(|s| bar.iter().position(|b| *b == Some(s))) {
                Some(other) => bar.swap(slot, other),
                None => {
                    if let Some(s) = skill {
                        sketch::make_way(db, bar, slot, s);
                    }
                    bar[slot] = skill;
                }
            }
            skills::clear_queue(w, a);
            Ok(0)
        }
        ProgressOp::SpendMastery { node } => {
            let sheet = &w.avatars.sheet[a];
            if !node_open_to(w.db, node.index(), sheet.class_id) {
                return Err(OpResult::Locked);
            }
            can_allocate_mastery(w.db, &sheet.mastery, node, mastery_points(sheet)).map_err(
                |e| match e {
                    MasteryError::NoSuchNode => OpResult::NothingThere,
                    MasteryError::NoPoints => OpResult::NoPoints,
                    MasteryError::MaxRank => OpResult::MaxRank,
                    MasteryError::Locked { .. } => OpResult::Locked,
                },
            )?;
            let rank = sheet.mastery.rank(node) + 1;
            w.avatars.sheet[a].mastery.set_rank(node, rank);
            combat::recompile(w, a, true);
            Ok(0)
        }
        ProgressOp::RefundSkill { npc, node } => {
            need_sage(w, a, npc)?;
            let alloc = &w.avatars.sheet[a].tree;
            let branches = w.avatars.sheet[a].branches;
            let tree = tree_of(w, a);
            let locked = branch::basic_node(w.db, tree, branches)
                .map_or_else(|| locked_nodes(tree, alloc), LockedNodes::one);
            can_refund(w.db, tree, alloc, node, locked.as_slice()).map_err(tree_error)?;
            let mut after = *alloc;
            after.set_rank(node, alloc.rank(node) - 1);
            let mut bar = w.avatars.sheet[a].bar;
            prune_bar(w.db, tree, &after, branches, &mut bar);
            let price = node_refund_cost(w.db, level);
            pay(w, a, price)?;
            w.avatars.sheet[a].tree = after;
            w.avatars.sheet[a].bar = bar;
            changed(w, a);
            Ok(price)
        }
        ProgressOp::RespecSkills { npc } => {
            need_sage(w, a, npc)?;
            let mut sheet = w.avatars.sheet[a];
            reset_tree(w.db, tree_of(w, a), &mut sheet);
            if sheet.tree == w.avatars.sheet[a].tree {
                return Err(OpResult::NothingToRefund);
            }
            let price = respec_cost(w.db, level);
            pay(w, a, price)?;
            w.avatars.sheet[a].tree = sheet.tree;
            w.avatars.sheet[a].bar = sheet.bar;
            changed(w, a);
            Ok(price)
        }
        ProgressOp::RespecStats { npc } => {
            need_sage(w, a, npc)?;
            let spent = w.avatars.sheet[a].attributes.spent();
            if spent == 0 {
                return Err(OpResult::NothingToRefund);
            }
            let price = respec_cost(w.db, level);
            pay(w, a, price)?;
            let sheet = &mut w.avatars.sheet[a];
            sheet.attributes = Attributes::ZERO;
            sheet.stat_points = sheet.stat_points.saturating_add(spent as u16);
            combat::recompile(w, a, true);
            Ok(price)
        }
        ProgressOp::RespecMastery { npc } => {
            need_sage(w, a, npc)?;
            if w.avatars.sheet[a].mastery.spent() == 0 {
                return Err(OpResult::NothingToRefund);
            }
            let price = respec_cost(w.db, level);
            pay(w, a, price)?;
            w.avatars.sheet[a].mastery = MasteryAlloc::new();
            combat::recompile(w, a, true);
            Ok(price)
        }
        ProgressOp::SaveLoadout { slot } => {
            let sheet = &w.avatars.sheet[a];
            let mut gear = [0; EQUIP_SLOT_COUNT];
            for (s, item) in sheet.inventory.equipment.iter() {
                gear[s.index()] = item.uid;
            }
            let saved = Loadout {
                bar: sheet.bar,
                gear,
            };
            let out = w.progress.state[a]
                .loadouts
                .get_mut(usize::from(slot))
                .ok_or(OpResult::WrongSlot)?;
            *out = Some(saved);
            Ok(0)
        }
        ProgressOp::SwitchLoadout { slot } => switch_loadout(w, a, slot).map(|()| 0),
        ProgressOp::ChooseBranch { npc, main, second } => choose_branch(
            w,
            a,
            npc,
            Branches {
                main: Some(main),
                second,
            },
        ),
        ProgressOp::SetRoster { roster } => match orders::set_roster(w, a, roster) {
            OpResult::Ok => Ok(0),
            e => Err(e),
        },
        ProgressOp::Meditate { on } => {
            if !on {
                stop_meditating(w, a);
                return Ok(0);
            }
            may_meditate(w, a)?;
            if meditated_today(w, a) >= w.db.progression.meditation.daily_cap_s {
                return Err(OpResult::DailyCap);
            }
            if w.progress.sit[a].is_none() {
                let mv = w.avatars.mv[a];
                w.progress.sit[a] = Some(Sit {
                    x: mv.x,
                    z: mv.z,
                    ticks: 0,
                    stand: false,
                });
                sit_event(w, a, true);
            }
            Ok(0)
        }
    }
}

fn branch_error(e: BranchLock) -> OpResult {
    match e {
        BranchLock::Level(_) => OpResult::TooLow,
        BranchLock::Unchosen | BranchLock::Other | BranchLock::SecondOnlyLends => OpResult::Locked,
    }
}

/// Chooses or changes the branches of avatar `a`: the gold it cost. What the choice shuts is
/// unlearned and its points are unspent again; the rest of the tree stays.
fn choose_branch(w: &mut ZoneWorld, a: usize, npc: u16, to: Branches) -> Result<u32, OpResult> {
    let sheet = &w.avatars.sheet[a];
    let (level, now) = (sheet.level, sheet.branches);
    // A branch of another class, or the same one twice.
    if to.of_class(w.db, sheet.class_id) != to {
        return Err(OpResult::NothingThere);
    }
    if level < w.db.progression.branches.choose_level {
        return Err(OpResult::TooLow);
    }
    if to == now {
        return Err(OpResult::NothingToRefund);
    }
    if in_combat(w, a) {
        return Err(OpResult::InCombat);
    }
    let fills = |now: Option<BranchId>, to| now.is_none() || now == to;
    let price = if fills(now.main, to.main) && fills(now.second, to.second) {
        0
    } else {
        need_sage(w, a, npc)?;
        respec_cost(w.db, level)
    };
    if price > 0 {
        pay(w, a, price)?;
    }
    let mut sheet = w.avatars.sheet[a];
    sheet.branches = to;
    settle_branches(w.db, tree_of(w, a), &mut sheet);
    w.avatars.sheet[a] = sheet;
    changed(w, a);
    Ok(price)
}

/// Avatar `a` dealt or took damage this tick.
#[inline]
pub(crate) fn mark_combat(w: &mut ZoneWorld, a: usize) {
    if let Some(t) = w.progress.fought.get_mut(a) {
        *t = Some(w.tick);
    }
    // A hit dealt or taken dismounts at once (§13.3).
    mounts::dismount(w, a);
}

/// Whether avatar `a` dealt or took damage in the last [`OUT_OF_COMBAT_S`] seconds.
pub(crate) fn in_combat(w: &ZoneWorld, a: usize) -> bool {
    let window = OUT_OF_COMBAT_S * u64::from(w.cfg.tick_hz);
    w.progress.fought[a].is_some_and(|t| w.tick.saturating_sub(t) < window)
}

/// Switches to a saved skill bar and gear set. A saved skill that is no longer learned leaves
/// its bar slot empty; a saved item that is gone (sold, discarded) or cannot be worn leaves its
/// gear slot as it is. When the bag has no room for what comes off, nothing changes.
fn switch_loadout(w: &mut ZoneWorld, a: usize, slot: u8) -> Result<(), OpResult> {
    let Some(lo) = w.progress.state[a]
        .loadouts
        .get(usize::from(slot))
        .copied()
        .ok_or(OpResult::WrongSlot)?
    else {
        return Err(OpResult::NothingThere);
    };
    if in_combat(w, a) {
        return Err(OpResult::InCombat);
    }
    let mut sheet = w.avatars.sheet[a];
    sheet.bar = lo.bar;
    prune_bar(
        w.db,
        tree_of(w, a),
        &sheet.tree,
        sheet.branches,
        &mut sheet.bar,
    );
    wear_gear(w.db, &mut sheet, &lo.gear)?;
    w.avatars.sheet[a] = sheet;
    changed(w, a);
    Ok(())
}

fn wear_gear(
    db: &ContentDb,
    sheet: &mut CharacterSheet,
    gear: &[u64; EQUIP_SLOT_COUNT],
) -> Result<(), OpResult> {
    let (class_id, level) = (sheet.class_id, sheet.level);
    for slot in EquipSlot::ALL {
        let uid = gear[slot.index()];
        let inv: &mut Inventory = &mut sheet.inventory;
        if uid == 0 || inv.equipment.get(slot).is_some_and(|i| i.uid == uid) {
            continue;
        }
        let worn_at = inv
            .equipment
            .iter()
            .find(|(_, i)| i.uid == uid)
            .map(|(s, _)| s);
        if let Some(from) = worn_at {
            // The other ring finger: swap the two.
            let fits = |s: EquipSlot, to: EquipSlot| {
                inv.equipment
                    .get(s)
                    .and_then(|i| db.item_bases.get(i.base.index()))
                    .is_none_or(|b| slots_for(b.slot).contains(&to))
            };
            if fits(from, slot) && fits(slot, from) {
                let x = inv.equipment.take(from);
                let y = inv.equipment.take(slot);
                inv.equipment.set(slot, x);
                inv.equipment.set(from, y);
            }
            continue;
        }
        let Some(at) = inv.bag.iter().position(|b| b.is_some_and(|i| i.uid == uid)) else {
            continue;
        };
        if let Err(InventoryError::BagTooFullForOtherHand | InventoryError::BagFull) =
            equip_from_bag(db, class_id, level, inv, at as u16, Some(slot))
        {
            return Err(OpResult::BagFull);
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// Meditation

/// Why avatar `a` may not meditate here and now (§13.2). "A house common room or a town shrine"
/// is a safe town until those places are in the terrain.
fn may_meditate(w: &ZoneWorld, a: usize) -> Result<(), OpResult> {
    if !w.cfg.afk_xp {
        return Err(OpResult::Disabled);
    }
    let level = u16::from(w.avatars.sheet[a].level);
    let below = u16::from(w.db.progression.meditation.below_account_max);
    if level + below >= u16::from(w.progress.state[a].account_max_level) {
        return Err(OpResult::TooHigh);
    }
    let mv = &w.avatars.mv[a];
    let in_town = w.terrain.areas().iter().any(|ar| {
        ar.kind == ZoneAreaKind::SafeTown && len2(ar.x - mv.x, ar.z - mv.z) < ar.radius * ar.radius
    });
    if w.avatars.life[a].dead || !in_town {
        return Err(OpResult::NotSafe);
    }
    Ok(())
}

fn today(w: &ZoneWorld) -> u32 {
    (w.unix_ms / DAY_MS) as u32
}

fn meditated_today(w: &ZoneWorld, a: usize) -> u32 {
    let s = &w.progress.state[a];
    if s.meditation_day == today(w) {
        s.meditation_s
    } else {
        0
    }
}

fn sit_event(w: &mut ZoneWorld, a: usize, on: bool) {
    let mv = w.avatars.mv[a];
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Meditation, a as u16, NONE)
            .at(mv.x, mv.z)
            .value(u32::from(on)),
    );
}

/// Avatar `a` gets up (a stop, or it did something else).
fn stop_meditating(w: &mut ZoneWorld, a: usize) {
    if w.progress.sit.get_mut(a).and_then(Option::take).is_some() {
        sit_event(w, a, false);
    }
}

/// What the client shows of meditation.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct MeditationView {
    /// The room allows it (`MMO_AFK_XP`).
    pub allowed: bool,
    pub sitting: bool,
    /// Seconds meditated today, and the day's cap.
    pub today_s: u32,
    pub cap_s: u32,
    /// Not of meditation: the avatar is in combat ([`in_combat`]), which the client shows before
    /// it asks for what combat refuses.
    pub in_combat: bool,
}

/// The meditation state of avatar `slot`.
pub fn meditation(w: &ZoneWorld, slot: u16) -> MeditationView {
    let a = usize::from(slot);
    if !w.avatars.used.get(a).copied().unwrap_or(false) {
        return MeditationView::default();
    }
    MeditationView {
        allowed: w.cfg.afk_xp,
        sitting: w.progress.sit[a].is_some(),
        today_s: meditated_today(w, a),
        cap_s: w.db.progression.meditation.daily_cap_s,
        in_combat: in_combat(w, a),
    }
}

/// A stop, a cast or an evade: avatar `a` gets up in this tick.
pub(crate) fn want_stand(w: &mut ZoneWorld, a: usize) {
    if let Some(Some(sit)) = w.progress.sit.get_mut(a) {
        sit.stand = true;
    }
}

/// Counts meditation: every `chunk_s` seconds of it gives `pct` % of a level, never doubled by
/// the rested pool, until the day's cap. Walking, fighting or leaving the town ends it.
pub fn run(w: &mut ZoneWorld) {
    let hz = w.cfg.tick_hz;
    for a in 0..w.progress.sit.len() {
        let Some(mut sit) = w.progress.sit[a] else {
            continue;
        };
        let act = &w.avatars.act[a];
        let mv = &w.avatars.mv[a];
        let up = sit.stand
            || may_meditate(w, a).is_err()
            || act.input.move_x != 0.0
            || act.input.move_z != 0.0
            || act.pursue
            || act.cast.is_some()
            || len2(mv.x - sit.x, mv.z - sit.z) > SIT_DRIFT * SIT_DRIFT;
        if up {
            stop_meditating(w, a);
            continue;
        }
        sit.ticks += 1;
        if sit.ticks < hz {
            w.progress.sit[a] = Some(sit);
            continue;
        }
        sit.ticks = 0;
        w.progress.sit[a] = Some(sit);
        let rules = &w.db.progression.meditation;
        let (cap, chunk, pct) = (rules.daily_cap_s, rules.chunk_s.max(1), rules.pct);
        let secs = meditated_today(w, a);
        if secs >= cap {
            stop_meditating(w, a);
            continue;
        }
        let day = today(w);
        let s = &mut w.progress.state[a];
        s.meditation_day = day;
        s.meditation_s = secs + 1;
        if s.meditation_s.is_multiple_of(chunk) {
            let sheet = &w.avatars.sheet[a];
            let need = xp_needed(w.db, sheet.level, sheet.mastery_level);
            grant_xp(w, a, (need * u64::from(pct) / 100).max(1), 0);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Slots

/// A fresh progression state for avatar slot `a` (it joins), and a legal sheet.
pub(crate) fn reset(w: &mut ZoneWorld, a: usize) {
    w.progress.state[a] = ProgressState::default();
    w.progress.sit[a] = None;
    w.progress.fought[a] = None;
    w.progress.acted[a] = None;
    w.progress.riding[a] = false;
    reconcile(w.db, &mut w.avatars.sheet[a]);
    let mut sheet = w.avatars.sheet[a];
    reconcile_branches(w.db, tree_of(w, a), &mut sheet);
    w.avatars.sheet[a] = sheet;
}

/// The progression state of avatar `slot`.
pub fn state(w: &ZoneWorld, slot: u16) -> Option<&ProgressState> {
    let i = usize::from(slot);
    (*w.avatars.used.get(i)?).then(|| &w.progress.state[i])
}

/// Restores what a save kept (§4.3).
pub(crate) fn restore(w: &mut ZoneWorld, slot: u16, state: &ProgressState) {
    let a = usize::from(slot);
    if !w.avatars.used.get(a).copied().unwrap_or(false) {
        return;
    }
    let sheet = &w.avatars.sheet[a];
    let mut s = *state;
    s.mastery_xp = if sheet.level < LEVEL_CAP {
        0
    } else {
        s.mastery_xp.min(
            w.db.progression
                .mastery_xp_to_next(sheet.mastery_level)
                .saturating_sub(1),
        )
    };
    w.progress.state[a] = s;
}

pub(crate) fn hash_state(h: &mut crate::StateHasher, w: &ZoneWorld) {
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] {
            continue;
        }
        let sheet = &w.avatars.sheet[a];
        h.u32(u32::from(sheet.stat_points));
        h.u32(sheet.attributes.spent());
        h.u32(u32::from(points_spent(&sheet.tree)));
        if let Some(main) = sheet.branches.main {
            h.u32(u32::from(main.0));
            h.u32(sheet.branches.second.map_or(0, |b| u32::from(b.0) + 1));
        }
        h.u32(u32::from(sheet.mastery_level));
        h.u32(sheet.mastery.spent());
        let s = &w.progress.state[a];
        h.u64(s.mastery_xp);
        h.u64(s.rested_xp);
        h.u32(s.meditation_day);
        h.u32(s.meditation_s);
        h.u32(u32::from(w.progress.sit[a].is_some()));
        h.u64(w.progress.fought[a].map_or(0, |t| t + 1));
        h.u64(w.progress.acted[a].map_or(0, |t| t + 1));
        h.u32(u32::from(w.progress.riding[a]));
    }
}
