//! Casting while running (`docs/specs/mmo.md` §9.3, §15.14, issue #403): a skill's `cast_run`, or that
//! of a status the caster holds, is the share of the run speed the stick walk keeps while the cast winds
//! up, in place of [`CAST_SLOW`].
//!
//! The wind-up is counted in whole ticks from its start, so its last tick is known then. The owner is
//! told the share and that tick, and the client's prediction slows the same ticks ([`RunCast::slow_at`]).

use rb_sim_content::combat::SkillDef;
use rb_sim_content::common::SkillCategory;

use crate::StateHasher;
use crate::zone::systems::movement::CAST_SLOW;
use crate::zone::systems::resource;
use crate::zone::world::ZoneWorld;

/// Seconds after the hit point the slow of a cast lasts.
pub(crate) const AFTER_HIT: f32 = 0.08;

/// The running cast of an avatar as both sides step it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct RunCast {
    /// The share of the run speed in whole percent, which the wire carries exactly; 0: none.
    pub percent: u8,
    /// The last tick walked at that share.
    pub end: u32,
}

impl RunCast {
    /// The share as the walk multiplies it.
    #[inline]
    pub fn share(self) -> f32 {
        f32::from(self.percent) / 100.0
    }

    /// The factor of the walk of tick `tick`, which is `other` without a running cast.
    #[inline]
    pub fn slow_at(self, tick: u32, other: f32) -> f32 {
        if self.percent > 0 && tick <= self.end {
            self.share()
        } else {
            other
        }
    }
}

/// The server's side of it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) struct Winding {
    percent: u8,
    /// Walks still to slow, the next one first. Whether that is this tick's or the next one's depends on
    /// where in the tick the cast started.
    left: u8,
    /// The last tick slowed, once none is left.
    end: u32,
}

impl Winding {
    pub(crate) const NONE: Self = Self {
        percent: 0,
        left: 0,
        end: 0,
    };

    pub(crate) fn hash(&self, h: &mut StateHasher) {
        if self.left > 0 {
            h.u32(u32::from(self.percent) << 8 | u32::from(self.left));
        }
    }
}

/// The share of avatar `a`'s run speed a cast of `def` keeps, in percent: the highest of the skill's own and
/// those of the statuses it holds. 0 when nothing lets it run.
fn percent(w: &ZoneWorld, a: usize, def: &SkillDef) -> u8 {
    let mut share = def.cast_run.unwrap_or(0.0);
    if def.category == SkillCategory::Basic {
        share = share.max(resource::basic_run(w, a).unwrap_or(0.0));
    }
    for st in w.avatars.statuses[a].as_slice() {
        let run = w.db.statuses.get(st.id.index()).and_then(|d| d.cast_run);
        if let Some(run) = run
            && st.left > 0.0
            && run.tag.is_none_or(|t| def.tags.contains(&t))
        {
            share = share.max(run.share);
        }
    }
    (share.clamp(0.0, 1.0) * 100.0).round() as u8
}

/// Avatar `a` starts a cast of `def` that takes `dur` seconds and strikes after `hit_at`. One without a share
/// ends the running cast before it.
pub(crate) fn start(w: &mut ZoneWorld, a: usize, def: &SkillDef, dur: f32, hit_at: f32) {
    let percent = percent(w, a, def);
    let walks = |s: f32| (s / w.dt - 1.0e-3).ceil().clamp(1.0, 200.0) as u8;
    // Never longer than the cast itself is there.
    let left = walks(hit_at + AFTER_HIT).min(walks(dur - w.dt));
    w.skills.avatars[a].run = if percent > 0 {
        Winding {
            percent,
            left,
            end: 0,
        }
    } else {
        Winding::NONE
    };
}

/// One tick of movement: the factor of the stick walk, with `casting` whether a cast winds up.
pub(crate) fn step(w: &mut ZoneWorld, a: usize, casting: bool) -> f32 {
    let tick = w.tick as u32 + 1;
    let r = &mut w.skills.avatars[a].run;
    if r.percent == 0 {
        return if casting { CAST_SLOW } else { 1.0 };
    }
    if r.left == 0 {
        return 1.0;
    }
    r.left -= 1;
    r.end = tick;
    f32::from(r.percent) / 100.0
}

/// The cast of avatar `a` was cut short (an evade, a fall).
pub(crate) fn stop(w: &mut ZoneWorld, a: usize) {
    w.skills.avatars[a].run = Winding::NONE;
}

impl ZoneWorld {
    /// The running cast of avatar `slot` after the last tick: it stays the same from the cast's start until
    /// the next cast, so it is sent once.
    pub fn run_cast(&self, slot: u16) -> RunCast {
        let Some(r) = self.skills.avatars.get(usize::from(slot)).map(|s| s.run) else {
            return RunCast::default();
        };
        if r.percent == 0 {
            return RunCast::default();
        }
        RunCast {
            percent: r.percent,
            end: if r.left > 0 {
                self.tick as u32 + u32::from(r.left)
            } else {
                r.end
            },
        }
    }
}
