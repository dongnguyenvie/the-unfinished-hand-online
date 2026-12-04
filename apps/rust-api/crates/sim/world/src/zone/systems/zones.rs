//! Zone transfers (`docs/specs/mmo.md` §7.1, §5.1, §13.9): gates, level gates, dungeon and raid
//! doors, dungeon exits and waystone jumps. A jump from a waystone is free and instant; one from
//! anywhere else in an overworld zone is paid for in gold after a short channel ([`Recall`]) and
//! may stay in the zone. For a transfer the sim only decides that an avatar leaves and where to: it raises [`TransferOut`], freezes the avatar (no input, invulnerable)
//! and the room saves it and hands it to the API. Heap-free after [`ZonesState::new`].
//!
//! An avatar that arrives standing in a gate, door or exit must step out of it first
//! ([`Transit::armed`]), so an arrival never bounces straight back. A dungeon door asks the avatar
//! to stand still in it for [`DOOR_STILL_S`] ([`DoorWait`]): one walked through on the road (doors
//! stand on road crossings) leaves nobody in a dungeon. The gate of an instanced world event does
//! the same for [`GATE_STILL_S`] ([`GateWait`]): one walked through, or stood in to talk to an
//! NPC nearby, leaves nobody in the event.

use rb_sim_math::len2;

use crate::zone::state::NONE;
use crate::zone::systems::economy::{self, GoldReason};
use crate::zone::systems::movement::{ATTUNE_RANGE, AVATAR_RADIUS};
use crate::zone::systems::{discover, progression, pvp, skills, vendors};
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
/// An avatar this far from where its channel started has moved.
const RECALL_SLACK: f32 = 0.25;
/// Seconds an avatar stands still in a dungeon door before it goes in.
pub const DOOR_STILL_S: f32 = 2.0;
/// Seconds of standing still in a door before the checks run and the client is told
/// ([`door_wait::STARTED`]): a stop on the way through says nothing.
pub const DOOR_NOTICE_S: f32 = 0.4;
/// Seconds an avatar stands still in the gate of an instanced world event before it goes in. The
/// gate is judged once a second: the client hears of the wait after the first still second.
pub const GATE_STILL_S: u64 = 3;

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
    /// No waystone jump out of a dungeon, rift or any other instance.
    pub const INSTANCE: u8 = 3;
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
    /// A jump from away from a waystone during or just after a fight.
    pub const IN_COMBAT: u8 = 12;
    /// Not enough gold for the fare (`value` the fare).
    pub const NO_GOLD: u8 = 13;
}

/// The steps of a wait in a dungeon door (`ZoneEvent::flags` of [`ZoneEventKind::DoorWait`]).
pub mod door_wait {
    /// The avatar moved, stepped out or got into a fight before it went in.
    pub const CANCELLED: u8 = 0;
    /// The avatar stood still in a door it may use: it goes in after `value` milliseconds.
    pub const STARTED: u8 = 1;
    /// The avatar stood still in the gate of an instanced world event it may join: it goes in
    /// after `value` milliseconds.
    pub const EVENT_STARTED: u8 = 2;
    /// The avatar moved, stepped out or got into a fight before it went into the event.
    pub const EVENT_CANCELLED: u8 = 3;
}

/// The steps of a paid jump (`ZoneEvent::flags` of [`ZoneEventKind::Recall`]).
pub mod recall {
    /// Moving, a fight or death broke the channel. Nothing was paid.
    pub const CANCELLED: u8 = 0;
    /// The channel began.
    pub const STARTED: u8 = 1;
    /// The fare was paid and the jump made.
    pub const DONE: u8 = 2;
}

/// The channel of a jump from away from a waystone. The fare is taken when it ends.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Recall {
    pub zx: i8,
    pub zz: i8,
    /// The tick the jump happens on.
    pub until: u64,
    /// The bits of the `x` and `z` the channel started at.
    at: (u32, u32),
}

/// An avatar standing in the door of site `site`, still since tick `since` at the point whose
/// bits are `at`; `told` once [`door_wait::STARTED`] went out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DoorWait {
    pub site: u16,
    pub since: u64,
    at: (u32, u32),
    pub told: bool,
}

/// An avatar standing in the gate of event run `run`, still since tick `since` at the point whose
/// bits are `at`; `told` once [`door_wait::EVENT_STARTED`] went out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct GateWait {
    pub run: u16,
    pub since: u64,
    at: (u32, u32),
    pub told: bool,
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
    /// A paid jump being channelled.
    pub recall: Option<Recall>,
    /// Standing in a dungeon door.
    pub door: Option<DoorWait>,
    /// Standing in the gate of an instanced world event.
    pub gate: Option<GateWait>,
    /// The bits of where the avatar stood when its link was lost: an event's gate waits for it to
    /// move from there.
    pub held_at: Option<(u32, u32)>,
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

/// The gold a jump from away from a waystone costs a character of `level` in zone `from` (§13.8):
/// `fare_per_zone × zone distance × level`. The distance is in zones, along the longer axis as
/// [`ring_of`] counts it; a jump inside the zone counts as one.
pub fn waystone_fare(
    db: &rb_sim_content::ContentDb,
    from: (i32, i32),
    to: (i32, i32),
    level: u8,
) -> u32 {
    let far = from.0.abs_diff(to.0).max(from.1.abs_diff(to.1)).max(1);
    db.progression
        .waystone
        .fare_per_zone
        .saturating_mul(far)
        .saturating_mul(u32::from(level))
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
            cancel_recall(w, a);
            cancel_door(w, a);
            super::endgame::drop_op(w, a);
            continue;
        }
        note_attuned(w, a);
        if let Some((zx, zz)) = travel {
            jump(w, a, i32::from(zx), i32::from(zz));
        } else {
            channel(w, a);
        }
        if w.zones.per[a].leaving {
            continue;
        }
        super::endgame::run_op(w, a);
        if w.zones.per[a].leaving {
            continue;
        }
        let (x, z) = (w.avatars.mv[a].x, w.avatars.mv[a].z);
        let at = trigger_at(w, x, z);
        if !w.zones.per[a].armed {
            // Turned back while it waited in a door (a refused jump): the door lets go of it too.
            cancel_door(w, a);
            w.zones.per[a].armed = at.is_none();
            continue;
        }
        if !matches!(at, Some(Trigger::Door(_))) {
            cancel_door(w, a);
        }
        match at {
            None => {}
            Some(Trigger::Gate(g)) => gate(w, a, g),
            Some(Trigger::Door(site)) => wait_in_door(w, a, site),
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

/// Avatar `a` stands in the door of site `site`: it goes in once it has stood still there for
/// [`DOOR_STILL_S`]. Moving starts the count again; the checks run, and the client hears of it,
/// after [`DOOR_NOTICE_S`] of standing still. A fight in the door and the channel of a paid jump
/// are no wait to go in: the count starts after them.
fn wait_in_door(w: &mut ZoneWorld, a: usize, site: u16) {
    if w.zones.per[a].recall.is_some() || progression::in_combat(w, a) {
        cancel_door(w, a);
        return;
    }
    let mv = w.avatars.mv[a];
    let input = w.avatars.act[a].input;
    let here = (mv.x.to_bits(), mv.z.to_bits());
    let fresh = DoorWait {
        site,
        since: w.tick,
        at: here,
        told: false,
    };
    let Some(wait) = w.zones.per[a].door.filter(|d| d.site == site) else {
        cancel_door(w, a);
        w.zones.per[a].door = Some(fresh);
        return;
    };
    let moved = len2(
        mv.x - f32::from_bits(wait.at.0),
        mv.z - f32::from_bits(wait.at.1),
    ) > RECALL_SLACK * RECALL_SLACK;
    if moved || input.move_x != 0.0 || input.move_z != 0.0 {
        cancel_door(w, a);
        w.zones.per[a].door = Some(fresh);
        return;
    }
    let hz = f32::from(w.cfg.tick_hz);
    let still = w.tick.saturating_sub(wait.since);
    let enter = (DOOR_STILL_S * hz).ceil() as u64;
    if still >= enter {
        w.zones.per[a].door = None;
        if door_open(w, a, site).is_some() {
            door(w, a, site);
        }
        return;
    }
    if !wait.told && still >= (DOOR_NOTICE_S * hz).ceil() as u64 {
        if door_open(w, a, site).is_none() {
            // Turned back (the toast says why); `armed` waits for a step out of the door.
            w.zones.per[a].door = None;
            return;
        }
        let left_ms = ((enter - still) as f32 * 1000.0 / hz) as u32;
        door_event(w, a, door_wait::STARTED, left_ms);
        if let Some(d) = w.zones.per[a].door.as_mut() {
            d.told = true;
        }
    }
}

/// The player of avatar `a` is gone (a lost link): a door or an event's gate does not take in an
/// avatar that only stands there because nobody moves it. Back in play, it steps out of the door
/// and in again; an event's gate waits for it to move.
pub(crate) fn unattended(w: &mut ZoneWorld, a: usize) {
    let at = w
        .avatars
        .mv
        .get(a)
        .map(|mv| (mv.x.to_bits(), mv.z.to_bits()));
    if let Some(t) = w.zones.per.get_mut(a) {
        t.door = None;
        t.armed = false;
        t.gate = None;
        t.held_at = at;
    }
}

/// Avatar `a` stands in the open gate of event run `run` and may join it: true once it has stood
/// still there for [`GATE_STILL_S`] (the caller sends it in). Called once a second. Moving, a
/// fight or a paid jump starts the count again; a lost link holds it until the avatar moves.
pub(crate) fn wait_in_gate(w: &mut ZoneWorld, a: usize, run: u16) -> bool {
    let mv = w.avatars.mv[a];
    if let Some(at) = w.zones.per[a].held_at {
        if len2(mv.x - f32::from_bits(at.0), mv.z - f32::from_bits(at.1))
            <= RECALL_SLACK * RECALL_SLACK
        {
            return false;
        }
        w.zones.per[a].held_at = None;
    }
    if leaving(w, a) {
        return false;
    }
    let input = w.avatars.act[a].input;
    let here = (mv.x.to_bits(), mv.z.to_bits());
    let fresh = GateWait {
        run,
        since: w.tick,
        at: here,
        told: false,
    };
    let busy = w.zones.per[a].recall.is_some() || progression::in_combat(w, a) || input.moving();
    let wait = w.zones.per[a].gate.filter(|g| g.run == run);
    let Some(wait) = wait.filter(|g| {
        !busy
            && len2(mv.x - f32::from_bits(g.at.0), mv.z - f32::from_bits(g.at.1))
                <= RECALL_SLACK * RECALL_SLACK
    }) else {
        cancel_gate(w, a);
        w.zones.per[a].gate = Some(fresh);
        return false;
    };
    let hz = u64::from(w.cfg.tick_hz);
    let still = w.tick.saturating_sub(wait.since);
    let enter = GATE_STILL_S * hz;
    if still + hz / 2 >= enter {
        w.zones.per[a].gate = None;
        return true;
    }
    if !wait.told {
        let left_ms = ((enter - still) * 1000 / hz.max(1)) as u32;
        door_event(w, a, door_wait::EVENT_STARTED, left_ms);
        if let Some(g) = w.zones.per[a].gate.as_mut() {
            g.told = true;
        }
    }
    false
}

/// Avatar `a` is not (or no longer) in the gate of run `run`, or may not use it: drops its wait
/// there, telling the client when it had been told it began.
pub(crate) fn leave_gate(w: &mut ZoneWorld, a: usize, run: u16) {
    if w.zones.per[a].gate.is_some_and(|g| g.run == run) {
        cancel_gate(w, a);
    }
}

fn cancel_gate(w: &mut ZoneWorld, a: usize) {
    if w.zones.per[a].gate.take().is_some_and(|g| g.told) {
        door_event(w, a, door_wait::EVENT_CANCELLED, 0);
    }
}

/// Drops avatar `a`'s wait in a door, telling the client when it had been told it began.
fn cancel_door(w: &mut ZoneWorld, a: usize) {
    if w.zones.per[a].door.take().is_some_and(|d| d.told) {
        door_event(w, a, door_wait::CANCELLED, 0);
    }
}

fn door_event(w: &mut ZoneWorld, a: usize, step: u8, value: u32) {
    let mv = w.avatars.mv[a];
    w.events.push(
        ZoneEvent::new(ZoneEventKind::DoorWait, a as u16, NONE)
            .at(mv.x, mv.z)
            .value(value)
            .flags(step),
    );
}

/// The theme of the dungeon behind site `site` when avatar `a` may go in; else `None`, after the
/// refusal (level or chapter) went out.
fn door_open(w: &mut ZoneWorld, a: usize, site: u16) -> Option<u8> {
    let theme = w.terrain.sites().get(site as usize)?.delve? as u8;
    let (zx, zz) = w.terrain.zone_coords();
    let def = zone_def(w.db, zx, zz);
    let need = def.map_or(1, |d| d.min_level.max(1));
    if w.avatars.sheet[a].level < need {
        refuse(w, a, refused::LEVEL, u32::from(need));
        return None;
    }
    if let Some(ch) = def
        .and_then(|d| d.chapter)
        .and_then(|c| dungeon_chapter(w.db, c))
    {
        // The quest log's flag (P15): a chapter done this session opens the door at once.
        if !super::quests::story_flag(w, a, ch.done_flag.index()) {
            refuse(w, a, refused::CHAPTER, u32::from(ch.number));
            return None;
        }
    }
    Some(theme)
}

/// Avatar `a` goes into the dungeon behind site `site` (its party's, or the raid's).
fn door(w: &mut ZoneWorld, a: usize, site: u16) {
    let Some(theme) = w
        .terrain
        .sites()
        .get(site as usize)
        .and_then(|s| s.delve)
        .map(|d| d as u8)
    else {
        return;
    };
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

/// How a jump that nothing refuses goes.
#[derive(Clone, Copy)]
enum Jump {
    /// From a waystone in reach: free and at once.
    Free,
    /// From anywhere else: this much gold, after a channel.
    Paid(u32),
}

/// Whether avatar `a` may jump to `(zx, zz)` as it stands now, and how: `Ok(None)` when there is
/// nowhere to go (its own zone, from a waystone), else the [`refused`] reason and its value.
fn may_jump(w: &ZoneWorld, a: usize, zx: i32, zz: i32) -> Result<Option<Jump>, (u8, u32)> {
    if w.cfg.kind != ZoneKind::Overworld {
        return Err((refused::INSTANCE, 0));
    }
    if pvp::outlaw(w, a) {
        return Err((refused::OUTLAW, pvp::points(w, a) as u32));
    }
    let Some(bit) = zone_bit(zx, zz) else {
        return Err((refused::EDGE, 0));
    };
    let (x, z) = (w.avatars.mv[a].x, w.avatars.mv[a].z);
    let at_stone = w
        .terrain
        .sites()
        .iter()
        .any(|s| s.waystone && len2(s.x - x, s.z - z) < ATTUNE_RANGE * ATTUNE_RANGE);
    let here = w.terrain.zone_coords();
    if at_stone && (zx, zz) == here {
        return Ok(None);
    }
    if w.zones.per[a].ways & (1 << bit) == 0 {
        return Err((refused::NOT_ATTUNED, 0));
    }
    let level = w.avatars.sheet[a].level;
    let need = min_level(w.db, zx, zz);
    if level < need {
        return Err((refused::LEVEL, u32::from(need)));
    }
    if at_stone {
        return Ok(Some(Jump::Free));
    }
    if progression::in_combat(w, a) {
        return Err((refused::IN_COMBAT, 0));
    }
    let fare = waystone_fare(w.db, here, (zx, zz), level);
    if vendors::goods(w, a as u16).is_none_or(|g| g.gold < fare) {
        return Err((refused::NO_GOLD, fare));
    }
    Ok(Some(Jump::Paid(fare)))
}

/// A jump the client asked for. It replaces a channel already running.
fn jump(w: &mut ZoneWorld, a: usize, zx: i32, zz: i32) {
    w.zones.per[a].recall = None;
    match may_jump(w, a, zx, zz) {
        Err((why, value)) => refuse(w, a, why, value),
        Ok(None) => {}
        Ok(Some(Jump::Free)) => arrive(w, a, zx, zz),
        Ok(Some(Jump::Paid(fare))) => {
            let secs = u64::from(w.db.progression.waystone.cast_s);
            let mv = w.avatars.mv[a];
            w.zones.per[a].recall = Some(Recall {
                zx: zx as i8,
                zz: zz as i8,
                until: w.tick + secs * u64::from(w.cfg.tick_hz),
                at: (mv.x.to_bits(), mv.z.to_bits()),
            });
            // A walk toward a target or a queued skill would break the channel by itself.
            let act = &mut w.avatars.act[a];
            act.input = Default::default();
            act.target = None;
            act.pursue = false;
            skills::clear_queue(w, a);
            progression::want_stand(w, a);
            // The jump was asked for last: it takes over from a door's wait, with its own notice.
            w.zones.per[a].door = None;
            recall_event(w, a, recall::STARTED, fare);
        }
    }
}

/// One tick of a channel: moving or a fight breaks it, and at its end the fare is paid and the
/// jump made, unless something refuses it by then.
fn channel(w: &mut ZoneWorld, a: usize) {
    let Some(r) = w.zones.per[a].recall else {
        return;
    };
    let mv = w.avatars.mv[a];
    let input = w.avatars.act[a].input;
    let walked = len2(mv.x - f32::from_bits(r.at.0), mv.z - f32::from_bits(r.at.1))
        > RECALL_SLACK * RECALL_SLACK;
    if walked || input.move_x != 0.0 || input.move_z != 0.0 || progression::in_combat(w, a) {
        cancel_recall(w, a);
        return;
    }
    if w.tick < r.until {
        return;
    }
    w.zones.per[a].recall = None;
    let (zx, zz) = (i32::from(r.zx), i32::from(r.zz));
    match may_jump(w, a, zx, zz) {
        Err((why, value)) => refuse(w, a, why, value),
        Ok(None) => {}
        Ok(Some(Jump::Free)) => arrive(w, a, zx, zz),
        Ok(Some(Jump::Paid(fare))) => {
            let goods = vendors::goods_mut(w, a);
            goods.gold = goods.gold.saturating_sub(fare);
            economy::note(w, a, GoldReason::WaystoneFare, -i64::from(fare));
            recall_event(w, a, recall::DONE, fare);
            arrive(w, a, zx, zz);
        }
    }
}

/// Moves avatar `a` to its waystone in `(zx, zz)`: within the zone at once, else by a transfer.
fn arrive(w: &mut ZoneWorld, a: usize, zx: i32, zz: i32) {
    if (zx, zz) == w.terrain.zone_coords() {
        let attuned = discover::journey(w, a as u16).map_or(NONE, |j| j.attuned);
        let (x, z) = entry_point(&w.terrain, ZoneEntry::Waystone, attuned);
        relocate(w, a, x, z);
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

fn cancel_recall(w: &mut ZoneWorld, a: usize) {
    if w.zones.per[a].recall.take().is_some() {
        recall_event(w, a, recall::CANCELLED, 0);
    }
}

fn recall_event(w: &mut ZoneWorld, a: usize, step: u8, fare: u32) {
    let mv = w.avatars.mv[a];
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Recall, a as u16, NONE)
            .at(mv.x, mv.z)
            .value(fare)
            .flags(step),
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
    t.recall = None;
    t.door = None;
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
        h.u32(
            u32::from(t.armed)
                | u32::from(t.leaving) << 1
                | u32::from(t.recall.is_some()) << 2
                | u32::from(t.door.is_some()) << 3
                | u32::from(t.gate.is_some()) << 4
                | u32::from(t.held_at.is_some()) << 5,
        );
        if let Some(r) = t.recall {
            h.u32(u32::from(r.zx as u8) | u32::from(r.zz as u8) << 8);
            h.u64(r.until);
            h.u32(r.at.0);
            h.u32(r.at.1);
        }
        if let Some(d) = t.door {
            h.u32(u32::from(d.site) | u32::from(d.told) << 16);
            h.u64(d.since);
            h.u32(d.at.0);
            h.u32(d.at.1);
        }
        if let Some(g) = t.gate {
            h.u32(u32::from(g.run) | u32::from(g.told) << 16);
            h.u64(g.since);
            h.u32(g.at.0);
            h.u32(g.at.1);
        }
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
    transit.recall = None;
    transit.door = None;
    transit.gate = None;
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
    use rb_sim_content::Content;
    use rb_sim_content::common::Element;
    use rb_sim_content::ids::ClassId;
    use rb_sim_rng::Pcg32;

    use super::*;
    use crate::rpg::build::CharacterSheet;
    use crate::zone::systems::combat;
    use crate::zone::terrain::DEFAULT_WORLD_SEED;
    use crate::zone::world::{ZoneCommand, ZoneCommandKind, ZoneConfig};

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

    /// An attuned avatar with gold, away from every waystone of `ow:0:0`.
    fn afield() -> (ZoneWorld, u16) {
        let db = &content().db;
        let t = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, 0);
        let stone = t.sites().iter().find(|s| s.waystone).map(|s| (s.x, s.z));
        let (sx, sz) = stone.unwrap_or_default();
        let (x, z) = walkable_near(&t, sx + 60.0, sz);
        let config = ZoneConfig {
            spawning: false,
            ..ZoneConfig::overworld(7)
        };
        let Ok(mut w) = ZoneWorld::new(config, db, t) else {
            panic!("a world");
        };
        let mut uid = 1;
        let mut sheet =
            CharacterSheet::new_starter(db, ClassId(0), &mut Pcg32::new(3, 1), &mut uid);
        sheet.level = 10;
        let Some(a) = w.join_avatar(&sheet, x, z) else {
            panic!("room for one");
        };
        vendors::goods_mut(&mut w, usize::from(a)).gold = 10_000;
        w.set_transit(a, 1 << zone_bit(0, 0).unwrap_or_default());
        w.tick();
        (w, a)
    }

    fn travel(w: &mut ZoneWorld, a: u16) {
        w.apply(&[ZoneCommand {
            avatar: a,
            kind: ZoneCommandKind::Travel { zx: 0, zz: 0 },
        }]);
        w.tick();
    }

    fn events(w: &ZoneWorld, kind: ZoneEventKind) -> Vec<u8> {
        w.events()
            .iter()
            .filter(|e| e.kind == kind)
            .map(|e| e.flags)
            .collect()
    }

    fn gold(w: &ZoneWorld, a: u16) -> u32 {
        vendors::goods(w, a).map_or(0, |g| g.gold)
    }

    #[test]
    fn a_fight_refuses_the_jump_until_it_is_over() {
        let (mut w, a) = afield();
        progression::mark_combat(&mut w, usize::from(a));
        travel(&mut w, a);
        assert_eq!(
            events(&w, ZoneEventKind::TransferRefused),
            vec![refused::IN_COMBAT]
        );
        assert!(events(&w, ZoneEventKind::Recall).is_empty());
        for _ in 0..progression::OUT_OF_COMBAT_S * u64::from(w.cfg.tick_hz) {
            w.tick();
        }
        travel(&mut w, a);
        assert_eq!(events(&w, ZoneEventKind::Recall), vec![recall::STARTED]);
    }

    #[test]
    fn damage_cancels_the_channel() {
        let (mut w, a) = afield();
        travel(&mut w, a);
        assert_eq!(events(&w, ZoneEventKind::Recall), vec![recall::STARTED]);
        w.tick();
        combat::damage_avatar(&mut w, usize::from(a), 1, NONE, Element::Physical, 0);
        // The next step sees the hit.
        let mut seen = Vec::new();
        for _ in 0..=content().db.progression.waystone.cast_s * u32::from(w.cfg.tick_hz) {
            w.tick();
            seen.extend(events(&w, ZoneEventKind::Recall));
        }
        assert_eq!(seen, vec![recall::CANCELLED]);
        assert_eq!(gold(&w, a), 10_000);
        assert!(w.transit(a).is_some_and(|t| t.recall.is_none()));
    }

    /// An avatar, every chapter done, standing in a dungeon door of `ow:0:0` it walked into.
    fn in_a_door() -> (ZoneWorld, u16) {
        let (mut w, a) = afield();
        let mut log = crate::zone::systems::quests::QuestLog::new();
        for ch in content().db.chapters.rows() {
            log.flags.set(ch.done_flag.index());
        }
        w.set_quests(a, &log);
        let door = w.terrain.sites().iter().find(|s| s.delve.is_some());
        let [x, z] = door.map(|s| s.door).unwrap_or_default();
        let mv = &mut w.avatars.mv[usize::from(a)];
        (mv.x, mv.z) = (x, z);
        w.zones.per[usize::from(a)].armed = true;
        w.tick();
        assert!(w.transit(a).is_some_and(|t| t.door.is_some()));
        (w, a)
    }

    /// Runs `s` seconds: the `DoorWait` steps and the number of transfers seen.
    fn run_for(w: &mut ZoneWorld, s: f32) -> (Vec<u8>, usize) {
        let (mut steps, mut outs) = (Vec::new(), 0);
        for _ in 0..(s * f32::from(w.cfg.tick_hz)).ceil() as u32 {
            w.tick();
            steps.extend(events(w, ZoneEventKind::DoorWait));
            outs += w.transfers().len();
        }
        (steps, outs)
    }

    #[test]
    fn a_fight_in_a_door_holds_the_wait_until_it_is_over() {
        let (mut w, a) = in_a_door();
        assert_eq!(run_for(&mut w, 1.0), (vec![door_wait::STARTED], 0));
        combat::damage_avatar(&mut w, usize::from(a), 1, NONE, Element::Physical, 0);
        let fight = progression::OUT_OF_COMBAT_S as f32 - 0.5;
        assert_eq!(run_for(&mut w, fight), (vec![door_wait::CANCELLED], 0));
        // Over: the two seconds run from here.
        assert_eq!(run_for(&mut w, DOOR_STILL_S), (vec![door_wait::STARTED], 0));
        assert_eq!(run_for(&mut w, 1.0), (vec![], 1));
    }

    #[test]
    fn a_paid_jump_from_a_door_is_not_cut_short_by_the_dungeon() {
        let (mut w, a) = in_a_door();
        travel(&mut w, a);
        assert_eq!(events(&w, ZoneEventKind::Recall), vec![recall::STARTED]);
        let cast = content().db.progression.waystone.cast_s as f32;
        let mut done = false;
        for _ in 0..=(cast * f32::from(w.cfg.tick_hz)) as u32 {
            w.tick();
            assert!(w.transfers().is_empty());
            assert!(events(&w, ZoneEventKind::DoorWait).is_empty());
            done |= events(&w, ZoneEventKind::Recall) == vec![recall::DONE];
        }
        assert!(done, "the jump was made");
    }

    #[test]
    fn a_door_does_not_take_an_avatar_whose_player_is_gone() {
        let (mut w, a) = in_a_door();
        w.unattended(a);
        assert_eq!(run_for(&mut w, DOOR_STILL_S * 2.0), (vec![], 0));
        // Stepping out arms the door again.
        let i = usize::from(a);
        let door = w.avatars.mv[i].x;
        w.avatars.mv[i].x = door + 20.0;
        w.tick();
        w.avatars.mv[i].x = door;
        assert_eq!(
            run_for(&mut w, DOOR_STILL_S + 0.5),
            (vec![door_wait::STARTED], 1)
        );
    }

    #[test]
    fn the_state_hash_covers_a_wait_in_a_door() {
        let (mut w, a) = in_a_door();
        let hash = |w: &ZoneWorld| {
            let mut h = crate::StateHasher::new();
            hash_state(&mut h, w);
            h.finish()
        };
        let waiting = hash(&w);
        w.zones.per[usize::from(a)].door = None;
        assert_ne!(hash(&w), waiting);
    }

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
