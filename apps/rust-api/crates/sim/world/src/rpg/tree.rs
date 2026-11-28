// Ported from Brushwild (MIT) src/game/rules/tree.ts — see THIRD_PARTY_NOTICES.md
//! Class skill trees (`skill`, `enhance`, `upgrade`, `passive`, `key`), cluster point gates,
//! prerequisite/exclusivity validation, refund strand checks, and respec costs.

use core::ops::Deref;

use rb_sim_content::ContentDb;
use rb_sim_content::combat::Effect;
use rb_sim_content::common::{Cluster, SkillCategory};
use rb_sim_content::ids::{ClassId, KeyPassiveId, PassiveId, SkillId};

/// Maximum nodes in a class skill tree (`mmo.md` §8.2: `skill ranks [u8; 128]`).
pub const MAX_TREE_NODES: usize = 128;

/// Maximum rank of an active skill node (`skills.ts` `SKILL_MAX_RANK = 5`).
pub const SKILL_MAX_RANK: u8 = 5;

/// Per-rank damage coefficient step above rank 1 (`skills.ts` `PASSIVE_RANK_STEP = 0.1`).
pub const PASSIVE_RANK_STEP: f32 = 0.1;

/// Starting skill points at level 1 (`skills.ts` `START_POINTS = 2`).
pub const START_POINTS: u16 = 2;

/// Active skill bar slot count (`character.ts` `BAR_SIZE = 6`).
pub const BAR_SIZE: usize = 6;

/// Dense index of a [`TreeNode`] inside a [`Tree`].
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct NodeIndex(pub u8);

impl NodeIndex {
    #[inline]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// Kind of a [`TreeNode`] (`tree.ts` `NodeKind`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NodeKind {
    Skill,
    Enhance,
    Upgrade,
    Passive,
    Key,
}

/// Content source backing a [`TreeNode`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NodeSource {
    Skill(SkillId),
    Enhance(SkillId),
    /// `branch`: `0` (`:a`) or `1` (`:b`).
    Upgrade {
        skill: SkillId,
        branch: u8,
    },
    Passive(PassiveId),
    Key(KeyPassiveId),
}

/// Mutual-exclusion group shared by competing nodes (`ultimate`, `{skill}:up`, `key`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ExclusiveGroup {
    Ultimate,
    SkillUpgrade(SkillId),
    Key,
}

/// A single node in a class [`Tree`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TreeNode {
    pub index: NodeIndex,
    pub source: NodeSource,
    pub cluster: Cluster,
    pub max: u8,
    pub requires: Option<NodeIndex>,
    pub exclusive: Option<ExclusiveGroup>,
}

impl TreeNode {
    const EMPTY: TreeNode = TreeNode {
        index: NodeIndex(0),
        source: NodeSource::Skill(SkillId(0)),
        cluster: Cluster::Basic,
        max: 0,
        requires: None,
        exclusive: None,
    };

    #[inline]
    pub const fn kind(&self) -> NodeKind {
        match self.source {
            NodeSource::Skill(_) => NodeKind::Skill,
            NodeSource::Enhance(_) => NodeKind::Enhance,
            NodeSource::Upgrade { .. } => NodeKind::Upgrade,
            NodeSource::Passive(_) => NodeKind::Passive,
            NodeSource::Key(_) => NodeKind::Key,
        }
    }

    #[inline]
    pub const fn skill(&self) -> Option<SkillId> {
        match self.source {
            NodeSource::Skill(s)
            | NodeSource::Enhance(s)
            | NodeSource::Upgrade { skill: s, .. } => Some(s),
            NodeSource::Passive(_) | NodeSource::Key(_) => None,
        }
    }

    /// Borrows this node's effects directly from `db` (`skill` nodes carry none).
    pub fn effects<'a>(&self, db: &'a ContentDb) -> &'a [Effect] {
        match self.source {
            NodeSource::Skill(_) => &[],
            NodeSource::Enhance(s) => db
                .skills
                .get(s.index())
                .map_or(&[], |d| d.enhance.effects.as_slice()),
            NodeSource::Upgrade { skill, branch } => db
                .skills
                .get(skill.index())
                .and_then(|d| d.upgrades.get(branch as usize))
                .map_or(&[], |u| u.effects.as_slice()),
            NodeSource::Passive(p) => db
                .passives
                .get(p.index())
                .map_or(&[], |d| d.effects.as_slice()),
            NodeSource::Key(k) => db
                .key_passives
                .get(k.index())
                .map_or(&[], |d| d.effects.as_slice()),
        }
    }

    /// Matches a save/UI string key (`"strike"`, `"strike+"`, `"strike:a"`, `"strike:b"`, …)
    /// without allocating.
    pub fn matches_key(&self, db: &ContentDb, key: &str) -> bool {
        if let Some(stem) = key.strip_suffix('+') {
            return matches!(self.source, NodeSource::Enhance(s) if db.skills.get(s.index()).is_some_and(|d| d.key == stem));
        }
        if let Some(stem) = key.strip_suffix(":a") {
            return matches!(self.source, NodeSource::Upgrade { skill: s, branch: 0 } if db.skills.get(s.index()).is_some_and(|d| d.key == stem));
        }
        if let Some(stem) = key.strip_suffix(":b") {
            return matches!(self.source, NodeSource::Upgrade { skill: s, branch: 1 } if db.skills.get(s.index()).is_some_and(|d| d.key == stem));
        }
        match self.source {
            NodeSource::Skill(s) => db.skills.get(s.index()).is_some_and(|d| d.key == key),
            NodeSource::Passive(p) => db.passives.get(p.index()).is_some_and(|d| d.key == key),
            NodeSource::Key(k) => db.key_passives.get(k.index()).is_some_and(|d| d.key == key),
            NodeSource::Enhance(_) | NodeSource::Upgrade { .. } => false,
        }
    }
}

#[inline]
pub const fn category_cluster(cat: SkillCategory) -> Cluster {
    match cat {
        SkillCategory::Basic => Cluster::Basic,
        SkillCategory::Core => Cluster::Core,
        SkillCategory::Defensive => Cluster::Defensive,
        SkillCategory::Mobility => Cluster::Mobility,
        SkillCategory::Mastery => Cluster::Mastery,
        SkillCategory::Ultimate => Cluster::Ultimate,
    }
}

#[inline]
const fn cluster_order(cluster: Cluster) -> u8 {
    match cluster {
        Cluster::Basic => 0,
        Cluster::Core => 1,
        Cluster::Defensive => 2,
        Cluster::Mobility => 3,
        Cluster::Mastery => 4,
        Cluster::Ultimate => 5,
        Cluster::Key => 6,
    }
}

/// Fixed-size skill tree for one class (`buildTree` in `tree.ts`, zero heap allocation).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Tree {
    pub class_id: ClassId,
    nodes: [TreeNode; MAX_TREE_NODES],
    len: u8,
}

impl Tree {
    #[inline]
    fn push(
        &mut self,
        source: NodeSource,
        cluster: Cluster,
        max: u8,
        requires: Option<NodeIndex>,
        exclusive: Option<ExclusiveGroup>,
    ) -> Option<NodeIndex> {
        let idx = self.len as usize;
        if idx >= MAX_TREE_NODES {
            return None;
        }
        let node_idx = NodeIndex(self.len);
        self.nodes[idx] = TreeNode {
            index: node_idx,
            source,
            cluster,
            max,
            requires,
            exclusive,
        };
        self.len += 1;
        Some(node_idx)
    }

    #[inline]
    pub fn nodes(&self) -> &[TreeNode] {
        &self.nodes[..self.len as usize]
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.len as usize
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[inline]
    pub fn get(&self, index: NodeIndex) -> Option<&TreeNode> {
        self.nodes().get(index.index())
    }

    /// Resolves a node string key (`"strike"`, `"strike+"`, `"strike:a"`, …) to its [`NodeIndex`].
    pub fn find(&self, db: &ContentDb, key: &str) -> Option<NodeIndex> {
        self.nodes()
            .iter()
            .find(|n| n.matches_key(db, key))
            .map(|n| n.index)
    }

    /// Finds the base [`NodeKind::Skill`] node for `skill_id`.
    pub fn find_skill_node(&self, skill_id: SkillId) -> Option<NodeIndex> {
        self.nodes()
            .iter()
            .find(|n| n.source == NodeSource::Skill(skill_id))
            .map(|n| n.index)
    }
}

/// Builds the skill tree for `class_id` in the exact node order of Brushwild's `buildTree`.
pub fn build_tree(db: &ContentDb, class_id: ClassId) -> Tree {
    let mut tree = Tree {
        class_id,
        nodes: [TreeNode::EMPTY; MAX_TREE_NODES],
        len: 0,
    };

    for (i, s) in db.skills.rows().iter().enumerate() {
        if s.class != class_id {
            continue;
        }
        let skill_id = SkillId(i as u16);
        let cluster = category_cluster(s.category);
        let skill_excl = if s.category == SkillCategory::Ultimate {
            Some(ExclusiveGroup::Ultimate)
        } else {
            None
        };
        let Some(skill_node) = tree.push(
            NodeSource::Skill(skill_id),
            cluster,
            SKILL_MAX_RANK,
            None,
            skill_excl,
        ) else {
            break;
        };
        let Some(enhance_node) = tree.push(
            NodeSource::Enhance(skill_id),
            cluster,
            1,
            Some(skill_node),
            None,
        ) else {
            break;
        };
        for branch in 0..2u8 {
            let _ = tree.push(
                NodeSource::Upgrade {
                    skill: skill_id,
                    branch,
                },
                cluster,
                1,
                Some(enhance_node),
                Some(ExclusiveGroup::SkillUpgrade(skill_id)),
            );
        }
    }

    for (i, p) in db.passives.rows().iter().enumerate() {
        if p.class != class_id {
            continue;
        }
        let _ = tree.push(
            NodeSource::Passive(PassiveId(i as u16)),
            category_cluster(p.cluster),
            p.max,
            None,
            None,
        );
    }

    for (i, k) in db.key_passives.rows().iter().enumerate() {
        if k.class != class_id {
            continue;
        }
        let _ = tree.push(
            NodeSource::Key(KeyPassiveId(i as u16)),
            Cluster::Key,
            1,
            None,
            Some(ExclusiveGroup::Key),
        );
    }

    tree
}

/// Allocated ranks across a class [`Tree`] (`mmo.md` §8.2: `skill ranks [u8; 128]`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TreeAllocation {
    pub ranks: [u8; MAX_TREE_NODES],
}

impl Default for TreeAllocation {
    fn default() -> Self {
        Self::new()
    }
}

impl TreeAllocation {
    #[inline]
    pub const fn new() -> Self {
        Self {
            ranks: [0; MAX_TREE_NODES],
        }
    }

    #[inline]
    pub const fn rank(&self, node: NodeIndex) -> u8 {
        self.ranks[node.index()]
    }

    #[inline]
    pub fn set_rank(&mut self, node: NodeIndex, rank: u8) {
        if let Some(slot) = self.ranks.get_mut(node.index()) {
            *slot = rank;
        }
    }

    #[inline]
    pub fn rank_by_key(&self, db: &ContentDb, tree: &Tree, key: &str) -> u8 {
        tree.find(db, key).map_or(0, |idx| self.rank(idx))
    }

    #[inline]
    pub fn set_by_key(&mut self, db: &ContentDb, tree: &Tree, key: &str, rank: u8) -> bool {
        let Some(idx) = tree.find(db, key) else {
            return false;
        };
        self.set_rank(idx, rank);
        true
    }

    /// Constructs a [`TreeAllocation`] from `(node_key, rank)` pairs.
    pub fn from_pairs(db: &ContentDb, tree: &Tree, pairs: &[(&str, u8)]) -> Self {
        let mut out = Self::new();
        for &(key, r) in pairs {
            let _ = out.set_by_key(db, tree, key, r);
        }
        out
    }

    /// Starting allocation for a newly created character (`newCharacter` in `character.ts`).
    pub fn starter(db: &ContentDb, class_id: ClassId, tree: &Tree) -> Self {
        let Some(cls) = db.classes.get(class_id.index()) else {
            return Self::new();
        };
        if cls.start_level.is_some() {
            return Self::maxed(tree);
        }
        let mut out = Self::new();
        for &skill_id in &cls.start {
            if let Some(node) = tree.find_skill_node(skill_id) {
                out.set_rank(node, 1);
            }
        }
        out
    }

    /// Fully maxed legal allocation (`maxedTree` in `character.ts`, used by the level-99 Cyborg).
    pub fn maxed(tree: &Tree) -> Self {
        let mut out = Self::new();
        let mut taken = [ExclusiveGroup::Ultimate; MAX_TREE_NODES];
        let mut taken_len = 0usize;
        for n in tree.nodes() {
            // The upgrades of a skill that lost its exclusive group (a second ultimate) stay empty.
            if n.requires.is_some_and(|req| out.rank(req) == 0) {
                continue;
            }
            if let Some(excl) = n.exclusive {
                if taken[..taken_len].contains(&excl) {
                    continue;
                }
                taken[taken_len] = excl;
                taken_len += 1;
            }
            out.set_rank(n.index, n.max);
        }
        out
    }
}

/// Rank of `node` in `alloc` (`rankOf` in `tree.ts`).
#[inline]
pub const fn rank_of(alloc: &TreeAllocation, node: NodeIndex) -> u8 {
    alloc.rank(node)
}

/// Total skill points spent across `alloc` (`pointsSpent` in `tree.ts`).
#[inline]
pub fn points_spent(alloc: &TreeAllocation) -> u16 {
    let mut sum = 0u16;
    for &r in &alloc.ranks {
        sum = sum.saturating_add(u16::from(r));
    }
    sum
}

/// Total skill points earned from `level` plus `bonus` (`pointsEarned` in `tree.ts`).
#[inline]
pub const fn points_earned(level: u8, bonus: u16) -> u16 {
    (level.saturating_sub(1) as u16) + START_POINTS + bonus
}

/// Required points above `cluster` from `ContentDb::clusters`.
pub fn cluster_requirement(db: &ContentDb, cluster: Cluster) -> u16 {
    db.clusters
        .iter()
        .find(|c| c.id == cluster)
        .map_or(0, |c| u16::from(c.req))
}

/// Points spent in branches strictly above `cluster` (`pointsAbove` in `tree.ts`).
pub fn points_above(tree: &Tree, alloc: &TreeAllocation, cluster: Cluster) -> u16 {
    let target = cluster_order(cluster);
    let mut sum = 0u16;
    for n in tree.nodes() {
        if cluster_order(n.cluster) < target {
            sum += u16::from(alloc.rank(n.index));
        }
    }
    sum
}

/// Whether `cluster` has enough points spent above it (`clusterOpen` in `tree.ts`).
#[inline]
pub fn cluster_open(db: &ContentDb, tree: &Tree, alloc: &TreeAllocation, cluster: Cluster) -> bool {
    points_above(tree, alloc, cluster) >= cluster_requirement(db, cluster)
}

/// Why [`can_allocate`] or [`can_refund`] refused a point change.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TreeError {
    NoSuchSkill,
    NoPoints,
    MaxRank,
    ClusterLocked { needed: u16 },
    RequiresNode(NodeIndex),
    ExclusiveChosen(NodeIndex),
    NothingToRefund,
    RefundDependentFirst(NodeIndex),
    KeepBasicSkill,
    WouldStrandNode(NodeIndex),
}

/// Validates spending one skill point on `node` (`canAllocate` in `tree.ts`).
pub fn can_allocate(
    db: &ContentDb,
    tree: &Tree,
    alloc: &TreeAllocation,
    node: NodeIndex,
    available: u16,
) -> Result<(), TreeError> {
    let Some(n) = tree.get(node) else {
        return Err(TreeError::NoSuchSkill);
    };
    if available == 0 {
        return Err(TreeError::NoPoints);
    }
    if alloc.rank(node) >= n.max {
        return Err(TreeError::MaxRank);
    }
    let req = cluster_requirement(db, n.cluster);
    let above = points_above(tree, alloc, n.cluster);
    if above < req {
        return Err(TreeError::ClusterLocked {
            needed: req - above,
        });
    }
    if let Some(prereq) = n.requires
        && alloc.rank(prereq) < 1
    {
        return Err(TreeError::RequiresNode(prereq));
    }
    if let Some(excl) = n.exclusive {
        for other in tree.nodes() {
            if other.index != node && other.exclusive == Some(excl) && alloc.rank(other.index) > 0 {
                return Err(TreeError::ExclusiveChosen(other.index));
            }
        }
    }
    Ok(())
}

/// Validates refunding one rank from `node` (`canRefund` in `tree.ts`).
pub fn can_refund(
    db: &ContentDb,
    tree: &Tree,
    alloc: &TreeAllocation,
    node: NodeIndex,
    locked: &[NodeIndex],
) -> Result<(), TreeError> {
    let current = alloc.rank(node);
    if tree.get(node).is_none() || current == 0 {
        return Err(TreeError::NothingToRefund);
    }
    let mut after = *alloc;
    after.set_rank(node, current - 1);

    if after.rank(node) == 0 {
        for other in tree.nodes() {
            if other.requires == Some(node) && after.rank(other.index) > 0 {
                return Err(TreeError::RefundDependentFirst(other.index));
            }
        }
        if locked.contains(&node) {
            return Err(TreeError::KeepBasicSkill);
        }
    }

    for other in tree.nodes() {
        if after.rank(other.index) > 0 && !cluster_open(db, tree, &after, other.cluster) {
            return Err(TreeError::WouldStrandNode(other.index));
        }
    }
    Ok(())
}

/// Fixed-capacity list (0 or 1 node) returned by [`locked_nodes`].
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct LockedNodes {
    items: [NodeIndex; 1],
    len: u8,
}

impl LockedNodes {
    #[inline]
    pub fn as_slice(&self) -> &[NodeIndex] {
        &self.items[..self.len as usize]
    }
}

impl Deref for LockedNodes {
    type Target = [NodeIndex];

    #[inline]
    fn deref(&self) -> &[NodeIndex] {
        self.as_slice()
    }
}

/// Locks the last remaining Basic skill so the character is never left without an attack (`lockedNodes` in `tree.ts`).
pub fn locked_nodes(tree: &Tree, alloc: &TreeAllocation) -> LockedNodes {
    let mut found = None;
    let mut count = 0u8;
    for n in tree.nodes() {
        if n.kind() == NodeKind::Skill && n.cluster == Cluster::Basic && alloc.rank(n.index) > 0 {
            found = Some(n.index);
            count += 1;
        }
    }
    if count == 1
        && let Some(only) = found
    {
        LockedNodes {
            items: [only],
            len: 1,
        }
    } else {
        LockedNodes::default()
    }
}

/// Single-point refund cost in gold (`refundCost` in `tree.ts`).
#[inline]
pub fn refund_cost(level: u8) -> u32 {
    if level < 8 {
        0
    } else {
        (4.0 + f32::from(level) * 2.5).round() as u32
    }
}
