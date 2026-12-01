//! Endgame (`docs/specs/mmo.md` §14): the instance's world tier and the town statue that changes
//! it, dungeon keys and their affixes ([`keys`]), world bosses and boss lairs ([`bosses`]) and
//! the requests that open a rift ([`super::rift`]).
//! The numbers are content (`tiers.json`, `keys.json`, `bosses.json`). Heap-free after
//! [`EndgameState::new`].

pub mod bosses;
pub mod keys;

use rb_sim_content::ContentDb;
use rb_sim_content::endgame::{SCRAP_MATERIAL, TIERS, WorldTierDef};
use rb_sim_content::ids::MaterialId;
use rb_sim_math::len2;

use crate::rpg::items::WorldTier;
use crate::zone::state::NONE;
use crate::zone::systems::{flood, quests, rift, zones};
use crate::zone::terrain::ZoneAreaKind;
use crate::zone::world::{ZoneKind, ZoneWorld};

pub use bosses::WorldBoss;

/// An endgame request of an avatar, run by the zone step of the next tick.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EndgameOp {
    /// The town statue: move to this zone on world tier `.0` (§14.1).
    Tier(u8),
    /// Hold the key of ring slot `.0` ready: the next matching dungeon door uses it
    /// ([`NONE`] as `u8` — 255 — puts it away).
    UseKey(u8),
    /// Summon the lair boss of `bosses.json` row `.0` (§5.2).
    Summon(u16),
    /// Open a rift at the town's obelisk (§14.3): [`rift::OPEN_NORMAL`] with a rift key,
    /// [`rift::OPEN_KEYSTONE`] with the keystone.
    OpenRift(u8),
    /// Pay ink for ink chest `chest` and take an item for slot `slot` (a `BaseSlot` index,
    /// §14.11).
    InkChest { chest: u8, slot: u8 },
}

/// [`EndgameOp::UseKey`] with no slot.
pub const NO_KEY: u8 = u8::MAX;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct PerAvatar {
    op: Option<EndgameOp>,
    /// The key ring slot armed for the next door, or [`NO_KEY`].
    armed_key: u8,
}

impl PerAvatar {
    const NEW: Self = Self {
        op: None,
        armed_key: NO_KEY,
    };
}

/// What the endgame keeps for the instance.
#[derive(Clone, Debug)]
pub struct EndgameState {
    per: Vec<PerAvatar>,
    /// This tier's row of `tiers.json`.
    pub(crate) tier: Option<&'static WorldTierDef>,
    pub(crate) scrap: Option<MaterialId>,
    /// How much of a heal reaches an avatar (the Erasure key affix).
    pub(crate) heal_mul: f32,
    pub(crate) affix: keys::AffixState,
    pub(crate) bosses: bosses::BossState,
}

impl EndgameState {
    pub(crate) fn new(db: &'static ContentDb, tier: u8, key_affixes: u16, avatars: usize) -> Self {
        Self {
            per: vec![PerAvatar::NEW; avatars],
            tier: db
                .world_tiers
                .rows()
                .get(usize::from(tier.clamp(1, TIERS) - 1)),
            scrap: db
                .materials
                .find(SCRAP_MATERIAL)
                .map(|i| MaterialId(i as u16)),
            heal_mul: keys::heal_mul(db, key_affixes),
            affix: keys::AffixState::new(),
            bosses: bosses::BossState::new(avatars),
        }
    }
}

/// The world tier `tier` names (1..=4; anything else is clamped).
pub const fn tier_of(tier: u8) -> WorldTier {
    match tier {
        0 | 1 => WorldTier::I,
        2 => WorldTier::II,
        3 => WorldTier::III,
        _ => WorldTier::IV,
    }
}

pub(crate) fn reset(w: &mut ZoneWorld, a: usize) {
    if let Some(p) = w.endgame.per.get_mut(a) {
        *p = PerAvatar::NEW;
    }
    bosses::forget_avatar(w, a);
}

pub(crate) fn latch(w: &mut ZoneWorld, a: usize, op: EndgameOp) {
    if let Some(p) = w.endgame.per.get_mut(a) {
        p.op = Some(op);
    }
}

/// The key ring slot avatar `a` holds ready, or [`NO_KEY`].
pub(crate) fn armed_key(w: &ZoneWorld, a: usize) -> u8 {
    w.endgame.per.get(a).map_or(NO_KEY, |p| p.armed_key)
}

pub(crate) fn arm_key(w: &mut ZoneWorld, a: usize, slot: u8) {
    if let Some(p) = w.endgame.per.get_mut(a) {
        p.armed_key = slot;
    }
}

/// The highest world tier avatar `a` may pick: the tiers whose level and flags it meets, in
/// order, or the one its save already unlocked.
pub(crate) fn allowed_tier(w: &ZoneWorld, a: usize) -> u8 {
    let level = w.avatars.sheet[a].level;
    let met =
        w.db.world_tiers
            .rows()
            .iter()
            .take_while(|t| {
                level >= t.level && t.flags.iter().all(|f| quests::story_flag(w, a, f.index()))
            })
            .count()
            .min(usize::from(TIERS)) as u8;
    met.max(w.quests.logs[a].tier_unlocked.min(TIERS)).max(1)
}

/// The highest world tier the avatar in `slot` may pick, 1 for an empty slot.
pub fn tier_open(w: &ZoneWorld, slot: u16) -> u8 {
    let a = usize::from(slot);
    if w.avatars.used.get(a).copied().unwrap_or(false) {
        allowed_tier(w, a)
    } else {
        1
    }
}

/// Avatar `a` stands in a town's safe area, where the tier statue and the lair summons are.
pub(crate) fn in_town(w: &ZoneWorld, a: usize) -> bool {
    if w.cfg.kind != ZoneKind::Overworld {
        return false;
    }
    let (x, z) = (w.avatars.mv[a].x, w.avatars.mv[a].z);
    w.terrain
        .sites()
        .iter()
        .any(|s| s.town && s.safe > 0.0 && len2(s.x - x, s.z - z) < s.safe * s.safe)
        || w.terrain.areas().iter().any(|ar| {
            ar.kind == ZoneAreaKind::SafeTown && len2(ar.x - x, ar.z - z) < ar.radius * ar.radius
        })
}

/// The latched request of living avatar `a`, run by the zone step.
pub(crate) fn run_op(w: &mut ZoneWorld, a: usize) {
    let Some(op) = w.endgame.per.get_mut(a).and_then(|p| p.op.take()) else {
        return;
    };
    match op {
        EndgameOp::Tier(tier) => change_tier(w, a, tier),
        EndgameOp::UseKey(slot) => keys::arm(w, a, slot),
        EndgameOp::Summon(boss) => bosses::summon(w, a, boss),
        EndgameOp::OpenRift(how) => rift::open(w, a, how),
        EndgameOp::InkChest { chest, slot } => flood::open(w, a, chest, slot),
    }
}

/// Drops requests of an avatar that cannot act (dead).
pub(crate) fn drop_op(w: &mut ZoneWorld, a: usize) {
    if let Some(p) = w.endgame.per.get_mut(a) {
        p.op = None;
    }
}

/// The statue: the avatar leaves for the same zone on another tier, where it stands.
fn change_tier(w: &mut ZoneWorld, a: usize, tier: u8) {
    if !in_town(w, a) {
        zones::refuse(w, a, zones::refused::NO_STATUE, 0);
        return;
    }
    if tier == w.cfg.world_tier || !(1..=TIERS).contains(&tier) {
        return;
    }
    let allowed = allowed_tier(w, a);
    if tier > allowed {
        zones::refuse(w, a, zones::refused::TIER_LOCKED, u32::from(tier));
        return;
    }
    let log = &mut w.quests.logs[a];
    log.world_tier = tier;
    log.tier_unlocked = log.tier_unlocked.max(allowed);
    log.version = log.version.wrapping_add(1);
    let (x, z) = (w.avatars.mv[a].x, w.avatars.mv[a].z);
    zones::leave(
        w,
        a,
        zones::ZoneTarget::Tier { tier },
        zones::ZoneEntry::At { x, z },
    );
}

/// The endgame step: the instance's own bosses and the floor bursts of its key.
pub fn run(w: &mut ZoneWorld) {
    keys::run(w);
    bosses::run(w);
}

pub(crate) fn hash_state(h: &mut crate::StateHasher, w: &ZoneWorld) {
    for (a, p) in w.endgame.per.iter().enumerate() {
        if !w.avatars.used[a] {
            continue;
        }
        if p.armed_key != NO_KEY {
            h.u32(a as u32);
            h.u32(u32::from(p.armed_key));
        }
        let log = &w.quests.logs[a];
        if log.keystone != 0 {
            h.u32(u32::from(log.keystone));
        }
        for k in log.keys.slots.iter().filter(|k| k.count > 0) {
            h.u32(u32::from(k.theme) | u32::from(k.count) << 8 | u32::from(k.affixes) << 16);
        }
        for c in log.boss_claims.iter().filter(|c| c.boss != NONE) {
            h.u32(u32::from(c.boss));
            h.u32(c.day);
        }
    }
    for (m, ai) in w.monsters.ai.iter().enumerate() {
        if w.monsters.used[m] && (ai.tier_phase || ai.grudge) {
            h.u32(m as u32 | u32::from(ai.tier_phase) << 16 | u32::from(ai.grudge) << 17);
        }
    }
    keys::hash_state(h, w);
    bosses::hash_state(h, w);
}
