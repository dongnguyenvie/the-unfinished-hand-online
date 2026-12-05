// Ported from Brushwild (MIT) src/game/systems/behaviors.ts and skills.ts (missiles, blasts,
// areas, traps) — see THIRD_PARTY_NOTICES.md

use rb_sim_content::common::SkillTag;
use rb_sim_math::{len2, sin, sin_cos, sqrt};

use crate::zone::state::MonsterRef;
use crate::zone::systems::ember;
use crate::zone::systems::movement::{AVATAR_RADIUS, AvatarMove, yaw_from_dir};
use crate::zone::systems::pvp;
use crate::zone::systems::skills::{CastCtx, MAX_SHOTS, foe};
use crate::zone::world::{ZoneKind, ZoneWorld};

use super::*;

pub(super) fn projectile(w: &mut ZoneWorld, ctx: &CastCtx) {
    // `asBeam`: no missile, the skill is a beam.
    if ctx.val(w.skills.keys.as_beam) > 0.0 {
        beam::beam(w, ctx);
        return;
    }
    // `rime`: no missile, a beam that vents over its ticks.
    if ctx.val(w.skills.keys.rime) > 0.0 {
        let a = ctx.owner as usize;
        w.avatars.mv[a].yaw = yaw_from_dir(ctx.aim.dir_x, ctx.aim.dir_z);
        rime(w, ctx, count_of(ctx, w.skills.keys.ticks, 1.0));
        return;
    }
    volley(w, ctx, 1.0);
    let echo = ctx.val(w.skills.keys.echo);
    if echo != 0.0 {
        later(w, 0.25, ctx, PendingKind::Volley { mult: echo });
    }
}

/// The point a laser or beam leaves from (`muzzleOf`): ahead of the chest, a little to the side.
pub(super) fn muzzle(mv: &AvatarMove) -> (f32, f32) {
    let (s, c) = sin_cos(mv.yaw);
    (mv.x + (c * 0.15 - s * 0.6), mv.z + (s * 0.15 + c * 0.6))
}

/// Rotates the aim by `turn` radians.
pub(super) fn turned(ctx: &CastCtx, turn: f32) -> (f32, f32) {
    let (s, c) = sin_cos(turn);
    (
        ctx.aim.dir_x * c - ctx.aim.dir_z * s,
        ctx.aim.dir_z * c + ctx.aim.dir_x * s,
    )
}

pub(super) fn volley(w: &mut ZoneWorld, ctx: &CastCtx, mult: f32) {
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    let count = count_of(ctx, k.count, 1.0);
    let spread = ctx.or(k.spread, 0.13);
    let mv = w.avatars.mv[a];
    let laser = ctx.val(k.laser) != 0.0;
    for i in 0..count {
        let turn = (i as f32 - (count - 1) as f32 / 2.0) * spread;
        let (dx, dz) = turned(ctx, turn);
        if laser {
            let (x, z) = muzzle(&mv);
            let y = w.terrain.surface_at(mv.x, mv.z) + 0.9;
            launch(w, ctx, (x, z), (dx, dz), mult, Some(y));
        } else {
            let from = (mv.x + dx * 0.6, mv.z + dz * 0.6);
            launch(w, ctx, from, (dx, dz), mult, None);
        }
    }
}

pub(super) fn launch(
    w: &mut ZoneWorld,
    ctx: &CastCtx,
    from: (f32, f32),
    dir: (f32, f32),
    mult: f32,
    y: Option<f32>,
) {
    let Some(def) = w.db.skills.get(ctx.skill.index()) else {
        return;
    };
    let k = w.skills.keys;
    let arrow = def.tags.contains(&SkillTag::Physical) && def.tags.contains(&SkillTag::Ranged);
    // A missile that leaves just ahead of its owner (a laser, given its height, is a beam's).
    let mv = &w.avatars.mv[usize::from(ctx.owner)];
    let (ox, oz) = (from.0 - mv.x, from.1 - mv.z);
    let ahead = ox * dir.0 + oz * dir.1;
    let lead = if y.is_none() && ahead > 0.0 && len2(ox, oz) <= MUZZLE_REACH * MUZZLE_REACH {
        ahead
    } else {
        0.0
    };
    let y =
        y.unwrap_or_else(|| w.terrain.surface_at(from.0, from.1) + if arrow { 1.25 } else { 0.95 });
    let speed = ctx.or(k.speed, 18.0);
    let life = ctx.or(k.life, 0.8);
    let mut shot = Shot {
        x: from.0,
        y,
        z: from.1,
        vx: dir.0 * speed,
        vz: dir.1 * speed,
        left: life,
        radius: ctx.or(k.radius, SHOT_RADIUS),
        element: ctx.element,
        arrow,
        y0: y,
        life,
        lead,
        pierce: ctx.val(k.pierce).round() as i32 + i32::from(ctx.pierce),
        mult,
        plain: false,
        hit: MonsterSet::EMPTY,
        hit_av: 0,
        hit_pet: [0; PET_WORDS],
        ctx: *ctx,
        back: Back::default(),
    };
    returning::leaves(w, ctx, &mut shot);
    let s = &mut w.skills;
    push(&mut s.shots, MAX_SHOTS, &mut s.dropped, shot);
}

/// The two missiles of a `frozenSplit`, to the sides of the one that went on. They split no
/// more and pass the foe they came out of.
pub(super) fn split_shot(
    w: &mut ZoneWorld,
    ctx: &CastCtx,
    at: (f32, f32),
    dir: (f32, f32),
    foe: u16,
    mult: f32,
) {
    let mut side = *ctx;
    side.params.set(w.skills.keys.frozen_split, 0.0);
    let len = sqrt(len2(dir.0, dir.1)).max(1.0e-3);
    let (x, z) = (dir.0 / len, dir.1 / len);
    for turn in [-SPLIT_TURN, SPLIT_TURN] {
        let (s, c) = sin_cos(turn);
        let had = w.skills.shots.len();
        launch(w, &side, at, (x * c - z * s, z * c + x * s), mult, None);
        if w.skills.shots.len() > had
            && let Some(shot) = w.skills.shots.last_mut()
        {
            shot.hit.insert(usize::from(foe));
        }
    }
}

/// Whether the `explode` of a missile bursts on monster `m`: with `explodeBurning` only on a
/// Burning foe (Kindle), with `explodeChilled` only on a Chilled or Frozen one (Shatter), with
/// `explodePoisoned` only on a Poisoned one (Burst Pod).
fn burst_armed(w: &ZoneWorld, ctx: &CastCtx, m: usize) -> bool {
    let k = w.skills.keys;
    let s = &w.monsters.statuses[m];
    let ids = w.keys.s;
    (ctx.val(k.explode_burning) <= 0.0 || s.has(ids.burn))
        && (ctx.val(k.explode_chilled) <= 0.0 || s.has(ids.chill) || s.has(ids.freeze))
        && (ctx.val(k.explode_poisoned) <= 0.0 || s.has(ids.poison))
}

/// What one missile does to the monster it meets (`onShotHit`).
fn shot_hit(w: &mut ZoneWorld, shot: &Shot, m: usize) {
    let ctx = shot.ctx;
    let a = ctx.owner;
    let k = w.skills.keys;
    let from = (shot.x - shot.vx * 0.05, shot.z - shot.vz * 0.05);
    // What the foe held before this blow decides a burst that has a condition.
    let armed = burst_armed(w, &ctx, m);
    let splits = !shot.plain && ember::splits(w, &ctx, m);
    hit(w, &ctx, m, k.coef, shot.mult, Some(from), shot.plain);
    if splits {
        let kind = PendingKind::Split {
            at: (shot.x, shot.z),
            dir: (shot.vx, shot.vz),
            foe: m as u16,
            mult: shot.mult,
        };
        later(w, 0.0, &ctx, kind);
    }
    if shot.plain {
        return;
    }
    let radius = ctx.val(k.explode);
    if radius != 0.0 && armed {
        blast_event(w, a, shot.x, shot.z, radius, shot.element, 0);
        for o in 0..w.monsters.used.len() {
            if o != m && near(w, a, o, shot.x, shot.z, radius) {
                hit(
                    w,
                    &ctx,
                    o,
                    k.explode_coef,
                    shot.mult,
                    Some((shot.x, shot.z)),
                    false,
                );
            }
        }
    }
    let jumps = ctx.val(k.chain).round().clamp(0.0, 64.0) as u32;
    let mut struck = MonsterSet::EMPTY;
    struck.insert(m);
    let mut last = m;
    for j in 0..jumps {
        let p = w.monsters.pos[last];
        let Some(next) = closest(w, a, p.x, p.z, |_, o, d2| {
            !struck.has(o) && d2 < SHOT_CHAIN_RANGE * SHOT_CHAIN_RANGE
        }) else {
            break;
        };
        struck.insert(next);
        let target = MonsterRef {
            slot: next as u16,
            generation: w.monsters.generation[next],
        };
        later(
            w,
            0.06 * (j + 1) as f32,
            &ctx,
            PendingKind::Hop {
                target,
                mult: shot.mult * 0.7,
                x: p.x,
                z: p.z,
                jumped: true,
            },
        );
        last = next;
    }
}

/// The ground (or, in a dungeon, a wall) stops a missile at height `y`.
pub(super) fn blocked(w: &ZoneWorld, x: f32, z: f32, y: f32) -> bool {
    w.terrain.surface_at(x, z) > y - 0.1
        || (w.cfg.kind == ZoneKind::Dungeon && !w.terrain.is_walkable(x, z))
}

/// Where a missile's step looks for foes from: its start, and with `lead` also the way from the spot
/// of the archer it has just left.
#[derive(Clone, Copy)]
struct Sweep {
    start: (f32, f32),
    spot: (f32, f32),
    dir: (f32, f32),
}

impl Sweep {
    fn of(start: (f32, f32), (vx, vz): (f32, f32), lead: f32) -> Self {
        let speed = sqrt(len2(vx, vz)).max(1.0e-4);
        let dir = (vx / speed, vz / speed);
        Self {
            start,
            spot: (start.0 - dir.0 * lead, start.1 - dir.1 * lead),
            dir,
        }
    }

    /// Where along `start → to` the missile first comes within `reach` of `p`. A foe it would pass
    /// by only because it started ahead of its archer comes before its start: below 0. One behind
    /// the archer is not such a foe.
    fn entry(&self, to: (f32, f32), p: (f32, f32), reach: f32) -> Option<f32> {
        if let Some(t) = entry_time(self.start, to, p, reach) {
            return Some(t);
        }
        let behind = (p.0 - self.spot.0) * self.dir.0 + (p.1 - self.spot.1) * self.dir.1;
        if behind < -BEHIND_BOW {
            return None;
        }
        let u = entry_time(self.spot, self.start, p, reach)?;
        let lead = sqrt(len2(self.start.0 - self.spot.0, self.start.1 - self.spot.1));
        let way = sqrt(len2(to.0 - self.start.0, to.1 - self.start.1));
        Some((u - 1.0) * lead / way.max(1.0e-4))
    }

    /// [`Sweep::entry`] for a player, whom a missile also finds `wide` paces past its `reach`
    /// (`reach` of `pvp.json`). Such a near miss lands where the missile passes nearest (at its
    /// end, when `spent` before that), not where it comes within that width: it takes nothing from
    /// whatever stands before that.
    fn entry_player(
        &self,
        to: (f32, f32),
        p: (f32, f32),
        reach: f32,
        wide: f32,
        spent: bool,
    ) -> Option<f32> {
        if let Some(t) = self.entry(to, p, reach) {
            return Some(t);
        }
        // Abeam on this step's way, from the archer's spot on the first one, with a hair to spare
        // for the seam between two steps.
        let (wx, wz) = (to.0 - self.spot.0, to.1 - self.spot.1);
        let way = len2(wx, wz);
        if wide <= 0.0 || way <= 0.0 {
            return None;
        }
        let mut u = ((p.0 - self.spot.0) * wx + (p.1 - self.spot.1) * wz) / way;
        if spent {
            u = u.min(1.0);
        }
        if !(-0.001..=1.001).contains(&u) {
            return None;
        }
        let far = len2(self.spot.0 + wx * u - p.0, self.spot.1 + wz * u - p.1);
        // As `entry` counts: from this step's start, below 0 on the way before it.
        let lead = sqrt(len2(self.start.0 - self.spot.0, self.start.1 - self.spot.1));
        let step = sqrt(len2(to.0 - self.start.0, to.1 - self.start.1)).max(1.0e-4);
        (far <= (reach + wide) * (reach + wide)).then_some((u * sqrt(way) - lead) / step)
    }
}

/// Flies a missile for one tick, sweeping its path so a fast one cannot skip a monster. False
/// when it is spent.
fn step_shot(w: &mut ZoneWorld, shot: &mut Shot) -> bool {
    let dt = w.dt.min(shot.left.max(0.0));
    let from = (shot.x, shot.z);
    let mut to = (from.0 + shot.vx * dt, from.1 + shot.vz * dt);
    shot.left -= w.dt;
    if shot.arrow {
        let done = (1.0 - shot.left.max(0.0) / shot.life).min(1.0);
        shot.y = shot.y0 + 0.45 * sin(core::f32::consts::PI * done) - 0.25 * done;
    }
    let mut spent = shot.left <= EPSILON;
    let length = sqrt(len2(to.0 - from.0, to.1 - from.1));
    let samples = (length / SHOT_STEP).ceil().clamp(1.0, 16.0) as u32;
    for i in 1..=samples {
        let f = i as f32 / samples as f32;
        let (x, z) = (from.0 + (to.0 - from.0) * f, from.1 + (to.1 - from.1) * f);
        if blocked(w, x, z, shot.y) {
            to = (x, z);
            spent = true;
            break;
        }
    }

    let reach_from = Sweep::of(from, (shot.vx, shot.vz), core::mem::take(&mut shot.lead));
    // What the path reaches, in the order it gets there; those it reaches at once stay in slot
    // order, as the reference takes the monsters of one frame in list order.
    let mut contacts = [(0.0_f32, 0_u16); SHOT_CONTACTS];
    let mut n = 0;
    for m in 0..w.monsters.used.len() {
        if !foe(w, shot.ctx.owner, m) || shot.hit.has(m) {
            continue;
        }
        let p = w.monsters.pos[m];
        let reach = w.monsters.info[m].radius + shot.radius;
        let Some(t) = reach_from.entry(to, (p.x, p.z), reach) else {
            continue;
        };
        let mut i = n.min(SHOT_CONTACTS - 1);
        if n == SHOT_CONTACTS && contacts[i].0 <= t {
            continue;
        }
        while i > 0 && contacts[i - 1].0 > t {
            contacts[i] = contacts[i - 1];
            i -= 1;
        }
        contacts[i] = (t, m as u16);
        n = (n + 1).min(SHOT_CONTACTS);
    }
    // Players the owner may hurt (P27), as `AVATAR_CONTACT | slot`.
    let owner = shot.ctx.owner as usize;
    for b in 0..w.avatars.used.len().min(128) {
        if b == owner || shot.hit_av & (1 << b) != 0 || !w.avatars.used[b] || w.avatars.life[b].dead
        {
            continue;
        }
        let p = w.avatars.mv[b];
        // Wider against a player, who is aimed at where it stood.
        let reach = AVATAR_RADIUS + shot.radius;
        let Some(t) = reach_from.entry_player(to, (p.x, p.z), reach, w.db.pvp.reach, spent) else {
            continue;
        };
        if !pvp::can_damage(w, owner, b) {
            continue;
        }
        let mut i = n.min(SHOT_CONTACTS - 1);
        if n == SHOT_CONTACTS && contacts[i].0 <= t {
            continue;
        }
        while i > 0 && contacts[i - 1].0 > t {
            contacts[i] = contacts[i - 1];
            i -= 1;
        }
        contacts[i] = (t, AVATAR_CONTACT | b as u16);
        n = (n + 1).min(SHOT_CONTACTS);
    }
    // Enemy companions (PvP): only when the owner may hurt their owner.
    for q in 0..w.pets.companion_base().min(PET_WORDS * 64) {
        let pet = w.pets.list[q];
        if !pet.live()
            || usize::from(pet.owner) == owner
            || shot.hit_pet[q / 64] & (1 << (q % 64)) != 0
        {
            continue;
        }
        let Some(t) = reach_from.entry(to, (pet.x, pet.z), pet.radius + shot.radius) else {
            continue;
        };
        if !pvp::can_damage(w, owner, usize::from(pet.owner)) {
            continue;
        }
        let mut i = n.min(SHOT_CONTACTS - 1);
        if n == SHOT_CONTACTS && contacts[i].0 <= t {
            continue;
        }
        while i > 0 && contacts[i - 1].0 > t {
            contacts[i] = contacts[i - 1];
            i -= 1;
        }
        contacts[i] = (t, PET_CONTACT | q as u16);
        n = (n + 1).min(SHOT_CONTACTS);
    }
    for &(t, m) in &contacts[..n] {
        if m & PET_CONTACT != 0 {
            let q = usize::from(m & !PET_CONTACT);
            if !w.pets.list[q].live() {
                continue;
            }
            shot.hit_pet[q / 64] |= 1 << (q % 64);
            (shot.x, shot.z) = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            hit_pet(w, &shot.ctx, q, w.skills.keys.coef, shot.mult);
            let through = shot.pierce > 0;
            shot.pierce -= 1;
            if !through {
                return false;
            }
            continue;
        }
        if m & AVATAR_CONTACT != 0 {
            let b = usize::from(m & !AVATAR_CONTACT);
            if w.avatars.life[b].dead {
                continue;
            }
            shot.hit_av |= 1 << b;
            (shot.x, shot.z) = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            hit_player(w, &shot.ctx, b, w.skills.keys.coef, shot.mult, shot.plain);
            let through = shot.pierce > 0;
            shot.pierce -= 1;
            if !through {
                return false;
            }
            continue;
        }
        let m = m as usize;
        if w.monsters.life[m].dead {
            continue;
        }
        shot.hit.insert(m);
        (shot.x, shot.z) = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
        shot_hit(w, shot, m);
        let through = shot.pierce > 0;
        shot.pierce -= 1;
        if !through {
            return false;
        }
    }
    (shot.x, shot.z) = to;
    !spent
}

pub(super) fn run_shots(w: &mut ZoneWorld) {
    let mut keep = 0;
    for i in 0..w.skills.shots.len() {
        let mut shot = w.skills.shots[i];
        let stays = returning::before(w, &mut shot)
            .unwrap_or_else(|| step_shot(w, &mut shot) || returning::waits(w, &mut shot));
        if stays {
            w.skills.shots[keep] = shot;
            keep += 1;
        }
    }
    w.skills.shots.truncate(keep);
}
