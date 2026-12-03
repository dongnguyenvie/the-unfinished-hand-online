//! Class branches (`docs/content/class-branches.md`): which tree nodes a character's choice opens,
//! the skills the second branch lends, and what comes back when the choice changes. A class
//! without `content/branches.json` rows has no node with a branch, so nothing here touches it.

use rb_sim_content::ContentDb;
use rb_sim_content::common::{Cluster, SkillCategory};
use rb_sim_content::ids::{BranchId, ClassId, SkillId};

use crate::rpg::tree::{
    BAR_SIZE, NodeIndex, NodeKind, Tree, TreeAllocation, TreeNode, cluster_open,
};

/// The branches a character chose: none before the choice, and no second without a main.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Branches {
    pub main: Option<BranchId>,
    pub second: Option<BranchId>,
}

/// Why a branch keeps a tree node shut.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BranchLock {
    /// Only the branch's basic and first skill are open before the choice.
    Unchosen,
    /// Neither the main nor the second branch.
    Other,
    /// The second branch lends skills and their enhancements only.
    SecondOnlyLends,
    /// An ultimate or key passive before its level.
    Level(u8),
}

impl Branches {
    /// The same choice without what `class` does not have.
    pub fn of_class(self, db: &ContentDb, class: ClassId) -> Self {
        let own = |b: Option<BranchId>| {
            b.filter(|b| db.branches.get(b.index()).is_some_and(|d| d.class == class))
        };
        let main = own(self.main);
        Self {
            main,
            second: own(self.second).filter(|&b| main.is_some_and(|m| m != b)),
        }
    }

    /// The main branch's basic attack. Its first rank costs no skill point.
    pub fn basic(self, db: &ContentDb) -> Option<SkillId> {
        Some(db.branches.get(self.main?.index())?.basic)
    }

    /// Skill points the choice pays: the first rank of the main branch's basic.
    #[inline]
    pub const fn free_points(self) -> u16 {
        self.main.is_some() as u16
    }

    /// Whether `skill` is lent by the second branch.
    pub fn lends(self, db: &ContentDb, skill: SkillId) -> bool {
        self.second.is_some()
            && db
                .skills
                .get(skill.index())
                .is_some_and(|d| d.branch == self.second)
    }

    /// Whether the choice and `level` open `node`. The tree's own rules come on top.
    pub fn node_open(self, db: &ContentDb, node: &TreeNode, level: u8) -> Result<(), BranchLock> {
        let Some(branch) = node.branch else {
            return Ok(());
        };
        let rules = &db.progression.branches;
        let lent = matches!(node.kind(), NodeKind::Skill | NodeKind::Enhance)
            && node.cluster != Cluster::Ultimate;
        if self.main == Some(branch) {
            let from = match node.cluster {
                Cluster::Ultimate => rules.ultimate_level,
                Cluster::Key => rules.key_level,
                _ => 0,
            };
            return if level < from {
                Err(BranchLock::Level(from))
            } else {
                Ok(())
            };
        }
        if self.main.is_none() {
            let early = db
                .branches
                .get(branch.index())
                .is_some_and(|b| node.skill() == Some(b.basic) || node.skill() == Some(b.first));
            return if lent && early {
                Ok(())
            } else {
                Err(BranchLock::Unchosen)
            };
        }
        if self.second != Some(branch) {
            return Err(BranchLock::Other);
        }
        if lent {
            Ok(())
        } else {
            Err(BranchLock::SecondOnlyLends)
        }
    }
}

/// Whether the class of `tree` has branches.
pub fn has_branches(tree: &Tree) -> bool {
    tree.nodes().iter().any(|n| n.branch.is_some())
}

/// Makes `alloc` legal for the choice: the main branch's basic has its free rank, and every node
/// that is shut now loses its ranks, with those that stood on them. Their points are unspent
/// again. Nothing happens to a class without branches.
pub fn settle_tree(
    db: &ContentDb,
    tree: &Tree,
    branches: Branches,
    level: u8,
    alloc: &mut TreeAllocation,
) {
    if !has_branches(tree) {
        return;
    }
    grant_basic(db, tree, branches, alloc);
    // Each round empties at least one node, or is the last.
    let mut again = true;
    while again {
        again = false;
        for n in tree.nodes() {
            if alloc.rank(n.index) == 0 {
                continue;
            }
            let open = branches.node_open(db, n, level).is_ok()
                && n.requires.is_none_or(|r| alloc.rank(r) > 0)
                && cluster_open(db, tree, alloc, n.cluster);
            if !open {
                alloc.set_rank(n.index, 0);
                again = true;
            }
        }
    }
}

/// Gives the main branch's basic its free rank.
pub fn grant_basic(db: &ContentDb, tree: &Tree, branches: Branches, alloc: &mut TreeAllocation) {
    if let Some(n) = basic_node(db, tree, branches)
        && alloc.rank(n) == 0
    {
        alloc.set_rank(n, 1);
    }
}

/// The tree node of the main branch's basic, which cannot be refunded.
pub fn basic_node(db: &ContentDb, tree: &Tree, branches: Branches) -> Option<NodeIndex> {
    tree.find_skill_node(branches.basic(db)?)
}

/// Takes what is not learned off `bar`, and the skills of the second branch past its slots.
pub fn prune_bar(
    db: &ContentDb,
    tree: &Tree,
    alloc: &TreeAllocation,
    branches: Branches,
    bar: &mut [Option<SkillId>; BAR_SIZE],
) {
    let mut lent = 0;
    for slot in &mut *bar {
        let Some(s) = *slot else { continue };
        let learned = tree.find_skill_node(s).is_some_and(|n| alloc.rank(n) > 0);
        lent += u8::from(learned && branches.lends(db, s));
        if !learned || (branches.lends(db, s) && lent > db.progression.branches.second_slots) {
            *slot = None;
        }
    }
    crate::rpg::sketch::one_button(db, bar);
}

/// Whether `skill` may take bar slot `slot` (`None`: a free one): the second branch has only so
/// many slots. A skill already on the bar only moves.
pub fn bar_has_room(
    db: &ContentDb,
    branches: Branches,
    bar: &[Option<SkillId>; BAR_SIZE],
    slot: Option<usize>,
    skill: SkillId,
) -> bool {
    if !branches.lends(db, skill) || bar.contains(&Some(skill)) {
        return true;
    }
    let lent = bar
        .iter()
        .enumerate()
        .filter(|&(i, s)| Some(i) != slot && s.is_some_and(|s| branches.lends(db, s)))
        .count();
    lent < usize::from(db.progression.branches.second_slots)
}

/// Puts the main branch's basic on the bar: over a basic in the attack slot, else in a free one.
pub fn seat_basic(db: &ContentDb, branches: Branches, bar: &mut [Option<SkillId>; BAR_SIZE]) {
    let Some(basic) = branches.basic(db) else {
        return;
    };
    if bar.contains(&Some(basic)) {
        return;
    }
    let attack_slot = bar[0].is_none_or(|s| {
        db.skills
            .get(s.index())
            .is_some_and(|d| d.category == SkillCategory::Basic)
    });
    if attack_slot {
        bar[0] = Some(basic);
    } else if let Some(free) = bar.iter_mut().find(|s| s.is_none()) {
        *free = Some(basic);
    }
}
