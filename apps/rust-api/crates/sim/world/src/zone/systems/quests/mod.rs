//! The quest engine (`docs/specs/mmo.md` §12, tick step 10): quest slots, conditions, actions,
//! rewards, dialogue, area membership, escorts, puzzles, defend waves, world events and the
//! bounty board. Event-driven (§12.5): the systems' [`ZoneEvent`]s and the engine's own
//! [`QuestEvent`]s go through a listener index of active objectives, so a tick never scans every
//! quest. Every buffer is sized in [`Quests::new`]; the step does not allocate.
//!
//! Quest prose is never here: the server holds ids and the client its text bundle (§12.2).

mod act;
pub(crate) mod areas;
mod bounty;
mod cond;
mod dialogue;
pub(crate) mod engine;
pub(crate) mod events;
pub(crate) mod instances;
#[cfg(test)]
mod kill_area_tests;
pub mod log;
#[cfg(test)]
mod party_spawn_tests;
mod war;

use rb_sim_content::ContentDb;
use rb_sim_content::dialogue::TALK_RANGE;
use rb_sim_content::ids::{EventId, ItemBaseId, QuestId, ZoneId};
use rb_sim_content::quests::{
    ItemRef, MAX_COUNTERS, MAX_FLAGS, MAX_WORLD_COUNTERS, MAX_WORLD_FLAGS, ObjectKind,
};
use rb_sim_content::world::FlagScope;
use rb_sim_rng::{Pcg32, stream};

use crate::zone::state::NONE;
use crate::zone::world::{ZoneConfig, ZoneEvent, ZoneEventKind, ZoneWorld};

pub(crate) use act::counter_add;
pub use areas::{AreaBits, ZoneArea};
pub use bounty::{BOARD_SLOTS, Offer};
pub(crate) use cond::counter;
pub use dialogue::DialogueView;
pub use events::EventRun;
pub use instances::{INSTANCES, Instance, InstanceKind};
pub use log::{
    AvatarBits, BOSS_CLAIMS, BossClaim, Fill, FlagBits, InkPurse, KEY_SLOTS, KEY_STACK, KeyRing,
    KeySlot, NEMESES, Nemesis, PageBits, QUEST_SLOTS, QuestBits, QuestLog, QuestSlot, RepeatTimer,
    SlotState, TitleBits, day_of,
};

/// Quest events kept per tick (§12.5); more are counted in [`Quests::dropped`].
pub const MAX_QUEST_EVENTS: usize = 1024;
/// Quest commands latched per tick.
pub const MAX_QUEST_OPS: usize = 256;
/// Teleports and other requests for the room per tick.
pub const MAX_REQUESTS: usize = 64;
/// Range of an object an avatar uses (`Use`), and of the board.
pub const USE_RANGE: f32 = 3.0;
/// Party members within this range share kills, and `shared_credit` progress (§8.4, §12.4).
pub const SHARE_RANGE: f32 = 50.0;

/// What the client asks of the quest engine (latched, run by the quest step).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum QuestOp {
    /// Talk to NPC slot `npc` (opens its dialogue, counts `talk` and `deliver`, turns in).
    Talk {
        npc: u16,
    },
    /// Pick a choice of the open dialogue's current node.
    Choose {
        node: u8,
        choice: u8,
    },
    CloseDialogue,
    /// Use an object of kind `object` here: a puzzle element (`element`, or `0xFF`) or the
    /// object an `interact` objective names.
    Use {
        object: ObjectKind,
        element: u8,
    },
    /// Take a quest from its giver (NPC in range, an offer, an item held, the board).
    Accept {
        quest: QuestId,
    },
    /// Take the board's offer `slot` (§12.6).
    AcceptBounty {
        slot: u8,
    },
    Abandon {
        quest: QuestId,
    },
    /// Hand in a ready quest at its `turn_in` NPC; `pick` chooses a `choose` reward.
    TurnIn {
        quest: QuestId,
        pick: u8,
    },
}

/// `ZoneEvent::value` of a [`ZoneEventKind::Quest`] event (`other` the quest id, `a` the
/// stage, `b` a detail).
pub mod quest_code {
    pub const ACCEPTED: u32 = 0;
    /// Entered stage `a`.
    pub const STAGE: u32 = 1;
    /// Objective `b` of the stage moved.
    pub const PROGRESS: u32 = 2;
    /// Every stage is done: hand it in.
    pub const READY: u32 = 3;
    pub const DONE: u32 = 4;
    pub const FAILED: u32 = 5;
    pub const ABANDONED: u32 = 6;
    /// A `QuestOp` was refused: `flags` is a [`super::refused`] reason.
    pub const REFUSED: u32 = 7;
    /// An NPC offers the quest (`offer_quest`).
    pub const OFFER: u32 = 8;
    /// `play_cue`: `b` the cue id.
    pub const CUE: u32 = 9;
    /// `mark_map`: `b` the area id.
    pub const MARK_MAP: u32 = 10;
    /// `open_door`: `b` the area id.
    pub const OPEN_DOOR: u32 = 11;
    /// `unlock_waystone`: `b` the area id.
    pub const WAYSTONE: u32 = 12;
    /// A title was earned: `b` the title id.
    pub const TITLE: u32 = 13;
    /// A world event started (`actor` NONE, `other` the event id).
    pub const EVENT_START: u32 = 14;
    /// A world event ended: `b` 1 on success.
    pub const EVENT_END: u32 = 15;
    /// The avatar joined a running event (`other` the event id).
    pub const EVENT_JOIN: u32 = 16;
    /// House reputation changed by `b` (signed, as `b as i16`).
    pub const REP: u32 = 17;
    /// PK points changed by `b` (signed).
    pub const PK: u32 = 18;
    /// A flag was set (`b` the flag id) or cleared (`a` = 1).
    pub const FLAG: u32 = 19;
    /// A puzzle step: `a` the step, `b` 1 if right.
    pub const PUZZLE: u32 = 20;
    /// A war capture began (`other` the war's quest, `a` the point).
    pub const CAPTURE: u32 = 21;
    /// A point was taken (`a` the point, `b` 1 when the capture scored).
    pub const CAPTURED: u32 = 22;
    /// A dungeon key dropped (§14.2): `a` its theme, `b` its affix mask.
    pub const KEY: u32 = 23;
    /// A world boss starts soon (`actor` NONE, `other` its event's quest): `a` its
    /// `bosses.json` row, `b` the minutes left.
    pub const BOSS_WARN: u32 = 24;
    /// A rift's guardian died (§14.3): `other` 1 when in time, else 0; `a` the player's
    /// keystone level now, `b` the seconds it took.
    pub const RIFT: u32 = 25;
    /// A torn page was found (`other` the `notebooks.json` row): `a` the page index, `b` 1
    /// when it completed the notebook.
    pub const PAGE: u32 = 26;
    /// A nemesis changed (§14.10): `other` [`super::super::nemesis::BORN`],
    /// [`super::super::nemesis::STRONGER`] or [`super::super::nemesis::SLAIN`]; `a` its slot in
    /// the log, `b` its `monsters.json` row.
    pub const NEMESIS: u32 = 27;
    /// An ink flood starts soon (`actor` NONE, `other` the `zones.json` row): `a` the
    /// `ink_flood.json` flood, `b` the minutes left. Every room says it (§14.11).
    pub const INK_WARN: u32 = 28;
    /// A step of the ink flood here: `other` a [`super::super::flood::step`], with its `a` and
    /// `b`.
    pub const INK: u32 = 29;
    /// Daily golden hour (`actor` NONE; `other` a [`super::super::golden_hour::step`]):
    /// `WARN` (`b` minutes left), `STARTED` (`b` seconds left), `ENDED`, `BOSS` (`a` event id,
    /// `b` zone id). Every room says it (§14.12).
    pub const GOLDEN_HOUR: u32 = 30;
    /// A Register box ticked (`other` box index 0..27, `a` 0 for first sheet or 1 for repeat).
    pub const REGISTER: u32 = 31;
    /// An achievement was completed (§12.9): `other` is the `achievements.json` row, `a`
    /// how many more achievements and pages came with it, `b` its gold.
    pub const ACHIEVEMENT: u32 = 32;
}

/// Why a [`QuestOp`] was refused (`flags` of a `REFUSED` event).
pub mod refused {
    pub const UNKNOWN: u8 = 0;
    pub const FAR: u8 = 1;
    pub const REQUIREMENTS: u8 = 2;
    pub const DONE: u8 = 3;
    pub const COOLDOWN: u8 = 4;
    pub const FULL: u8 = 5;
    pub const PARTY: u8 = 6;
    pub const NOT_READY: u8 = 7;
    pub const BAG_FULL: u8 = 8;
    pub const ACTIVE: u8 = 9;
    pub const NOT_OFFERED: u8 = 10;
}

/// What a quest event is about (§12.5).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Ev {
    /// `a` monster def, `b` rank index, `c` monster slot; at the monster.
    Killed = 0,
    /// The bag or materials changed (collect counts are re-read).
    Inventory = 1,
    /// `a` npc def, `b` npc slot.
    Talked = 2,
    /// `a` quest id.
    Signaled = 3,
    /// `a` area id.
    Entered = 4,
    /// `a` area id.
    Left = 5,
    /// `a` a `discover::found` kind, `b` the terrain site index or `NONE`.
    Discovered = 6,
    /// `a` object kind index, `b` puzzle element or `NONE`.
    Interacted = 7,
    /// `a` puzzle id.
    PuzzleSolved = 8,
    /// `a` quest id.
    EscortArrived = 9,
    /// `a` quest id.
    WaveCleared = 10,
    /// `a` site kind id or `NONE`, `b` world tier, `c` key affixes (P12, P24 push it).
    DungeonCleared = 11,
    /// `a` rift level, `b` seconds (P25 pushes it).
    RiftCleared = 12,
    /// `a` `CraftKind` index, `b` the level reached (P19 pushes it).
    Crafted = 13,
    /// `a` level, `b` 1 for a mastery level.
    LevelUp = 14,
    /// `a` skill id.
    Cast = 15,
    /// `a` event id, `amount` points.
    EventScore = 16,
    /// `a` the new house level.
    RepChanged = 17,
    /// `a` the victim's house or `NONE`, `b` 1 when that is an enemy house (P27 pushes it).
    PvpKill = 18,
    /// `a` the quest kind index of a quest turned in.
    QuestDone = 19,
    /// One second passed (timer objectives; written by the engine, never pushed).
    Second = 20,
}

pub const EV_KINDS: usize = 21;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct QuestEvent {
    pub kind: Ev,
    /// The avatar slot.
    pub subject: u16,
    pub a: u16,
    pub b: u16,
    pub c: u16,
    pub amount: u32,
    pub x: f32,
    pub z: f32,
    /// `Killed`: where the monster was spawned (its home), so a fight that drifted out of an
    /// objective's area still counts.
    pub hx: f32,
    pub hz: f32,
}

impl QuestEvent {
    pub const fn new(kind: Ev, subject: u16, a: u16) -> Self {
        Self {
            kind,
            subject,
            a,
            b: NONE,
            c: NONE,
            amount: 1,
            x: 0.0,
            z: 0.0,
            hx: f32::NAN,
            hz: f32::NAN,
        }
    }
}

/// Something the room must do for the engine (P12 runs it): move the avatar to another zone.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct QuestRequest {
    pub avatar: u16,
    pub zone: ZoneId,
    /// The area to land in, or `NONE` for the zone's entry.
    pub area: u16,
}

/// One active objective an event may move: `(avatar, slot, objective, stage, quest)`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Listener {
    pub avatar: u8,
    pub slot: u8,
    pub obj: u8,
    pub stage: u8,
    pub quest: u16,
}

/// What a content site kind means on this zone's terrain.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum SiteMatch {
    Kind(crate::zone::terrain::sites::SiteKind),
    Den,
    Waystone,
    /// A `discover::found` kind (cache, stones, beacon, land).
    Found(u32),
    /// A story site with no terrain twin: matched by area only.
    None,
}

/// The quest engine's state in the world.
#[derive(Clone, Debug)]
pub struct Quests {
    pub(crate) logs: Vec<QuestLog>,
    pub(crate) dialog: Vec<DialogueView>,
    pub(crate) offered: Vec<[u16; log::OFFERED_SLOTS]>,
    /// Areas each avatar stands in, and where it was when they were last computed.
    pub(crate) inside: Vec<AreaBits>,
    pub(crate) last_pos: Vec<(f32, f32)>,
    /// Slots whose stage must be checked this tick (bit per slot).
    pub(crate) touched: Vec<u32>,
    pub(crate) ops: Vec<(u16, QuestOp)>,
    pub(crate) events: Vec<QuestEvent>,
    pub(crate) dropped: u32,
    pub(crate) listeners: Vec<Listener>,
    pub(crate) scratch: Vec<Listener>,
    pub(crate) ranges: [(u32, u32); EV_KINDS],
    pub(crate) listen_dirty: bool,
    pub(crate) instances: Vec<Instance>,
    pub(crate) areas: Vec<ZoneArea>,
    /// `AreaId` → index in `areas`, or `NONE` (another zone's area).
    pub(crate) area_local: Vec<u16>,
    pub(crate) sites: Vec<SiteMatch>,
    pub(crate) zone: Option<ZoneId>,
    pub(crate) event_instance: Option<EventId>,
    pub(crate) world_flags: FlagBits,
    pub(crate) world_counters: [u16; MAX_COUNTERS],
    pub(crate) world_counter_period: [u32; MAX_COUNTERS],
    pub(crate) world_version: u32,
    pub(crate) runs: Vec<EventRun>,
    pub(crate) requests: Vec<QuestRequest>,
    pub(crate) rng: Pcg32,
    /// Ticks into the current second.
    pub(crate) second: u16,
    /// The wall-clock minute the scheduler last looked at.
    pub(crate) minute: u64,
    /// The world hour the scheduler last saw (`WorldHour` schedules).
    pub(crate) hour: u8,
    /// Quests the bounty board fills, per template (`NONE`: none).
    pub(crate) bounty_quest: Vec<u16>,
    /// Quests with an `auto` giver, and `(area, quest)` of those with an `area` giver.
    pub(crate) autos: Vec<u16>,
    pub(crate) area_givers: Vec<(u16, u16)>,
    /// Quests an NPC or an area hands out (the journal's open set).
    pub(crate) givers: Vec<u16>,
    /// Item bases of each slot, for `roll` rewards with a slot.
    pub(crate) bases_by_slot: Vec<Vec<ItemBaseId>>,
    /// Per avatar this tick: [`FELL`] and [`EVADED`] (cargo).
    pub(crate) fell: Vec<u8>,
    /// The territory of this zone and its war (P28).
    pub(crate) war: war::WarState,
    /// Per avatar: house cup points not yet taken by a save (§11.4).
    pub(crate) cup: Vec<u32>,
}

pub(crate) const FELL: u8 = 1;
pub(crate) const EVADED: u8 = 2;

impl Quests {
    pub(crate) fn new(db: &ContentDb, cfg: &ZoneConfig, na: usize) -> Self {
        let mut bases_by_slot: Vec<Vec<ItemBaseId>> =
            vec![Vec::new(); rb_sim_content::common::BaseSlot::ALL.len()];
        for (i, b) in db.item_bases.rows().iter().enumerate() {
            if let Some(k) = rb_sim_content::common::BaseSlot::ALL
                .iter()
                .position(|s| *s == b.slot)
            {
                bases_by_slot[k].push(ItemBaseId(i as u16));
            }
        }
        let bounty_quest = (0..db.bounties.len())
            .map(|b| {
                db.quests
                    .rows()
                    .iter()
                    .position(|q| q.bounty.is_some_and(|t| t.index() == b))
                    .map_or(NONE, |q| q as u16)
            })
            .collect();
        let mut autos = Vec::new();
        let mut area_givers = Vec::new();
        let mut givers = Vec::new();
        for (i, q) in db.quests.rows().iter().enumerate() {
            match q.giver {
                rb_sim_content::quests::Giver::Auto(_) => autos.push(i as u16),
                rb_sim_content::quests::Giver::Area(ar) => {
                    area_givers.push((ar.0, i as u16));
                    givers.push(i as u16);
                }
                rb_sim_content::quests::Giver::Npc(_) => givers.push(i as u16),
                _ => {}
            }
        }
        area_givers.sort_unstable();
        Self {
            autos,
            area_givers,
            givers,
            logs: vec![QuestLog::new(); na],
            dialog: vec![DialogueView::CLOSED; na],
            offered: vec![[NONE; log::OFFERED_SLOTS]; na],
            inside: vec![AreaBits::new(); na],
            last_pos: vec![(f32::MAX, f32::MAX); na],
            touched: vec![0; na],
            ops: Vec::with_capacity(MAX_QUEST_OPS),
            events: Vec::with_capacity(MAX_QUEST_EVENTS),
            dropped: 0,
            listeners: Vec::with_capacity(na * QUEST_SLOTS * log::OBJECTIVES),
            scratch: Vec::with_capacity(na * QUEST_SLOTS * log::OBJECTIVES),
            ranges: [(0, 0); EV_KINDS],
            listen_dirty: false,
            instances: vec![Instance::FREE; INSTANCES],
            areas: Vec::with_capacity(db.areas.len().min(AreaBits::BITS)),
            area_local: vec![NONE; db.areas.len()],
            sites: areas::site_matches(db),
            zone: None,
            event_instance: None,
            world_flags: FlagBits::new(),
            world_counters: [0; MAX_COUNTERS],
            world_counter_period: [0; MAX_COUNTERS],
            world_version: 0,
            runs: Vec::with_capacity(rb_sim_content::quests::MAX_ZONE_EVENTS),
            requests: Vec::with_capacity(MAX_REQUESTS),
            rng: Pcg32::new(cfg.seed, stream::QUEST),
            second: 0,
            minute: u64::MAX,
            hour: 0xFF,
            bounty_quest,
            bases_by_slot,
            fell: vec![0; na],
            war: war::WarState::new(),
            cup: vec![0; na],
        }
    }

    /// Quest events dropped this tick (the buffer was full).
    #[inline]
    pub fn dropped(&self) -> u32 {
        self.dropped
    }
}

/// Pushes a quest event (dropped and counted when the buffer is full).
#[inline]
pub(crate) fn push(w: &mut ZoneWorld, e: QuestEvent) {
    let q = &mut w.quests;
    if q.events.len() < MAX_QUEST_EVENTS {
        q.events.push(e);
    } else {
        q.dropped = q.dropped.saturating_add(1);
    }
}

/// A `Quest` zone event for avatar `a` (or `NONE`).
#[inline]
pub(crate) fn note(w: &mut ZoneWorld, a: u16, code: u32, quest: u16, stage: u16, detail: u32) {
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Quest, a, quest)
            .value(code)
            .ab(f32::from(stage), detail as f32),
    );
}

#[inline]
pub(crate) fn refuse(w: &mut ZoneWorld, a: u16, quest: u16, why: u8) {
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Quest, a, quest)
            .value(quest_code::REFUSED)
            .flags(why),
    );
}

/// The world clock in ms: `unix_ms` once the room set it, else the tick clock (tests).
#[inline]
pub(crate) fn now_ms(w: &ZoneWorld) -> u64 {
    if w.unix_ms != 0 {
        w.unix_ms
    } else {
        w.tick * 1000 / u64::from(w.cfg.tick_hz.max(1))
    }
}

/// The PvP policy content gives `(x, z)` (§15.4): a running event's area, then an area of the
/// zone, then the zone row. `None` is no rule (the caller's default).
pub(crate) fn pvp_policy(
    w: &ZoneWorld,
    x: f32,
    z: f32,
) -> Option<rb_sim_content::common::PvpPolicy> {
    place_pvp(w, x, z).or_else(|| zone_pvp(w))
}

/// The policy a running event's area or an area of the zone gives `(x, z)`, without the zone row.
pub(crate) fn place_pvp(
    w: &ZoneWorld,
    x: f32,
    z: f32,
) -> Option<rb_sim_content::common::PvpPolicy> {
    for r in &w.quests.runs {
        if !r.running {
            continue;
        }
        if let Some(d) = w.db.events.get(usize::from(r.event))
            // A war fights by membership (`war_fighting`), not by place: a visitor to the
            // territory keeps the zone's own rules.
            && d.war.is_none()
            && let Some(p) = d.pvp
            // The run's own area in this zone (P23); an event instance has none and is the
            // event's from wall to wall.
            && (r.area == NONE || areas::contains(w, r.area, x, z))
        {
            return Some(p);
        }
    }
    for zone_area in &w.quests.areas {
        if let Some(p) =
            w.db.areas
                .get(usize::from(zone_area.area))
                .and_then(|d| d.pvp)
            && zone_area.contains(x, z)
        {
            return Some(p);
        }
    }
    None
}

/// The zone row's own policy (Hearthmere is `safe` everywhere), before any area or event.
pub(crate) fn zone_pvp(w: &ZoneWorld) -> Option<rb_sim_content::common::PvpPolicy> {
    w.quests
        .zone
        .and_then(|z| w.db.zones.get(z.index()))
        .map(|d| d.pvp)
}

/// `(x, z)` lies inside a duel ground of this zone, or within `margin` of its edge.
pub(crate) fn near_duel_ground(w: &ZoneWorld, x: f32, z: f32, margin: f32) -> bool {
    use rb_sim_content::world::{AreaKind, AreaShape};
    w.quests.areas.iter().any(|zone_area| {
        w.db.areas
            .get(usize::from(zone_area.area))
            .is_some_and(|d| match d.shape {
                AreaShape::Circle { x: cx, z: cz, r } if d.kind == AreaKind::Duel => {
                    let r = r + margin;
                    rb_sim_math::len2(x - cx, z - cz) < r * r
                }
                _ => false,
            })
    })
}

/// The kind of the area whose policy [`pvp_policy`] gives `(x, z)`, or `None` when an event or the
/// zone row gives it.
pub(crate) fn pvp_area_kind(
    w: &ZoneWorld,
    x: f32,
    z: f32,
) -> Option<rb_sim_content::world::AreaKind> {
    for r in &w.quests.runs {
        if r.running
            && let Some(d) = w.db.events.get(usize::from(r.event))
            && d.war.is_none()
            && d.pvp.is_some()
            && (r.area == NONE || areas::contains(w, r.area, x, z))
        {
            return None;
        }
    }
    w.quests.areas.iter().find_map(|zone_area| {
        w.db.areas
            .get(usize::from(zone_area.area))
            .filter(|d| d.pvp.is_some() && zone_area.contains(x, z))
            .map(|d| d.kind)
    })
}

pub use war::{Hook, NO_HOUSE, WarReport};

/// Avatar `a` fights in the house war on this territory (P28).
pub(crate) fn war_fighting(w: &ZoneWorld, a: usize) -> bool {
    war::fighting(w, a)
}

/// A hit on avatar `a` breaks its war captures.
pub(crate) fn war_damaged(w: &mut ZoneWorld, a: usize) {
    war::damaged(w, a);
}

pub(crate) fn set_territory_owner(w: &mut ZoneWorld, owner: Option<u8>) {
    w.quests.war.owner = owner.unwrap_or(NO_HOUSE);
}

pub(crate) fn territory_owner(w: &ZoneWorld) -> Option<u8> {
    Some(w.quests.war.owner).filter(|o| *o != NO_HOUSE)
}

pub(crate) fn war_report(w: &ZoneWorld) -> Option<WarReport> {
    war::report(w)
}

pub(crate) fn war_points(w: &ZoneWorld) -> &[Hook] {
    war::points(w)
}

/// Gives avatar `a` title `title` (a `titles` row): a season reward taken from the mail (P26).
pub(crate) fn grant_title(w: &mut ZoneWorld, a: usize, title: u16) {
    let Some(l) = w.quests.logs.get_mut(a) else {
        return;
    };
    l.titles.set(usize::from(title));
    l.version = l.version.wrapping_add(1);
    note(w, a as u16, quest_code::TITLE, NONE, 0, u32::from(title));
    crate::zone::systems::book::on_progress(w, a);
}

/// Gives avatar `a` page `page` of notebook `notebook` (`content/notebooks.json`). A page the
/// character already has is refused (`false`). The last page of a notebook also grants its title.
pub(crate) fn grant_page(w: &mut ZoneWorld, a: usize, notebook: usize, page: usize) -> bool {
    use rb_sim_content::world::{MAX_NOTEBOOKS, NOTEBOOK_PAGES_MAX};
    let Some(nb) = w.db.notebooks.get(notebook) else {
        return false;
    };
    let pages = nb.pages.len().min(NOTEBOOK_PAGES_MAX);
    let Some(l) = w.quests.logs.get_mut(a) else {
        return false;
    };
    let base = notebook * NOTEBOOK_PAGES_MAX;
    if notebook >= MAX_NOTEBOOKS || page >= pages || l.pages.has(base + page) {
        return false;
    }
    l.pages.set(base + page);
    l.version = l.version.wrapping_add(1);
    let full = (0..pages).all(|p| l.pages.has(base + p));
    let title = nb.title.index();
    let new_title = full && !l.titles.has(title);
    note(
        w,
        a as u16,
        quest_code::PAGE,
        notebook as u16,
        page as u16,
        u32::from(full),
    );
    if new_title {
        grant_title(w, a, title as u16);
    }
    true
}

/// `points` house cup points for avatar `a`'s house (§11.4); a character without a house earns
/// none.
pub(crate) fn earn_cup(w: &mut ZoneWorld, a: usize, points: u16) {
    if war::house(w, a) != NO_HOUSE
        && let Some(c) = w.quests.cup.get_mut(a)
    {
        *c = c.saturating_add(u32::from(points));
    }
}

pub(crate) fn take_cup_points(w: &mut ZoneWorld, slot: u16) -> u32 {
    w.quests
        .cup
        .get_mut(usize::from(slot))
        .map_or(0, core::mem::take)
}

/// This world is a world event's instance, whose bosses are not a dungeon's (P23).
pub(crate) fn in_event_instance(w: &ZoneWorld) -> bool {
    w.quests.event_instance.is_some()
}

/// This world is the instance of an `arena` event whose run is on.
pub(crate) fn arena_instance(w: &ZoneWorld) -> bool {
    w.quests.event_instance.is_some()
        && w.quests.runs.iter().any(|r| {
            r.running
                && w.db
                    .events
                    .get(usize::from(r.event))
                    .is_some_and(|d| d.pvp == Some(rb_sim_content::common::PvpPolicy::Arena))
        })
}

/// Adds `d` PK points to avatar `a` (never below 0) for the PvP system.
#[inline]
pub(crate) fn add_pk_points(w: &mut ZoneWorld, a: usize, d: i16) {
    act::add_pk_points(w, a, d);
}

/// The item `r` names as the inventory counts it.
pub(crate) fn item_count(w: &ZoneWorld, a: usize, r: ItemRef) -> u32 {
    let inv = &w.avatars.sheet[a].inventory;
    match r {
        ItemRef::Material(m) => crate::rpg::inventory::material_count(&inv.materials, m),
        ItemRef::Base(b) => inv
            .bag
            .iter()
            .flatten()
            .filter(|it| it.base == b && it.unique.is_none())
            .count() as u32,
        ItemRef::Unique(u) => inv
            .bag
            .iter()
            .flatten()
            .filter(|it| it.unique == Some(u))
            .count() as u32,
    }
}

// ---------------------------------------------------------------------------------------------
// Lifecycle and the public side

/// A new avatar starts with an empty log until the room loads its save.
pub(crate) fn reset(w: &mut ZoneWorld, a: usize) {
    let q = &mut w.quests;
    q.logs[a] = QuestLog::new();
    q.dialog[a] = DialogueView::CLOSED;
    q.offered[a] = [NONE; log::OFFERED_SLOTS];
    q.inside[a] = AreaBits::new();
    q.last_pos[a] = (f32::MAX, f32::MAX);
    q.touched[a] = 0;
    q.fell[a] = 0;
    q.cup[a] = 0;
    q.listen_dirty = true;
}

/// The avatar left: its instances end, its world-event scores go, its quest spawns despawn (a
/// party spawn passes to a party member still in the zone first).
pub(crate) fn forget(w: &mut ZoneWorld, a: usize) {
    war::damaged(w, a);
    if let Some(c) = w.quests.cup.get_mut(a) {
        *c = 0;
    }
    instances::forget_owner(w, a as u16);
    events::forget(w, a);
    act::hand_over(w, a as u16);
    act::despawn_owned(w, a as u16, NONE);
    w.quests.ops.retain(|(s, _)| *s as usize != a);
    w.quests.listen_dirty = true;
}

/// Replaces the log of avatar `slot` (a save was loaded), then starts what its active stages
/// need (instances, collect counts).
pub(crate) fn set_log(w: &mut ZoneWorld, slot: u16, log: &QuestLog) {
    let a = slot as usize;
    if !w.avatars.used.get(a).copied().unwrap_or(false) {
        return;
    }
    w.quests.logs[a] = *log;
    // Instance ids of another zone mean nothing here.
    for s in 0..QUEST_SLOTS {
        w.quests.logs[a].slots[s].instance = NONE;
    }
    for s in 0..QUEST_SLOTS {
        if !w.quests.logs[a].slots[s].is_free() {
            engine::resume_stage(w, a, s);
        }
    }
    w.quests.logs[a].version = w.quests.logs[a].version.wrapping_add(1);
    w.quests.listen_dirty = true;
}

/// Latches quest commands (run by the quest step).
pub(crate) fn latch(w: &mut ZoneWorld, avatar: u16, op: QuestOp) {
    if w.quests.ops.len() < MAX_QUEST_OPS {
        w.quests.ops.push((avatar, op));
    }
}

/// Places this zone: resolves its areas and site kinds, places its content NPCs and loads its
/// world events. Allocation-free after `new` (the tables are sized there).
pub(crate) fn set_zone(w: &mut ZoneWorld, zone: ZoneId) {
    w.quests.zone = Some(zone);
    w.quests.event_instance = None;
    areas::resolve(w, zone);
    act::place_npcs(w, zone);
    events::load(w, zone);
    war::set_zone(w, zone);
    for a in 0..w.quests.last_pos.len() {
        w.quests.last_pos[a] = (f32::MAX, f32::MAX);
    }
}

/// What a zone saves of its world flags and counters (§5.4). Bit and slot `n` are the `n`-th
/// world-scoped row of the content table (`world_flag_ids`, `world_counter_ids`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorldState {
    pub flags: u64,
    pub counters: [u16; MAX_WORLD_COUNTERS],
    /// The reset period each counter's value belongs to.
    pub periods: [u32; MAX_WORLD_COUNTERS],
}

/// The content ids of the world flags, in [`WorldState`] bit order.
pub fn world_flag_ids(db: &ContentDb) -> impl Iterator<Item = usize> + '_ {
    db.flags
        .rows()
        .iter()
        .enumerate()
        .take(MAX_FLAGS)
        .filter(|(_, f)| f.scope == FlagScope::World)
        .map(|(i, _)| i)
        .take(MAX_WORLD_FLAGS)
}

/// The content ids of the world counters, in [`WorldState`] slot order.
pub fn world_counter_ids(db: &ContentDb) -> impl Iterator<Item = usize> + '_ {
    db.counters
        .rows()
        .iter()
        .enumerate()
        .take(MAX_COUNTERS)
        .filter(|(_, c)| c.scope == FlagScope::World)
        .map(|(i, _)| i)
        .take(MAX_WORLD_COUNTERS)
}

pub(crate) fn world_state(w: &ZoneWorld) -> WorldState {
    let mut s = WorldState::default();
    for (n, f) in world_flag_ids(w.db).enumerate() {
        if w.quests.world_flags.has(f) {
            s.flags |= 1 << n;
        }
    }
    for (n, c) in world_counter_ids(w.db).enumerate() {
        s.counters[n] = w.quests.world_counters[c];
        s.periods[n] = w.quests.world_counter_period[c];
    }
    s
}

pub(crate) fn set_world_state(w: &mut ZoneWorld, s: &WorldState) {
    for (n, f) in world_flag_ids(w.db).enumerate() {
        w.quests.world_flags.put(f, s.flags & (1 << n) != 0);
    }
    for (n, c) in world_counter_ids(w.db).enumerate() {
        w.quests.world_counters[c] = s.counters[n];
        w.quests.world_counter_period[c] = s.periods[n];
    }
}

/// Configures this world as an instanced room of event `event` (`ev:<zx>:<zz>:…`, P23): resolves
/// the site-shaped areas of the event's zone onto the dungeon rooms (circles and rectangles are
/// overworld coordinates) and arms the one run for minute `opens_min`.
pub(crate) fn set_event_instance(w: &mut ZoneWorld, event: EventId, opens_min: u32) {
    let Some(d) = w.db.events.get(event.index()) else {
        return;
    };
    w.quests.zone = Some(d.zone);
    w.quests.event_instance = Some(event);
    areas::resolve(w, d.zone);
    events::load_instance(w, event, opens_min);
    for a in 0..w.quests.last_pos.len() {
        w.quests.last_pos[a] = (f32::MAX, f32::MAX);
    }
}

/// A quest event from another system (dungeon or rift cleared, crafted, PvP kill).
pub(crate) fn external(w: &mut ZoneWorld, e: QuestEvent) {
    if e.kind == Ev::RiftCleared {
        let pts = w.db.progression.cup.rift;
        earn_cup(w, usize::from(e.subject), pts);
    }
    if e.kind != Ev::Second {
        push(w, e);
    }
}

/// The quest step (§8.3 step 10).
pub fn run(w: &mut ZoneWorld) {
    w.quests.requests.clear();
    // 1. What happened this tick, as quest events.
    events::translate(w);
    engine::cargo(w);
    areas::run(w);
    // 2. Commands (talk, choose, use, accept, abandon, turn in).
    let n = w.quests.ops.len();
    for i in 0..n {
        let (a, op) = w.quests.ops[i];
        engine::op(w, a as usize, op);
    }
    w.quests.ops.clear();
    // 3. Instances: escorts walk, plates and quizzes, defend waves; war captures.
    instances::run(w);
    war::tick(w);
    // 4. Once a second: timers, fail conditions, the event scheduler.
    w.quests.second += 1;
    let second = w.quests.second >= w.cfg.tick_hz;
    if second {
        w.quests.second = 0;
        engine::each_second(w);
        events::schedule(w);
        war::holding(w);
    }
    // 5. Events × listeners, then the touched stages. Finishing a stage writes events of its
    //    own (a turn-in, goods taken): a few rounds settle them in the same tick.
    let mut from = 0;
    for _ in 0..4 {
        if w.quests.listen_dirty {
            engine::rebuild_listeners(w);
        }
        let to = w.quests.events.len();
        engine::dispatch(w, from, to);
        events::run(w, from, to);
        engine::settle(w);
        from = to;
        if w.quests.events.len() == from {
            break;
        }
    }
    w.quests.events.clear();
    w.quests.dropped = 0;
    w.quests.fell.fill(0);
}

/// Hash of the quest state (§8.5).
pub(crate) fn hash_state(h: &mut crate::StateHasher, w: &ZoneWorld) {
    let q = &w.quests;
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] {
            continue;
        }
        let l = &q.logs[a];
        for s in &l.slots {
            h.u32(u32::from(s.quest));
            h.u32(u32::from(s.stage) | u32::from(s.done) << 8 | (s.state as u32) << 16);
            for c in s.counters {
                h.u32(u32::from(c));
            }
        }
        h.u32(l.done.count());
        h.u32(l.flags.count());
        h.u32(l.rep as u32);
    }
    for i in &q.instances {
        if i.used {
            h.u32(u32::from(i.quest));
            h.f32(i.x);
            h.f32(i.z);
            h.u32(u32::from(i.step));
        }
    }
    for r in &q.runs {
        h.u32(u32::from(r.running) | u32::from(r.stage) << 8);
    }
    war::hash_state(h, w);
    h.u32(q.world_flags.count());
    for c in q.world_counters {
        h.u32(u32::from(c));
    }
    for s in q.rng.state() {
        h.u32(s);
    }
}

// The public read side lives on `ZoneWorld` (world.rs); these are its helpers.

/// The log of avatar `slot`.
/// Story flag `f` of avatar `a` (or of the zone, for a world flag): the chapter gates of P12.
pub(crate) fn story_flag(w: &ZoneWorld, a: usize, f: usize) -> bool {
    cond::flag(w, a, f)
}

pub fn log(w: &ZoneWorld, slot: u16) -> Option<&QuestLog> {
    let a = slot as usize;
    w.avatars
        .used
        .get(a)
        .copied()
        .unwrap_or(false)
        .then(|| &w.quests.logs[a])
}

/// The dialogue avatar `slot` has open.
pub fn dialogue(w: &ZoneWorld, slot: u16) -> Option<&DialogueView> {
    let a = slot as usize;
    w.avatars
        .used
        .get(a)
        .copied()
        .unwrap_or(false)
        .then(|| &w.quests.dialog[a])
}

/// Avatar `a` is in a dialogue: one is open, and its NPC is still beside them. Walking off closes
/// none, so an open one alone does not say that somebody is talking.
pub(crate) fn talking(w: &ZoneWorld, a: usize) -> bool {
    let v = &w.quests.dialog[a];
    v.is_open()
        && (v.npc == NONE
            || w.npcs.list.get(usize::from(v.npc)).is_some_and(|n| {
                let m = &w.avatars.mv[a];
                rb_sim_math::len2(n.x - m.x, n.z - m.z) <= TALK_RANGE * TALK_RANGE
            }))
}

/// What the journal of avatar `slot` shows beyond its quest slots: `done` has the quests turned
/// in (a repeatable until its reset), `open` those an NPC or an area would hand out now. False
/// when the slot is empty. Reads only; both sets are overwritten.
pub fn journal(w: &ZoneWorld, slot: u16, done: &mut QuestBits, open: &mut QuestBits) -> bool {
    let Some(l) = log(w, slot) else {
        return false;
    };
    *done = l.done;
    let now = now_ms(w);
    for r in l
        .repeats
        .iter()
        .filter(|r| r.quest != NONE && r.available_ms > now)
    {
        done.set(usize::from(r.quest));
    }
    *open = QuestBits::new();
    for &q in &w.quests.givers {
        if engine::refusal(w, usize::from(slot), q).is_none() {
            open.set(usize::from(q));
        }
    }
    true
}

/// The bounty board offers for avatar `slot` (§12.6).
pub fn board(w: &ZoneWorld, slot: u16) -> [Option<Offer>; BOARD_SLOTS] {
    let a = usize::from(slot);
    bounty::offers(w, a).map(|o| o.map(|o| bounty::shown(w, a, o)))
}

/// The offers of the board avatar `slot` stands at (none anywhere else).
pub fn board_here(w: &ZoneWorld, slot: u16) -> [Option<Offer>; BOARD_SLOTS] {
    bounty::offers_here(w, usize::from(slot))
}

/// The bounties avatar `slot` holds, with what the board filled in and the xp they pay now: the offer slot is
/// [`BOARD_SLOTS`].
pub fn bounties_taken(w: &ZoneWorld, slot: u16) -> impl Iterator<Item = Offer> + '_ {
    w.quests(slot)
        .into_iter()
        .flat_map(|log| log.slots.iter())
        .filter(|s| !s.is_free())
        .filter_map(move |s| {
            let bounty = engine::def(w, s.quest)?.bounty?;
            let o = Offer {
                quest: s.quest,
                bounty: bounty.0,
                fill: s.fill,
            };
            Some(bounty::shown(w, usize::from(slot), o))
        })
}

/// The world events of this zone.
pub fn runs(w: &ZoneWorld) -> &[EventRun] {
    &w.quests.runs
}

/// Starts world event `e` now (a `start_event` action, a GM).
pub fn start_event(w: &mut ZoneWorld, e: EventId) -> bool {
    events::start(w, e)
}

/// A world flag of this zone's realm (set by events).
pub fn world_flag(w: &ZoneWorld, flag: u16) -> bool {
    w.quests.world_flags.has(usize::from(flag))
}
