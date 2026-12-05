// Ported from Brushwild (MIT) src/game/systems/behaviors.ts and skills.ts (missiles, blasts,
// areas, traps) — see THIRD_PARTY_NOTICES.md
//! The 22 skill behaviours (`docs/specs/mmo.md` §8.1, M4). A cast fires its behaviour once; what
//! happens later is a [`Pending`] action (the reference's timer closures) or a [`Shot`],
//! [`Blast`], [`Area`], [`Trap`] or [`glyphs`] entry that carries the cast with it. Dashes move in the movement
//! step ([`run_dash`]).

use rb_sim_content::combat::{Behavior, SkillDef};
use rb_sim_content::ids::ParamId;

use crate::zone::systems::glyphs::{self};
use crate::zone::systems::skills::CastCtx;
use crate::zone::systems::{
    combat, laid, monster_ref_live, openings, pets, placed, rods, shell, soak, switches, tally,
    tether,
};
use crate::zone::world::{MAX_MONSTERS, ZoneWorld};

/// A dash moves in steps no longer than this, so it cannot jump through an obstacle.
const DASH_STEP: f32 = 0.4;
/// Seconds before a beam cast twice starts over.
const AGAIN: f32 = 0.35;
/// Missiles check the ground at least this often along their path.
const SHOT_STEP: f32 = 1.0;
/// A missile's radius when the skill names none.
const SHOT_RADIUS: f32 = 0.45;
/// How far ahead of its owner a missile leaves, a little more than which still counts as there.
const MUZZLE_REACH: f32 = 0.65;
/// A foe this far behind an archer is behind it, not on its spot.
const BEHIND_BOW: f32 = 0.25;
/// Monsters one missile can reach in one tick.
const SHOT_CONTACTS: usize = 48;
/// Words of a shot's companion bitset: every pet slot of a full zone.
const PET_WORDS: usize = crate::zone::world::MAX_AVATARS * pets::POOL_PER_AVATAR / 64;
/// A missile contact that is an avatar slot, not a monster (monster slots stay below it).
const AVATAR_CONTACT: u16 = 0x8000;
/// A shot contact on an enemy tamer companion: `PET_CONTACT | pet slot` (PvP).
const PET_CONTACT: u16 = 0x4000;
/// How far a missile's chain jumps (`chain` upgrades).
const SHOT_CHAIN_RANGE: f32 = 6.0;
/// A chain with no target under the cursor takes the nearest foe this close to it.
const CHAIN_SEEK: f32 = 4.0;
/// Most foes `pctPerFoe` counts.
const TAUNT_BARRIER_FOES: usize = 5;
/// How far to each side of a split missile its two new ones leave, in radians.
const SPLIT_TURN: f32 = 0.5;
/// Most frozen foes `barrierPerFoe` counts.
const FROZEN_BARRIER_FOES: usize = 5;
/// Most foes an `onFoes` blast spreads its strikes over: the nearest.
const STRUCK_FOES: usize = 16;
/// The half width of a nova's `column` when the skill names no `width`.
const COLUMN_WIDTH: f32 = 1.2;
/// Seconds a frost reflection's Chill is applied for (`reflectChill`).
pub(crate) const REFLECT_CHILL_S: f32 = 3.0;
/// The most tags a cast carries ([`cast_tags`]).
pub(crate) const MAX_CAST_TAGS: usize = 8;
/// How near a foe the caster Taunted must be for `genPerTaunted` to count it.
const TAUNTED_SEEK: f32 = 8.0;
/// The seconds a leap beside the companions takes (Leap With Them).
const POUNCE_AIR: f32 = 0.35;
/// Where that leap ends, short of the foe's edge.
pub(crate) const POUNCE_GAP: f32 = 1.2;
/// A `pull` landing drags a foe to this far from the landing point.
const GATHER_GAP: f32 = 1.0;
/// Turn between two heads of a beam, in radians.
const BEAM_SPLAY: f32 = 0.26;
/// Slack for timers that reach zero through repeated `f32` steps.
const EPSILON: f32 = 1.0e-4;

mod returning;
pub(crate) use returning::Back;

/// A set of monster slots (the reference's `Set<number>` of struck ids).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct MonsterSet([u64; MAX_MONSTERS.div_ceil(64)]);

impl MonsterSet {
    pub(crate) const EMPTY: Self = Self([0; MAX_MONSTERS.div_ceil(64)]);

    #[inline]
    pub(crate) fn has(&self, m: usize) -> bool {
        self.0[m / 64] & (1 << (m % 64)) != 0
    }

    #[inline]
    pub(crate) fn insert(&mut self, m: usize) {
        self.0[m / 64] |= 1 << (m % 64);
    }

    pub(crate) fn remove_all(&mut self, other: &Self) {
        for (x, y) in self.0.iter_mut().zip(&other.0) {
            *x &= !y;
        }
    }

    /// How many it holds.
    pub(crate) fn len(&self) -> u32 {
        self.0.iter().map(|w| w.count_ones()).sum()
    }
}

mod area;
mod beam;
mod blast;
mod chain;
mod dash;
mod hits;
mod mark;
mod melee;
mod nova;
mod pools;
mod projectile;
mod support;
mod swap;
mod tamer;
mod trap;

pub use dash::{DashMove, step_dash};
pub use pools::{Area, Blast, Shot, Trap};

pub(crate) use area::channeling;
pub(crate) use dash::{
    Dash, drag_to, loose_nearest, rollback_aim, rooted, run_dash, segment_distance2,
};
pub(crate) use hits::{
    avatar_near, blast_event, cast_tags, chain_event, closest, element_tag, explode, hit,
    hit_around, hit_player, near, payout, pet_near, provoke, spread,
};
pub(crate) use nova::lane_strike;
pub(crate) use pools::{Pending, PendingKind, add_blast, later, push};
pub(crate) use support::ally_near;
pub(crate) use swap::{Partner, swap_partner};
pub(crate) use tamer::leap_beside;
pub(crate) use trap::snag;

use area::run_areas;
use beam::{burn_beam, rime};
use blast::{nearest_foes, run_blasts};
use dash::{drag, entry_time};
use hits::{hit_pet, hit_player_part};
use melee::{finals, flick, strike};
use nova::{column_strike, haste_self, pulse, refill};
use pools::add_area;
use projectile::{blocked, launch, muzzle, run_shots, split_shot, turned, volley};
use support::{barrier, buff, heal, set_reflect, taunted_by};
use tamer::{command, rally, summon};
use trap::{run_traps, spring_all};

/// A whole number of at least one (`Math.max(1, Math.round(P.x ?? 1))`).
#[inline]
fn count_of(ctx: &CastCtx, key: ParamId, or: f32) -> u32 {
    ctx.or(key, or).round().clamp(1.0, 64.0) as u32
}

// ---------------------------------------------------------------------------------------------
// Firing

/// These behaviours fire when the cast starts, not at its hit point.
#[inline]
pub(crate) const fn instant(behavior: Behavior) -> bool {
    matches!(
        behavior,
        Behavior::Dash | Behavior::Leap | Behavior::Swap | Behavior::Brace
    )
}

/// The hit point of a cast.
pub(crate) fn fire(w: &mut ZoneWorld, ctx: &CastCtx, def: &'static SkillDef) {
    run_behavior(w, ctx, def);
    openings::forks::fired(w, ctx, def);
}

fn run_behavior(w: &mut ZoneWorld, ctx: &CastCtx, def: &'static SkillDef) {
    // `layAgain`: what springs from now on is laid again.
    laid::open(w, ctx);
    tether::gather(w, ctx);
    match def.behavior {
        Behavior::Melee => melee::melee(w, ctx),
        Behavior::Projectile => projectile::projectile(w, ctx),
        Behavior::Nova => nova::nova(w, ctx),
        Behavior::Blast => blast::blast(w, ctx, def),
        Behavior::Zone => area::zone(w, ctx, def),
        Behavior::Dash => dash::dash(w, ctx),
        Behavior::Leap => dash::leap(w, ctx),
        Behavior::Buff => buff(w, ctx, def),
        Behavior::Heal => heal(w, ctx),
        Behavior::Barrier => barrier(w, ctx),
        Behavior::Chain => chain::chain(w, ctx, def),
        Behavior::Trap => trap::trap(w, ctx),
        Behavior::Mark => mark::mark(w, ctx, def),
        Behavior::Beam => beam::beam(w, ctx),
        Behavior::Summon => summon(w, ctx, def),
        Behavior::Command => command(w, ctx, def),
        Behavior::Rally => rally(w, ctx, def),
        Behavior::Swap => swap::swap(w, ctx),
        Behavior::Inscribe => glyphs::inscribe(w, ctx, def),
        Behavior::Brace => soak::start(w, ctx),
        Behavior::Place => placed::place(w, ctx, def),
        Behavior::Tether => tether::fire(w, ctx, def),
    }
    shell::arm(w, ctx);
}

// ---------------------------------------------------------------------------------------------
// The tick

fn run_pending(w: &mut ZoneWorld) {
    // Take what is due out first: an action may queue more.
    let tick = w.tick;
    let s = &mut w.skills;
    s.due.clear();
    let mut keep = 0;
    for i in 0..s.pending.len() {
        let p = s.pending[i];
        if p.due <= tick {
            s.due.push(p);
        } else {
            s.pending[keep] = p;
            keep += 1;
        }
    }
    s.pending.truncate(keep);
    for i in 0..w.skills.due.len() {
        let p = w.skills.due[i];
        let a = p.ctx.owner as usize;
        let dead = w.avatars.life[a].dead;
        match p.kind {
            PendingKind::Hop {
                target,
                mult,
                x,
                z,
                jumped,
            } => {
                if monster_ref_live(w, target) {
                    let m = target.slot as usize;
                    let to = w.monsters.pos[m];
                    chain_event(w, p.ctx.owner, target.slot, (x, z), (to.x, to.z));
                    let coef = w.skills.keys.coef;
                    hit(w, &p.ctx, m, coef, mult, Some((x, z)), false);
                    // `jumpInk`: each jump writes ink (Margin Note).
                    let ink = p.ctx.val(w.skills.keys.jump_ink);
                    if jumped && ink > 0.0 && !dead {
                        combat::gain(w, a, ink, false);
                    }
                }
            }
            PendingKind::Arc { from, to } => {
                chain_event(w, p.ctx.owner, crate::zone::state::NONE, from, to);
            }
            // A fallen caster swings, shoots and burns no more.
            _ if dead => {}
            PendingKind::Swing { mult } => {
                strike(w, &p.ctx, mult);
            }
            PendingKind::Volley { mult } => volley(w, &p.ctx, mult),
            PendingKind::Pulse { mult } => pulse(w, &p.ctx, mult),
            PendingKind::Beam => burn_beam(w, &p.ctx),
            PendingKind::Flick { first } => flick(w, &p.ctx, first),
            PendingKind::Finals => finals(w, &p.ctx),
            PendingKind::Wipe => tally::wipe(w, &p.ctx),
            PendingKind::Rime { left } => rime(w, &p.ctx, left),
            PendingKind::Triangle => rods::triangle(w, &p.ctx),
            PendingKind::Burst => shell::burst(w, &p.ctx),
            PendingKind::Split { at, dir, foe, mult } => split_shot(w, &p.ctx, at, dir, foe, mult),
            PendingKind::Catch { mark, seq, foe } => placed::catch(w, mark, seq, foe),
        }
    }
    w.skills.due.clear();
}

/// Pending actions, missiles, blasts, areas and traps, in the reference's order.
pub(crate) fn run(w: &mut ZoneWorld) {
    run_pending(w);
    run_shots(w);
    run_blasts(w);
    run_areas(w);
    run_traps(w);
    glyphs::run(w);
    placed::run(w);
    tether::run(w);
    soak::run(w);
    laid::run(w);
    tally::run(w);
    switches::run(w);
    openings::run(w);
}
