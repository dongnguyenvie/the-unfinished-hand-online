//! House wars and territory (`docs/specs/mmo.md` §15.7, P28): the second half of a P23 world
//! event with `war` set. While its run is on, every member of the run (a house, a level inside
//! the territory's window) fights under the `war` policy, capture points and kills score for the
//! member's house, and this channel's house scores are what the room reports. The API sums the
//! channels and decides who takes the territory; the sim only ever holds the owner it is told.
//! Heap-free: everything here is fixed size.

use rb_sim_content::events::{ScoreOn, WarDef};
use rb_sim_content::ids::ZoneId;
use rb_sim_content::world::{HOUSES, MAX_HOOKS};
use rb_sim_math::len2;

use crate::zone::state::NONE;
use crate::zone::systems::status;
use crate::zone::systems::zones::walkable_near;
use crate::zone::terrain::ZONE_HALF;
use crate::zone::world::ZoneWorld;

use super::{events, note, now_ms, quest_code};

/// No house: an unheld point or territory, a character not sorted yet.
pub const NO_HOUSE: u8 = 0xFF;
/// Victims remembered for the kill window.
const VICTIMS: usize = 64;
/// Seconds a holding status lasts without a refresh (refreshed every second).
const HOLDING_S: f32 = 3.0;

/// A capture point.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Hook {
    pub x: f32,
    pub z: f32,
    /// The house whose colour it carries, or [`NO_HOUSE`].
    pub owner: u8,
    /// The avatar capturing it, or [`NONE`].
    pub capturer: u16,
    /// Seconds left of that capture.
    pub left: f32,
    /// When the owner took it.
    taken_ms: u64,
    /// When a capture of it last scored (0: never).
    scored_ms: u64,
    /// Seconds the owner has held it toward the next minute.
    held_s: u16,
}

impl Hook {
    const EMPTY: Self = Self {
        x: 0.0,
        z: 0.0,
        owner: NO_HOUSE,
        capturer: NONE,
        left: 0.0,
        taken_ms: 0,
        scored_ms: 0,
        held_s: 0,
    };
}

/// What this channel knows of the war, for the room to report (§15.7).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WarReport {
    /// The `EventId` of the war.
    pub event: u16,
    /// The war's start minute (unix ms / 60 000): the same on every channel of the zone.
    pub key: u32,
    pub ends_ms: u64,
    /// This channel's score per house.
    pub score: [u32; HOUSES],
    /// The war has ended here.
    pub over: bool,
    /// Changes with every change of the other fields.
    pub version: u32,
}

#[derive(Clone, Copy, Debug)]
struct Victim {
    key: u64,
    until_ms: u64,
}

/// The territory of this zone and the war on it.
#[derive(Clone, Debug)]
pub(crate) struct WarState {
    hooks: [Hook; MAX_HOOKS],
    hook_count: u8,
    /// Levels that join this territory's war.
    window: [u8; 2],
    /// The house holding the territory, or [`NO_HOUSE`].
    pub(crate) owner: u8,
    /// Index of the war's run, or [`NONE`] when no war is on.
    run: u16,
    report: Option<WarReport>,
    victims: [Victim; VICTIMS],
    next_victim: u8,
}

impl WarState {
    pub(crate) const fn new() -> Self {
        Self {
            hooks: [Hook::EMPTY; MAX_HOOKS],
            hook_count: 0,
            window: [0, 0],
            owner: NO_HOUSE,
            run: NONE,
            report: None,
            victims: [Victim {
                key: 0,
                until_ms: 0,
            }; VICTIMS],
            next_victim: 0,
        }
    }
}

/// Places the capture points of `zone` (none when it is no territory).
pub(crate) fn set_zone(w: &mut ZoneWorld, zone: ZoneId) {
    let mut s = WarState::new();
    s.owner = w.quests.war.owner;
    if let Some(t) =
        w.db.zones
            .get(zone.index())
            .and_then(|z| z.territory.as_ref())
    {
        s.window = t.window;
        let (ox, oz) = w.terrain.origin();
        let (cx, cz) = ((ox + ZONE_HALF) as f32, (oz + ZONE_HALF) as f32);
        for (h, at) in s.hooks.iter_mut().zip(&t.hooks) {
            (h.x, h.z) = walkable_near(&w.terrain, cx + at[0], cz + at[1]);
            s.hook_count += 1;
        }
    }
    w.quests.war = s;
}

/// The house of avatar `a` as an index, or [`NO_HOUSE`].
#[inline]
pub(crate) fn house(w: &ZoneWorld, a: usize) -> u8 {
    w.quests
        .logs
        .get(a)
        .map(|l| l.house)
        .filter(|h| usize::from(*h) < HOUSES)
        .map_or(NO_HOUSE, |h| h as u8)
}

fn rules(w: &ZoneWorld) -> Option<(usize, WarDef)> {
    let r = usize::from(w.quests.war.run);
    let run = w.quests.runs.get(r)?;
    let def = w.db.events.get(usize::from(run.event))?.war?;
    Some((r, def))
}

/// Avatar `a` may join this territory's war: a house, and a level inside the window.
pub(crate) fn may_join(w: &ZoneWorld, a: usize) -> bool {
    let [min, max] = w.quests.war.window;
    let level = w.avatars.sheet[a].level;
    house(w, a) != NO_HOUSE && level >= min && level <= max
}

/// Avatar `a` fights in the war: it is a member of the run (§15.4 `war`).
#[inline]
pub(crate) fn fighting(w: &ZoneWorld, a: usize) -> bool {
    w.quests
        .runs
        .get(usize::from(w.quests.war.run))
        .is_some_and(|r| r.running && r.joined.has(a))
        && house(w, a) != NO_HOUSE
}

fn add_score(w: &mut ZoneWorld, house: u8, pts: u16) {
    if let Some(r) = &mut w.quests.war.report
        && let Some(s) = r.score.get_mut(usize::from(house))
        && pts > 0
    {
        *s = s.saturating_add(u32::from(pts));
        r.version = r.version.wrapping_add(1);
    }
}

/// Run `r` of a war event began (as of `started_ms`): fresh points, no score.
pub(crate) fn begin(w: &mut ZoneWorld, r: usize, started_ms: u64, ends_ms: u64) {
    let event = w.quests.runs[r].event;
    let version = w.quests.war.report.map_or(0, |p| p.version);
    for h in &mut w.quests.war.hooks {
        *h = Hook {
            x: h.x,
            z: h.z,
            ..Hook::EMPTY
        };
    }
    w.quests.war.victims.fill(Victim {
        key: 0,
        until_ms: 0,
    });
    w.quests.war.run = r as u16;
    w.quests.war.report = Some(WarReport {
        event,
        key: (started_ms / 60_000) as u32,
        ends_ms,
        score: [0; HOUSES],
        over: false,
        version: version.wrapping_add(1),
    });
}

/// The war ends: one house holding every point scores for it, and the report is final.
pub(crate) fn end(w: &mut ZoneWorld, r: usize) {
    if usize::from(w.quests.war.run) != r {
        return;
    }
    let n = usize::from(w.quests.war.hook_count);
    if let Some((_, def)) = rules(w)
        && n > 0
    {
        let first = w.quests.war.hooks[0].owner;
        if first != NO_HOUSE && w.quests.war.hooks[..n].iter().all(|h| h.owner == first) {
            add_score(w, first, def.full_pts);
        }
    }
    if let Some(p) = &mut w.quests.war.report {
        p.over = true;
        p.version = p.version.wrapping_add(1);
    }
    for h in &mut w.quests.war.hooks {
        h.owner = NO_HOUSE;
        h.capturer = NONE;
    }
    w.quests.war.run = NONE;
}

/// Avatar `a` interacted with the point it stands at: its capture starts.
pub(crate) fn use_point(w: &mut ZoneWorld, a: usize) {
    let Some((r, def)) = rules(w) else {
        return;
    };
    if !fighting(w, a) {
        return;
    }
    let mine = house(w, a);
    let (x, z) = (w.avatars.mv[a].x, w.avatars.mv[a].z);
    let n = usize::from(w.quests.war.hook_count);
    let Some(i) = w.quests.war.hooks[..n]
        .iter()
        .position(|h| len2(h.x - x, h.z - z) <= def.radius * def.radius)
    else {
        return;
    };
    let h = w.quests.war.hooks[i];
    if h.owner == mine || h.capturer == a as u16 {
        return;
    }
    // One capture per avatar.
    damaged(w, a);
    let h = &mut w.quests.war.hooks[i];
    h.capturer = a as u16;
    h.left = f32::from(def.capture_s);
    let quest = w.quests.runs[r].quest;
    note(w, a as u16, quest_code::CAPTURE, quest, i as u16, 0);
}

/// A hit breaks the captures of avatar `a`.
pub(crate) fn damaged(w: &mut ZoneWorld, a: usize) {
    for h in &mut w.quests.war.hooks {
        if h.capturer == a as u16 {
            h.capturer = NONE;
            h.left = 0.0;
        }
    }
}

/// Every tick: the captures under way.
pub(crate) fn tick(w: &mut ZoneWorld) {
    let Some((r, def)) = rules(w) else {
        return;
    };
    for i in 0..usize::from(w.quests.war.hook_count) {
        let h = w.quests.war.hooks[i];
        let a = usize::from(h.capturer);
        if h.capturer == NONE {
            continue;
        }
        let stands = fighting(w, a)
            && w.avatars.used[a]
            && !w.avatars.life[a].dead
            && house(w, a) != h.owner
            && len2(h.x - w.avatars.mv[a].x, h.z - w.avatars.mv[a].z) <= def.radius * def.radius;
        if !stands {
            w.quests.war.hooks[i].capturer = NONE;
            continue;
        }
        w.quests.war.hooks[i].left -= w.dt;
        if w.quests.war.hooks[i].left <= 0.0 {
            take(w, r, i, a, def);
        }
    }
}

/// Point `i` takes the colour of avatar `a`'s house. The capture scores only when the point was
/// not just taken and has not scored lately, so two houses cannot farm it between them.
fn take(w: &mut ZoneWorld, r: usize, i: usize, a: usize, def: WarDef) {
    let now = now_ms(w);
    let mine = house(w, a);
    let h = w.quests.war.hooks[i];
    let settled = h.owner == NO_HOUSE || now >= h.taken_ms + u64::from(def.retake_s) * 1000;
    let rested = h.scored_ms == 0 || now >= h.scored_ms + u64::from(def.cooldown_s) * 1000;
    let counts = settled && rested;
    w.quests.war.hooks[i] = Hook {
        owner: mine,
        capturer: NONE,
        left: 0.0,
        taken_ms: now,
        scored_ms: if counts { now.max(1) } else { h.scored_ms },
        held_s: 0,
        ..h
    };
    if counts {
        add_score(w, mine, def.capture_pts);
        events::score(w, r, a, ScoreOn::Capture, 1.0);
    }
    let quest = w.quests.runs[r].quest;
    note(
        w,
        a as u16,
        quest_code::CAPTURED,
        quest,
        i as u16,
        u32::from(counts),
    );
}

/// A second of a running war: each point held a full minute scores for its house, and for the
/// members of that house standing at it.
pub(crate) fn second(w: &mut ZoneWorld) {
    let Some((r, def)) = rules(w) else {
        return;
    };
    for i in 0..usize::from(w.quests.war.hook_count) {
        let h = &mut w.quests.war.hooks[i];
        if h.owner == NO_HOUSE {
            continue;
        }
        h.held_s += 1;
        if h.held_s < 60 {
            continue;
        }
        h.held_s = 0;
        let h = *h;
        add_score(w, h.owner, def.hold_pts);
        for a in 0..w.avatars.used.len() {
            if w.avatars.used[a]
                && !w.avatars.life[a].dead
                && fighting(w, a)
                && house(w, a) == h.owner
                && len2(h.x - w.avatars.mv[a].x, h.z - w.avatars.mv[a].z) <= def.radius * def.radius
            {
                events::score(w, r, a, ScoreOn::Defend, 1.0);
            }
        }
    }
}

/// Avatar `a` felled avatar `b` in the war. True when it scores: members of two houses, and `b`
/// was not already a scoring victim inside the window.
pub(crate) fn kill(w: &mut ZoneWorld, a: usize, b: usize) -> bool {
    let Some((r, def)) = rules(w) else {
        return false;
    };
    if !fighting(w, a) || !fighting(w, b) || house(w, a) == house(w, b) {
        return false;
    }
    let now = now_ms(w);
    // The character, so a relog does not reset the window; the slot where there is no key.
    let key = match w.pvp.key_of(b) {
        0 => b as u64 + 1,
        k => k,
    };
    if w.quests
        .war
        .victims
        .iter()
        .any(|v| v.key == key && now < v.until_ms)
    {
        return false;
    }
    let i = usize::from(w.quests.war.next_victim) % VICTIMS;
    w.quests.war.victims[i] = Victim {
        key,
        until_ms: now + u64::from(def.victim_s) * 1000,
    };
    w.quests.war.next_victim = ((i + 1) % VICTIMS) as u8;
    add_score(w, house(w, a), def.kill_pts);
    events::score(w, r, a, ScoreOn::PlayerKill, 1.0);
    true
}

/// Once a second: members of the holding house carry its status while they are in the territory.
pub(crate) fn holding(w: &mut ZoneWorld) {
    let owner = w.quests.war.owner;
    let Some(status) = w.db.houses.get(usize::from(owner)).map(|h| h.holding) else {
        return;
    };
    if w.quests.war.hook_count == 0 {
        return;
    }
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] || w.avatars.life[a].dead || house(w, a) != owner {
            continue;
        }
        // A refresh keeps the stats as they are: only a new status recompiles the build.
        match w.avatars.statuses[a].find_mut(status) {
            Some(s) => s.left = HOLDING_S,
            None => status::apply_avatar(w, a, status, HOLDING_S, 1.0, 1),
        }
    }
}

/// The report of the war running or just over here.
pub(crate) fn report(w: &ZoneWorld) -> Option<WarReport> {
    w.quests.war.report
}

/// The capture points of this territory.
pub(crate) fn points(w: &ZoneWorld) -> &[Hook] {
    &w.quests.war.hooks[..usize::from(w.quests.war.hook_count)]
}

/// Hash of the war state (§8.5).
pub(crate) fn hash_state(h: &mut crate::StateHasher, w: &ZoneWorld) {
    let s = &w.quests.war;
    h.u32(u32::from(s.owner) | u32::from(s.run) << 8);
    for p in &s.hooks {
        h.u32(u32::from(p.owner) | u32::from(p.capturer) << 8);
        h.f32(p.left);
    }
    if let Some(r) = s.report {
        for v in r.score {
            h.u32(v);
        }
    }
}

#[cfg(test)]
mod tests;
