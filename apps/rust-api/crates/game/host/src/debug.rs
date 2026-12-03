//! Debug kit (`docs/debug-kit.md`): turns a `/debug` op of the social bus into the sim's
//! [`DebugOp`]. Compiled only with the cargo feature `debug-tools`.

use rb_game_ticket::mmo::DebugOpDto;
use rb_sim_world::zone::systems::debug::{DebugName, DebugOp, QuestSet};

/// The sim op of `dto`; `None` for a name that is empty or too long, or an unknown quest state.
pub fn to_op(dto: &DebugOpDto) -> Option<DebugOp> {
    let name = |s: &str| DebugName::new(s);
    Some(match dto {
        DebugOpDto::SetLevel { level } => DebugOp::SetLevel { level: *level },
        DebugOpDto::AddXp { xp } => DebugOp::AddXp { xp: *xp },
        DebugOpDto::SetGold { gold } => DebugOp::SetGold { gold: *gold },
        DebugOpDto::GiveItem {
            base,
            ilvl,
            rarity,
            equip,
            upgrade,
            ground,
        } => DebugOp::GiveItem {
            base: name(base)?,
            ilvl: ilvl.unwrap_or(1),
            rarity: rarity.unwrap_or(2),
            equip: equip.unwrap_or(false),
            upgrade: upgrade.unwrap_or(0),
            ground: ground.unwrap_or(false),
        },
        DebugOpDto::GiveMaterial { material, count } => DebugOp::GiveMaterial {
            material: name(material)?,
            count: *count,
        },
        DebugOpDto::DropLoot {
            kind,
            amount,
            count,
            distance,
        } => DebugOp::DropLoot {
            kind: name(kind)?,
            amount: amount.unwrap_or(1),
            count: count.unwrap_or(1),
            distance: distance.unwrap_or(8),
        },
        DebugOpDto::SetTier { tier } => DebugOp::SetTier { tier: *tier },
        DebugOpDto::SetKeystone { level } => DebugOp::SetKeystone { level: *level },
        DebugOpDto::SetFlag { flag, on } => DebugOp::SetFlag {
            flag: name(flag)?,
            on: *on,
        },
        DebugOpDto::SetQuest { quest, state } => DebugOp::SetQuest {
            quest: name(quest)?,
            state: match state.as_str() {
                "clear" => QuestSet::Clear,
                "active" => QuestSet::Active,
                "done" => QuestSet::Done,
                _ => return None,
            },
        },
        DebugOpDto::CompleteObjective { quest } => DebugOp::CompleteObjective {
            quest: name(quest)?,
        },
        DebugOpDto::Teleport { x, z } => DebugOp::Teleport {
            x: *x as f32,
            z: *z as f32,
        },
        DebugOpDto::TeleportArea { area } => DebugOp::TeleportArea { area: name(area)? },
        DebugOpDto::Zone { zx, zz, x, z } => DebugOp::Zone {
            zx: *zx,
            zz: *zz,
            x: x.map_or(f32::NAN, |v| v as f32),
            z: z.map_or(f32::NAN, |v| v as f32),
        },
        DebugOpDto::Dungeon => DebugOp::Dungeon,
        DebugOpDto::ExitZone => DebugOp::ExitZone,
        DebugOpDto::Spawn {
            monster,
            rank,
            level,
            count,
            x,
            z,
        } => DebugOp::Spawn {
            monster: name(monster)?,
            rank: rank.unwrap_or(0),
            level: level.unwrap_or(0),
            count: count.unwrap_or(1),
            at: match (x, z) {
                (Some(x), Some(z)) => Some((*x as f32, *z as f32)),
                _ => None,
            },
        },
        DebugOpDto::ClearCooldowns => DebugOp::ClearCooldowns,
        DebugOpDto::God { on } => DebugOp::God { on: *on },
        DebugOpDto::Reset => DebugOp::Reset,
        DebugOpDto::Build { build } => DebugOp::Build {
            build: name(build)?,
        },
        DebugOpDto::Warp { ms } => DebugOp::Warp { ms: *ms },
        DebugOpDto::Heal => DebugOp::Heal,
        DebugOpDto::ClearDrops => DebugOp::ClearDrops,
        DebugOpDto::AgeDrops => DebugOp::AgeDrops,
    })
}

/// `GAME_DEBUG_ZONE_SOFT_CAP` (load tests, `docs/debug-kit.md`): the soft cap every overworld
/// zone instance reports, so placement packs 100 bots into one instance (mmo.md T2). 0 keeps the
/// two-thirds rule. Set once at start, before any room exists.
static ZONE_SOFT_CAP: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

pub fn set_zone_soft_cap(cap: u32) {
    ZONE_SOFT_CAP.store(cap, std::sync::atomic::Ordering::Relaxed);
}

pub(crate) fn zone_soft_cap() -> Option<u32> {
    match ZONE_SOFT_CAP.load(std::sync::atomic::Ordering::Relaxed) {
        0 => None,
        c => Some(c),
    }
}
