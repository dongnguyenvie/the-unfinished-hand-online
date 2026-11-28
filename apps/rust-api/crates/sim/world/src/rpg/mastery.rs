//! The mastery boards (`mmo.md` §13.3): which ranks a character holds and whether a point may go
//! where it is asked to. Node effects are applied by `rpg::build::gather_effects`.

use rb_sim_content::ContentDb;
use rb_sim_content::ids::{ClassId, MasteryNodeId};
use rb_sim_content::world::MAX_MASTERY_NODES;

/// Ranks per mastery node, indexed by [`MasteryNodeId`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MasteryAlloc {
    pub ranks: [u8; MAX_MASTERY_NODES],
}

impl Default for MasteryAlloc {
    fn default() -> Self {
        Self::new()
    }
}

/// Why a mastery point was refused.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MasteryError {
    NoSuchNode,
    NoPoints,
    MaxRank,
    /// The board needs `needed` more points on other nodes first.
    Locked {
        needed: u16,
    },
}

impl MasteryAlloc {
    pub const fn new() -> Self {
        Self {
            ranks: [0; MAX_MASTERY_NODES],
        }
    }

    #[inline]
    pub fn rank(&self, node: MasteryNodeId) -> u8 {
        self.ranks.get(node.index()).copied().unwrap_or(0)
    }

    #[inline]
    pub fn set_rank(&mut self, node: MasteryNodeId, rank: u8) {
        if let Some(r) = self.ranks.get_mut(node.index()) {
            *r = rank;
        }
    }

    /// Points spent on all boards.
    pub fn spent(&self) -> u32 {
        self.ranks.iter().map(|&r| u32::from(r)).sum()
    }
}

/// Points on the board of `node`, not counting `node` itself.
fn board_points_besides(db: &ContentDb, alloc: &MasteryAlloc, node: usize) -> u32 {
    let Some(def) = db.mastery_nodes.get(node) else {
        return 0;
    };
    db.mastery_nodes
        .rows()
        .iter()
        .zip(&alloc.ranks)
        .enumerate()
        .filter(|(i, (n, _))| *i != node && n.board == def.board)
        .map(|(_, (_, &r))| u32::from(r))
        .sum()
}

/// Whether `class` may spend points on the board of `node`.
pub fn node_open_to(db: &ContentDb, node: usize, class: ClassId) -> bool {
    db.mastery_nodes
        .get(node)
        .and_then(|n| db.mastery_boards.get(n.board.index()))
        .is_some_and(|b| b.class.is_none_or(|c| c == class))
}

/// Validates spending one of a `class` character's `unspent` points on `node`.
pub fn can_allocate_mastery(
    db: &ContentDb,
    class: ClassId,
    alloc: &MasteryAlloc,
    node: MasteryNodeId,
    unspent: u32,
) -> Result<(), MasteryError> {
    let Some(def) = db.mastery_nodes.get(node.index()) else {
        return Err(MasteryError::NoSuchNode);
    };
    if !node_open_to(db, node.index(), class) {
        return Err(MasteryError::NoSuchNode);
    }
    if unspent == 0 {
        return Err(MasteryError::NoPoints);
    }
    if alloc.rank(node) >= def.max {
        return Err(MasteryError::MaxRank);
    }
    let have = board_points_besides(db, alloc, node.index());
    let need = u32::from(def.requires_points);
    if have < need {
        return Err(MasteryError::Locked {
            needed: (need - have) as u16,
        });
    }
    Ok(())
}

/// Whether a loaded allocation is one `mastery_level` points of a `class` character could have
/// made: every rank within its node, on a board open to the class, every gate met, and no more
/// points than levels. (The gate check is on the final
/// board, so two gated nodes could vouch for each other; the shipped boards cannot, one gated
/// node needing more than the other holds.)
pub fn mastery_valid(
    db: &ContentDb,
    class: ClassId,
    alloc: &MasteryAlloc,
    mastery_level: u16,
) -> bool {
    alloc.spent() <= u32::from(mastery_level)
        && alloc.ranks.iter().enumerate().all(|(i, &r)| {
            r == 0
                || db.mastery_nodes.get(i).is_some_and(|n| {
                    r <= n.max
                        && node_open_to(db, i, class)
                        && board_points_besides(db, alloc, i) >= u32::from(n.requires_points)
                })
        })
}
