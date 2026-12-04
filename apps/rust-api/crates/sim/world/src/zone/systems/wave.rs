//! The waves a basic attack throws (`docs/specs/mmo.md` §15.14, issue #403): a `melee` skill with a
//! `wave` sends one that long toward its aim while it is armed, by a buff with `waveOn` for its
//! `duration` (Hearthfire Brand) or by loads, one a swing, that a dash with `pickUp` took from the
//! marks on its way (Take Up the Fire). A loaded wave is `waveSize` times as long and as wide.

use crate::zone::systems::behaviors;
use crate::zone::systems::placed::PLACED_SLOTS;
use crate::zone::systems::skills::{CastCtx, ticks};
use crate::zone::world::ZoneWorld;

/// Seconds a load keeps when the skill names none.
const KEEP_S: f32 = 10.0;

/// What arms an avatar's waves.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Waves {
    /// Every swing throws one until this tick.
    pub until: u64,
    /// Swings that throw a larger one, kept until `keep`.
    pub loads: u8,
    pub size: f32,
    pub keep: u64,
}

/// `waveOn`: the swings of the next `seconds` throw a wave.
pub(crate) fn arm(w: &mut ZoneWorld, ctx: &CastCtx, seconds: f32) {
    if ctx.val(w.skills.keys.wave_on) > 0.0 {
        let until = w.tick + ticks(w, seconds);
        let v = &mut w.skills.avatars[usize::from(ctx.owner)].waves;
        v.until = v.until.max(until);
    }
}

/// `n` more swings throw a wave of the cast's `waveSize`, for `waveKeep` seconds.
pub(crate) fn load(w: &mut ZoneWorld, ctx: &CastCtx, n: u32) {
    let k = w.skills.keys;
    let keep = w.tick + ticks(w, ctx.or(k.wave_keep, KEEP_S));
    let tick = w.tick;
    let v = &mut w.skills.avatars[usize::from(ctx.owner)].waves;
    let have = if tick < v.keep { u32::from(v.loads) } else { 0 };
    v.loads = (have + n).min(PLACED_SLOTS as u32) as u8;
    v.size = ctx.or(k.wave_size, 2.0);
    v.keep = keep;
}

/// The wave of a swing, when one is armed: every foe along it takes `coefWave` and the swing's
/// statuses; a Burning one `waveVsBurning` more, and of a loaded wave a Stun of `waveStun`.
pub(crate) fn throw(w: &mut ZoneWorld, ctx: &CastCtx) {
    let k = w.skills.keys;
    let length = ctx.val(k.wave);
    if length <= 0.0 {
        return;
    }
    let tick = w.tick;
    let v = &mut w.skills.avatars[usize::from(ctx.owner)].waves;
    let loaded = v.loads > 0 && tick < v.keep;
    if loaded {
        v.loads -= 1;
    } else if tick >= v.until {
        return;
    }
    let (size, reach) = if loaded {
        (v.size, ctx.val(k.wave_reach))
    } else {
        (1.0, 0.0)
    };
    let mut burning = *ctx;
    burning.more += ctx.val(k.wave_vs_burning);
    let stun = ctx.val(k.wave_stun);
    if loaded && stun > 0.0 {
        burning.params.set(w.keys.p.stun, stun);
        burning.params.set(w.keys.p.stun_chance, 1.0);
    }
    let half = ctx.or(k.wave_width, 1.0) * size;
    let long = length * size + reach;
    behaviors::lane_strike(w, ctx, &burning, long, half, k.coef_wave, 1.0);
}
