//! The debug kit's sim ops (`docs/debug-kit.md`). Compiled only with the cargo feature
//! `debug-tools`, which no production build enables. A [`DebugOp`] is plain `Copy` data so it
//! crosses the shard queue like any control message; names are content keys (`"sword"`,
//! `"first_term_done"`) resolved here against the content the world runs on.
//!
//! The ops change what a character owns directly (level, purse, flags, quests, items) and
//! bypass the rules a played game enforces. They are the e2e runner's way to put a character
//! in any state in one call, never a game feature.

use rb_sim_content::common::{Attr, MonsterRank, Rarity};
use rb_sim_content::ids::{BranchId, ItemBaseId, MaterialId, MonsterId, PetId, SkillId};

use crate::rpg::branch::Branches;
use crate::rpg::inventory::{add_material, add_to_bag, equip_from_bag};
use crate::rpg::items::{RollOptions, generate_item};
use crate::rpg::tree::{BAR_SIZE, build_tree};
use crate::zone::systems::pets::PET_SLOTS;
use crate::zone::systems::progression::ProgressOp;
use crate::zone::systems::quests::engine;
use crate::zone::systems::quests::log::{Fill, QuestLog, QuestSlot};
use crate::zone::systems::vendors::OpResult;
use crate::zone::systems::{loot, progression, quests, respawn, skills, zones};
use crate::zone::world::ZoneWorld;

/// Longest content key an op carries.
pub const NAME_LEN: usize = 32;

/// A content key, inline.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DebugName {
    len: u8,
    bytes: [u8; NAME_LEN],
}

impl DebugName {
    /// `None` when `s` is empty or longer than [`NAME_LEN`].
    pub fn new(s: &str) -> Option<Self> {
        let b = s.as_bytes();
        if b.is_empty() || b.len() > NAME_LEN {
            return None;
        }
        let mut bytes = [0u8; NAME_LEN];
        bytes[..b.len()].copy_from_slice(b);
        Some(Self {
            len: b.len() as u8,
            bytes,
        })
    }

    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.bytes[..usize::from(self.len)]).unwrap_or("")
    }
}

/// What `SetQuest` does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum QuestSet {
    /// Forgets the quest: not taken, not done.
    Clear,
    /// Takes it as if from its giver (the giver, level and chain checks of play still apply to
    /// nothing here, only the slot count).
    Active,
    /// Marks it done without its rewards.
    Done,
}

/// One debug operation on one character.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DebugOp {
    SetLevel {
        level: u8,
    },
    AddXp {
        xp: u32,
    },
    SetGold {
        gold: u32,
    },
    /// An item of `base` into the bag, `rarity` 0..=4 (common … unique), at upgrade level
    /// `upgrade` (`+0..=+10`); worn at once when `equip`, or dropped on the ground beside the
    /// hero instead when `ground` (its beam and sound, issue 192).
    GiveItem {
        base: DebugName,
        ilvl: u16,
        rarity: u8,
        equip: bool,
        upgrade: u8,
        ground: bool,
    },
    GiveMaterial {
        material: DebugName,
        count: u32,
    },
    /// `count` drops of one payload `distance` m before the hero (its owner), `amount` each: `kind` is
    /// `gold`, `tonic` or a material's id (the drop labels, issue 238).
    DropLoot {
        kind: DebugName,
        amount: u32,
        count: u16,
        distance: u8,
    },
    /// World tier `tier` (1..=5) chosen and unlocked.
    SetTier {
        tier: u8,
    },
    SetKeystone {
        level: u8,
    },
    /// A character, account or (zone) world flag.
    SetFlag {
        flag: DebugName,
        on: bool,
    },
    SetQuest {
        quest: DebugName,
        state: QuestSet,
    },
    /// Every objective of the quest's current stage is met.
    CompleteObjective {
        quest: DebugName,
    },
    /// Within this zone, to the walkable point nearest `(x, z)`.
    Teleport {
        x: f32,
        z: f32,
    },
    /// Within this zone, to the centre of the named area (`content/areas.json`).
    TeleportArea {
        area: DebugName,
    },
    /// To the overworld zone `(zx, zz)`: the room carries the avatar over. A dead avatar is revived
    /// first (as for `Dungeon` and `ExitZone`).
    Zone {
        zx: i8,
        zz: i8,
        x: f32,
        z: f32,
    },
    /// Into the dungeon behind the nearest door of this zone.
    Dungeon,
    /// Out of a dungeon, back to its door.
    ExitZone,
    /// `count` monsters of `monster`, in a ring around `at` (the avatar when `None`).
    Spawn {
        monster: DebugName,
        rank: u8,
        level: u8,
        count: u8,
        at: Option<(f32, f32)>,
    },
    ClearCooldowns,
    God {
        on: bool,
    },
    /// Level 1, empty bags, no quests, no gold, tier I: a new character of the same class.
    Reset,
    /// A finished character of [`BUILDS`]: its branches, skill points, stat points and bar. It starts from a
    /// respec and goes through the rules of play, so it is a build a player can have.
    Build {
        build: DebugName,
    },
    /// Moves the game clock of this room by `ms` (negative: back). The room applies it.
    Warp {
        ms: i64,
    },
    /// Heals and revives the avatar where it stands.
    Heal,
    /// Takes the avatar's drops off the ground (the perf bench's fight starts on bare ground, issue 170).
    ClearDrops,
    /// The avatar's drops are in their last half minute (`Drop::expiring`: the label blinks, issue 306).
    AgeDrops,
}

/// What an op did.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DebugOutcome {
    Done,
    /// A key matched no content row.
    Unknown(&'static str),
    /// The state does not allow it (dead avatar, full bag, no walkable point).
    Refused(&'static str),
}

/// Per-world debug state: god mode bits.
#[derive(Clone, Debug)]
pub struct DebugState {
    pub(crate) god: Vec<bool>,
}

impl DebugState {
    pub(crate) fn new(avatars: usize) -> Self {
        Self {
            god: vec![false; avatars],
        }
    }
}

fn rarity_of(n: u8) -> Rarity {
    match n {
        0 => Rarity::Common,
        1 => Rarity::Magic,
        2 => Rarity::Rare,
        3 => Rarity::Legendary,
        _ => Rarity::Unique,
    }
}

fn rank_of(n: u8) -> MonsterRank {
    match n {
        0 => MonsterRank::Normal,
        1 => MonsterRank::Elite,
        _ => MonsterRank::Boss,
    }
}

/// Runs `op` on avatar `a`.
pub fn apply(w: &mut ZoneWorld, a: usize, op: &DebugOp) -> DebugOutcome {
    if !w.avatars.used.get(a).copied().unwrap_or(false) {
        return DebugOutcome::Refused("no such avatar");
    }
    match *op {
        DebugOp::SetLevel { level } => {
            progression::debug_set_level(w, a, level);
            DebugOutcome::Done
        }
        DebugOp::AddXp { xp } => {
            progression::grant_xp(w, a, u64::from(xp), 0);
            DebugOutcome::Done
        }
        DebugOp::SetGold { gold } => {
            w.goods[a].gold = gold;
            DebugOutcome::Done
        }
        DebugOp::GiveItem {
            base,
            ilvl,
            rarity,
            equip,
            upgrade,
            ground,
        } => give_item(w, a, base, ilvl, rarity, (equip, upgrade, ground)),
        DebugOp::GiveMaterial { material, count } => {
            let Some(i) = w.db.materials.find(material.as_str()) else {
                return DebugOutcome::Unknown("material");
            };
            add_material(
                &mut w.avatars.sheet[a].inventory.materials,
                MaterialId(i as u16),
                count,
            );
            DebugOutcome::Done
        }
        DebugOp::DropLoot {
            kind,
            amount,
            count,
            distance,
        } => drop_loot(w, a, kind, amount, count, distance),
        DebugOp::SetTier { tier } => {
            let tier = tier.clamp(1, 5);
            let log = &mut w.quests.logs[a];
            log.world_tier = tier;
            log.tier_unlocked = log.tier_unlocked.max(tier);
            log.version = log.version.wrapping_add(1);
            DebugOutcome::Done
        }
        DebugOp::SetKeystone { level } => {
            let log = &mut w.quests.logs[a];
            log.keystone = level;
            log.version = log.version.wrapping_add(1);
            DebugOutcome::Done
        }
        DebugOp::SetFlag { flag, on } => set_flag(w, a, flag, on),
        DebugOp::SetQuest { quest, state } => set_quest(w, a, quest, state),
        DebugOp::CompleteObjective { quest } => {
            let Some(q) = w.db.quests.find(quest.as_str()) else {
                return DebugOutcome::Unknown("quest");
            };
            let Some(s) = w.quests.logs[a].slot_of(q as u16) else {
                return DebugOutcome::Refused("quest not active");
            };
            engine::debug_complete_stage(w, a, s);
            DebugOutcome::Done
        }
        DebugOp::Teleport { x, z } => {
            if w.gm_teleport(a as u16, x, z) {
                DebugOutcome::Done
            } else {
                DebugOutcome::Refused("no walkable point")
            }
        }
        DebugOp::TeleportArea { area } => {
            let Some(id) = w.db.areas.find(area.as_str()) else {
                return DebugOutcome::Unknown("area");
            };
            let Some(placed) = quests::areas::get(w, id as u16).map(|p| (p.x, p.z)) else {
                return DebugOutcome::Refused("area not in this zone");
            };
            if w.gm_teleport(a as u16, placed.0, placed.1) {
                DebugOutcome::Done
            } else {
                DebugOutcome::Refused("no walkable point")
            }
        }
        DebugOp::Zone { zx, zz, x, z } => {
            if !ready_to_leave(w, a) {
                return DebugOutcome::Refused("leaving");
            }
            let entry = if x.is_finite() && z.is_finite() {
                zones::ZoneEntry::At { x, z }
            } else {
                zones::ZoneEntry::Waystone
            };
            zones::debug_leave(w, a, zones::ZoneTarget::Overworld { zx, zz }, entry);
            DebugOutcome::Done
        }
        DebugOp::Dungeon => {
            if !ready_to_leave(w, a) {
                return DebugOutcome::Refused("leaving");
            }
            if zones::debug_enter_dungeon(w, a) {
                DebugOutcome::Done
            } else {
                DebugOutcome::Refused("no dungeon door in this zone")
            }
        }
        DebugOp::ExitZone => {
            if !ready_to_leave(w, a) {
                return DebugOutcome::Refused("leaving");
            }
            zones::debug_leave(
                w,
                a,
                zones::ZoneTarget::Exit,
                zones::ZoneEntry::Door { site: 0 },
            );
            DebugOutcome::Done
        }
        DebugOp::Spawn {
            monster,
            rank,
            level,
            count,
            at,
        } => spawn(w, a, monster, rank, level, count, at),
        DebugOp::ClearCooldowns => {
            skills::debug_clear_cooldowns(w, a);
            DebugOutcome::Done
        }
        DebugOp::God { on } => {
            if let Some(g) = w.debug.god.get_mut(a) {
                *g = on;
            }
            DebugOutcome::Done
        }
        DebugOp::ClearDrops => {
            loot::forget(w, a as u16);
            DebugOutcome::Done
        }
        DebugOp::AgeDrops => {
            loot::age_to_expiry(w, a as u16);
            DebugOutcome::Done
        }
        DebugOp::Heal => {
            let life = &mut w.avatars.life[a];
            life.dead = false;
            life.hp = life.max_hp;
            life.respawn = 0.0;
            DebugOutcome::Done
        }
        DebugOp::Reset => reset(w, a),
        DebugOp::Build { build } => apply_build(w, a, build.as_str()),
        // The room owns the clock.
        DebugOp::Warp { .. } => DebugOutcome::Refused("a room op"),
    }
}

/// Before a debug zone move: a dead hero is brought back where it fell (the op is fire-and-forget,
/// so refusing it during the 3.2 s of a death left the e2e runner waiting with nothing said; the
/// smooth-play flow lost Kitefield and Hearthmere legs to it). False while a transfer is already
/// under way: that one lands.
fn ready_to_leave(w: &mut ZoneWorld, a: usize) -> bool {
    if zones::leaving(w, a) {
        return false;
    }
    if w.avatars.life[a].dead {
        respawn::revive_here(w, a);
    }
    true
}

/// God mode: full life and a standing shield, every tick before the combat step.
pub(crate) fn tick_god(w: &mut ZoneWorld) {
    for a in 0..w.debug.god.len() {
        if !w.debug.god[a] || !w.avatars.used[a] || w.avatars.life[a].dead {
            continue;
        }
        let life = &mut w.avatars.life[a];
        life.hp = life.max_hp;
        life.invuln = life.invuln.max(1.0);
    }
}

fn give_item(
    w: &mut ZoneWorld,
    a: usize,
    base: DebugName,
    ilvl: u16,
    rarity: u8,
    (equip, upgrade, ground): (bool, u8, bool),
) -> DebugOutcome {
    let Some(b) = w.db.item_bases.find(base.as_str()) else {
        return DebugOutcome::Unknown("item base");
    };
    let uid = loot::take_uid(w);
    let class_id = w.avatars.sheet[a].class_id;
    let mut item = generate_item(
        w.db,
        &mut w.rng_loot,
        uid,
        &RollOptions {
            ilvl: ilvl.max(1),
            rarity: Some(rarity_of(rarity)),
            base: Some(ItemBaseId(b as u16)),
            class_id: Some(class_id),
            ..RollOptions::default()
        },
    );
    item.upgrade = upgrade.min(w.db.item_rules.crafting.max_upgrade());
    if ground {
        let mv = w.avatars.mv[a];
        // As a monster's drop: anybody's.
        loot::scatter_loot(w, loot::DropPayload::Item(item), a as u16, mv.x, mv.z, 1.0);
        return DebugOutcome::Done;
    }
    let sheet = &mut w.avatars.sheet[a];
    let Some(at) = add_to_bag(&mut sheet.inventory.bag, item) else {
        return DebugOutcome::Refused("bag full");
    };
    if equip {
        let (class, level) = (sheet.class_id, sheet.level);
        if equip_from_bag(w.db, class, level, &mut sheet.inventory, at, None).is_err() {
            return DebugOutcome::Refused("cannot equip");
        }
    }
    w.avatars.dirty[a] = true;
    DebugOutcome::Done
}

fn drop_loot(
    w: &mut ZoneWorld,
    a: usize,
    kind: DebugName,
    amount: u32,
    count: u16,
    distance: u8,
) -> DebugOutcome {
    let k = kind.as_str();
    let payload = if k == "gold" {
        loot::DropPayload::Gold(amount.max(1))
    } else if k == "tonic" {
        loot::DropPayload::Potion(1)
    } else if let Some(i) = w.db.materials.find(k) {
        loot::DropPayload::Material {
            id: MaterialId(i as u16),
            count: amount.clamp(1, u32::from(u16::MAX)) as u16,
        }
    } else {
        return DebugOutcome::Unknown("loot kind");
    };
    // Far enough that the magnet (4 m) leaves them on the ground.
    let mv = w.avatars.mv[a];
    let (x, z) = (mv.x + f32::from(distance.max(6)), mv.z);
    for _ in 0..count.min(32) {
        loot::scatter_one(w, payload, a as u16, x, z);
    }
    DebugOutcome::Done
}

fn set_flag(w: &mut ZoneWorld, a: usize, flag: DebugName, on: bool) -> DebugOutcome {
    let Some(f) = w.db.flags.find(flag.as_str()) else {
        return DebugOutcome::Unknown("flag");
    };
    let world_scope =
        w.db.flags
            .get(f)
            .is_some_and(|d| d.scope == rb_sim_content::world::FlagScope::World);
    if world_scope {
        if on {
            w.quests.world_flags.set(f);
        } else {
            w.quests.world_flags.clear(f);
        }
    } else {
        let log = &mut w.quests.logs[a];
        if on {
            log.flags.set(f);
        } else {
            log.flags.clear(f);
        }
        log.version = log.version.wrapping_add(1);
    }
    w.quests.listen_dirty = true;
    DebugOutcome::Done
}

fn set_quest(w: &mut ZoneWorld, a: usize, quest: DebugName, state: QuestSet) -> DebugOutcome {
    let Some(q) = w.db.quests.find(quest.as_str()) else {
        return DebugOutcome::Unknown("quest");
    };
    let q = q as u16;
    // Whatever it was, it is not taken any more.
    if let Some(s) = w.quests.logs[a].slot_of(q) {
        crate::zone::systems::quests::instances::end_slot(w, a, s);
        w.quests.logs[a].slots[s] = QuestSlot::EMPTY;
    }
    {
        let l = &mut w.quests.logs[a];
        l.done.clear(usize::from(q));
        l.failed.clear(usize::from(q));
        l.version = l.version.wrapping_add(1);
    }
    w.quests.listen_dirty = true;
    match state {
        QuestSet::Clear => DebugOutcome::Done,
        QuestSet::Done => {
            w.quests.logs[a].done.set(usize::from(q));
            DebugOutcome::Done
        }
        QuestSet::Active => match engine::accept(w, a, q, Fill::NONE) {
            Ok(_) => DebugOutcome::Done,
            Err(_) => DebugOutcome::Refused("quest refused"),
        },
    }
}

fn spawn(
    w: &mut ZoneWorld,
    a: usize,
    monster: DebugName,
    rank: u8,
    level: u8,
    count: u8,
    at: Option<(f32, f32)>,
) -> DebugOutcome {
    let Some(m) = w.db.monsters.find(monster.as_str()) else {
        return DebugOutcome::Unknown("monster");
    };
    let mv = w.avatars.mv[a];
    let (cx, cz) = at.unwrap_or((mv.x + 4.0, mv.z));
    let count = count.clamp(1, 12);
    let level = if level == 0 {
        w.avatars.sheet[a].level
    } else {
        level
    };
    let mut spawned = 0u8;
    for i in 0..count {
        // A ring of 2.5 m when more than one.
        let (dx, dz) = if count == 1 {
            (0.0, 0.0)
        } else {
            let t = f32::from(i) / f32::from(count) * core::f32::consts::TAU;
            (rb_sim_math::cos(t) * 2.5, rb_sim_math::sin(t) * 2.5)
        };
        if w.spawn_monster(MonsterId(m as u16), rank_of(rank), level, cx + dx, cz + dz)
            .is_some()
        {
            spawned += 1;
        }
    }
    if spawned == 0 {
        DebugOutcome::Refused("monster table full")
    } else {
        DebugOutcome::Done
    }
}

/// A new character of the avatar's class: level 1, nothing owned, tier I, no quests.
fn reset(w: &mut ZoneWorld, a: usize) -> DebugOutcome {
    let class_id = w.avatars.sheet[a].class_id;
    let mut rng = rb_sim_rng::Pcg32::new(w.cfg.seed, 0xDEB6);
    let mut uid = loot::take_uid(w);
    let fresh = crate::rpg::build::CharacterSheet::new_starter(w.db, class_id, &mut rng, &mut uid);
    w.next_uid = w.next_uid.max(uid.wrapping_add(1));
    w.avatars.sheet[a] = fresh;
    w.avatars.progress[a].xp = 0;
    w.goods[a].gold = 0;
    let seed = w.quests.logs[a].seed;
    let realm = w.quests.logs[a].realm;
    let mut log = QuestLog::new();
    log.seed = seed;
    log.realm = realm;
    quests::set_log(w, a as u16, &log);
    w.quests.listen_dirty = true;
    w.avatars.dirty[a] = true;
    progression::debug_set_level(w, a, fresh.level);
    skills::debug_clear_cooldowns(w, a);
    DebugOutcome::Done
}

/// A finished character: what a player of the branch would have at `level`.
pub struct Build {
    pub name: &'static str,
    pub class: &'static str,
    pub level: u8,
    /// Main branch, second branch.
    pub branches: [&'static str; 2],
    /// Tree nodes and the ranks to learn, in an order the tree's gates allow.
    pub learn: &'static [(&'static str, u8)],
    /// The bar, the basic attack first.
    pub bar: [&'static str; BAR_SIZE],
    /// The companions the Sketch button draws, or none.
    pub roster: &'static [&'static str],
}

/// The level 60 heroes with a finished build, one for each branch.
pub const BUILDS: &[Build] = &[
    Build {
        name: "warden-wall",
        class: "warden",
        level: 60,
        branches: ["wall", "debt_ledger"],
        learn: &[
            ("bash", 5),
            ("bash+", 1),
            ("bash:b", 1),
            ("toughskin", 3),
            ("earthsplitter", 5),
            ("earthsplitter+", 1),
            ("earthsplitter:b", 1),
            ("keep_door", 5),
            ("keep_door+", 1),
            ("keep_door:b", 1),
            ("shieldwall", 5),
            ("shieldwall+", 1),
            ("wall_mortar", 1),
            ("wall_echo", 1),
            ("rally", 5),
            ("rally+", 1),
            ("laststand", 5),
            ("laststand+", 1),
            ("ironwill", 3),
            ("shieldarm", 3),
            ("heavyhand", 3),
            ("stalwart", 3),
            ("shieldwall:b", 1),
            ("rally:a", 1),
            ("laststand:a", 1),
            ("unbroken", 1),
        ],
        bar: [
            "bash",
            "earthsplitter",
            "keep_door",
            "shieldwall",
            "rally",
            "laststand",
        ],
        roster: &[],
    },
    Build {
        name: "warden-ledger",
        class: "warden",
        level: 60,
        branches: ["debt_ledger", "cinder_oath"],
        learn: &[
            ("debt_cut", 5),
            ("debt_cut+", 1),
            ("debt_cut:b", 1),
            ("toughskin", 3),
            ("reaping", 5),
            ("reaping+", 1),
            ("reaping:a", 1),
            ("bloodletter", 3),
            ("ledger_ink", 1),
            ("whirl", 5),
            ("whirl+", 1),
            ("whirl:a", 1),
            ("call_in", 5),
            ("call_in+", 1),
            ("ledger_swift", 1),
            ("leap", 5),
            ("leap+", 1),
            ("page_ripper", 5),
            ("page_ripper+", 1),
            ("page_ripper:b", 1),
            ("heavyhand", 3),
            ("executioner", 3),
            ("brute", 3),
            ("call_in:b", 1),
            ("leap:a", 1),
            ("bloodrage", 1),
        ],
        bar: [
            "debt_cut",
            "reaping",
            "whirl",
            "call_in",
            "leap",
            "page_ripper",
        ],
        roster: &[],
    },
    Build {
        name: "warden-cinder",
        class: "warden",
        level: 60,
        branches: ["cinder_oath", "wall"],
        learn: &[
            ("cinderstroke", 5),
            ("cinderstroke+", 1),
            ("cinderstroke:b", 1),
            ("toughskin", 3),
            ("pyreline", 5),
            ("pyreline+", 1),
            ("pyreline:a", 1),
            ("emberoath", 3),
            ("cinder_reach", 1),
            ("hauling", 5),
            ("hauling+", 1),
            ("hauling:a", 1),
            ("take_fire", 5),
            ("take_fire+", 1),
            ("cinder_stoke", 1),
            ("brand", 5),
            ("brand+", 1),
            ("avalanche", 5),
            ("avalanche+", 1),
            ("avalanche:b", 1),
            ("openveins", 3),
            ("heavyhand", 3),
            ("executioner", 3),
            ("take_fire:b", 1),
            ("brand:a", 1),
            ("cinderoath", 1),
        ],
        bar: [
            "cinderstroke",
            "pyreline",
            "hauling",
            "take_fire",
            "brand",
            "avalanche",
        ],
        roster: &[],
    },
    Build {
        name: "emberwright-kiln",
        class: "emberwright",
        level: 60,
        branches: ["kiln", "frost_ink"],
        learn: &[
            ("cinderling", 5),
            ("cinderling+", 1),
            ("cinderling:b", 1),
            ("kindling", 3),
            ("emberbolt", 5),
            ("emberbolt+", 1),
            ("flamewreath", 5),
            ("flamewreath+", 1),
            ("innerfire", 3),
            ("kiln_ash", 1),
            ("kiln_draft", 1),
            ("inkfall", 5),
            ("inkfall+", 1),
            ("inkfall:a", 1),
            ("vent", 5),
            ("vent+", 1),
            ("vent:a", 1),
            ("crackle_glaze", 5),
            ("crackle_glaze+", 1),
            ("firestorm", 5),
            ("firestorm+", 1),
            ("firestorm:a", 1),
            ("ashfall", 3),
            ("elementalist", 3),
            ("conflagration", 1),
        ],
        bar: [
            "cinderling",
            "flamewreath",
            "crackle_glaze",
            "inkfall",
            "vent",
            "firestorm",
        ],
        roster: &[],
    },
    Build {
        name: "emberwright-frost",
        class: "emberwright",
        level: 60,
        branches: ["frost_ink", "storm_nib"],
        learn: &[
            ("frostshard", 5),
            ("frostshard+", 1),
            ("frostshard:a", 1),
            ("rimecraft", 3),
            ("emberbolt", 5),
            ("emberbolt+", 1),
            ("icelance", 5),
            ("icelance+", 1),
            ("icelance:b", 1),
            ("frost_pendulum", 1),
            ("frost_shard_edge", 1),
            ("hammer_tap", 5),
            ("hammer_tap+", 1),
            ("hammer_tap:a", 1),
            ("deepwell", 3),
            ("warding", 3),
            ("galestep", 5),
            ("galestep+", 1),
            ("quickening", 3),
            ("rimereader", 3),
            ("deepfreeze", 5),
            ("deepfreeze+", 1),
            ("deepfreeze:a", 1),
            ("elementalist", 3),
            ("shatter", 1),
        ],
        bar: [
            "frostshard",
            "emberbolt",
            "icelance",
            "galestep",
            "hammer_tap",
            "deepfreeze",
        ],
        roster: &[],
    },
    Build {
        name: "emberwright-storm",
        class: "emberwright",
        level: 60,
        branches: ["storm_nib", "kiln"],
        learn: &[
            ("spark", 5),
            ("spark+", 1),
            ("spark:a", 1),
            ("livewire", 3),
            ("emberbolt", 3),
            ("chainlightning", 5),
            ("chainlightning+", 1),
            ("chainlightning:a", 1),
            ("set_nib", 5),
            ("set_nib+", 1),
            ("set_nib:a", 1),
            ("stormcraft", 3),
            ("storm_ink", 1),
            ("storm_circuit", 1),
            ("back_to_nib", 5),
            ("back_to_nib+", 1),
            ("stormring", 5),
            ("stormring+", 1),
            ("stormring:a", 1),
            ("conduit", 3),
            ("glassmind", 3),
            ("stormcall", 5),
            ("stormcall+", 1),
            ("stormcall:a", 1),
            ("elementalist", 3),
            ("livingstorm", 1),
        ],
        bar: [
            "spark",
            "set_nib",
            "back_to_nib",
            "chainlightning",
            "stormring",
            "stormcall",
        ],
        roster: &[],
    },
    Build {
        name: "glossator-guard",
        class: "glossator",
        level: 60,
        branches: ["sketch_guard", "red_pen"],
        learn: &[
            ("inkflick", 5),
            ("inkflick+", 1),
            ("inkflick:b", 1),
            ("steadyquill", 3),
            ("stet", 1),
            ("draft_sword", 5),
            ("draft_sword+", 1),
            ("draft_sword:a", 1),
            ("rub_out", 5),
            ("rub_out+", 1),
            ("draftsmanship", 3),
            ("guard_thick_ink", 1),
            ("draft_archer", 5),
            ("draft_archer+", 1),
            ("blot", 1),
            ("form_up", 1),
            ("form_up+", 1),
            ("form_up:a", 1),
            ("guard_fast_erase", 1),
            ("first_draft", 5),
            ("first_draft+", 1),
            ("first_draft:a", 1),
            ("rub_out:a", 1),
            ("draft_archer:a", 1),
            ("closereading", 3),
            ("deepinkwell", 3),
            ("lightpage", 3),
            ("lastword", 3),
            ("pentimento", 1),
        ],
        bar: [
            "inkflick",
            "draft_sword",
            "draft_archer",
            "rub_out",
            "form_up",
            "first_draft",
        ],
        roster: &[],
    },
    Build {
        name: "glossator-red",
        class: "glossator",
        level: 60,
        branches: ["red_pen", "blank_page"],
        learn: &[
            ("nibstroke", 5),
            ("nibstroke+", 1),
            ("nibstroke:a", 1),
            ("steadyquill", 3),
            ("strikethrough", 5),
            ("strikethrough+", 1),
            ("strikethrough:a", 1),
            ("rubric", 5),
            ("rubric+", 1),
            ("rubric:a", 1),
            ("redink", 3),
            ("red_strict", 1),
            ("circle", 5),
            ("circle+", 1),
            ("circle:a", 1),
            ("hand_back", 5),
            ("hand_back+", 1),
            ("red_inkwell", 1),
            ("redline", 1),
            ("redpen", 5),
            ("redpen+", 1),
            ("redpen:b", 1),
            ("hand_back:a", 1),
            ("hardnib", 3),
            ("closereading", 3),
            ("lastword", 3),
            ("overwrite", 1),
        ],
        bar: [
            "nibstroke",
            "rubric",
            "circle",
            "hand_back",
            "strikethrough",
            "redpen",
        ],
        roster: &[],
    },
    Build {
        name: "glossator-blank",
        class: "glossator",
        level: 60,
        branches: ["blank_page", "red_pen"],
        learn: &[
            ("inkflick", 5),
            ("inkflick+", 1),
            ("inkflick:a", 1),
            ("darkwash", 3),
            ("stet", 1),
            ("write_word", 5),
            ("write_word+", 1),
            ("write_word:a", 1),
            ("blank_soak", 1),
            ("word_mending", 5),
            ("word_mending+", 1),
            ("stet_other", 5),
            ("stet_other+", 1),
            ("stet_other:a", 1),
            ("blank_calm", 1),
            ("read_aloud", 5),
            ("read_aloud+", 1),
            ("read_aloud:b", 1),
            ("palimpsest", 5),
            ("palimpsest+", 1),
            ("palimpsest:b", 1),
            ("word_mending:a", 1),
            ("blotter", 3),
            ("deepinkwell", 3),
            ("wideborder", 3),
            ("lastword", 3),
            ("scholiast", 1),
        ],
        bar: [
            "inkflick",
            "write_word",
            "word_mending",
            "stet_other",
            "read_aloud",
            "palimpsest",
        ],
        roster: &[],
    },
    Build {
        name: "strider-needle",
        class: "strider",
        level: 60,
        branches: ["needle", "wind_bow"],
        learn: &[
            ("twincut", 5),
            ("twincut+", 1),
            ("twincut:b", 1),
            ("fleetfoot", 3),
            ("shadowfang", 5),
            ("shadowfang+", 1),
            ("shadowfang:b", 1),
            ("thread_through", 5),
            ("thread_through+", 1),
            ("thread_through:b", 1),
            ("smokepouch", 5),
            ("smokepouch+", 1),
            ("huntersmark", 5),
            ("huntersmark+", 1),
            ("needle_patience", 1),
            ("needle_seam", 1),
            ("nightfall", 5),
            ("nightfall+", 1),
            ("sharpened", 3),
            ("umbral", 3),
            ("keeneye", 3),
            ("closequarters", 3),
            ("smokepouch:b", 1),
            ("huntersmark:b", 1),
            ("nightfall:a", 1),
            ("nightwalker", 1),
        ],
        bar: [
            "twincut",
            "shadowfang",
            "thread_through",
            "smokepouch",
            "huntersmark",
            "nightfall",
        ],
        roster: &[],
    },
    Build {
        name: "strider-wind",
        class: "strider",
        level: 60,
        branches: ["wind_bow", "bramble"],
        learn: &[
            ("quickshot", 5),
            ("quickshot+", 1),
            ("quickshot:a", 1),
            ("fleetfoot", 3),
            ("arrowfan", 5),
            ("arrowfan+", 1),
            ("arrowfan:a", 1),
            ("folded_arrow", 5),
            ("folded_arrow+", 1),
            ("folded_arrow:a", 1),
            ("run_wind", 5),
            ("run_wind+", 1),
            ("piercingshot", 5),
            ("piercingshot+", 1),
            ("wind_stride", 1),
            ("wind_draw", 1),
            ("hundredarrows", 5),
            ("hundredarrows+", 1),
            ("sharpened", 3),
            ("keeneye", 3),
            ("steadyaim", 3),
            ("exploit", 3),
            ("lightfeet", 2),
            ("run_wind:a", 1),
            ("piercingshot:b", 1),
            ("hundredarrows:a", 1),
            ("precision", 1),
        ],
        bar: [
            "quickshot",
            "folded_arrow",
            "run_wind",
            "arrowfan",
            "piercingshot",
            "hundredarrows",
        ],
        roster: &[],
    },
    Build {
        name: "strider-bramble",
        class: "strider",
        level: 60,
        branches: ["bramble", "needle"],
        learn: &[
            ("thornshot", 5),
            ("thornshot+", 1),
            ("thornshot:b", 1),
            ("fleetfoot", 3),
            ("venomburst", 5),
            ("venomburst+", 1),
            ("venomburst:a", 1),
            ("snaretrap", 5),
            ("snaretrap+", 1),
            ("snaretrap:a", 1),
            ("trip_cord", 5),
            ("trip_cord+", 1),
            ("rainofarrows", 5),
            ("rainofarrows+", 1),
            ("bramble_coat", 1),
            ("bramble_dose", 1),
            ("dead_end", 5),
            ("dead_end+", 1),
            ("toxicology", 3),
            ("sharpened", 3),
            ("lightfeet", 3),
            ("keeneye", 3),
            ("trip_cord:b", 1),
            ("rainofarrows:a", 1),
            ("dead_end:a", 1),
            ("venomous", 1),
        ],
        bar: [
            "thornshot",
            "venomburst",
            "snaretrap",
            "trip_cord",
            "rainofarrows",
            "dead_end",
        ],
        roster: &[],
    },
    Build {
        name: "tamer-pack",
        class: "tamer",
        level: 60,
        branches: ["pack", "great_beast"],
        learn: &[
            ("lash", 5),
            ("lash+", 1),
            ("lash:b", 1),
            ("kennel_lore", 3),
            ("sketch_mastiff", 5),
            ("sketch_mastiff+", 1),
            ("sketch_mastiff:b", 1),
            ("sketch_finch", 5),
            ("sketch_finch+", 1),
            ("sketch_finch:a", 1),
            ("full_page", 1),
            ("pack_scent", 1),
            ("pounce", 5),
            ("pounce+", 1),
            ("fan_out", 5),
            ("fan_out+", 1),
            ("fan_out:b", 1),
            ("bound", 5),
            ("bound+", 1),
            ("sic", 5),
            ("sic+", 1),
            ("crowded_margin", 5),
            ("crowded_margin+", 1),
            ("pack_throat", 1),
            ("sharp_nibs", 3),
            ("pack_leader", 1),
        ],
        bar: [
            "lash",
            "sketch_mastiff",
            "fan_out",
            "pounce",
            "bound",
            "crowded_margin",
        ],
        roster: &["blotmastiff", "quillfinch", "quillfinch"],
    },
    Build {
        name: "tamer-beast",
        class: "tamer",
        level: 60,
        branches: ["great_beast", "lead_lash"],
        learn: &[
            ("lash", 5),
            ("lash+", 1),
            ("lash:b", 1),
            ("kennel_lore", 3),
            ("sketch_mastiff", 5),
            ("sketch_mastiff+", 1),
            ("sketch_mastiff:b", 1),
            ("ram", 5),
            ("ram+", 1),
            ("ram:a", 1),
            ("back_to_back", 5),
            ("back_to_back+", 1),
            ("back_to_back:a", 1),
            ("beast_hide", 1),
            ("bold_strokes", 5),
            ("bold_strokes+", 1),
            ("beast_step", 1),
            ("sic", 5),
            ("sic+", 1),
            ("great_sketch", 5),
            ("great_sketch+", 1),
            ("one_true_beast", 3),
            ("sharp_nibs", 3),
            ("redraw", 3),
            ("scamper", 1),
            ("great_beast", 1),
        ],
        bar: [
            "lash",
            "sketch_mastiff",
            "ram",
            "back_to_back",
            "bold_strokes",
            "great_sketch",
        ],
        roster: &["blotmastiff"],
    },
    Build {
        name: "tamer-lash",
        class: "tamer",
        level: 60,
        branches: ["lead_lash", "pack"],
        learn: &[
            ("lash", 5),
            ("lash+", 1),
            ("lash:b", 1),
            ("kennel_lore", 3),
            ("sketch_mastiff", 5),
            ("sketch_mastiff+", 1),
            ("sketch_mastiff:b", 1),
            ("the_lead", 5),
            ("the_lead+", 1),
            ("the_lead:a", 1),
            ("lash_grip", 1),
            ("lash_reach", 1),
            ("whipcrack", 5),
            ("whipcrack+", 1),
            ("whipcrack:a", 1),
            ("set_them_on", 5),
            ("set_them_on+", 1),
            ("reel_in", 5),
            ("reel_in+", 1),
            ("the_string", 5),
            ("the_string+", 1),
            ("sharp_nibs", 3),
            ("sic", 5),
            ("sic+", 1),
            ("sic:a", 1),
            ("bonded_hand", 1),
        ],
        bar: [
            "lash",
            "sketch_mastiff",
            "the_lead",
            "whipcrack",
            "reel_in",
            "the_string",
        ],
        roster: &["blotmastiff"],
    },
];

fn apply_build(w: &mut ZoneWorld, a: usize, name: &str) -> DebugOutcome {
    let Some(b) = BUILDS.iter().find(|b| b.name == name) else {
        return DebugOutcome::Unknown("build");
    };
    let db = w.db;
    let class = w.avatars.sheet[a].class_id;
    if db.classes.find(b.class) != Some(class.index()) {
        return DebugOutcome::Refused("another class's build");
    }
    let [Some(main), Some(second)] = b.branches.map(|k| db.branches.find(k)) else {
        return DebugOutcome::Unknown("branch");
    };
    let tree = build_tree(db, class);
    progression::debug_calm(w, a);
    progression::debug_set_level(w, a, b.level);
    let sheet = &mut w.avatars.sheet[a];
    sheet.branches = Branches::default();
    sheet.bar = [None; BAR_SIZE];
    progression::reset_tree(db, &tree, sheet);
    let choose = ProgressOp::ChooseBranch {
        npc: crate::zone::state::NONE,
        main: BranchId(main as u16),
        second: Some(BranchId(second as u16)),
    };
    if progression::run_op(w, a, choose).0 != OpResult::Ok {
        return DebugOutcome::Refused("branches");
    }
    for &(key, ranks) in b.learn {
        let Some(node) = tree.find(db, key) else {
            return DebugOutcome::Unknown("tree node");
        };
        while w.avatars.sheet[a].tree.rank(node) < ranks {
            if progression::run_op(w, a, ProgressOp::LearnSkill { node }).0 != OpResult::Ok {
                return DebugOutcome::Refused("tree node");
            }
        }
    }
    for (slot, key) in b.bar.iter().enumerate() {
        let op = ProgressOp::SetBar {
            slot: slot as u8,
            skill: db.skills.find(key).map(|s| SkillId(s as u16)),
        };
        if progression::run_op(w, a, op).0 != OpResult::Ok {
            return DebugOutcome::Refused("bar");
        }
    }
    if !b.roster.is_empty() {
        let mut roster = [None; PET_SLOTS];
        for (pick, key) in roster.iter_mut().zip(b.roster) {
            *pick = db.pets.find(key).map(|i| PetId(i as u16));
        }
        if progression::run_op(w, a, ProgressOp::SetRoster { roster }).0 != OpResult::Ok {
            return DebugOutcome::Refused("roster");
        }
    }
    // Two of three stat points on what the class hits with, the rest on life.
    let points = w.avatars.sheet[a].stat_points;
    let primary = db.classes.get(class.index()).map(|c| c.primary);
    if let Some(attr) = primary {
        let op = |attr, points| ProgressOp::SpendStat { attr, points };
        let on_life = points / 3;
        progression::run_op(w, a, op(attr, points - on_life));
        progression::run_op(w, a, op(Attr::Vigor, on_life));
    }
    w.avatars.dirty[a] = true;
    DebugOutcome::Done
}

#[cfg(test)]
mod tests {
    use rb_sim_content::Content;
    use rb_sim_content::ids::ClassId;
    use rb_sim_rng::Pcg32;

    use super::*;
    use crate::rpg::build::CharacterSheet;
    use crate::zone::systems::combat;
    use crate::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
    use crate::zone::world::ZoneConfig;

    fn content() -> &'static Content {
        static CONTENT: std::sync::OnceLock<Content> = std::sync::OnceLock::new();
        CONTENT.get_or_init(|| {
            let path = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../../../content/gen/content.bin"
            );
            let bytes = std::fs::read(path).unwrap_or_default();
            Content::decode(&bytes).unwrap_or_else(|e| panic!("run `pnpm generate` first: {e}"))
        })
    }

    fn one_hero() -> (ZoneWorld, u16) {
        hero_of("warden")
    }

    fn hero_of(class: &str) -> (ZoneWorld, u16) {
        let db = &content().db;
        let Some(class) = db.classes.find(class) else {
            panic!("no class {class}");
        };
        let t = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 1, -1);
        let (x, z) = zones::walkable_near(&t, 0.0, 0.0);
        let config = ZoneConfig {
            spawning: false,
            ..ZoneConfig::overworld(7)
        };
        let Ok(mut w) = ZoneWorld::new(config, db, t) else {
            panic!("a world");
        };
        let mut uid = 1;
        let class = ClassId(class as u16);
        let sheet = CharacterSheet::new_starter(db, class, &mut Pcg32::new(3, 1), &mut uid);
        let Some(a) = w.join_avatar(&sheet, x, z) else {
            panic!("room for one");
        };
        w.tick();
        (w, a)
    }

    /// The smooth-play stall (Kitefield, 2026-12-01): a `zone` op that reached the room in the
    /// seconds a hero lay dead was refused and dropped, and the runner waited 120 s for a
    /// transfer that never came. The op now revives the hero and the transfer goes out.
    #[test]
    fn a_zone_op_on_a_dead_hero_still_transfers() {
        let (mut w, a) = one_hero();
        let i = usize::from(a);
        combat::fall(&mut w, i, NONE_SRC, 0);
        assert!(w.avatars.life[i].dead);
        let op = DebugOp::Zone {
            zx: 0,
            zz: 0,
            x: 0.0,
            z: 0.0,
        };
        assert_eq!(apply(&mut w, i, &op), DebugOutcome::Done);
        assert!(!w.avatars.life[i].dead);
        w.tick();
        assert_eq!(
            w.transfers().len(),
            1,
            "the transfer goes out on the next step"
        );
        // A second op while that one is under way is refused; the first one lands.
        assert_eq!(apply(&mut w, i, &op), DebugOutcome::Refused("leaving"));
    }

    /// Each build is one a player can have: the rules of play take every step of it, no point is
    /// left, and a join (which settles a tree and its bar) changes nothing.
    #[test]
    fn every_build_is_legal_and_spends_all_its_points() {
        for b in BUILDS {
            let (mut w, a) = hero_of(b.class);
            let i = usize::from(a);
            let Some(build) = DebugName::new(b.name) else {
                panic!("{} is too long a name", b.name);
            };
            let op = DebugOp::Build { build };
            assert_eq!(apply(&mut w, i, &op), DebugOutcome::Done, "{}", b.name);
            let sheet = w.avatars.sheet[i];
            assert_eq!(progression::skill_points(&sheet), 0, "{}", b.name);
            let roster = w.pet_squad(a).map(|s| s.roster.iter().flatten().count());
            assert_eq!(roster, Some(b.roster.len()), "{}", b.name);
            assert_eq!(sheet.stat_points, 0, "{}", b.name);
            assert!(sheet.bar.iter().all(Option::is_some), "{}", b.name);
            let mut settled = sheet;
            let tree = build_tree(w.db, sheet.class_id);
            progression::reconcile_branches(w.db, &tree, &mut settled);
            assert_eq!(settled.tree, sheet.tree, "{}", b.name);
            assert_eq!(settled.bar, sheet.bar, "{}", b.name);
            // Again over itself: the preset of a hero that already has one.
            assert_eq!(apply(&mut w, i, &op), DebugOutcome::Done, "{}", b.name);
        }
    }

    const NONE_SRC: u16 = crate::zone::state::NONE;
}
