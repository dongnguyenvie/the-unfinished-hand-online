//! What upgrade forks hang on openings, `through` and `slip`, each a few parameters:
//!
//! - `focusCuts`, `focusNext`: of the cuts `openFocus` gathers, that many go to the open foe and
//!   the rest to the nearest other one within `focusNext` of it.
//! - `veilDur`: ground that holds every foe in it open.
//! - `openNext`: the next opening needs nothing from the foe.
//! - `openReady` (with `openReadyEvery`, `openReadyMax`) and `openBack` (with `openBackSafe`): an
//!   opening taken soon after a leap makes the leap ready again, or pulls back to where it began.
//! - `slipReady` (with `slipOpen`) and `slipIdle`: a slip that a blow missed is ready at once; one
//!   that none missed waits longer.
//!
//! What one of these sets off never sets it off again: the ones that ready a skill count once a
//! foe in their time, and the pull back strikes nothing.
//!
//! No allocation: fixed records, one per avatar.

use rb_sim_content::combat::{SkillDef, Targeting};
use rb_sim_content::ids::SkillId;
use rb_sim_math::{len2, sqrt};

use crate::StateHasher;
use crate::zone::state::MonsterRef;
use crate::zone::systems::behaviors::{Dash, avatar_near, closest, near};
use crate::zone::systems::skills::{CastCtx, ticks, whole_ticks};
use crate::zone::systems::tally::Debtor;
use crate::zone::systems::{monster_ref_live, riders};
use crate::zone::world::ZoneWorld;

/// Foes one avatar holds off from readying a skill again at once.
const RESTS: usize = 8;
/// The speed of the pull back to where a leap began.
const BACK_SPEED: f32 = 30.0;
/// The radius of a veil whose skill names none.
const VEIL_RADIUS: f32 = 2.6;

#[derive(Clone, Copy, Debug)]
struct Cuts {
    cast: u32,
    first: MonsterRef,
    next: Option<MonsterRef>,
    done: u16,
}

#[derive(Clone, Copy, Debug)]
struct Veil {
    until: u64,
    r: f32,
    at: (f32, f32),
    ctx: CastCtx,
}

#[derive(Clone, Copy, Debug)]
struct Leap {
    /// Where it began.
    from: (f32, f32),
    /// Before these ticks an opening readies it, or pulls back; 0: not (any more).
    ready_until: u64,
    back_until: u64,
    /// Openings in a row that readied it.
    chain: u8,
    readied: bool,
    ctx: Option<CastCtx>,
}

#[derive(Clone, Copy, Debug)]
struct Slip {
    until: u64,
    missed: bool,
    ctx: CastCtx,
}

/// One avatar's forks.
#[derive(Clone, Copy, Debug)]
pub(super) struct Forks {
    cuts: Option<Cuts>,
    veil: Option<Veil>,
    /// Before this tick the next opening needs nothing from the foe.
    forced: u64,
    leap: Leap,
    /// The pull back starts at the end of the tick.
    pull: bool,
    slip: Option<Slip>,
    rests: [Option<(Debtor, SkillId, u64)>; RESTS],
}

impl Forks {
    pub(super) const EMPTY: Self = Self {
        cuts: None,
        veil: None,
        forced: 0,
        leap: Leap {
            from: (0.0, 0.0),
            ready_until: 0,
            back_until: 0,
            chain: 0,
            readied: false,
            ctx: None,
        },
        pull: false,
        slip: None,
        rests: [None; RESTS],
    };

    pub(super) fn hash(&self, h: &mut StateHasher) {
        if let Some(c) = self.cuts {
            h.u32(c.cast);
            h.u32(u32::from(c.done));
        }
        if let Some(v) = self.veil {
            h.u64(v.until);
            h.f32(v.at.0);
            h.f32(v.at.1);
        }
        h.u64(self.forced);
        h.u64(self.leap.ready_until);
        h.u64(self.leap.back_until);
        h.u32(u32::from(self.leap.chain));
        if let Some(s) = self.slip {
            h.u64(s.until);
            h.u32(u32::from(s.missed));
        }
        for r in self.rests.iter().flatten() {
            h.u64(r.2);
        }
    }
}

#[inline]
fn of(w: &mut ZoneWorld, a: usize) -> &mut Forks {
    &mut w.skills.openings.avatars[a].forks
}

/// Avatar `a` has an opening that needs nothing from the foe (`openNext`).
#[inline]
pub(super) fn forced(w: &ZoneWorld, a: usize) -> bool {
    w.tick < w.skills.openings.avatars[a].forks.forced
}

/// The monster the next cut of a swing of `ctx` goes to under `openFocus`.
pub(crate) fn cut(w: &mut ZoneWorld, ctx: &CastCtx, reach: f32, arc: f32) -> Option<usize> {
    let k = w.skills.keys;
    let per = ctx.val(k.focus_cuts).round().max(0.0) as u16;
    if per == 0 {
        return super::focus_monster(w, ctx, reach, arc);
    }
    let a = usize::from(ctx.owner);
    let held = of(w, a)
        .cuts
        .filter(|c| ctx.serial != 0 && c.cast == ctx.serial);
    let mut c = match held {
        Some(c) => c,
        None => {
            let m = super::focus_monster(w, ctx, reach, arc)?;
            Cuts {
                cast: ctx.serial,
                first: w.monster_ref(m as u16)?,
                next: None,
                done: 0,
            }
        }
    };
    if c.done >= per && c.next.is_none_or(|n| !monster_ref_live(w, n)) {
        let first = usize::from(c.first.slot);
        let p = w.monsters.pos[first];
        let within = ctx.val(k.focus_next);
        c.next = closest(w, ctx.owner, p.x, p.z, |w, m, _| {
            m != first && !w.monsters.life[m].under && near(w, ctx.owner, m, p.x, p.z, within)
        })
        .and_then(|m| w.monster_ref(m as u16));
    }
    // With nobody else near, the rest stays on the first.
    let to = c.next.filter(|_| c.done >= per).unwrap_or(c.first);
    c.done = c.done.saturating_add(1);
    of(w, a).cuts = Some(c);
    monster_ref_live(w, to).then_some(usize::from(to.slot))
}

/// A cast reached its hit point and its behaviour ran: `veilDur`, `openNext`, and where a leap
/// with `openBack` began.
pub(crate) fn fired(w: &mut ZoneWorld, ctx: &CastCtx, def: &SkillDef) {
    let k = w.skills.keys;
    let a = usize::from(ctx.owner);
    let mv = w.avatars.mv[a];
    let veil = ctx.val(k.veil_dur);
    if veil > 0.0 {
        let aimed = matches!(def.targeting, Targeting::Ground);
        let v = Veil {
            until: w.tick + ticks(w, veil),
            r: ctx.or(k.radius, VEIL_RADIUS),
            at: if aimed {
                (ctx.aim.x, ctx.aim.z)
            } else {
                (mv.x, mv.z)
            },
            ctx: *ctx,
        };
        of(w, a).veil = Some(v);
    }
    let next = ctx.val(k.open_next);
    if next > 0.0 {
        let until = w.tick + ticks(w, next);
        of(w, a).forced = until;
    }
    if ctx.val(k.open_back) > 0.0 {
        of(w, a).leap.from = (mv.x, mv.z);
    }
}

/// A leap of `ctx` landed and its blow is struck: the openings after it count.
pub(crate) fn landed(w: &mut ZoneWorld, ctx: &CastCtx) {
    let k = w.skills.keys;
    let (ready, back) = (ctx.val(k.open_ready), ctx.val(k.open_back));
    if ready <= 0.0 && back <= 0.0 {
        return;
    }
    let tick = w.tick;
    let until = |s: f32| if s > 0.0 { tick + ticks(w, s) } else { 0 };
    let (ready_until, back_until) = (until(ready), until(back));
    let l = &mut of(w, usize::from(ctx.owner)).leap;
    // A leap that no opening readied ends the row.
    if !l.readied {
        l.chain = 0;
    }
    (l.ready_until, l.back_until) = (ready_until, back_until);
    l.readied = false;
    l.ctx = Some(*ctx);
}

/// `who` may ready `skill` of avatar `a` now; if so, not again for `seconds`.
fn rest(w: &mut ZoneWorld, a: usize, who: Debtor, skill: SkillId, seconds: f32) -> bool {
    let tick = w.tick;
    let until = tick + ticks(w, seconds);
    let rests = &mut of(w, a).rests;
    if rests
        .iter()
        .flatten()
        .any(|r| r.0 == who && r.1 == skill && r.2 > tick)
    {
        return false;
    }
    match rests.iter_mut().find(|r| r.is_none_or(|r| r.2 <= tick)) {
        Some(free) => {
            *free = Some((who, skill, until));
            true
        }
        None => false,
    }
}

fn ready_now(w: &mut ZoneWorld, a: usize, skill: SkillId) {
    let ord = usize::from(w.skills.ordinal[skill.index()]);
    w.skills.avatars[a].cooldowns[ord] = 0;
}

/// Avatar `a` took a new opening on `who`.
pub(super) fn took(w: &mut ZoneWorld, a: usize, who: Debtor) {
    let tick = w.tick;
    let k = w.skills.keys;
    let f = of(w, a);
    f.forced = 0;
    let l = f.leap;
    let Some(ctx) = l.ctx else {
        return;
    };
    if tick < l.back_until {
        let f = of(w, a);
        f.leap.back_until = 0;
        f.pull = true;
    }
    let most = ctx.or(k.open_ready_max, 1.0).round().clamp(0.0, 255.0) as u8;
    if tick < l.ready_until
        && l.chain < most
        && rest(w, a, who, ctx.skill, ctx.val(k.open_ready_every))
    {
        let leap = &mut of(w, a).leap;
        leap.ready_until = 0;
        leap.chain += 1;
        leap.readied = true;
        ready_now(w, a, ctx.skill);
    }
}

/// A slip of `ctx` starts, before any blow can miss it.
pub(super) fn slipping(w: &mut ZoneWorld, ctx: &CastCtx, seconds: f32) {
    let k = w.skills.keys;
    if ctx.val(k.slip_ready) <= 0.0 && ctx.val(k.slip_idle) <= 0.0 {
        return;
    }
    let until = w.tick + ticks(w, seconds);
    of(w, usize::from(ctx.owner)).slip = Some(Slip {
        until,
        missed: false,
        ctx: *ctx,
    });
}

/// A blow of `who` missed the slip of avatar `a`. How long the opening it makes lasts, when a fork
/// says so.
pub(super) fn missed(w: &mut ZoneWorld, a: usize, who: Debtor) -> Option<f32> {
    let tick = w.tick;
    let k = w.skills.keys;
    let s = of(w, a).slip.filter(|s| tick < s.until)?;
    if let Some(slip) = &mut of(w, a).slip {
        slip.missed = true;
    }
    let every = s.ctx.val(k.slip_ready);
    if every <= 0.0 || !rest(w, a, who, s.ctx.skill, every) {
        return None;
    }
    ready_now(w, a, s.ctx.skill);
    Some(s.ctx.val(k.slip_open)).filter(|v| *v > 0.0)
}

/// One tick: the veils hold their foes open, pulls back start and slips that nothing missed cost
/// their time.
pub(super) fn run(w: &mut ZoneWorld) {
    let tick = w.tick;
    for a in 0..w.avatars.used.len() {
        // Read in place: a record is large, and nearly always holds nothing.
        let f = &w.skills.openings.avatars[a].forks;
        let veil = f.veil.as_ref().map(|v| tick >= v.until);
        let slip_over = f.slip.as_ref().is_some_and(|s| tick + 1 >= s.until);
        let pull = f.pull;
        match veil {
            Some(true) => of(w, a).veil = None,
            Some(false) => {
                if let Some(v) = w.skills.openings.avatars[a].forks.veil {
                    shroud(w, &v);
                }
            }
            None => {}
        }
        if pull {
            of(w, a).pull = false;
            pull_back(w, a);
        }
        if slip_over && let Some(s) = of(w, a).slip.take() {
            let idle = s.ctx.val(w.skills.keys.slip_idle);
            if !s.missed && idle > 0.0 {
                let more = whole_ticks(idle, w.dt);
                let ord = usize::from(w.skills.ordinal[s.ctx.skill.index()]);
                let c = &mut w.skills.avatars[a].cooldowns[ord];
                *c = c.saturating_add(more);
            }
        }
    }
}

/// Every foe in veil `v` is open until the next tick is over.
fn shroud(w: &mut ZoneWorld, v: &Veil) {
    let a = v.ctx.owner;
    let (x, z) = v.at;
    let until = w.tick + 2;
    for m in 0..w.monsters.used.len() {
        if near(w, a, m, x, z, v.r) {
            let who = super::monster(w, m);
            super::hold(w, who, w.tick, until);
        }
    }
    if riders::on(w, &v.ctx) {
        for b in 0..w.avatars.used.len() {
            if avatar_near(w, usize::from(a), b, x, z, v.r) {
                super::hold(w, Debtor::Avatar(b as u16), w.tick, until);
            }
        }
    }
}

/// `openBack`: the avatar, never anyone else, flies back to where its leap began.
fn pull_back(w: &mut ZoneWorld, a: usize) {
    let l = w.skills.openings.avatars[a].forks.leap;
    let Some(ctx) = l.ctx else {
        return;
    };
    let mv = w.avatars.mv[a];
    let (dx, dz) = (l.from.0 - mv.x, l.from.1 - mv.z);
    let d = sqrt(len2(dx, dz));
    if w.avatars.life[a].dead || d < 0.1 {
        return;
    }
    w.skills.avatars[a].dash = Some(Dash::line(dx / d, dz / d, BACK_SPEED, d));
    let safe = ctx.val(w.skills.keys.open_back_safe);
    let life = &mut w.avatars.life[a];
    life.invuln = life.invuln.max(safe);
}
