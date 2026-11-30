//! Zone transfers (`docs/specs/mmo.md` §7.1, §5.1, §13.9): gates, level gates, dungeon and raid
//! doors, dungeon exits and waystone jumps across zones. The sim only decides that an avatar
//! leaves and where to: it raises [`TransferOut`], freezes the avatar (no input, invulnerable)
//! and the room saves it and hands it to the API. Heap-free after [`ZonesState::new`].
//!
//! An avatar that arrives standing in a gate, door or exit must step out of it first
//! ([`Transit::armed`]), so an arrival never bounces straight back.

use rb_sim_math::len2;

use crate::zone::state::NONE;
use crate::zone::systems::movement::{ATTUNE_RANGE, AVATAR_RADIUS};
use crate::zone::systems::{discover, pvp};
use crate::zone::terrain::{
    DungeonRoomKind, GateSide, ZONE_HALF, ZONE_SIZE, ZoneAreaKind, ZoneTerrain,
};
use crate::zone::world::{ZoneEvent, ZoneEventKind, ZoneKind, ZoneWorld};

/// The overworld is `(2 · WORLD_RING + 1)²` zones, `ow:-3:-3` to `ow:3:3` (§5.1).
pub const WORLD_RING: i32 = 3;
/// Zones on a side of the overworld grid.
pub const WORLD_SIDE: i32 = 2 * WORLD_RING + 1;
/// How far inside the next zone a gate puts the avatar: past that zone's own gate area.
pub const GATE_INSET: f32 = 12.0;
/// Distance to the waystone of a dungeon's entrance room that leaves the dungeon.
pub const EXIT_RANGE: f32 = 2.6;
/// Where a dungeon puts an arrival: this far from the entrance waystone.
pub const START_OFFSET: f32 = 5.0;
/// Avatars of one party needed at a door for a raid instance (§5.2).
pub const RAID_MIN: u16 = 6;
/// A walkable point is searched this many units around a wanted one.
const FIND_RADIUS: i32 = 32;

/// Where an avatar goes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ZoneTarget {
    /// The overworld zone `ow:<zx>:<zz>` (a gate or a waystone jump).
    Overworld { zx: i8, zz: i8 },
    /// A dungeon behind the door of site `site` of this zone (`raid`: the raid instance;
    /// `affixes`: the key that opened it, bit = `keys.json` row, 0 without).
    Dungeon {
        site: u16,
        theme: u8,
        raid: bool,
        affixes: u16,
    },
    /// An instanced world event (`ev:<zx>:<zz>:<event>:<bucket>:<theme>:<cap>`, P23).
    Event {
        event: u16,
        bucket: u32,
        theme: u8,
        max_players: u8,
    },
    /// Out of this dungeon, back to its door (out of the jail: Hearthmere's waystone).
    Exit,
    /// The jail (P27): a guard killed a dark red name.
    Jail,
    /// This overworld zone on world tier `tier` (the town statue, §14.1).
    Tier { tier: u8 },
    /// The lair of `bosses.json` row `boss` (§5.2); `nonce` names this summon's instance.
    Lair { boss: u16, nonce: u32 },
    /// A rift (§14.3): `level` is the keystone level, 0 for a normal rift; `nonce` names
    /// this opening's instance; `week` is the week of a weekly rift (#198), 0 for any other.
    Rift { level: u8, nonce: u32, week: u16 },
}

impl ZoneTarget {
    /// The instance kind of the target (§5.2): 0 overworld, 1 dungeon, 2 raid, 4 jail, 5 rift,
    /// 6 boss lair, 7 event (`zone_instances.kind`).
    pub const fn kind(self) -> u8 {
        match self {
            Self::Overworld { .. } | Self::Exit | Self::Tier { .. } => 0,
            Self::Dungeon { raid: false, .. } => 1,
            Self::Dungeon { raid: true, .. } => 2,
            Self::Jail => 4,
            Self::Rift { .. } => 5,
            Self::Lair { .. } => 6,
            Self::Event { .. } => 7,
        }
    }
}

/// Where in the target the avatar appears. The target room resolves it on its own terrain
/// ([`entry_point`]).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ZoneEntry {
    /// A world point (the mirrored gate point).
    At { x: f32, z: f32 },
    /// The waystone the avatar attuned in the target zone.
    Waystone,
    /// The dungeon door of site `site`.
    Door { site: u16 },
    /// A dungeon's entrance room.
    Start,
}

/// One avatar leaving (§7.1).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct TransferOut {
    pub avatar: u16,
    pub target: ZoneTarget,
    pub entry: ZoneEntry,
}

/// Why a transfer was refused (`ZoneEvent::flags` of [`ZoneEventKind::TransferRefused`]).
pub mod refused {
    /// Below the target's minimum level (`value`); the gate warden turns the avatar back.
    pub const LEVEL: u8 = 0;
    /// The story chapter that opens the dungeon (`value` its chapter number) is not done.
    pub const CHAPTER: u8 = 1;
    /// The target zone has no waystone the avatar attuned.
    pub const NOT_ATTUNED: u8 = 2;
    /// A waystone jump needs a waystone in reach.
    pub const NO_WAYSTONE: u8 = 3;
    /// The edge of the world.
    pub const EDGE: u8 = 4;
    /// The jail's door stays shut while PK points are left (`value` the points).
    pub const SENTENCE: u8 = 5;
    /// Waystones turn red names of 3 points or more away (`value` the points, §15.3).
    pub const OUTLAW: u8 = 6;
    /// The world tier is not open here: the statue's pick is locked, or a lair asks for a
    /// higher one (`value` that tier).
    pub const TIER_LOCKED: u8 = 7;
    /// The tier statue and the lair summons are in a town.
    pub const NO_STATUE: u8 = 8;
    /// No key in that slot, or the zone's world tier is below III.
    pub const BAD_KEY: u8 = 9;
    /// Not enough of the summoning material or rift keys (`value` its id).
    pub const NO_MATERIAL: u8 = 10;
    /// A keystone rift needs a keystone: clear a normal rift first.
    pub const NO_KEYSTONE: u8 = 11;
}

/// Transfer state of one avatar.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Transit {
    /// Bit [`zone_bit`] for every overworld zone with an attuned waystone.
    pub ways: u64,
    /// Left every gate, door and exit since it joined or was turned back.
    pub armed: bool,
    /// A latched waystone jump.
    pub travel: Option<(i8, i8)>,
    /// A transfer was raised: the avatar is frozen until the room takes it out.
    pub leaving: bool,
}

#[derive(Clone, Debug)]
pub struct ZonesState {
    per: Vec<Transit>,
    outs: Vec<TransferOut>,
    /// Debug-kit transfers raised between two steps: `run` clears `outs` first, so they wait here for it.
    #[cfg(feature = "debug-tools")]
    pending: Vec<TransferOut>,
}

impl ZonesState {
    pub(crate) fn new(avatars: usize) -> Self {
        Self {
            per: vec![Transit::default(); avatars],
            outs: Vec::with_capacity(avatars),
            #[cfg(feature = "debug-tools")]
            pending: Vec::with_capacity(avatars),
        }
    }
}

/// The bit of overworld zone `(zx, zz)` in [`Transit::ways`], `None` off the grid.
pub const fn zone_bit(zx: i32, zz: i32) -> Option<u32> {
    if zx < -WORLD_RING || zx > WORLD_RING || zz < -WORLD_RING || zz > WORLD_RING {
        return None;
    }
    Some(((zx + WORLD_RING) * WORLD_SIDE + (zz + WORLD_RING)) as u32)
}

/// The zone ring of `(zx, zz)`: its distance from Hearthmere's zone (`zones.json` `ring`).
pub const fn ring_of(zx: i32, zz: i32) -> u8 {
    let r = if zx.abs() > zz.abs() {
        zx.abs()
    } else {
        zz.abs()
    };
    if r > 255 { 255 } else { r as u8 }
}

/// The `zones.json` row placed at overworld zone `(zx, zz)` (its `at`).
pub fn zone_def(
    db: &rb_sim_content::ContentDb,
    zx: i32,
    zz: i32,
) -> Option<&rb_sim_content::world::ZoneDef> {
    db.zones.rows().iter().find(|z| {
        z.at.is_some_and(|[x, z]| i32::from(x) == zx && i32::from(z) == zz)
    })
}

/// The chapter whose end opens the dungeons of a zone of `chapter`: the one before it, and the
/// first chapter itself for its own zones (§13.9: its end unlocks the first dungeon).
fn dungeon_chapter(
    db: &rb_sim_content::ContentDb,
    chapter: rb_sim_content::ids::ChapterId,
) -> Option<&rb_sim_content::world::ChapterDef> {
    let own = db.chapters.get(chapter.index())?;
    let before = own.number.saturating_sub(1).max(1);
    db.chapters.rows().iter().find(|c| c.number == before)
}

/// The minimum level of overworld zone `(zx, zz)` (1 without a row).
pub fn min_level(db: &rb_sim_content::ContentDb, zx: i32, zz: i32) -> u8 {
    zone_def(db, zx, zz).map_or(1, |z| z.min_level.max(1))
}

pub(crate) fn reset(w: &mut ZoneWorld, a: usize) {
    if let Some(t) = w.zones.per.get_mut(a) {
        *t = Transit::default();
    }
}

/// The room sets what the save knows: the attuned zones.
pub(crate) fn set_transit(w: &mut ZoneWorld, a: usize, ways: u64) {
    if let Some(t) = w.zones.per.get_mut(a) {
        t.ways = ways;
    }
}

pub(crate) fn transit(w: &ZoneWorld, slot: u16) -> Option<&Transit> {
    let i = slot as usize;
    if !w.avatars.used.get(i).copied().unwrap_or(false) {
        return None;
    }
    w.zones.per.get(i)
}

/// A transfer was raised for avatar `a`: its commands are ignored until the room takes it out.
pub(crate) fn leaving(w: &ZoneWorld, a: usize) -> bool {
    w.zones.per.get(a).is_some_and(|t| t.leaving)
}

pub(crate) fn want_travel(w: &mut ZoneWorld, a: usize, zx: i8, zz: i8) {
    if let Some(t) = w.zones.per.get_mut(a) {
        t.travel = Some((zx, zz));
    }
}

pub(crate) fn transfers(w: &ZoneWorld) -> &[TransferOut] {
    &w.zones.outs
}

/// Transfers avatar `a` into an event instance when an event gate admits it (P23).
pub(crate) fn request_event(
    w: &mut ZoneWorld,
    a: usize,
    event: u16,
    bucket: u32,
    theme: u8,
    max_players: u8,
) {
    if a >= w.avatars.used.len() || !w.avatars.used[a] || w.avatars.life[a].dead || leaving(w, a) {
        return;
    }
    leave(
        w,
        a,
        ZoneTarget::Event {
            event,
            bucket,
            theme,
            max_players,
        },
        ZoneEntry::Start,
    );
}

/// Gates, doors, exits and jumps, after movement.
pub fn run(w: &mut ZoneWorld) {
    w.zones.outs.clear();
    #[cfg(feature = "debug-tools")]
    {
        let waiting = &mut w.zones.pending;
        w.zones.outs.append(waiting);
    }
    // No door, gate or waystone leaves an arena match (§15.8): it ends first.
    if w.cfg.arena {
        return;
    }
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] {
            continue;
        }
        if w.zones.per[a].leaving {
            freeze(w, a);
            continue;
        }
        let travel = w.zones.per[a].travel.take();
        if w.avatars.life[a].dead {
            super::endgame::drop_op(w, a);
            continue;
        }
        note_attuned(w, a);
        if let Some((zx, zz)) = travel {
            jump(w, a, i32::from(zx), i32::from(zz));
            if w.zones.per[a].leaving {
                continue;
            }
        }
        super::endgame::run_op(w, a);
        if w.zones.per[a].leaving {
            continue;
        }
        let (x, z) = (w.avatars.mv[a].x, w.avatars.mv[a].z);
        let at = trigger_at(w, x, z);
        let t = &mut w.zones.per[a];
        if !t.armed {
            t.armed = at.is_none();
            continue;
        }
        match at {
            None => {}
            Some(Trigger::Gate(g)) => gate(w, a, g),
            Some(Trigger::Door(site)) => door(w, a, site),
            Some(Trigger::Exit) => exit(w, a),
        }
    }
}

#[derive(Clone, Copy)]
enum Trigger {
    Gate(usize),
    Door(u16),
    Exit,
}

fn trigger_at(w: &ZoneWorld, x: f32, z: f32) -> Option<Trigger> {
    let t = &w.terrain;
    if w.cfg.kind == ZoneKind::Dungeon {
        let r = t
            .dungeon_rooms()
            .iter()
            .find(|r| r.kind == DungeonRoomKind::Entrance)?;
        return (len2(r.x - x, r.z - z) < EXIT_RANGE * EXIT_RANGE).then_some(Trigger::Exit);
    }
    for (i, g) in t.gates().iter().enumerate() {
        if len2(g.x - x, g.z - z) < g.radius * g.radius {
            return Some(Trigger::Gate(i));
        }
    }
    let door = t.areas().iter().find(|ar| {
        ar.kind == ZoneAreaKind::DungeonDoor && len2(ar.x - x, ar.z - z) < ar.radius * ar.radius
    })?;
    // The door's site: the delve whose door is nearest.
    let mut best = NONE;
    let mut best_d2 = f32::MAX;
    for (i, s) in t.sites().iter().enumerate() {
        if s.delve.is_none() {
            continue;
        }
        let d2 = len2(s.door[0] - door.x, s.door[1] - door.z);
        if d2 < best_d2 {
            best_d2 = d2;
            best = i as u16;
        }
    }
    (best != NONE).then_some(Trigger::Door(best))
}

fn gate(w: &mut ZoneWorld, a: usize, g: usize) {
    let Some(&gate) = w.terrain.gates().get(g) else {
        return;
    };
    let (tx, tz) = (gate.target_zx, gate.target_zz);
    if zone_bit(tx, tz).is_none() {
        refuse(w, a, refused::EDGE, 0);
        return;
    }
    let need = min_level(w.db, tx, tz);
    if w.avatars.sheet[a].level < need {
        refuse(w, a, refused::LEVEL, u32::from(need));
        return;
    }
    let (x, z) = mirrored(&w.terrain, gate.side, gate.x, gate.z);
    leave(
        w,
        a,
        ZoneTarget::Overworld {
            zx: tx as i8,
            zz: tz as i8,
        },
        ZoneEntry::At { x, z },
    );
}

/// The point on the other side of a gate, [`GATE_INSET`] into the next zone.
fn mirrored(t: &ZoneTerrain, side: GateSide, gx: f32, gz: f32) -> (f32, f32) {
    let (zx, zz) = t.zone_coords();
    let x0 = (zx * ZONE_SIZE as i32 - ZONE_HALF) as f32;
    let z0 = (zz * ZONE_SIZE as i32 - ZONE_HALF) as f32;
    let size = ZONE_SIZE as f32;
    match side {
        GateSide::North => (gx, z0 - GATE_INSET),
        GateSide::South => (gx, z0 + size + GATE_INSET),
        GateSide::West => (x0 - GATE_INSET, gz),
        GateSide::East => (x0 + size + GATE_INSET, gz),
    }
}

fn door(w: &mut ZoneWorld, a: usize, site: u16) {
    let Some(s) = w.terrain.sites().get(site as usize) else {
        return;
    };
    let theme = match s.delve {
        Some(d) => d as u8,
        None => return,
    };
    let (zx, zz) = w.terrain.zone_coords();
    let def = zone_def(w.db, zx, zz);
    let need = def.map_or(1, |d| d.min_level.max(1));
    if w.avatars.sheet[a].level < need {
        refuse(w, a, refused::LEVEL, u32::from(need));
        return;
    }
    if let Some(ch) = def
        .and_then(|d| d.chapter)
        .and_then(|c| dungeon_chapter(w.db, c))
    {
        // The quest log's flag (P15): a chapter done this session opens the door at once.
        if !super::quests::story_flag(w, a, ch.done_flag.index()) {
            refuse(w, a, refused::CHAPTER, u32::from(ch.number));
            return;
        }
    }
    let party = w.avatars.party[a];
    let members = if party == 0 {
        1
    } else {
        (0..w.avatars.used.len())
            .filter(|&b| w.avatars.used[b] && w.avatars.party[b] == party)
            .count() as u16
    };
    let affixes = super::endgame::keys::take_for_door(w, a, theme);
    leave(
        w,
        a,
        ZoneTarget::Dungeon {
            site,
            theme,
            raid: members >= RAID_MIN,
            affixes,
        },
        ZoneEntry::Start,
    );
}

/// Debug kit: avatar `a` into the dungeon behind the nearest door of this zone, past the level
/// and chapter checks. False when the zone has no door.
#[cfg(feature = "debug-tools")]
pub(crate) fn debug_enter_dungeon(w: &mut ZoneWorld, a: usize) -> bool {
    let mv = w.avatars.mv[a];
    let best = w
        .terrain
        .sites()
        .iter()
        .enumerate()
        .filter(|(_, s)| s.delve.is_some())
        .min_by(|(_, p), (_, q)| {
            len2(p.x - mv.x, p.z - mv.z).total_cmp(&len2(q.x - mv.x, q.z - mv.z))
        })
        .map(|(i, s)| (i as u16, s.delve.map_or(0, |d| d as u8)));
    let Some((site, theme)) = best else {
        return false;
    };
    debug_leave(
        w,
        a,
        ZoneTarget::Dungeon {
            site,
            theme,
            raid: false,
            affixes: 0,
        },
        ZoneEntry::Start,
    );
    true
}

fn exit(w: &mut ZoneWorld, a: usize) {
    let points = pvp::points(w, a);
    if w.cfg.jail && points > 0 {
        refuse(w, a, refused::SENTENCE, points as u32);
        return;
    }
    leave(w, a, ZoneTarget::Exit, ZoneEntry::Door { site: 0 });
}

/// Sends avatar `a` to the jail (a guard killed it at dark red, §15.5).
pub(crate) fn send_to_jail(w: &mut ZoneWorld, a: usize) {
    if !w.zones.per[a].leaving {
        leave(w, a, ZoneTarget::Jail, ZoneEntry::Start);
    }
}

fn jump(w: &mut ZoneWorld, a: usize, zx: i32, zz: i32) {
    if w.cfg.kind != ZoneKind::Overworld {
        refuse(w, a, refused::NO_WAYSTONE, 0);
        return;
    }
    if pvp::outlaw(w, a) {
        refuse(w, a, refused::OUTLAW, pvp::points(w, a) as u32);
        return;
    }
    let (x, z) = (w.avatars.mv[a].x, w.avatars.mv[a].z);
    let near = w
        .terrain
        .sites()
        .iter()
        .any(|s| s.waystone && len2(s.x - x, s.z - z) < ATTUNE_RANGE * ATTUNE_RANGE);
    if !near {
        refuse(w, a, refused::NO_WAYSTONE, 0);
        return;
    }
    let Some(bit) = zone_bit(zx, zz) else {
        refuse(w, a, refused::EDGE, 0);
        return;
    };
    if (zx, zz) == w.terrain.zone_coords() {
        return;
    }
    if w.zones.per[a].ways & (1 << bit) == 0 {
        refuse(w, a, refused::NOT_ATTUNED, 0);
        return;
    }
    let need = min_level(w.db, zx, zz);
    if w.avatars.sheet[a].level < need {
        refuse(w, a, refused::LEVEL, u32::from(need));
        return;
    }
    leave(
        w,
        a,
        ZoneTarget::Overworld {
            zx: zx as i8,
            zz: zz as i8,
        },
        ZoneEntry::Waystone,
    );
}

/// The zone's own bit once the avatar attuned a waystone here.
fn note_attuned(w: &mut ZoneWorld, a: usize) {
    if w.cfg.kind != ZoneKind::Overworld {
        return;
    }
    let attuned = discover::journey(w, a as u16).is_some_and(|j| j.attuned != NONE);
    if attuned {
        let (zx, zz) = w.terrain.zone_coords();
        if let Some(bit) = zone_bit(zx, zz) {
            w.zones.per[a].ways |= 1 << bit;
        }
    }
}

pub(crate) fn refuse(w: &mut ZoneWorld, a: usize, why: u8, value: u32) {
    w.zones.per[a].armed = false;
    let mv = w.avatars.mv[a];
    w.events.push(
        ZoneEvent::new(ZoneEventKind::TransferRefused, a as u16, NONE)
            .at(mv.x, mv.z)
            .value(value)
            .flags(why),
    );
}

pub(crate) fn leave(w: &mut ZoneWorld, a: usize, target: ZoneTarget, entry: ZoneEntry) {
    let t = &mut w.zones.per[a];
    t.leaving = true;
    t.travel = None;
    w.zones.outs.push(TransferOut {
        avatar: a as u16,
        target,
        entry,
    });
    freeze(w, a);
    let mv = w.avatars.mv[a];
    w.events.push(
        ZoneEvent::new(ZoneEventKind::TransferOut, a as u16, NONE)
            .at(mv.x, mv.z)
            .value(u32::from(target.kind())),
    );
}

/// [`leave`] for a debug op, which runs between two steps: the transfer is held for the next `run`.
#[cfg(feature = "debug-tools")]
pub(crate) fn debug_leave(w: &mut ZoneWorld, a: usize, target: ZoneTarget, entry: ZoneEntry) {
    leave(w, a, target, entry);
    if let Some(out) = w.zones.outs.pop() {
        w.zones.pending.push(out);
    }
}

/// No walking, no target, no casts; monsters cannot hurt it (§7.2).
fn freeze(w: &mut ZoneWorld, a: usize) {
    let act = &mut w.avatars.act[a];
    act.input = Default::default();
    act.target = None;
    act.pursue = false;
    let life = &mut w.avatars.life[a];
    life.invuln = life.invuln.max(1.0);
}

pub(crate) fn hash_state(h: &mut crate::StateHasher, w: &ZoneWorld) {
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] {
            continue;
        }
        let t = &w.zones.per[a];
        h.u64(t.ways);
        h.u32(u32::from(t.armed) | u32::from(t.leaving) << 1);
    }
}

/// A GM move (§16.4, P31): avatar `a` to the walkable point nearest `(x, z)`. A gate it lands
/// in stays shut until it steps out. False for a point with no walkable ground near it, or an
/// avatar that is not in the world, is dead or is leaving the zone.
pub(crate) fn relocate(w: &mut ZoneWorld, a: usize, x: f32, z: f32) -> bool {
    let here = w.avatars.used.get(a).copied().unwrap_or(false)
        && !w.avatars.life[a].dead
        && !w.zones.per[a].leaving;
    if !here || !x.is_finite() || !z.is_finite() {
        return false;
    }
    let (x, z) = walkable_near(&w.terrain, x, z);
    if !w.terrain.is_circle_walkable(x, z, AVATAR_RADIUS) {
        return false;
    }
    let mv = &mut w.avatars.mv[a];
    mv.x = x;
    mv.z = z;
    let transit = &mut w.zones.per[a];
    transit.armed = false;
    transit.travel = None;
    true
}

/// The point an arrival appears at in `t` (§7.2), on walkable ground. `attuned` is the site
/// whose waystone the avatar attuned in this zone, or [`NONE`].
pub fn entry_point(t: &ZoneTerrain, entry: ZoneEntry, attuned: u16) -> (f32, f32) {
    let (x, z) = match entry {
        ZoneEntry::At { x, z } => (x, z),
        ZoneEntry::Waystone => t
            .sites()
            .get(attuned as usize)
            .filter(|s| s.waystone)
            .or_else(|| t.sites().iter().find(|s| s.town && s.waystone))
            .map_or_else(|| centre(t), |s| (s.x + ATTUNE_RANGE + 1.0, s.z)),
        ZoneEntry::Door { site } => t
            .sites()
            .get(site as usize)
            .filter(|s| s.delve.is_some())
            .map_or_else(|| centre(t), |s| (s.door[0], s.door[1])),
        ZoneEntry::Start => t
            .dungeon_rooms()
            .iter()
            .find(|r| r.kind == DungeonRoomKind::Entrance)
            .map_or_else(|| centre(t), |r| (r.x, r.z + START_OFFSET)),
    };
    walkable_near(t, x, z)
}

fn centre(t: &ZoneTerrain) -> (f32, f32) {
    let (ox, oz) = t.origin();
    let (w, d) = t.collision().dimensions();
    (ox as f32 + w as f32 * 0.5, oz as f32 + d as f32 * 0.5)
}

/// The nearest walkable point to `(x, z)` inside `t` (rings of 1 unit), else the clamped point.
pub fn walkable_near(t: &ZoneTerrain, x: f32, z: f32) -> (f32, f32) {
    let (ox, oz) = t.origin();
    let (w, d) = t.collision().dimensions();
    let pad = 2.0;
    let cx = x.clamp(ox as f32 + pad, (ox + w as i32) as f32 - pad);
    let cz = z.clamp(oz as f32 + pad, (oz + d as i32) as f32 - pad);
    if t.is_circle_walkable(cx, cz, AVATAR_RADIUS) {
        return (cx, cz);
    }
    for r in 1..=FIND_RADIUS {
        for i in -r..=r {
            for (dx, dz) in [(i, -r), (i, r), (-r, i), (r, i)] {
                let (px, pz) = (cx + dx as f32, cz + dz as f32);
                if t.is_circle_walkable(px, pz, AVATAR_RADIUS) {
                    return (px, pz);
                }
            }
        }
    }
    (cx, cz)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zone_bits_cover_the_grid_once() {
        let mut seen = 0_u64;
        for zx in -WORLD_RING..=WORLD_RING {
            for zz in -WORLD_RING..=WORLD_RING {
                let b = zone_bit(zx, zz).unwrap_or(64);
                assert!(b < 49);
                assert_eq!(seen & (1 << b), 0);
                seen |= 1 << b;
            }
        }
        assert_eq!(zone_bit(4, 0), None);
        assert_eq!(zone_bit(0, -4), None);
    }

    #[test]
    fn rings() {
        assert_eq!(ring_of(0, 0), 0);
        assert_eq!(ring_of(-1, 1), 1);
        assert_eq!(ring_of(2, -1), 2);
        assert_eq!(ring_of(-3, 3), 3);
    }
}
