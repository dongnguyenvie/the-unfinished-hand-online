//! Tethers (`docs/specs/mmo.md` §15.14, issue #403): a line from an avatar to a foe, or to a
//! companion of its own. A `tether` skill lays it, with one of three rules ([`rule`]): the two ends
//! **share** every blow (Back to Back), a foe is **dragged** by walking away from it (The Lead, The
//! Whole String), and a player is **slowed** while held, through [`riders`] and never moved. It ends
//! when it is stretched past `tetherBreak`, after `duration`, when its `drain` cannot be paid, and
//! with either end.
//!
//! On a held foe: `setOn` turns it on its neighbours (the `miraged` status), `tetherLeap` leaps to
//! it, `onTether` centres a skill on it, `on_tether_hit` gives resource for striking it, and
//! `tetherAlly` and `tetherSplash` make it count as a companion (Bonded Hand). The rest are what
//! upgrade forks change of these (`content/README.md`); none of them moves or turns a player.
//!
//! Each avatar holds at most [`LEADS`] foes and one shared line. No allocation: every list is sized
//! in `ZoneWorld::new`.

use rb_sim_content::combat::{Behavior, SkillDef};
use rb_sim_content::common::{Element, SkillCategory};
use rb_sim_content::ids::SkillId;
use rb_sim_math::{len2, sqrt};

use crate::StateHasher;
use crate::rpg::build::CompiledParams;
use crate::rpg::stats::StatId;
use crate::zone::state::{AiState, MonsterRef, NONE};
use crate::zone::systems::movement::AVATAR_RADIUS;
use crate::zone::systems::skills::{Aim, CastCtx, foe, ticks};
use crate::zone::systems::{
    behaviors, combat, monster_ref_live, pets, placed, pvp, resource, riders, status, zones,
};
use crate::zone::world::{
    MAX_MONSTERS, ZoneEvent, ZoneEventKind, ZoneWorld, event_flags, pack_sign,
};

/// Foes one avatar can hold at once, whatever `tetherCount` says.
pub const LEADS: usize = 5;
/// A line is told again this often, for who came near since and for a frame that was lost.
pub const RETELL_S: f32 = 2.0;
/// The `ticks left` of a line without a `duration`.
pub const NO_END: u16 = u16::MAX;

/// What a line does: the `tether` parameter, and the rule on the wire.
pub mod rule {
    /// Every blow on either end is split between them while they are within `tetherNear`.
    pub const SHARE: u8 = 1;
    /// The foe is dragged when the holder walks away. A player is slowed instead.
    pub const DRAG: u8 = 2;
    /// Players only: slowed while held.
    pub const SLOW: u8 = 3;
}

/// What the far end of a line is, on the wire.
pub mod end_kind {
    pub const MONSTER: u8 = 0;
    pub const AVATAR: u8 = 1;
    pub const PET: u8 = 2;
}

/// How far from the aim point a single line looks for a foe when the one aimed at will not do.
const SEEK: f32 = 4.0;
/// A foe may be this much farther than the skill's `range` when it is hooked.
const REACH_SLACK: f32 = 0.5;
/// The shortest a dragged line is, without `tetherSlack`.
const SLACK: f32 = 3.0;
/// How fast a foe is dragged, in metres a second, without `tetherPull`.
const PULL: f32 = 8.0;
const PULL_MAX: f32 = 16.0;
/// An elite is dragged at this share of the speed.
const ELITE_PULL: f32 = 0.5;
/// The slow of a held player is given this often, and lasts this long.
const SLOW_EVERY_S: f32 = 0.25;
const SLOW_S: f32 = 0.5;
/// Shared blows: within this, and this share goes to the other end.
const NEAR: f32 = 4.0;
const SHARE: f32 = 0.5;
/// Seconds before a foe can be set on its neighbours again, without `setOnEvery`.
const SET_ON_EVERY: f32 = 10.0;
/// A turned foe goes for a neighbour this near; a boss with nobody this near is alone.
pub const TURN_SEEK: f32 = 6.0;
/// `setOnPack`: how near the held foe the pack is looked for without `setOnPackRange`.
const PACK_RANGE: f32 = 5.0;
/// The most foes `setOnPack` and `tetherGather` reach.
const PACK_MOST: usize = 8;
/// `tetherHit`: a foe is bumped this often, a caster bumps this many a second without
/// `tetherHitMax`, and this much room between two bodies counts.
const BUMP_EVERY_S: f32 = 1.0;
const BUMPS: f32 = 5.0;
const BUMP_ROOM: f32 = 0.3;
/// `tetherGather`: the foes it pulls without `tetherGatherMax`.
const GATHERS: f32 = 5.0;
/// The ring `tetherTangle` draws where the held foes meet.
const TANGLE_RING: f32 = 1.5;
/// `tetherSplash`: how far from the held foe, and how many.
const SPLASH_RANGE: f32 = 3.0;
const SPLASH_FOES: usize = 4;
const SPLASH_MOST: usize = 8;

/// The two cords of an avatar: the foes it holds, and the line it shares.
const HELD: usize = 0;
const SHARED: usize = 1;
/// The number of the shared line on the wire, after the leads.
const SHARED_NUMBER: usize = LEADS;

/// The far end of a line.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tied {
    Monster(MonsterRef),
    Avatar(u16),
    /// A companion by its pool slot and that slot's generation.
    Pet(u16, u16),
}

#[derive(Clone, Copy, Debug)]
struct Link {
    end: Tied,
    /// A dragged foe is not pulled while it is within this.
    length: f32,
    /// The tick a held player is slowed again.
    slow_at: u64,
    told: u64,
}

/// The lines one cast laid; the shared line has one.
#[derive(Clone, Copy, Debug)]
struct Cord {
    ctx: CastCtx,
    /// The tick it ends; `u64::MAX` without a `duration`.
    until: u64,
    links: [Option<Link>; LEADS],
}

/// What a monster slot remembers of the tethers.
#[derive(Clone, Copy, Debug, Default)]
struct Turn {
    generation: u16,
    /// Turned until this tick, by avatar `by`, on `at`.
    until: u64,
    /// The tick it can be turned again.
    ready: u64,
    by: u16,
    at: Option<MonsterRef>,
    /// `tetherKeepTurn` already made this turn longer.
    longer: bool,
    /// `setOnSnap`: the line of `by` to it snaps when the turn ends.
    snaps: bool,
    /// The tick a dragged foe may bump it again (`tetherHit`).
    bump: u64,
}

/// The lines of a zone.
#[derive(Clone, Debug)]
pub(crate) struct Tethers {
    cords: Vec<[Option<Cord>; 2]>,
    live: u32,
    /// By monster slot.
    turns: Vec<Turn>,
    /// The tick `on_tether_hit` gives again, by avatar.
    gain_ready: Vec<u64>,
    /// `(the tick a second began, the bumps in it)`, by avatar.
    bumps: Vec<(u64, u32)>,
    /// Ends cut between two ticks (an avatar left), told in the next.
    gone: Vec<ZoneEvent>,
    /// A shared part is on its way to the other end: it is not split again.
    passing: bool,
}

impl Tethers {
    pub(crate) fn new(max_avatars: usize) -> Self {
        Self {
            cords: vec![[None; 2]; max_avatars],
            live: 0,
            turns: vec![Turn::default(); MAX_MONSTERS],
            gain_ready: vec![0; max_avatars],
            bumps: vec![(0, 0); max_avatars],
            gone: Vec::with_capacity(max_avatars * (LEADS + 1)),
            passing: false,
        }
    }

    pub(crate) fn hash(&self, h: &mut StateHasher) {
        for (a, cords) in self.cords.iter().enumerate() {
            for (c, cord) in cords.iter().enumerate() {
                let Some(cord) = cord else {
                    continue;
                };
                h.u32(a as u32);
                h.u32(c as u32);
                h.u64(cord.until);
                for l in cord.links.iter().flatten() {
                    let (id, generation, kind) = wire(l.end);
                    h.u32(u32::from(id) | u32::from(generation) << 16);
                    h.u32(u32::from(kind));
                    h.f32(l.length);
                    h.u64(l.slow_at);
                }
            }
            if self.gain_ready[a] != 0 {
                h.u64(self.gain_ready[a]);
            }
            if self.bumps[a].0 != 0 {
                h.u64(self.bumps[a].0);
                h.u32(self.bumps[a].1);
            }
        }
        for (m, t) in self.turns.iter().enumerate() {
            if t.ready != 0 || t.bump != 0 {
                h.u32(m as u32);
                h.u64(t.until);
                h.u64(t.ready);
                h.u64(t.bump);
                h.u32(u32::from(t.longer) | u32::from(t.snaps) << 1 | u32::from(t.by) << 2);
            }
        }
    }
}

impl ZoneWorld {
    /// The far ends of the lines avatar `slot` holds: its foes, then the one it shares with.
    pub fn tethered(&self, slot: u16) -> impl Iterator<Item = Tied> + '_ {
        self.skills
            .tethers
            .cords
            .get(usize::from(slot))
            .into_iter()
            .flatten()
            .flatten()
            .flat_map(|c| c.links.iter().flatten().map(|l| l.end))
    }
}

fn wire(end: Tied) -> (u16, u16, u8) {
    match end {
        Tied::Monster(m) => (m.slot, m.generation, end_kind::MONSTER),
        Tied::Avatar(b) => (b, 0, end_kind::AVATAR),
        Tied::Pet(p, generation) => (p, generation, end_kind::PET),
    }
}

/// Where the live end `end` stands and the radius of its body.
fn at(w: &ZoneWorld, end: Tied) -> Option<(f32, f32, f32)> {
    match end {
        Tied::Monster(m) => monster_ref_live(w, m).then(|| {
            let p = &w.monsters.pos[usize::from(m.slot)];
            (p.x, p.z, w.monsters.info[usize::from(m.slot)].radius)
        }),
        Tied::Avatar(b) => {
            let b = usize::from(b);
            (w.avatars.used[b] && !w.avatars.life[b].dead).then(|| {
                let mv = &w.avatars.mv[b];
                (mv.x, mv.z, AVATAR_RADIUS)
            })
        }
        Tied::Pet(p, generation) => w
            .pets
            .get(usize::from(p))
            .filter(|x| x.live() && x.generation == generation)
            .map(|x| (x.x, x.z, x.radius)),
    }
}

/// The way from avatar `a` to the edge of a body of `radius` at `(x, z)`.
fn gap(w: &ZoneWorld, a: usize, x: f32, z: f32, radius: f32) -> f32 {
    let mv = &w.avatars.mv[a];
    (sqrt(len2(x - mv.x, z - mv.z)) - radius).max(0.0)
}

/// The stretch at which a line of `ctx` to `end` breaks.
fn breaks_at(w: &ZoneWorld, ctx: &CastCtx, end: Tied) -> f32 {
    let k = w.skills.keys;
    let far = ctx.val(k.tether_break);
    match end {
        Tied::Avatar(_) => ctx.or(k.tether_pvp_break, far),
        _ => far,
    }
}

/// Avatar `a` or its party fights monster `m`: one of them is its target or on its threat table,
/// and it is not walking home.
fn fought(w: &ZoneWorld, a: usize, m: usize) -> bool {
    let ai = &w.monsters.ai[m];
    if ai.state == AiState::Home {
        return false;
    }
    let party = w.avatars.party[a];
    let ours = |b: u16| {
        let b = usize::from(b);
        b == a
            || (party != 0 && w.avatars.used.get(b) == Some(&true) && w.avatars.party[b] == party)
    };
    (ai.target != NONE && ours(ai.target))
        || w.monsters.threat[m]
            .entries
            .iter()
            .any(|&(b, _)| b != NONE && ours(b))
}

/// Monster `m` cannot be dragged at all: a boss or Stonehide. It deals `tetherLess` less to who
/// holds it.
fn anchored(w: &ZoneWorld, m: usize) -> bool {
    let info = &w.monsters.info[m];
    info.boss() || info.affix_mask & w.keys.a.stonehide != 0
}

// ---------------------------------------------------------------------------------------------
// Finding the other end

/// `tetherReach`: how much farther than its `range` a skill with these parameters hooks.
pub(crate) fn longer(w: &ZoneWorld, params: &CompiledParams) -> f32 {
    params
        .get(w.skills.keys.tether_reach)
        .unwrap_or(0.0)
        .max(0.0)
}

/// Whom a new line of `def` may hold, `count` of them at most: the monster aimed at first, then the
/// nearest to the aim point (one line, within [`SEEK`]) or to the caster (more). A monster only
/// when `a` or its party fights it, a player only for a skill with `players` that may hurt it; each
/// in the skill's range and in clear line. `tether` 3 finds players alone.
fn pick(
    w: &mut ZoneWorld,
    a: usize,
    def: &SkillDef,
    params: &CompiledParams,
    aim: &Aim,
) -> [Option<Tied>; LEADS] {
    let k = w.skills.keys;
    let what = params.get(k.tether).unwrap_or(0.0) as u8;
    let count = (params.get(k.tether_count).unwrap_or(1.0) as usize).clamp(1, LEADS);
    let far = params.get(k.tether_break).unwrap_or(0.0);
    let far_pvp = params.get(k.tether_pvp_break).unwrap_or(far);
    let range = def.range + longer(w, params);
    let mv = w.avatars.mv[a];
    let from = if count == 1 {
        (aim.x, aim.z)
    } else {
        (mv.x, mv.z)
    };
    let mut found = [None; LEADS];
    for i in 0..count {
        let mut best: Option<(Tied, f32)> = None;
        let monsters = if what == rule::DRAG {
            w.monsters.used.len()
        } else {
            0
        };
        for m in 0..monsters {
            if !foe(w, a as u16, m) || w.monsters.life[m].under || !fought(w, a, m) {
                continue;
            }
            let Some(r) = w.monster_ref(m as u16) else {
                continue;
            };
            let p = w.monsters.pos[m];
            let reach = gap(w, a, p.x, p.z, w.monsters.info[m].radius);
            if found.contains(&Some(Tied::Monster(r))) || reach > far.min(range + REACH_SLACK) {
                continue;
            }
            let order = if aim.target == Some(r) {
                -1.0
            } else {
                len2(p.x - from.0, p.z - from.1)
            };
            if (count > 1 || order <= SEEK * SEEK)
                && best.is_none_or(|(_, o)| order < o)
                && w.terrain.is_line_walkable(mv.x, mv.z, p.x, p.z)
            {
                best = Some((Tied::Monster(r), order));
            }
        }
        let players = if def.players { w.avatars.used.len() } else { 0 };
        for b in 0..players {
            let end = Tied::Avatar(b as u16);
            if b == a || found.contains(&Some(end)) || !pvp::can_damage(w, a, b) {
                continue;
            }
            let p = w.avatars.mv[b];
            let order = len2(p.x - from.0, p.z - from.1);
            if gap(w, a, p.x, p.z, AVATAR_RADIUS) <= far_pvp.min(range + REACH_SLACK)
                && (count > 1 || order <= SEEK * SEEK)
                && best.is_none_or(|(_, o)| order < o)
                && w.terrain.is_line_walkable(mv.x, mv.z, p.x, p.z)
            {
                best = Some((end, order));
            }
        }
        let Some((end, _)) = best else {
            break;
        };
        found[i] = Some(end);
    }
    found
}

/// The companion a shared line of avatar `a` goes to: its nearest roster companion (no sketch
/// soldier, no story companion) within `far`.
fn partner(w: &ZoneWorld, a: usize, far: f32) -> Option<Tied> {
    let mut best: Option<(Tied, f32)> = None;
    for (p, x) in w.pets.list.iter().enumerate() {
        if !x.live() || usize::from(x.owner) != a || x.soldier.is_some() || w.pets.is_companion(p) {
            continue;
        }
        let d = gap(w, a, x.x, x.z, x.radius);
        if d <= far && best.is_none_or(|(_, o)| d < o) {
            best = Some((Tied::Pet(p as u16, x.generation), d));
        }
    }
    best.map(|(end, _)| end)
}

/// The foe avatar `a` holds that a cast aimed at `aim` means, of those `keep` accepts: the monster
/// aimed at, else the nearest to the aim point.
fn held(w: &ZoneWorld, a: usize, aim: &Aim, keep: impl Fn(Tied) -> bool) -> Option<Tied> {
    let cord = w.skills.tethers.cords[a][HELD].as_ref()?;
    let mut best: Option<(Tied, f32)> = None;
    for l in cord.links.iter().flatten() {
        let Some((x, z, _)) = at(w, l.end).filter(|_| keep(l.end)) else {
            continue;
        };
        let order = if matches!(l.end, Tied::Monster(m) if aim.target == Some(m)) {
            -1.0
        } else {
            len2(x - aim.x, z - aim.z)
        };
        if best.is_none_or(|(_, o)| order < o) {
            best = Some((l.end, order));
        }
    }
    best.map(|(end, _)| end)
}

/// Monster `m` was not turned of late.
fn rested(w: &ZoneWorld, m: usize) -> bool {
    let t = &w.skills.tethers.turns[m];
    t.generation != w.monsters.generation[m] || w.tick >= t.ready
}

/// A boss with no other monster within [`TURN_SEEK`]: nobody to be set on, or on it.
fn lone(w: &ZoneWorld, m: usize) -> bool {
    w.monsters.info[m].boss() && combat::neighbour(w, m, TURN_SEEK).is_none()
}

/// The `most` monsters nearest `(x, z)` within `r` that avatar `a` may fight and `keep` accepts.
fn nearest(
    w: &ZoneWorld,
    a: usize,
    (x, z): (f32, f32),
    r: f32,
    most: usize,
    keep: impl Fn(&ZoneWorld, usize) -> bool,
) -> [Option<usize>; PACK_MOST] {
    let mut near = [(f32::MAX, None); PACK_MOST];
    for o in 0..w.monsters.used.len() {
        if !behaviors::near(w, a as u16, o, x, z, r) || w.monsters.life[o].under || !keep(w, o) {
            continue;
        }
        let p = &w.monsters.pos[o];
        let mut next = (len2(p.x - x, p.z - z), Some(o));
        for n in near.iter_mut().take(most) {
            if next.0 < n.0 {
                core::mem::swap(n, &mut next);
            }
        }
    }
    near.map(|(_, o)| o)
}

/// `setOnPack`: the foes of avatar `a` that would be set on its held monster `m`: those it or its
/// party fights within `setOnPackRange` that rest no more, at most `setOnPack`.
fn pack(w: &ZoneWorld, a: usize, params: &CompiledParams, m: usize) -> [Option<usize>; PACK_MOST] {
    let k = w.skills.keys;
    let most = (params.get(k.set_on_pack).unwrap_or(0.0) as usize).min(PACK_MOST);
    let r = params.get(k.set_on_pack_range).unwrap_or(PACK_RANGE);
    let p = w.monsters.pos[m];
    nearest(w, a, (p.x, p.z), r, most, |w, o| {
        o != m && fought(w, a, o) && rested(w, o)
    })
}

/// The held monster a `setOn` cast acts on: one it can turn, or with `setOnPack` one with a pack to
/// turn on it. A lone boss counts while it rests no more: it takes the blow instead.
fn ripe(w: &ZoneWorld, a: usize, params: &CompiledParams, aim: &Aim) -> Option<MonsterRef> {
    let packs = params.get(w.skills.keys.set_on_pack).unwrap_or(0.0) >= 1.0;
    let found = held(w, a, aim, |end| {
        let Tied::Monster(r) = end else {
            return false;
        };
        let m = usize::from(r.slot);
        !w.monsters.life[m].under
            && if packs {
                pack(w, a, params, m)[0].is_some() || (lone(w, m) && rested(w, m))
            } else {
                rested(w, m)
            }
    });
    match found {
        Some(Tied::Monster(m)) => Some(m),
        _ => None,
    }
}

/// `aim` turned onto `end`.
fn toward(w: &ZoneWorld, a: usize, end: Tied, aim: Aim) -> Aim {
    let Some((x, z, _)) = at(w, end) else {
        return aim;
    };
    let mv = &w.avatars.mv[a];
    let (dx, dz) = (x - mv.x, z - mv.z);
    let d = sqrt(len2(dx, dz));
    let (dir_x, dir_z) = if d > 0.05 {
        (dx / d, dz / d)
    } else {
        (aim.dir_x, aim.dir_z)
    };
    Aim {
        x,
        z,
        dir_x,
        dir_z,
        target: match end {
            Tied::Monster(m) => Some(m),
            _ => None,
        },
    }
}

/// What a cast request makes of its aim. `None`: it is not cast, and costs and cools down nothing —
/// a `tether` skill with nobody to hold or to turn, or a `tetherLeap` without a held foe. A leap
/// goes along the line and stops at the foe; `onTether` aims at the held foe, if there is one.
pub(crate) fn ready(
    w: &mut ZoneWorld,
    a: usize,
    def: &SkillDef,
    params: &mut CompiledParams,
    aim: Aim,
) -> Option<Aim> {
    let k = w.skills.keys;
    let value = |p: &CompiledParams, key| p.get(key).unwrap_or(0.0);
    if def.behavior == Behavior::Tether {
        return match value(params, k.tether) as u8 {
            rule::SHARE => partner(w, a, value(params, k.tether_break)).map(|_| aim),
            rule::DRAG | rule::SLOW => {
                pick(w, a, def, params, &aim)[0].map(|end| toward(w, a, end, aim))
            }
            _ => ripe(w, a, params, &aim).map(|m| toward(w, a, Tied::Monster(m), aim)),
        };
    }
    if value(params, k.tether_leap) > 0.0 {
        let end = held(w, a, &aim, |_| true)?;
        let (x, z, radius) = at(w, end)?;
        let to = toward(w, a, end, aim);
        // `tetherOver`: it goes over the foe and lands that far behind it.
        let over = value(params, k.tether_over);
        let long = if over > 0.0 {
            gap(w, a, x, z, 0.0) + over
        } else {
            (gap(w, a, x, z, radius) - AVATAR_RADIUS).max(0.05)
        };
        let mv = &w.avatars.mv[a];
        params.set(k.distance, long);
        return Some(Aim {
            x: mv.x + to.dir_x * long,
            z: mv.z + to.dir_z * long,
            ..to
        });
    }
    if value(params, k.on_tether) > 0.0
        && let Some(end) = held(w, a, &aim, |_| true)
    {
        return Some(toward(w, a, end, aim));
    }
    Some(aim)
}

/// Where a cast with `onTether` is centred: on the held foe it was aimed at. `None` without the
/// parameter or a held foe: it is centred as ever.
pub(crate) fn centre(w: &ZoneWorld, ctx: &CastCtx) -> Option<(f32, f32)> {
    if ctx.val(w.skills.keys.on_tether) <= 0.0 {
        return None;
    }
    let end = held(w, usize::from(ctx.owner), &ctx.aim, |_| true)?;
    at(w, end).map(|(x, z, _)| (x, z))
}

// ---------------------------------------------------------------------------------------------
// Laying and cutting

/// The `tether` behaviour at its hit point.
pub(crate) fn fire(w: &mut ZoneWorld, ctx: &CastCtx, def: &SkillDef) {
    let k = w.skills.keys;
    let a = usize::from(ctx.owner);
    match ctx.val(k.tether) as u8 {
        rule::SHARE => {
            if let Some(end) = partner(w, a, ctx.val(k.tether_break)) {
                cut(w, a, SHARED);
                tie(w, ctx, SHARED, &[Some(end)]);
            }
        }
        rule::DRAG | rule::SLOW => {
            let found = pick(w, a, def, &ctx.params, &ctx.aim);
            if found[0].is_none() {
                return;
            }
            cut(w, a, HELD);
            // The hook is a hostile act: its blow, or its statuses alone.
            for end in found.into_iter().flatten() {
                match end {
                    Tied::Monster(m) => {
                        behaviors::hit(w, ctx, usize::from(m.slot), k.coef, 1.0, None, false);
                    }
                    Tied::Avatar(b) => {
                        behaviors::hit_player(w, ctx, usize::from(b), k.coef, 1.0, false);
                    }
                    Tied::Pet(..) => {}
                }
            }
            tie(w, ctx, HELD, &found);
            turn_held(w, ctx);
        }
        _ => set_on(w, ctx),
    }
}

/// How long a new line of avatar `a` to `end`, which stands at `(x, z)`, is: as far as it is away,
/// at least `tetherSlack` and short of the break. Walking away from there drags a monster.
fn line(w: &ZoneWorld, ctx: &CastCtx, a: usize, end: Tied, (x, z, radius): (f32, f32, f32)) -> f32 {
    gap(w, a, x, z, radius)
        .max(ctx.or(w.skills.keys.tether_slack, SLACK))
        .min((breaks_at(w, ctx, end) - REACH_SLACK).max(0.0))
}

/// Lays cord `c` of the caster to the live ends of `ends`.
fn tie(w: &mut ZoneWorld, ctx: &CastCtx, c: usize, ends: &[Option<Tied>]) {
    let k = w.skills.keys;
    let a = usize::from(ctx.owner);
    if w.avatars.life[a].dead {
        return;
    }
    let seconds = ctx.val(k.duration);
    let until = if seconds > 0.0 {
        w.tick + ticks(w, seconds)
    } else {
        u64::MAX
    };
    let mut links = [None; LEADS];
    let mut n = 0;
    for &end in ends.iter().flatten() {
        let Some((x, z, radius)) = at(w, end) else {
            continue;
        };
        let length = line(w, ctx, a, end, (x, z, radius));
        links[n] = Some(Link {
            end,
            length,
            slow_at: w.tick,
            told: w.tick,
        });
        n += 1;
    }
    if n == 0 {
        return;
    }
    w.skills.tethers.cords[a][c] = Some(Cord {
        ctx: *ctx,
        until,
        links,
    });
    w.skills.tethers.live += n as u32;
    for i in 0..n {
        tell(w, a, c, i);
    }
}

/// The event of line `i` of cord `c` of avatar `a`, with `left` ticks to go (0: it is gone).
fn event(w: &ZoneWorld, a: usize, c: usize, i: usize, left: u16) -> Option<ZoneEvent> {
    let cord = w.skills.tethers.cords[a][c].as_ref()?;
    let link = cord.links[i].as_ref()?;
    let (id, _, kind) = wire(link.end);
    let what = match link.end {
        Tied::Pet(..) => rule::SHARE,
        Tied::Avatar(_) => rule::SLOW,
        Tied::Monster(_) => rule::DRAG,
    };
    let number = if c == SHARED { SHARED_NUMBER } else { i };
    let flags = if kind == end_kind::MONSTER {
        event_flags::TO_MONSTER
    } else {
        0
    };
    let mv = &w.avatars.mv[a];
    let SkillId(skill) = cord.ctx.skill;
    Some(
        ZoneEvent::new(ZoneEventKind::Tether, a as u16, id)
            .at(mv.x, mv.z)
            .ab(breaks_at(w, &cord.ctx, link.end), f32::from(skill))
            .value(
                u32::from(left)
                    | (number as u32) << 16
                    | u32::from(what) << 19
                    | u32::from(kind) << 21,
            )
            .flags(flags),
    )
}

fn tell(w: &mut ZoneWorld, a: usize, c: usize, i: usize) {
    let tick = w.tick;
    let Some(cord) = w.skills.tethers.cords[a][c].as_mut() else {
        return;
    };
    let left = if cord.until == u64::MAX {
        NO_END
    } else {
        cord.until
            .saturating_sub(tick)
            .clamp(1, u64::from(NO_END - 1)) as u16
    };
    if let Some(l) = cord.links[i].as_mut() {
        l.told = tick;
    }
    if let Some(e) = event(w, a, c, i, left) {
        w.events.push(e);
    }
}

/// Line `i` of cord `c` of avatar `a` is gone, and with the last one the cord. `later`: between two
/// ticks, so it is told in the next.
fn free(w: &mut ZoneWorld, a: usize, c: usize, i: usize, later: bool) {
    let Some(e) = event(w, a, c, i, 0) else {
        return;
    };
    let t = &mut w.skills.tethers;
    let Some(cord) = t.cords[a][c].as_mut() else {
        return;
    };
    cord.links[i] = None;
    if cord.links.iter().all(Option::is_none) {
        t.cords[a][c] = None;
    }
    t.live -= 1;
    if !later {
        w.events.push(e);
    } else if t.gone.len() < t.gone.capacity() {
        t.gone.push(e);
    }
}

fn cut(w: &mut ZoneWorld, a: usize, c: usize) {
    for i in 0..LEADS {
        free(w, a, c, i, false);
    }
}

/// Every line of avatar `a`, and every line to it.
fn drop_all(w: &mut ZoneWorld, a: usize, later: bool) {
    if w.skills.tethers.live == 0 {
        return;
    }
    for b in 0..w.skills.tethers.cords.len() {
        for c in [HELD, SHARED] {
            for i in 0..LEADS {
                let theirs = w.skills.tethers.cords[b][c]
                    .as_ref()
                    .and_then(|cord| cord.links[i])
                    .is_some_and(|l| b == a || l.end == Tied::Avatar(a as u16));
                if theirs {
                    free(w, b, c, i, later);
                }
            }
        }
    }
}

/// Avatar `a` fell or got up again.
pub(crate) fn interrupt(w: &mut ZoneWorld, a: usize) {
    drop_all(w, a, false);
}

/// Avatar `a` left the zone.
pub(crate) fn leave(w: &mut ZoneWorld, a: usize) {
    drop_all(w, a, true);
    w.skills.tethers.gain_ready[a] = 0;
    w.skills.tethers.bumps[a] = (0, 0);
}

// ---------------------------------------------------------------------------------------------
// Holding

/// One tick of every line: its time and drain, whether both ends and the stretch hold, the drag and
/// the slow.
pub(crate) fn run(w: &mut ZoneWorld) {
    for i in 0..w.skills.tethers.gone.len() {
        let e = w.skills.tethers.gone[i];
        w.events.push(e);
    }
    w.skills.tethers.gone.clear();
    if w.skills.tethers.live == 0 {
        return;
    }
    for a in 0..w.skills.tethers.cords.len() {
        for c in [HELD, SHARED] {
            let Some(cord) = w.skills.tethers.cords[a][c] else {
                continue;
            };
            let drain = cord.ctx.val(w.skills.keys.drain).max(0.0) * w.dt;
            let have = w.avatars.life[a].resource;
            let owner = w.avatars.used[a] && !w.avatars.life[a].dead && !zones::leaving(w, a);
            if owner && w.tick >= cord.until && cord.ctx.val(w.skills.keys.tether_tangle) > 0.0 {
                tangle(w, a, &cord);
                continue;
            }
            if !owner || w.tick >= cord.until || (drain > 0.0 && have < drain) {
                cut(w, a, c);
                continue;
            }
            w.avatars.life[a].resource = have - drain;
            for (i, link) in cord.links.iter().enumerate() {
                if let Some(link) = link {
                    hold(w, a, c, i, &cord.ctx, link);
                }
            }
        }
    }
}

fn hold(w: &mut ZoneWorld, a: usize, c: usize, i: usize, ctx: &CastCtx, link: &Link) {
    let far = breaks_at(w, ctx, link.end);
    let holds = at(w, link.end).is_some_and(|(x, z, radius)| gap(w, a, x, z, radius) <= far)
        && match link.end {
            Tied::Monster(m) => {
                let m = usize::from(m.slot);
                foe(w, a as u16, m) && fought(w, a, m)
            }
            Tied::Avatar(b) => {
                !zones::leaving(w, usize::from(b)) && pvp::can_damage(w, a, usize::from(b))
            }
            Tied::Pet(p, _) => usize::from(w.pets.list[usize::from(p)].owner) == a,
        };
    if !holds || snapped(w, a, link.end) {
        free(w, a, c, i, false);
        return;
    }
    match link.end {
        Tied::Monster(m) => drag(w, a, usize::from(m.slot), ctx, link.length),
        Tied::Avatar(b) if w.tick >= link.slow_at => {
            let k = w.skills.keys;
            let strength = ctx.or(k.tether_slow, riders::SLOW_MAX);
            let slow = w.keys.s.slow;
            riders::afflict(w, a, usize::from(b), slow, SLOW_S, strength, 1);
            let next = w.tick + ticks(w, SLOW_EVERY_S).max(1);
            if let Some(l) = link_mut(w, a, c, i) {
                l.slow_at = next;
            }
        }
        _ => {}
    }
    let retell = ticks(w, RETELL_S);
    let tick = w.tick;
    if link_mut(w, a, c, i).is_some_and(|l| tick >= l.told + retell) {
        tell(w, a, c, i);
    }
}

fn link_mut(w: &mut ZoneWorld, a: usize, c: usize, i: usize) -> Option<&mut Link> {
    w.skills.tethers.cords[a][c].as_mut()?.links[i].as_mut()
}

/// Monster `m` can be moved by a line, or by what a line sets off.
fn movable(w: &ZoneWorld, m: usize) -> bool {
    !anchored(w, m) && !behaviors::rooted(w, m) && !w.monsters.life[m].under
}

/// Moves monster `m` toward `(x, z)`: never farther from home than its leash, and round the walls.
fn pull(w: &mut ZoneWorld, m: usize, mut x: f32, mut z: f32) {
    let p = w.monsters.pos[m];
    let (hx, hz) = (w.monsters.ai[m].hx, w.monsters.ai[m].hz);
    let from_home = |x: f32, z: f32| sqrt(len2(x - hx, z - hz));
    // A hair inside the leash, past which it would give up and walk home.
    let most = (w.cfg.leash() - 0.05).max(from_home(p.x, p.z));
    let out = from_home(x, z);
    if out > most {
        (x, z) = (hx + (x - hx) / out * most, hz + (z - hz) / out * most);
    }
    behaviors::drag_to(w, m, x, z, 0.0);
    // Sliding along a wall must not carry it out either.
    let q = w.monsters.pos[m];
    if from_home(q.x, q.z) > most + 0.01 {
        (w.monsters.pos[m].x, w.monsters.pos[m].z) = (p.x, p.z);
    }
}

/// [`pull`] at once, until `short` of `(x, z)`, and not through a wall: marks on the way count, and
/// a push is gone.
fn throw(w: &mut ZoneWorld, m: usize, (x, z): (f32, f32), short: f32) {
    let p = w.monsters.pos[m];
    let d = sqrt(len2(x - p.x, z - p.z));
    if !movable(w, m) || d <= short || !w.terrain.is_line_walkable(p.x, p.z, x, z) {
        return;
    }
    let go = (d - short) / d;
    pull(w, m, p.x + (x - p.x) * go, p.z + (z - p.z) * go);
    let ai = &mut w.monsters.ai[m];
    ai.push_x = 0.0;
    ai.push_z = 0.0;
    let q = w.monsters.pos[m];
    placed::swept(w, m, (p.x, p.z), (q.x, q.z));
}

/// Pulls the held monster `m` toward avatar `a` while it is farther than the line is long.
fn drag(w: &mut ZoneWorld, a: usize, m: usize, ctx: &CastCtx, length: f32) {
    if !movable(w, m) {
        return;
    }
    let p = w.monsters.pos[m];
    let mv = w.avatars.mv[a];
    let d = sqrt(len2(mv.x - p.x, mv.z - p.z));
    let over = d - w.monsters.info[m].radius - length;
    if over <= 0.0 || d <= 1.0e-3 {
        return;
    }
    let k = w.skills.keys;
    let share = if w.monsters.info[m].elite() {
        ELITE_PULL
    } else {
        1.0
    };
    let step = over.min(ctx.or(k.tether_pull, PULL).clamp(0.0, PULL_MAX) * share * w.dt);
    if step <= 0.0 {
        return;
    }
    pull(
        w,
        m,
        p.x + (mv.x - p.x) / d * step,
        p.z + (mv.z - p.z) / d * step,
    );
    if ctx.val(k.tether_hit) > 0.0 {
        bump(w, a, m, ctx);
    }
}

/// `tetherHit`: the foes the dragged monster `m` is pulled into take it, once a second each and
/// `tetherHitMax` a second of one caster.
fn bump(w: &mut ZoneWorld, a: usize, m: usize, ctx: &CastCtx) {
    let k = w.skills.keys;
    let most = ctx.or(k.tether_hit_max, BUMPS) as u32;
    let second = ticks(w, BUMP_EVERY_S);
    let at = w.monsters.pos[m];
    let body = w.monsters.info[m].radius + BUMP_ROOM;
    for o in 0..w.monsters.used.len() {
        if o == m || !behaviors::near(w, a as u16, o, at.x, at.z, body) || w.monsters.life[o].under
        {
            continue;
        }
        if memory(w, o).bump > w.tick {
            continue;
        }
        let (since, n) = w.skills.tethers.bumps[a];
        let (since, n) = if since == 0 || w.tick >= since + second {
            (w.tick, 0)
        } else {
            (since, n)
        };
        if n >= most {
            return;
        }
        w.skills.tethers.bumps[a] = (since, n + 1);
        let until = w.tick + second;
        memory(w, o).bump = until;
        behaviors::hit(w, ctx, o, k.tether_hit, 1.0, Some((at.x, at.z)), true);
    }
}

/// `tetherTangle`: a held cord whose time is up throws its monsters together at the middle of the
/// held foes, and each foe takes the blow once for every foe that was held. Players stay put.
fn tangle(w: &mut ZoneWorld, a: usize, cord: &Cord) {
    let mut ends = [None; LEADS];
    let (mut x, mut z, mut n) = (0.0, 0.0, 0);
    for end in cord.links.iter().flatten().map(|l| l.end) {
        if let Some(p) = at(w, end) {
            ends[n] = Some(end);
            x += p.0;
            z += p.1;
            n += 1;
        }
    }
    // The lines go first: nothing this sets off finds them.
    cut(w, a, HELD);
    if n == 0 {
        return;
    }
    let middle = (x / n as f32, z / n as f32);
    for &end in ends.iter().flatten() {
        if let Tied::Monster(r) = end
            && foe(w, a as u16, usize::from(r.slot))
        {
            let m = usize::from(r.slot);
            let radius = w.monsters.info[m].radius;
            throw(w, m, middle, radius);
        }
    }
    let coef = w.skills.keys.tether_tangle;
    let (owner, element) = (a as u16, cord.ctx.element);
    behaviors::blast_event(w, owner, middle.0, middle.1, TANGLE_RING, element, 0);
    for &end in ends.iter().flatten() {
        match end {
            Tied::Monster(r) if foe(w, owner, usize::from(r.slot)) => {
                let m = usize::from(r.slot);
                behaviors::hit(w, &cord.ctx, m, coef, n as f32, Some(middle), true);
            }
            Tied::Avatar(b) if pvp::can_damage(w, a, usize::from(b)) => {
                behaviors::hit_player(w, &cord.ctx, usize::from(b), coef, n as f32, true);
            }
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Blows

/// Unmovable foes held deal `tetherLess` less to who holds them.
pub(crate) fn eased(w: &ZoneWorld, a: usize, m: u16, amount: u32) -> u32 {
    let Some(cord) = w.skills.tethers.cords[a][HELD].as_ref() else {
        return amount;
    };
    let less = cord.ctx.val(w.skills.keys.tether_less);
    let held = less > 0.0
        && cord.links.iter().flatten().any(|l| {
            matches!(l.end, Tied::Monster(r)
                if r.slot == m && monster_ref_live(w, r) && anchored(w, usize::from(m)))
        });
    if !held {
        return amount;
    }
    (amount as f32 * (1.0 - less.min(0.9))).round() as u32
}

/// The shared line of avatar `a` to a live companion within `tetherNear`: the companion, and the
/// share of a blow that goes to the other end.
fn shared(w: &ZoneWorld, a: usize) -> Option<(usize, f32)> {
    let t = &w.skills.tethers;
    if t.passing {
        return None;
    }
    let cord = t.cords.get(a)?[SHARED].as_ref()?;
    let end = cord.links[0]?.end;
    let Tied::Pet(p, _) = end else {
        return None;
    };
    let (x, z, radius) = at(w, end)?;
    let k = w.skills.keys;
    (gap(w, a, x, z, radius) <= cord.ctx.or(k.tether_near, NEAR)).then(|| {
        let share = cord.ctx.or(k.tether_share, SHARE).clamp(0.0, 1.0);
        (usize::from(p), share)
    })
}

/// A blow of `amount` is about to land on avatar `a`: the share of its companion goes there now.
/// Returns what the avatar keeps. `src` and `flags` are the blow's, as on a damage event.
pub(crate) fn share_avatar(
    w: &mut ZoneWorld,
    a: usize,
    amount: u32,
    src: u16,
    el: Element,
    flags: u8,
) -> u32 {
    let Some((p, share)) = shared(w, a) else {
        return amount;
    };
    let part = (amount as f32 * share) as u32;
    if part == 0 || w.avatars.life[a].dead {
        return amount;
    }
    w.skills.tethers.passing = true;
    pets::hurt(w, p, part, src, flags, el);
    w.skills.tethers.passing = false;
    amount - part
}

/// [`share_avatar`] the other way: a blow of `amount` on companion `p`, whose owner takes its share.
/// Returns what the companion keeps. An owner that cannot be hurt takes none.
pub(crate) fn share_pet(
    w: &mut ZoneWorld,
    p: usize,
    amount: u32,
    src: u16,
    el: Element,
    flags: u8,
) -> u32 {
    let a = usize::from(w.pets.list[p].owner);
    let Some((_, share)) = shared(w, a).filter(|&(held, _)| held == p) else {
        return amount;
    };
    // `tetherOneWay`: the line only takes from the owner.
    let one_way = w.skills.tethers.cords[a][SHARED]
        .is_some_and(|c| c.ctx.val(w.skills.keys.tether_one_way) > 0.0);
    if one_way {
        return amount;
    }
    let part = (amount as f32 * share) as u32;
    let l = &w.avatars.life[a];
    let rival = flags & event_flags::FROM_AVATAR != 0;
    if part == 0 || l.dead || l.invuln > 0.0 || (!rival && l.safe) {
        return amount;
    }
    w.skills.tethers.passing = true;
    if rival {
        pvp::land(w, usize::from(src), a, part, el, flags);
    } else {
        combat::damage_avatar(w, a, part, src, el, flags);
    }
    w.skills.tethers.passing = false;
    amount - part
}

/// A blow of avatar `a` dealt `amount` to monster `m`. If it holds the foe: a basic attack gives
/// its `on_tether_hit`, and `tetherSplash` of the blow also strikes the foes nearest it.
pub(crate) fn struck(
    w: &mut ZoneWorld,
    a: usize,
    m: usize,
    skill: Option<SkillId>,
    amount: u32,
    el: Element,
) {
    let Some(ctx) = holding(w, a, m) else {
        return;
    };
    let basic = skill.filter(|s| {
        w.db.skills
            .get(s.index())
            .is_some_and(|d| d.category == SkillCategory::Basic)
    });
    if let Some(s) = basic
        && w.tick >= w.skills.tethers.gain_ready[a]
    {
        // `on_tether_hit` of the branch, and what the blow's own `tetherGen` adds (Firm Grip).
        let (gives, icd) = resource::on_tether_hit(w, a).unwrap_or((0.0, 0.0));
        let more = w.avatars.build[a]
            .skill(s)
            .and_then(|c| c.params.get(w.skills.keys.tether_gen))
            .unwrap_or(0.0);
        if gives + more > 0.0 {
            w.skills.tethers.gain_ready[a] = w.tick + ticks(w, icd);
            combat::gain(w, a, gives + more, true);
        }
    }
    let k = w.skills.keys;
    let dealt = (amount as f32 * ctx.val(k.tether_splash)).round() as u32;
    if dealt == 0 {
        return;
    }
    let r = ctx.or(k.tether_splash_range, SPLASH_RANGE);
    let most = (ctx.or(k.tether_splash_foes, SPLASH_FOES as f32) as usize).min(SPLASH_MOST);
    let at = w.monsters.pos[m];
    let mut near = [(f32::MAX, 0_usize); SPLASH_MOST];
    for o in 0..w.monsters.used.len() {
        if o == m || !behaviors::near(w, a as u16, o, at.x, at.z, r) || w.monsters.life[o].under {
            continue;
        }
        let p = &w.monsters.pos[o];
        let mut next = (len2(p.x - at.x, p.z - at.z), o);
        for n in near.iter_mut().take(most) {
            if next.0 < n.0 {
                core::mem::swap(n, &mut next);
            }
        }
    }
    for &(d2, o) in near.iter().take(most) {
        if d2 < f32::MAX {
            combat::damage_monster(w, o, dealt, Some(a as u16), el, 0);
        }
    }
}

/// Whether avatar `a` holds monster `m` with a line.
pub(crate) fn holds(w: &ZoneWorld, a: usize, m: usize) -> bool {
    holding(w, a, m).is_some()
}

/// The cast that holds monster `m` for avatar `a`, the monster alive or just felled.
fn holding(w: &ZoneWorld, a: usize, m: usize) -> Option<CastCtx> {
    let cord = w.skills.tethers.cords[a][HELD].as_ref()?;
    let generation = w.monsters.generation[m];
    cord.links
        .iter()
        .flatten()
        .any(|l| {
            l.end
                == Tied::Monster(MonsterRef {
                    slot: m as u16,
                    generation,
                })
        })
        .then_some(cord.ctx)
}

// ---------------------------------------------------------------------------------------------
// Set on its neighbours

/// The memory of monster slot `m`, empty when it was of another monster than stands in it.
fn memory(w: &mut ZoneWorld, m: usize) -> &mut Turn {
    let generation = w.monsters.generation[m];
    let t = &mut w.skills.tethers.turns[m];
    if t.generation != generation {
        *t = Turn {
            generation,
            ..Turn::default()
        };
    }
    t
}

/// Monster `m` is set on its neighbours by avatar `a` for `seconds`, on `on` when there is one, and
/// rests for `every` seconds.
fn turn(w: &mut ZoneWorld, a: u16, m: usize, seconds: f32, every: f32, on: Option<usize>) {
    let on = on.and_then(|o| w.monster_ref(o as u16));
    let (until, ready) = (w.tick + ticks(w, seconds), w.tick + ticks(w, every));
    let t = memory(w, m);
    *t = Turn {
        generation: t.generation,
        until,
        ready,
        by: a,
        at: on,
        longer: false,
        snaps: false,
        bump: t.bump,
    };
    w.monsters.threat[m].add(a, 1.0);
    // The turn is short: a swing under way is dropped and the next one is ready.
    let ai = &mut w.monsters.ai[m];
    if ai.state == AiState::Attack {
        ai.state = AiState::Chase;
        ai.action = false;
        ai.action_t = 0.0;
    }
    ai.cd = 0.0;
    let id = w.keys.s.miraged;
    status::apply_monster(w, m, id, seconds, 0.0, 1, Some(a));
    let p = w.monsters.pos[m];
    let quarry = u32::from(on.map_or(NONE, |r| r.slot));
    w.events.push(
        ZoneEvent::new(ZoneEventKind::PackSign, a, m as u16)
            .at(p.x, p.z)
            .ab(seconds, 0.0)
            .value(pack_sign::TURN | quarry << 8),
    );
}

/// The lone boss `m` takes one Tandem blow of the caster in place of a turn, and rests as if it had
/// turned: `setOnBlow` of the weapon or the caster's `tandem`, whichever is more, times
/// `setOnBlowMul`.
fn blow(w: &mut ZoneWorld, ctx: &CastCtx, m: usize, every: f32) {
    let k = w.skills.keys;
    let a = usize::from(ctx.owner);
    let ready = w.tick + ticks(w, every);
    let t = memory(w, m);
    t.until = 0;
    t.ready = ready;
    w.monsters.threat[m].add(ctx.owner, 1.0);
    let share = ctx.val(k.set_on_blow).max(tandem(w, a)) * ctx.or(k.set_on_blow_mul, 1.0);
    if share > 0.0 {
        pets::orders::tell_tandem(w, a, m);
        combat::tandem_strike(w, a, m, share);
    }
}

/// `setOn`: the held foe attacks its neighbour for that long (`miraged`), once in `setOnEvery` a
/// foe whoever holds it. With `setOnPack` it is the other way round: the pack near it attacks it. A
/// boss with nobody near takes one Tandem blow in either place. `setOnSnap` ends the line with the
/// turn.
fn set_on(w: &mut ZoneWorld, ctx: &CastCtx) {
    let k = w.skills.keys;
    let a = usize::from(ctx.owner);
    let seconds = ctx.val(k.set_on);
    if seconds <= 0.0 {
        return;
    }
    let Some(r) = ripe(w, a, &ctx.params, &ctx.aim) else {
        return;
    };
    let m = usize::from(r.slot);
    let every = ctx.or(k.set_on_every, SET_ON_EVERY);
    let snaps = ctx.val(k.set_on_snap) > 0.0;
    if ctx.val(k.set_on_pack) >= 1.0 {
        let others = pack(w, a, &ctx.params, m);
        if others[0].is_none() {
            blow(w, ctx, m, every);
        }
        for o in others.into_iter().flatten() {
            turn(w, ctx.owner, o, seconds, every, Some(m));
        }
    } else if lone(w, m) {
        blow(w, ctx, m, every);
        if snaps {
            snap(w, a, r);
        }
    } else {
        let other = combat::neighbour(w, m, TURN_SEEK);
        turn(w, ctx.owner, m, seconds, every, other);
        w.skills.tethers.turns[m].snaps = snaps;
    }
}

/// `tetherTurn`: the monsters a new cord holds fight each other for that long, which is their turn
/// for `setOn` (one that still rests is left alone). A lone boss takes the Tandem blow.
fn turn_held(w: &mut ZoneWorld, ctx: &CastCtx) {
    let k = w.skills.keys;
    let a = usize::from(ctx.owner);
    let seconds = ctx.val(k.tether_turn);
    let Some(cord) = w.skills.tethers.cords[a][HELD].filter(|_| seconds > 0.0) else {
        return;
    };
    let every = ctx.or(k.set_on_every, SET_ON_EVERY);
    let monsters = cord.links.map(|l| match l.map(|l| l.end) {
        Some(Tied::Monster(r)) if monster_ref_live(w, r) => Some(usize::from(r.slot)),
        _ => None,
    });
    for m in monsters.into_iter().flatten() {
        if w.monsters.life[m].dead || !rested(w, m) {
            continue;
        }
        let p = w.monsters.pos[m];
        let apart = |o: usize| len2(w.monsters.pos[o].x - p.x, w.monsters.pos[o].z - p.z);
        let other = monsters
            .into_iter()
            .flatten()
            .filter(|&o| o != m && !w.monsters.life[o].dead)
            .min_by(|&x, &y| apart(x).total_cmp(&apart(y)));
        if other.is_none() && lone(w, m) {
            blow(w, ctx, m, every);
        } else {
            let other = other.or_else(|| combat::neighbour(w, m, TURN_SEEK));
            turn(w, ctx.owner, m, seconds, every, other);
        }
    }
}

/// The line of avatar `a` to monster `r` is gone.
fn snap(w: &mut ZoneWorld, a: usize, r: MonsterRef) {
    for i in 0..LEADS {
        if link_mut(w, a, HELD, i).is_some_and(|l| l.end == Tied::Monster(r)) {
            free(w, a, HELD, i, false);
        }
    }
}

/// The turn avatar `a` put on the held `end` with `setOnSnap` is over.
fn snapped(w: &mut ZoneWorld, a: usize, end: Tied) -> bool {
    let Tied::Monster(r) = end else {
        return false;
    };
    let tick = w.tick;
    let t = &mut w.skills.tethers.turns[usize::from(r.slot)];
    let over = t.snaps && usize::from(t.by) == a && t.generation == r.generation && tick >= t.until;
    if over {
        t.snaps = false;
    }
    over
}

/// A tether set monster `m` on its neighbours: it leaves who it fought, a companion too.
pub(crate) fn turned(w: &ZoneWorld, m: usize) -> bool {
    let t = &w.skills.tethers.turns[m];
    w.tick < t.until
        && t.generation == w.monsters.generation[m]
        && w.monsters.statuses[m].has(w.keys.s.miraged)
}

/// The monster turned monster `m` was set on, while that lives.
fn quarry_of(w: &ZoneWorld, m: usize) -> Option<MonsterRef> {
    if !turned(w, m) {
        return None;
    }
    w.skills.tethers.turns[m]
        .at
        .filter(|&r| monster_ref_live(w, r))
}

/// Where turned monster `m` goes, and the radius there.
pub(crate) fn goal(w: &ZoneWorld, m: usize) -> Option<(f32, f32, f32)> {
    at(w, Tied::Monster(quarry_of(w, m)?))
}

/// Whom turned monster `m` strikes with an attack that reaches `reach`: the one it was set on while
/// that lives (`Some(None)` when out of reach). `None`: its nearest neighbour, as any Miraged one.
pub(crate) fn victim(w: &ZoneWorld, m: usize, reach: f32) -> Option<Option<usize>> {
    let o = usize::from(quarry_of(w, m)?.slot);
    let (p, q) = (&w.monsters.pos[m], &w.monsters.pos[o]);
    let to = reach + w.monsters.info[o].radius;
    let within = len2(q.x - p.x, q.z - p.z) < to * to && !w.monsters.life[o].under;
    Some(within.then_some(o))
}

/// `tetherKeepTurn`: a blow of the cast on a foe its caster turned does not hurt it, and makes the
/// turn that much longer, once.
pub(crate) fn spared(w: &mut ZoneWorld, ctx: &CastCtx, m: usize) -> bool {
    let more = ctx.val(w.skills.keys.tether_keep_turn);
    if more <= 0.0 || !turned(w, m) || w.skills.tethers.turns[m].by != ctx.owner {
        return false;
    }
    if !w.skills.tethers.turns[m].longer {
        let extra = ticks(w, more);
        let t = &mut w.skills.tethers.turns[m];
        t.longer = true;
        t.until += extra;
        let id = w.keys.s.miraged;
        if let Some(s) = w.monsters.statuses[m].find_mut(id) {
            s.left += more;
            s.dur = s.dur.max(s.left);
        }
    }
    true
}

fn tandem(w: &ZoneWorld, a: usize) -> f32 {
    let t = &w.avatars.build[a].totals;
    t.add_of(StatId::Tandem) * t.more_of(StatId::Tandem)
}

/// Monster `m`, Miraged by avatar `a`, struck monster `o`. A foe held with `tetherAlly` counts as a
/// companion: with the caster on `o` too it lands a Tandem strike.
pub(crate) fn ally_struck(w: &mut ZoneWorld, a: usize, m: usize, o: usize) {
    if a >= w.skills.tethers.cords.len() {
        return;
    }
    let counts = holding(w, a, m).is_some_and(|ctx| ctx.val(w.skills.keys.tether_ally) > 0.0);
    let share = tandem(w, a);
    if counts && share > 0.0 && !w.monsters.life[o].dead && pets::tandem_mark(w, a, o, true) {
        pets::orders::tell_tandem(w, a, o);
        combat::tandem_strike(w, a, o, share);
    }
}

// ---------------------------------------------------------------------------------------------
// What other casts do with a held foe

/// `tetherGather`, as a cast lands and before its blow: the foes within that of the held foe it
/// means are pulled to its side, the nearest first, `tetherGatherMax` of them.
pub(crate) fn gather(w: &mut ZoneWorld, ctx: &CastCtx) {
    let k = w.skills.keys;
    let r = ctx.val(k.tether_gather);
    if r <= 0.0 {
        return;
    }
    let a = usize::from(ctx.owner);
    let Some(end) = held(w, a, &ctx.aim, |_| true) else {
        return;
    };
    let Some((x, z, radius)) = at(w, end) else {
        return;
    };
    let most = (ctx.or(k.tether_gather_max, GATHERS) as usize).min(PACK_MOST);
    let found = nearest(w, a, (x, z), r, most, |w, o| {
        !matches!(end, Tied::Monster(m) if usize::from(m.slot) == o) && movable(w, o)
    });
    for o in found.into_iter().flatten() {
        let beside = radius + w.monsters.info[o].radius;
        throw(w, o, (x, z), beside);
    }
}

/// `tetherPass`, as a leap along a line lands: the line passes to the nearest other monster within
/// that which the caster or their party fights, an elite or a boss first. With none it stays.
pub(crate) fn landed(w: &mut ZoneWorld, ctx: &CastCtx) {
    let r = ctx.val(w.skills.keys.tether_pass);
    if r <= 0.0 {
        return;
    }
    let a = usize::from(ctx.owner);
    let Some(from) = held(w, a, &ctx.aim, |_| true) else {
        return;
    };
    let Some(cord) = w.skills.tethers.cords[a][HELD] else {
        return;
    };
    // A line that only slows players goes to no monster.
    if cord.ctx.val(w.skills.keys.tether) as u8 != rule::DRAG {
        return;
    }
    let far = cord.ctx.val(w.skills.keys.tether_break);
    let mv = w.avatars.mv[a];
    let mut best: Option<(MonsterRef, (bool, f32))> = None;
    for m in 0..w.monsters.used.len() {
        if !behaviors::near(w, ctx.owner, m, mv.x, mv.z, r)
            || w.monsters.life[m].under
            || !fought(w, a, m)
        {
            continue;
        }
        let Some(other) = w.monster_ref(m as u16) else {
            continue;
        };
        let p = w.monsters.pos[m];
        let taken = cord
            .links
            .iter()
            .flatten()
            .any(|l| l.end == Tied::Monster(other));
        let order = (!w.monsters.info[m].elite(), len2(p.x - mv.x, p.z - mv.z));
        if !taken
            && gap(w, a, p.x, p.z, w.monsters.info[m].radius) <= far
            && best.is_none_or(|(_, o)| order < o)
            && w.terrain.is_line_walkable(mv.x, mv.z, p.x, p.z)
        {
            best = Some((other, order));
        }
    }
    let Some((other, _)) = best else {
        return;
    };
    let Some(i) = cord
        .links
        .iter()
        .position(|l| l.is_some_and(|l| l.end == from))
    else {
        return;
    };
    let end = Tied::Monster(other);
    let Some(there) = at(w, end) else {
        return;
    };
    let length = line(w, &cord.ctx, a, end, there);
    let tick = w.tick;
    if let Some(l) = link_mut(w, a, HELD, i) {
        *l = Link {
            end,
            length,
            slow_at: tick,
            told: tick,
        };
        tell(w, a, HELD, i);
    }
}
