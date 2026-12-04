//! The returning missile (`docs/specs/mmo.md` §15.16, issue #403). A missile of a cast with
//! `returnAfter` goes through what it meets, flies out for its `life` (or to the first wall) and
//! waits there. That many seconds after it left, it turns to where its caster is then and flies
//! there, through what lies between, so the caster aims it with its legs. It is gone when it
//! arrives, at a wall on the way, or when its caster is down. With `returns` it turns so that many
//! times, `returnAfter` apart. With `returnStill` it also turns once it waits and its caster has
//! stood still that long, and deals `returnPerS` more for each second it waited, at most
//! `returnMax`.

use rb_sim_math::{len2, sqrt};

use super::{EPSILON, MonsterSet, PET_WORDS, SHOT_STEP, Shot, blocked};
use crate::zone::systems::footwork;
use crate::zone::systems::skills::CastCtx;
use crate::zone::world::{ZoneEvent, ZoneEventKind, ZoneWorld};

/// The longest a missile flies back, in seconds.
const HOME_MAX_S: f32 = 4.0;

/// The way back of a missile.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Back {
    /// Seconds until it turns; 0: it does not, or has.
    pub turn: f32,
    /// Its way out is over and it waits to turn.
    pub waiting: bool,
    /// Turns it makes after the next one.
    more: u8,
    /// Seconds it has waited.
    waited: f32,
}

/// A missile of `ctx` leaves.
pub(super) fn leaves(w: &ZoneWorld, ctx: &CastCtx, shot: &mut Shot) {
    let k = w.skills.keys;
    let after = ctx.val(k.return_after);
    if after > 0.0 {
        shot.back.turn = after;
        shot.back.more = ctx.or(k.returns, 1.0).round().clamp(1.0, 8.0) as u8 - 1;
        shot.pierce = i32::MAX / 2;
    }
}

/// Before a tick of flight. `Some(keep)`: the missile does not fly this tick.
pub(super) fn before(w: &mut ZoneWorld, shot: &mut Shot) -> Option<bool> {
    if shot.back.turn <= 0.0 {
        return None;
    }
    let (k, ctx) = (w.skills.keys, shot.ctx);
    let a = usize::from(ctx.owner);
    shot.back.turn -= w.dt;
    let mut called = false;
    if shot.back.waiting {
        shot.back.waited += w.dt;
        let still = ctx.val(k.return_still);
        called = still > 0.0 && footwork::still(w, a, still);
    }
    if !called && shot.back.turn > EPSILON {
        return shot.back.waiting.then_some(true);
    }
    if !w.avatars.used[a] || w.avatars.life[a].dead {
        return Some(false);
    }
    let waited = shot.back.waited;
    let more = shot.back.more;
    shot.back = Back::default();
    if more > 0 {
        shot.back.turn = ctx.val(k.return_after);
        shot.back.more = more - 1;
    }
    let mv = w.avatars.mv[a];
    let (dx, dz) = (mv.x - shot.x, mv.z - shot.z);
    let d = sqrt(len2(dx, dz));
    let speed = sqrt(len2(shot.vx, shot.vz));
    if d <= 0.05 || speed <= 0.0 {
        // It is with its caster already.
        shot.back.waiting = shot.back.turn > 0.0;
        return Some(shot.back.waiting);
    }
    (shot.vx, shot.vz) = (dx / d * speed, dz / d * speed);
    shot.left = (d / speed).min(HOME_MAX_S);
    shot.life = shot.left;
    let ground = w
        .terrain
        .surface_at(shot.x, shot.z)
        .max(w.terrain.surface_at(mv.x, mv.z));
    shot.y0 = ground + if shot.arrow { 1.25 } else { 0.95 };
    shot.y = shot.y0;
    shot.mult *= 1.0
        + (ctx.val(k.return_per_s) * waited)
            .min(ctx.val(k.return_max))
            .max(0.0);
    // Nothing else tells a client that it turned, or where to.
    w.events.push(
        ZoneEvent::new(ZoneEventKind::TurnedBack, ctx.owner, ctx.skill.0)
            .flags(ctx.element as u8)
            .at(shot.x, shot.z)
            .ab(mv.x, mv.z)
            .value((shot.left * 1000.0).round() as u32),
    );
    // A new way: what it met going out it may meet again.
    shot.hit = MonsterSet::EMPTY;
    shot.hit_av = 0;
    shot.hit_pet = [0; PET_WORDS];
    None
}

/// The missile's flight ended. True when it stays, to come back.
pub(super) fn waits(w: &ZoneWorld, shot: &mut Shot) -> bool {
    let stays = shot.back.turn > 0.0;
    shot.back.waiting = stays;
    // Against a wall it waits a step short of it, or it could not leave.
    if stays && blocked(w, shot.x, shot.z, shot.y) {
        let speed = sqrt(len2(shot.vx, shot.vz)).max(1.0e-3);
        shot.x -= shot.vx / speed * SHOT_STEP;
        shot.z -= shot.vz / speed * SHOT_STEP;
    }
    stays
}
