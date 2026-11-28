//! Quest instances (`docs/specs/mmo.md` §12.3, §12.4): escorts walking a content path, puzzles
//! (order, toggle, plates, match, quiz) and defend waves, for one owner (an avatar and its
//! party) or for a zone event. A fixed pool; solutions never leave the server.

use rb_sim_content::events::{PuzzleKind, Solution};
use rb_sim_content::quests::{ESCORT_ALONE_S, MAX_PUZZLE_ELEMENTS, ObjectKind, Objective};
use rb_sim_math::{atan2, len2, sqrt};
use rb_sim_rng::Pcg32;

use crate::zone::state::{AiState, NONE, NpcSlot};
use crate::zone::systems::{may_engage, spawner};
use crate::zone::world::ZoneWorld;

use super::{Ev, QuestEvent, USE_RANGE, areas, engine, note, push, quest_code};

/// Instances per zone (§12.3).
pub const INSTANCES: usize = 64;
/// Escort walking speed (units per second).
pub const ESCORT_SPEED: f32 = 3.2;
/// An escort's hit points per quest level.
pub const ESCORT_HP_PER_LEVEL: f32 = 60.0;
/// A monster this close to an escort, attacking, hurts it.
const ESCORT_REACH: f32 = 2.2;
/// A plate counts an owner standing this close.
const PLATE_R: f32 = 1.2;
/// Seconds between two wave checks.
const WAVE_CHECK: f32 = 0.5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InstanceKind {
    Escort,
    Puzzle,
    Defend,
}

/// One escort, puzzle or defend in progress.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Instance {
    pub used: bool,
    pub kind: InstanceKind,
    /// The avatar it runs for, or [`NONE`] for a zone event.
    pub owner: u16,
    /// The owner's party when the quest shares it (0: the owner alone).
    pub party: u16,
    pub quest: u16,
    /// The owner's slot and the objective.
    pub slot: u8,
    pub obj: u8,
    /// A zone event's run index, or [`NONE`].
    pub run: u16,
    // Escort.
    pub npc: u16,
    pub path: u16,
    pub wp: u8,
    pub x: f32,
    pub z: f32,
    pub follow: f32,
    pub alone: f32,
    pub alone_max: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub lost: bool,
    pub arrived: bool,
    // Puzzle.
    pub puzzle: u16,
    pub step: u8,
    pub len: u8,
    pub bits: u32,
    pub states: [u8; MAX_PUZZLE_ELEMENTS],
    pub answer: [u8; MAX_PUZZLE_ELEMENTS],
    pub timer: f32,
    pub right: u8,
    pub solved: bool,
    // Defend.
    pub wave: u8,
    pub group: u16,
}

impl Instance {
    pub const FREE: Instance = Instance {
        used: false,
        kind: InstanceKind::Puzzle,
        owner: NONE,
        party: 0,
        quest: NONE,
        slot: 0,
        obj: 0,
        run: NONE,
        npc: NONE,
        path: NONE,
        wp: 0,
        x: 0.0,
        z: 0.0,
        follow: 0.0,
        alone: 0.0,
        alone_max: 0.0,
        hp: 0.0,
        max_hp: 0.0,
        lost: false,
        arrived: false,
        puzzle: NONE,
        step: 0,
        len: 0,
        bits: 0,
        states: [0; MAX_PUZZLE_ELEMENTS],
        answer: [0; MAX_PUZZLE_ELEMENTS],
        timer: 0.0,
        right: 0,
        solved: false,
        wave: 0,
        group: NONE,
    };
}

/// Avatar `b` counts as the instance's owner side.
#[inline]
fn member(w: &ZoneWorld, inst: &Instance, b: usize) -> bool {
    if !w.avatars.used[b] || w.avatars.life[b].dead {
        return false;
    }
    if inst.owner == NONE {
        // A zone event's instance: every avatar that joined the run.
        return w
            .quests
            .runs
            .get(usize::from(inst.run))
            .is_some_and(|r| r.joined.has(b));
    }
    usize::from(inst.owner) == b || (inst.party != 0 && w.avatars.party[b] == inst.party)
}

/// Writes `kind` (with `a` the quest or puzzle id) for every member holding the quest, or for
/// the run (`subject` NONE) of a zone event's instance.
fn tell(w: &mut ZoneWorld, i: usize, kind: Ev, id: u16, amount: u32) {
    let inst = w.quests.instances[i];
    if inst.owner == NONE {
        let mut e = QuestEvent::new(kind, NONE, id);
        e.amount = amount;
        e.c = inst.run;
        push(w, e);
        return;
    }
    for b in 0..w.avatars.used.len() {
        if member(w, &inst, b) && w.quests.logs[b].slot_of(inst.quest).is_some() {
            let mut e = QuestEvent::new(kind, b as u16, id);
            e.amount = amount;
            push(w, e);
        }
    }
}

fn alloc(w: &mut ZoneWorld) -> Option<usize> {
    w.quests.instances.iter().position(|i| !i.used)
}

/// The draw of a seeded answer: per owner (its party, else the character) and puzzle.
fn seeded(w: &ZoneWorld, owner: u16, party: u16, puzzle: u16) -> u64 {
    let who = if party != 0 {
        0x5041_5254_0000_0000 | u64::from(party)
    } else if owner != NONE {
        let s = w.quests.logs[usize::from(owner)].seed;
        if s != 0 { s } else { u64::from(owner) }
    } else {
        w.cfg.seed
    };
    who ^ (u64::from(puzzle) << 48)
}

/// Starts the instance of objective `o` of slot `s` of avatar `a` (escort, puzzle, defend).
pub(crate) fn start(w: &mut ZoneWorld, a: usize, s: usize, o: usize, fresh: bool) {
    let slot = w.quests.logs[a].slots[s];
    let Some(d) = engine::def(w, slot.quest) else {
        return;
    };
    let Some(obj) = d
        .stages
        .get(usize::from(slot.stage))
        .and_then(|st| st.objectives.get(o))
    else {
        return;
    };
    let shared = !matches!(d.group, rb_sim_content::quests::Group::Solo);
    let party = if shared { w.avatars.party[a] } else { 0 };
    // A party member already runs this objective: share it.
    if party != 0
        && let Some(i) = w.quests.instances.iter().position(|i| {
            i.used && i.quest == slot.quest && i.party == party && usize::from(i.obj) == o
        })
    {
        w.quests.logs[a].slots[s].instance = i as u16;
        return;
    }
    let Some(i) = alloc(w) else {
        return;
    };
    let mut inst = Instance {
        used: true,
        owner: a as u16,
        party,
        quest: slot.quest,
        slot: s as u8,
        obj: o as u8,
        ..Instance::FREE
    };
    if !init(
        w,
        &mut inst,
        &obj.kind,
        obj.area.map(|ar| ar.0),
        d.level,
        fresh,
    ) {
        return;
    }
    w.quests.instances[i] = inst;
    w.quests.logs[a].slots[s].instance = i as u16;
}

/// Starts objective `o` of a zone event's stage (owner NONE).
pub(crate) fn start_for_run(w: &mut ZoneWorld, run: usize, quest: u16, stage: u8, o: usize) {
    let Some(d) = engine::def(w, quest) else {
        return;
    };
    let Some(obj) = d
        .stages
        .get(usize::from(stage))
        .and_then(|st| st.objectives.get(o))
    else {
        return;
    };
    let Some(i) = alloc(w) else {
        return;
    };
    let mut inst = Instance {
        used: true,
        quest,
        obj: o as u8,
        run: run as u16,
        ..Instance::FREE
    };
    let fallback_area = obj.area.map(|ar| ar.0).or_else(|| {
        let ra = w.quests.runs.get(run)?.area;
        (ra != NONE).then_some(ra)
    });
    if init(w, &mut inst, &obj.kind, fallback_area, d.level, true) {
        w.quests.instances[i] = inst;
    }
}

fn init(
    w: &mut ZoneWorld,
    inst: &mut Instance,
    kind: &'static Objective,
    area: Option<u16>,
    level: u8,
    fresh: bool,
) -> bool {
    match kind {
        Objective::Escort {
            npc,
            path,
            follow_radius,
            alone_s,
        } => {
            let Some(p) = w.db.paths.get(path.index()) else {
                return false;
            };
            let Some(start) = areas::get(w, p.from.0).map(|z| (z.x, z.z)) else {
                return false;
            };
            // The NPC an `on_enter` spawn placed for this owner, else one placed now.
            let found = w.npcs.list.iter().position(|n| {
                n.npc == Some(*npc)
                    && (n.owner == inst.owner || (inst.party != 0 && n.party == inst.party))
            });
            let n = match found {
                Some(n) => n,
                None => {
                    let slot = NpcSlot {
                        npc: Some(*npc),
                        x: start.0,
                        z: start.1,
                        owner: inst.owner,
                        party: inst.party,
                        ..NpcSlot::FREE
                    };
                    match w.npcs.list.iter().position(NpcSlot::is_free) {
                        Some(f) => {
                            w.npcs.list[f] = slot;
                            f
                        }
                        None if w.npcs.list.len() < crate::zone::world::MAX_NPCS => {
                            w.npcs.list.push(slot);
                            w.npcs.list.len() - 1
                        }
                        None => return false,
                    }
                }
            };
            if !fresh {
                w.npcs.list[n].x = start.0;
                w.npcs.list[n].z = start.1;
            }
            inst.kind = InstanceKind::Escort;
            inst.npc = n as u16;
            inst.path = path.0;
            inst.x = w.npcs.list[n].x;
            inst.z = w.npcs.list[n].z;
            inst.follow = *follow_radius;
            inst.alone_max = f32::from(alone_s.unwrap_or(ESCORT_ALONE_S));
            inst.max_hp = ESCORT_HP_PER_LEVEL * f32::from(level.max(1));
            inst.hp = inst.max_hp;
            true
        }
        Objective::Puzzle(p) => {
            let Some(def) = w.db.puzzles.get(p.index()) else {
                return false;
            };
            inst.kind = InstanceKind::Puzzle;
            inst.puzzle = p.0;
            let n = def.elements.len().min(MAX_PUZZLE_ELEMENTS);
            match &def.solution {
                Solution::Fixed(steps) => {
                    let len = steps.len().min(MAX_PUZZLE_ELEMENTS);
                    inst.answer[..len].copy_from_slice(&steps[..len]);
                    inst.len = len as u8;
                }
                Solution::Seeded { len } => {
                    let len = usize::from(*len).min(MAX_PUZZLE_ELEMENTS);
                    let mut rng = Pcg32::new(seeded(w, inst.owner, inst.party, p.0), 0x5155_495a);
                    for k in 0..len {
                        inst.answer[k] = rng.below(n.max(1) as u32) as u8;
                    }
                    if def.kind == PuzzleKind::Match {
                        // One target state per element.
                        for k in 0..n {
                            inst.answer[k] = rng.below(n.max(2) as u32) as u8;
                        }
                        inst.len = n as u8;
                    } else {
                        inst.len = len as u8;
                    }
                }
            }
            true
        }
        Objective::Defend { waves } => {
            let Some(&first) = waves.first() else {
                return false;
            };
            inst.kind = InstanceKind::Defend;
            inst.group = first.0;
            let at = area.and_then(|ar| areas::get(w, ar)).map(|z| (z.x, z.z));
            let Some((x, z)) = at else {
                return false;
            };
            inst.x = x;
            inst.z = z;
            spawn_wave(w, inst, first.index());
            true
        }
        _ => false,
    }
}

fn spawn_wave(w: &mut ZoneWorld, inst: &Instance, group: usize) {
    let level = if inst.owner != NONE {
        w.avatars.sheet[usize::from(inst.owner)].level
    } else {
        w.quests
            .zone
            .and_then(|z| w.db.zones.get(z.index()))
            .map_or(1, |z| z.band[0].max(1))
    };
    spawner::spawn_group_owned(w, group, inst.x, inst.z, level, inst.owner, inst.party);
    // Waves come for the defenders.
    for m in 0..w.monsters.used.len() {
        let info = &w.monsters.info[m];
        if w.monsters.used[m] && info.group == group as u16 && info.personal_to == inst.owner {
            w.monsters.ai[m].provoked = true;
        }
    }
}

/// The slot's stage ended: its instance goes (a party's shared one stays while others use it).
pub(crate) fn end_slot(w: &mut ZoneWorld, a: usize, s: usize) {
    let i = w.quests.logs[a].slots[s].instance;
    w.quests.logs[a].slots[s].instance = NONE;
    if i == NONE {
        return;
    }
    let Some(inst) = w.quests.instances.get(usize::from(i)).copied() else {
        return;
    };
    let shared = (0..w.avatars.used.len()).any(|b| {
        w.avatars.used[b]
            && w.quests.logs[b]
                .slots
                .iter()
                .any(|sl| sl.instance == i && sl.quest == inst.quest)
    });
    if !shared {
        free(w, usize::from(i));
    }
}

fn free(w: &mut ZoneWorld, i: usize) {
    let inst = w.quests.instances[i];
    if inst.kind == InstanceKind::Escort
        && let Some(n) = w.npcs.list.get_mut(usize::from(inst.npc))
        && n.owner == inst.owner
        && n.owner != NONE
    {
        *n = NpcSlot::FREE;
    }
    w.quests.instances[i] = Instance::FREE;
}

/// Ends every instance of `owner` (it left the zone).
pub(crate) fn forget_owner(w: &mut ZoneWorld, owner: u16) {
    for i in 0..w.quests.instances.len() {
        if w.quests.instances[i].used && w.quests.instances[i].owner == owner {
            free(w, i);
        }
    }
}

/// Ends the instances of zone event run `run`.
pub(crate) fn end_run(w: &mut ZoneWorld, run: usize) {
    for i in 0..w.quests.instances.len() {
        let inst = &w.quests.instances[i];
        if inst.used && inst.owner == NONE && usize::from(inst.run) == run {
            free(w, i);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Per tick

pub(crate) fn run(w: &mut ZoneWorld) {
    for i in 0..w.quests.instances.len() {
        if !w.quests.instances[i].used {
            continue;
        }
        match w.quests.instances[i].kind {
            InstanceKind::Escort => escort(w, i),
            InstanceKind::Puzzle => puzzle_tick(w, i),
            InstanceKind::Defend => defend(w, i),
        }
    }
}

/// The point the escort walks to: waypoint `wp` of its path, then the path's end area.
fn waypoint(w: &ZoneWorld, inst: &Instance) -> Option<(f32, f32, bool)> {
    let p = w.db.paths.get(usize::from(inst.path))?;
    let from = areas::get(w, p.from.0)?;
    if let Some(pt) = p.points.get(usize::from(inst.wp)) {
        return Some((from.x + pt[0], from.z + pt[1], false));
    }
    let to = areas::get(w, p.to.0)?;
    Some((to.x, to.z, true))
}

fn escort(w: &mut ZoneWorld, i: usize) {
    let dt = w.dt;
    let inst = w.quests.instances[i];
    if inst.lost || inst.arrived {
        return;
    }
    let follow2 = inst.follow * inst.follow;
    let near = (0..w.avatars.used.len()).any(|b| {
        member(w, &inst, b) && {
            let v = &w.avatars.mv[b];
            len2(v.x - inst.x, v.z - inst.z) <= follow2
        }
    });
    // Attacking monsters next to it hurt it.
    let mut hurt = 0.0;
    for m in 0..w.monsters.used.len() {
        if !w.monsters.used[m] || w.monsters.life[m].dead {
            continue;
        }
        let owner = usize::from(inst.owner);
        if inst.owner != NONE && !may_engage(w, m, owner) {
            continue;
        }
        let p = &w.monsters.pos[m];
        let busy = matches!(w.monsters.ai[m].state, AiState::Attack | AiState::Chase);
        if busy && len2(p.x - inst.x, p.z - inst.z) <= ESCORT_REACH * ESCORT_REACH {
            hurt += w.monsters.info[m].atk * dt;
        }
    }
    let mut next = inst;
    next.hp -= hurt;
    if next.hp <= 0.0 {
        next.hp = 0.0;
        next.lost = true;
    }
    if near {
        next.alone = 0.0;
        if let Some((tx, tz, last)) = waypoint(w, &inst) {
            let (dx, dz) = (tx - inst.x, tz - inst.z);
            let d = sqrt(len2(dx, dz));
            let step = ESCORT_SPEED * dt;
            if d <= step.max(0.05) {
                next.x = tx;
                next.z = tz;
                if last {
                    next.arrived = true;
                } else {
                    ambush(w, &inst);
                    next.wp = inst.wp.saturating_add(1);
                }
            } else {
                next.x = inst.x + dx / d * step;
                next.z = inst.z + dz / d * step;
            }
            if let Some(n) = w.npcs.list.get_mut(usize::from(inst.npc)) {
                n.x = next.x;
                n.z = next.z;
                if d > 0.01 {
                    n.yaw = atan2(dx, -dz);
                }
            }
        }
    } else {
        next.alone += dt;
        if next.alone >= next.alone_max {
            next.lost = true;
        }
    }
    w.quests.instances[i] = next;
    if next.arrived {
        tell(w, i, Ev::EscortArrived, inst.quest, 1);
    }
    if next.lost && inst.owner != NONE {
        // `fail_if: escort_lost` fails it at the next second; touch the slots now.
        for b in 0..w.avatars.used.len() {
            if member(w, &inst, b) {
                engine::touch_all(w, b);
            }
        }
    }
}

/// The ambush groups of the waypoint the escort reached.
fn ambush(w: &mut ZoneWorld, inst: &Instance) {
    let Some(p) = w.db.paths.get(usize::from(inst.path)) else {
        return;
    };
    for (wp, group) in &p.ambush {
        if *wp == inst.wp {
            let level = if inst.owner != NONE {
                w.avatars.sheet[usize::from(inst.owner)].level
            } else {
                1
            };
            spawner::spawn_group_owned(
                w,
                group.index(),
                inst.x,
                inst.z,
                level,
                inst.owner,
                inst.party,
            );
        }
    }
}

/// Element `k` of the puzzle, in world coordinates.
fn element_at(w: &ZoneWorld, puzzle: u16, k: usize) -> Option<(f32, f32)> {
    let def = w.db.puzzles.get(usize::from(puzzle))?;
    let at = def.elements.get(k)?.at;
    let c = areas::get(w, def.area.0)?;
    Some((c.x + at[0], c.z + at[1]))
}

/// The element a member stands on (plates, quiz), as a bit mask.
fn occupied(w: &ZoneWorld, inst: &Instance) -> u32 {
    let Some(def) = w.db.puzzles.get(usize::from(inst.puzzle)) else {
        return 0;
    };
    let mut mask = 0u32;
    for k in 0..def.elements.len().min(MAX_PUZZLE_ELEMENTS) {
        let Some((x, z)) = element_at(w, inst.puzzle, k) else {
            continue;
        };
        if (0..w.avatars.used.len()).any(|b| {
            member(w, inst, b) && {
                let v = &w.avatars.mv[b];
                len2(v.x - x, v.z - z) <= PLATE_R * PLATE_R
            }
        }) {
            mask |= 1 << k;
        }
    }
    mask
}

fn answer_mask(inst: &Instance) -> u32 {
    let mut m = 0u32;
    for k in 0..usize::from(inst.len) {
        m |= 1 << (inst.answer[k] as u32 % 32);
    }
    m
}

fn solve(w: &mut ZoneWorld, i: usize, amount: u32) {
    let inst = w.quests.instances[i];
    if inst.solved {
        return;
    }
    w.quests.instances[i].solved = true;
    tell(w, i, Ev::PuzzleSolved, inst.puzzle, amount);
}

fn puzzle_tick(w: &mut ZoneWorld, i: usize) {
    let inst = w.quests.instances[i];
    if inst.solved {
        return;
    }
    let Some(def) = w.db.puzzles.get(usize::from(inst.puzzle)) else {
        return;
    };
    match def.kind {
        PuzzleKind::Plates => {
            if occupied(w, &inst) == answer_mask(&inst) && inst.len > 0 {
                solve(w, i, 1);
            }
        }
        PuzzleKind::Quiz => {
            let bell = f32::from(def.bell_s.max(1));
            let t = inst.timer + w.dt;
            if t < bell {
                w.quests.instances[i].timer = t;
                return;
            }
            w.quests.instances[i].timer = 0.0;
            let want = inst.answer[usize::from(inst.step)] as usize;
            let Some((x, z)) = element_at(w, inst.puzzle, want) else {
                return;
            };
            // Every member answers for itself: on the right circle when the bell rings.
            let mut right = 0u32;
            for b in 0..w.avatars.used.len() {
                if !member(w, &inst, b) {
                    continue;
                }
                let v = &w.avatars.mv[b];
                if len2(v.x - x, v.z - z) <= PLATE_R * PLATE_R {
                    right += 1;
                    if inst.owner == NONE {
                        super::events::score(
                            w,
                            usize::from(inst.run),
                            b,
                            rb_sim_content::events::ScoreOn::Objective,
                            1.0,
                        );
                    }
                }
            }
            let ok = right > 0;
            let step = inst.step + 1;
            w.quests.instances[i].step = step;
            if ok {
                w.quests.instances[i].right = inst.right.saturating_add(1);
            }
            note(
                w,
                inst.owner,
                quest_code::PUZZLE,
                inst.quest,
                u16::from(inst.step),
                u32::from(ok),
            );
            if step >= inst.len {
                let r = u32::from(w.quests.instances[i].right);
                solve(w, i, r);
            }
        }
        PuzzleKind::Order | PuzzleKind::Toggle | PuzzleKind::Match => {}
    }
}

/// `Use`: an owner pressed a puzzle element in reach.
pub(crate) fn use_object(w: &mut ZoneWorld, a: usize, object: ObjectKind, element: u8) {
    if element == 0xFF {
        return;
    }
    let k = usize::from(element);
    let (ax, az) = (w.avatars.mv[a].x, w.avatars.mv[a].z);
    for i in 0..w.quests.instances.len() {
        let inst = w.quests.instances[i];
        if !inst.used || inst.kind != InstanceKind::Puzzle || inst.solved || !member(w, &inst, a) {
            continue;
        }
        let Some(def) = w.db.puzzles.get(usize::from(inst.puzzle)) else {
            continue;
        };
        if def.elements.get(k).is_none_or(|e| e.object != object) {
            continue;
        }
        let Some((x, z)) = element_at(w, inst.puzzle, k) else {
            continue;
        };
        if len2(ax - x, az - z) > USE_RANGE * USE_RANGE {
            continue;
        }
        let p = &mut w.quests.instances[i];
        let (right, done) = match def.kind {
            PuzzleKind::Order => {
                let right = p.answer[usize::from(p.step)] == element;
                if right {
                    p.step += 1;
                } else if def.reset_on_fail {
                    p.step = 0;
                }
                (right, p.step >= p.len)
            }
            PuzzleKind::Toggle => {
                p.bits ^= 1 << k;
                let want = answer_mask(p);
                (true, p.bits == want)
            }
            PuzzleKind::Match => {
                let n = def.elements.len().clamp(2, MAX_PUZZLE_ELEMENTS) as u8;
                p.states[k] = (p.states[k] + 1) % n;
                let len = usize::from(p.len);
                (true, (0..len).all(|e| p.states[e] == p.answer[e]))
            }
            PuzzleKind::Plates | PuzzleKind::Quiz => continue,
        };
        let step = u16::from(p.step);
        note(
            w,
            a as u16,
            quest_code::PUZZLE,
            inst.quest,
            step,
            u32::from(right),
        );
        if done {
            solve(w, i, 1);
        }
    }
}

fn defend(w: &mut ZoneWorld, i: usize) {
    let inst = w.quests.instances[i];
    if inst.group == NONE {
        return;
    }
    let t = inst.timer + w.dt;
    if t < WAVE_CHECK {
        w.quests.instances[i].timer = t;
        return;
    }
    w.quests.instances[i].timer = 0.0;
    let alive = (0..w.monsters.used.len()).any(|m| {
        let info = &w.monsters.info[m];
        w.monsters.used[m]
            && !w.monsters.life[m].dead
            && info.group == inst.group
            && info.personal_to == inst.owner
    });
    if alive {
        return;
    }
    let waves = engine::def(w, inst.quest)
        .and_then(|d| {
            let stage = if inst.owner != NONE {
                w.quests.logs[usize::from(inst.owner)].slots[usize::from(inst.slot)].stage
            } else {
                w.quests
                    .runs
                    .get(usize::from(inst.run))
                    .map_or(0, |r| r.stage)
            };
            d.stages.get(usize::from(stage))
        })
        .and_then(|st| st.objectives.get(usize::from(inst.obj)))
        .and_then(|o| match &o.kind {
            Objective::Defend { waves } => Some(waves),
            _ => None,
        });
    tell(w, i, Ev::WaveCleared, inst.quest, 1);
    let next = usize::from(inst.wave) + 1;
    match waves.and_then(|ws| ws.get(next)) {
        Some(g) => {
            w.quests.instances[i].wave = next as u8;
            w.quests.instances[i].group = g.0;
            let inst = w.quests.instances[i];
            spawn_wave(w, &inst, g.index());
        }
        None => w.quests.instances[i].group = NONE,
    }
}
