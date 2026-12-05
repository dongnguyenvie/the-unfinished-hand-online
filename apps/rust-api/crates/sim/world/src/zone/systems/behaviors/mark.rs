// Ported from Brushwild (MIT) src/game/systems/behaviors.ts and skills.ts (missiles, blasts,
// areas, traps) — see THIRD_PARTY_NOTICES.md

use rb_sim_content::combat::SkillDef;
use rb_sim_math::len2;

use crate::zone::systems::movement::AVATAR_RADIUS;
use crate::zone::systems::skills::CastCtx;
use crate::zone::systems::{monster_ref_live, quarry, riders, status};
use crate::zone::world::ZoneWorld;

use super::*;

pub(super) fn mark(w: &mut ZoneWorld, ctx: &CastCtx, def: &SkillDef) {
    let a = ctx.owner;
    let k = w.skills.keys;
    let target = ctx.aim.target.filter(|&t| monster_ref_live(w, t));
    // With `players` and no monster aimed at: the player nearest the aim.
    let rival = if def.players && target.is_none() {
        riders::nearest(w, usize::from(a), ctx.aim.x, ctx.aim.z, CHAIN_SEEK)
    } else {
        None
    };
    let (x, z, edge) = match (target, rival) {
        (Some(t), _) => {
            let p = w.monsters.pos[t.slot as usize];
            (p.x, p.z, w.monsters.info[t.slot as usize].radius)
        }
        (None, Some((b, _))) => (w.avatars.mv[b].x, w.avatars.mv[b].z, AVATAR_RADIUS),
        (None, None) => return,
    };
    let mv = w.avatars.mv[a as usize];
    // The reference trusts its client's target; the server checks the range (§16.3).
    let reach = def.range + edge + 2.0;
    if len2(x - mv.x, z - mv.z) > reach * reach {
        return;
    }
    let radius = ctx.val(k.radius);
    let duration = ctx.or(k.duration, 8.0);
    let potency = ctx.or(k.potency, 0.3);
    let marked = w.skills.marked;
    let annotated = (ctx.val(k.annotate) > 0.0).then_some(w.skills.annotated);
    // A Mark that jumps is the one quarry: the new cast lifts the old.
    if ctx.val(k.mark_jump) > 0.0 {
        quarry::lift(w, a as usize);
        if def.players {
            riders::lift_marks(w, usize::from(a));
        }
    }
    for m in 0..w.monsters.used.len() {
        let chosen = if radius != 0.0 {
            near(w, a, m, x, z, radius)
        } else {
            target.is_some_and(|t| m == t.slot as usize)
        };
        if chosen {
            status::apply_monster(w, m, marked, duration, potency, 1, Some(a));
            if let Some(id) = annotated {
                status::apply_monster(w, m, id, duration, 0.0, 1, Some(a));
            }
        }
    }
    if def.players {
        for b in 0..w.avatars.used.len() {
            let chosen = if radius != 0.0 {
                avatar_near(w, usize::from(a), b, x, z, radius)
            } else {
                rival.is_some_and(|(r, _)| r == b)
            };
            if chosen {
                let a = usize::from(a);
                riders::afflict(w, a, b, marked, duration, potency, 1);
                if let Some(id) = annotated {
                    riders::afflict(w, a, b, id, duration, 0.0, 1);
                }
            }
        }
    }
    // The line to a player has no monster at its end.
    let end = target.map_or(crate::zone::state::NONE, |t| t.slot);
    chain_event(w, a, end, (mv.x, mv.z), (x, z));
}
