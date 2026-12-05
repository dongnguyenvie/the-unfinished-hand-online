// Ported from Brushwild (MIT) src/game/systems/behaviors.ts and skills.ts (missiles, blasts,
// areas, traps) — see THIRD_PARTY_NOTICES.md

use rb_sim_content::combat::{PetPool, SkillDef};
use rb_sim_content::ids::PetId;
use rb_sim_math::{len2, sqrt};

use crate::zone::systems::glyphs::{self};
use crate::zone::systems::movement::yaw_from_dir;
use crate::zone::systems::skills::CastCtx;
use crate::zone::systems::{combat, formations, monster_ref_live, pets, status};
use crate::zone::world::ZoneWorld;

use super::*;

/// `summon`: sketch `count` of the skill's `pet`. A `sketch` pet is a soldier (#189), with
/// `escorts` of the skill's `escort` beside it.
pub(super) fn summon(w: &mut ZoneWorld, ctx: &CastCtx, def: &SkillDef) {
    let Some(kind) = def.pet else {
        return;
    };
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    let n = count_of(ctx, k.count, 1.0);
    if !is_soldier(w, kind) {
        if pets::orders::sketch_roster(w, ctx) {
            return;
        }
        pets::summon(w, a, kind, n);
        return;
    }
    let source = if ctx.val(k.outside) > 0.0 {
        pets::DraftSource::Extra
    } else {
        pets::DraftSource::Skill
    };
    let soldier = pets::Soldier {
        life: 1.0 + ctx.val(k.toughness),
        threat: ctx.or(k.threat, 1.0),
        reach: ctx.or(k.pet_range, 1.0),
        slow: ctx.val(w.keys.p.slow),
        slow_dur: ctx.val(w.keys.p.slow_dur),
        burst: ctx.val(k.ink_burst),
        ..pets::Soldier::plain(source)
    };
    let seconds = ctx.val(k.duration);
    let escorts = ctx.val(k.escorts).round().max(0.0) as u32;
    for (kind, n) in [(Some(kind), n), (def.escort, escorts)] {
        if let Some(kind) = kind
            && n > 0
        {
            let cap =
                w.db.pets
                    .get(kind.index())
                    .map_or(0, |d| usize::from(d.cap));
            pets::draft(w, a, kind, n, cap, seconds, soldier, None);
        }
    }
    // A finisher's Blot lands at the drawer's feet.
    if ctx.val(k.blot) > 0.0 {
        let mv = w.avatars.mv[a];
        glyphs::blot(w, ctx, mv.x, mv.z, 0.0);
    }
}

fn is_soldier(w: &ZoneWorld, kind: PetId) -> bool {
    w.db.pets
        .get(kind.index())
        .is_some_and(|d| d.pool == PetPool::Sketch)
}

/// `command`: `order` 0 sends the companions at the cast's target, with `potency` attack speed
/// (and `perOut` more for each companion out) and `slow` on their hits for `duration`; 1 calls
/// them back to guard; 2 is a [`pounce`]. `pct` mends them, `barrierPct` shields them for
/// `barrierDur`.
pub(super) fn command(w: &mut ZoneWorld, ctx: &CastCtx, def: &SkillDef) {
    if pets::orders::command(w, ctx) {
        return;
    }
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    if ctx.val(k.formation) > 0.0 {
        formations::toggle(w, ctx);
        return;
    }
    if ctx.val(k.erase) > 0.0 {
        formations::erase_weakest(w, ctx, def);
        return;
    }
    let order = ctx.val(k.order);
    if order >= 1.5 {
        pounce(w, ctx);
        return;
    }
    let order = if order >= 0.5 {
        pets::PetOrder::Heel
    } else {
        pets::PetOrder::Attack
    };
    let target = ctx.aim.target.filter(|&t| monster_ref_live(w, t));
    pets::order(w, a, order, target);
    if order == pets::PetOrder::Attack {
        let haste = ctx.val(k.potency) + ctx.val(k.per_out) * pets::live_count(w, a) as f32;
        let (slow, slow_dur) = (ctx.val(w.keys.p.slow), ctx.val(w.keys.p.slow_dur));
        pets::rush(w, a, haste, slow, slow_dur, ctx.val(k.duration));
    }
    pets::mend_all(
        w,
        a,
        ctx.val(k.pct),
        ctx.val(k.barrier_pct),
        ctx.val(k.barrier_dur),
    );
    if ctx.val(k.recall) > 0.0 {
        let taunt = ctx.val(w.keys.p.taunt);
        pets::recall(w, a, taunt, ctx.or(k.radius, 3.0));
        // The owner shares the companions' shield.
        let barrier = ctx.val(k.barrier_pct);
        if barrier > 0.0 {
            combat::barrier_avatar(w, a, barrier, ctx.or(k.barrier_dur, 4.0));
        }
    }
}

/// Pounce: the companions leap on the target for `petStrike` of their blow (`pileOn` more for
/// each beyond the first); with `petFollow` the caster leaps in beside them. A target that fell
/// during the cast takes nothing.
fn pounce(w: &mut ZoneWorld, ctx: &CastCtx) {
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    let Some(t) = ctx.aim.target.filter(|&t| monster_ref_live(w, t)) else {
        return;
    };
    let at = w.monsters.pos[usize::from(t.slot)];
    let edge = w.monsters.info[usize::from(t.slot)].radius;
    pets::pounce(w, a, t, ctx.val(k.pet_strike), ctx.val(k.pile_on));
    if ctx.val(k.pet_follow) > 0.0 {
        leap_beside(w, a, at.x, at.z, edge + POUNCE_GAP);
    }
}

/// A leap of avatar `a` toward `(x, z)` that stops `gap` short of it and lands no blow.
pub(crate) fn leap_beside(w: &mut ZoneWorld, a: usize, x: f32, z: f32, gap: f32) {
    let mv = w.avatars.mv[a];
    let (dx, dz) = (x - mv.x, z - mv.z);
    let l = sqrt(len2(dx, dz));
    let d = l - gap;
    if d <= 0.0 {
        return;
    }
    let (ux, uz) = (dx / l, dz / l);
    w.avatars.mv[a].yaw = yaw_from_dir(ux, uz);
    let mut motion = Dash::line(ux, uz, d / POUNCE_AIR, d);
    motion.leap = true;
    w.skills.avatars[a].dash = Some(motion);
    let life = &mut w.avatars.life[a];
    life.invuln = life.invuln.max(POUNCE_AIR + 0.05);
}

/// `rally`: `revive` sketches the fallen at once, then every companion (with `solo`, only the
/// first) gets `more` damage and `potency` attack speed for `duration`, `pct` mending and a
/// `barrierPct` shield. With `consume` the Rapport it spent is more damage too (`perUnit`), and
/// the caster gets `share` of all of it. `escorts` draws the skill's `escort` for the same time.
pub(super) fn rally(w: &mut ZoneWorld, ctx: &CastCtx, def: &SkillDef) {
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    if ctx.val(k.revive) > 0.0 {
        pets::revive_all(w, a);
    }
    let solo = ctx.val(k.solo) > 0.0;
    let spent = if ctx.val(k.consume) > 0.0 {
        ctx.ink
    } else {
        0.0
    };
    let more = ctx.val(w.keys.p.more) + spent;
    let duration = ctx.val(k.duration);
    pets::boost(w, a, more, ctx.val(k.potency), duration, solo);
    let share = ctx.val(k.share);
    if share > 0.0 && more > 0.0 {
        let id = w.keys.s.boldstrokes;
        status::apply_avatar(w, a, id, duration, more * share, 1);
    }
    pets::mend_all(
        w,
        a,
        ctx.val(k.pct),
        ctx.val(k.barrier_pct),
        ctx.val(k.barrier_dur),
    );
    let escorts = ctx.val(k.escorts).round().max(0.0) as u32;
    if let Some(kind) = def.escort
        && escorts > 0
    {
        let guest = pets::Soldier::plain(pets::DraftSource::Guest);
        let cap = escorts as usize;
        pets::draft(w, a, kind, escorts, cap, duration, guest, None);
    }
}
