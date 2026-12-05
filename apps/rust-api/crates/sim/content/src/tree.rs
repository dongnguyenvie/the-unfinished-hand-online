// Ported from Brushwild (MIT) src/game/rules/tree.ts (`buildTree`) — see THIRD_PARTY_NOTICES.md
//! The order of a class's skill tree nodes. A node index is what the wire, saves and the sim
//! name a node by, so the sim (`rb_sim_world::rpg::tree`) and the web client's table
//! (`rb_bin_content_gen`) both walk it here.

use crate::ContentDb;
use crate::common::{Cluster, SkillCategory};
use crate::ids::{BranchId, ClassId, KeyPassiveId, PassiveId, SkillId};

/// Maximum rank of an active skill node (`skills.ts` `SKILL_MAX_RANK = 5`).
pub const SKILL_MAX_RANK: u8 = 5;

/// Starting skill points at level 1 (`skills.ts` `START_POINTS = 2`).
pub const START_POINTS: u16 = 2;

/// What a node is. The first node of a skill is followed by its enhancement and its two
/// upgrades, in that order.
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

/// One node of the walk. `requires` is the index (position in the walk) of its prerequisite.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TreeRow {
    pub source: NodeSource,
    /// The class branch the node belongs to; `None` is the trunk.
    pub branch: Option<BranchId>,
    pub cluster: Cluster,
    pub max: u8,
    pub requires: Option<u8>,
    pub exclusive: Option<ExclusiveGroup>,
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

/// Calls `push` with every node of `class`'s tree in node order, until it answers `false` (the
/// caller is full). Nothing is allocated.
pub fn class_tree(db: &ContentDb, class: ClassId, mut push: impl FnMut(TreeRow) -> bool) {
    let mut at: u8 = 0;
    let mut add = |row: TreeRow| -> Option<u8> {
        if !push(row) {
            return None;
        }
        let i = at;
        at = at.saturating_add(1);
        Some(i)
    };

    for (i, s) in db.skills.rows().iter().enumerate() {
        if s.class != class {
            continue;
        }
        let skill = SkillId(i as u16);
        let cluster = category_cluster(s.category);
        let exclusive = (s.category == SkillCategory::Ultimate).then_some(ExclusiveGroup::Ultimate);
        let Some(node) = add(TreeRow {
            source: NodeSource::Skill(skill),
            branch: s.branch,
            cluster,
            max: SKILL_MAX_RANK,
            requires: None,
            exclusive,
        }) else {
            return;
        };
        let Some(enhance) = add(TreeRow {
            source: NodeSource::Enhance(skill),
            branch: s.branch,
            cluster,
            max: 1,
            requires: Some(node),
            exclusive: None,
        }) else {
            return;
        };
        for fork in 0..2u8 {
            let _ = add(TreeRow {
                source: NodeSource::Upgrade {
                    skill,
                    branch: fork,
                },
                branch: s.branch,
                cluster,
                max: 1,
                requires: Some(enhance),
                exclusive: Some(ExclusiveGroup::SkillUpgrade(skill)),
            });
        }
    }

    for (i, p) in db.passives.rows().iter().enumerate() {
        if p.class != class {
            continue;
        }
        let _ = add(TreeRow {
            source: NodeSource::Passive(PassiveId(i as u16)),
            branch: p.branch,
            cluster: category_cluster(p.cluster),
            max: p.max,
            requires: None,
            exclusive: None,
        });
    }

    for (i, k) in db.key_passives.rows().iter().enumerate() {
        if k.class != class {
            continue;
        }
        let _ = add(TreeRow {
            source: NodeSource::Key(KeyPassiveId(i as u16)),
            branch: k.branch,
            cluster: Cluster::Key,
            max: 1,
            requires: None,
            exclusive: Some(ExclusiveGroup::Key),
        });
    }
}
