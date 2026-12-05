// Ported from Brushwild (MIT) src/game/systems/behaviors.ts and skills.ts (missiles, blasts,
// areas, traps) — see THIRD_PARTY_NOTICES.md

use rb_sim_content::combat::SkillDef;
use rb_sim_math::len2;

use crate::zone::state::MonsterRef;
use crate::zone::systems::skills::CastCtx;
use crate::zone::systems::{monster_ref_live, rods, scrapers};
use crate::zone::world::ZoneWorld;

use super::*;

pub(super) fn chain(w: &mut ZoneWorld, ctx: &CastCtx, def: &SkillDef) {
    let a = ctx.owner;
    let k = w.skills.keys;
    let mv = w.avatars.mv[a as usize];
    let aim = ctx.aim;
    // At a Scraper (or its foe) it is one bolt: a chain jumps between monsters only.
    if let Some(b) = scrapers::aimed(w, a as usize) {
        let p = w.avatars.mv[b];
        chain_event(w, a, crate::zone::state::NONE, (mv.x, mv.z), (p.x, p.z));
        if len2(p.x - mv.x, p.z - mv.z) <= (def.range + 2.0) * (def.range + 2.0) {
            hit_player(w, ctx, b, k.coef, 1.0, false);
        }
        return;
    }
    let first = aim
        .target
        .filter(|&t| monster_ref_live(w, t))
        .map(|t| t.slot as usize)
        .or_else(|| {
            closest(w, a, aim.x, aim.z, |w, m, _| {
                near(w, a, m, aim.x, aim.z, CHAIN_SEEK)
            })
        })
        .filter(|&m| {
            let p = &w.monsters.pos[m];
            let reach = def.range + 2.0;
            len2(p.x - mv.x, p.z - mv.z) <= reach * reach
        });
    let Some(first) = first else {
        chain_event(w, a, crate::zone::state::NONE, (mv.x, mv.z), (aim.x, aim.z));
        return;
    };
    if ctx.val(k.rod_bounce) > 0.0 {
        bounce(w, ctx, first);
        return;
    }
    let jumps = ctx.or(k.jumps, 4.0).round().clamp(0.0, 64.0) as u32;
    // `bareJumps`: until it has gone through a rod it jumps only that often.
    let bare = ctx.val(k.bare_jumps).round().clamp(0.0, 64.0) as u32;
    let mut through = false;
    let range = ctx.or(k.jump_range, 6.0);
    let falloff = ctx.or(k.falloff, 0.9);
    let mut struck = MonsterSet::EMPTY;
    let mut twice = MonsterSet::EMPTY;
    let mut from = (mv.x, mv.z);
    let mut mult = 1.0;
    let mut current = Some(first);
    // `rodJump`: it may jump through each of the caster's rods once, which renews its falloff.
    let mut relay = rods::Relay::of(w, ctx);
    for j in 0..=jumps {
        let Some(m) = current else {
            break;
        };
        if struck.has(m) {
            twice.insert(m);
        }
        struck.insert(m);
        let target = MonsterRef {
            slot: m as u16,
            generation: w.monsters.generation[m],
        };
        let p = w.monsters.pos[m];
        let next = if j < jumps {
            let straight = bare == 0 || through || j < bare;
            relay.next(w, a, (p.x, p.z), range, &struck, &twice, straight)
        } else {
            None
        };
        // `lastStun`: the jump the chain ends on Stuns.
        let mut hop = *ctx;
        let stun = ctx.val(k.last_stun);
        if next.is_none() && stun > 0.0 {
            hop.params.set(w.keys.p.stun, stun);
        }
        later(
            w,
            0.05 * j as f32,
            &hop,
            PendingKind::Hop {
                target,
                mult,
                x: from.0,
                z: from.1,
                jumped: j > 0,
            },
        );
        from = (p.x, p.z);
        mult *= falloff;
        if let Some(jump) = next.filter(|n| n.rods > 0) {
            // The arcs to the rods are seen as the next foe is struck.
            for &rod in &jump.via[..usize::from(jump.rods)] {
                let arc = PendingKind::Arc { from, to: rod };
                later(w, 0.05 * (j + 1) as f32, ctx, arc);
                from = rod;
            }
            mult = 1.0;
            through = true;
        }
        current = next.map(|n| usize::from(n.foe));
    }
}

/// `rodBounce`: the bolt does not leap on: it goes back and forth between monster `m` and the
/// caster's rods within that range of it: 1 hit, and one more at `bounceMult` for each rod,
/// `bounceMax` in all.
fn bounce(w: &mut ZoneWorld, ctx: &CastCtx, m: usize) {
    let a = usize::from(ctx.owner);
    let k = w.skills.keys;
    let mv = w.avatars.mv[a];
    let p = w.monsters.pos[m];
    let target = MonsterRef {
        slot: m as u16,
        generation: w.monsters.generation[m],
    };
    let first = PendingKind::Hop {
        target,
        mult: 1.0,
        x: mv.x,
        z: mv.z,
        jumped: false,
    };
    later(w, 0.0, ctx, first);
    let reach = ctx.val(k.rod_bounce);
    let most = ctx.or(k.bounce_max, 3.0).round().clamp(1.0, 5.0) as u32;
    let mult = ctx.or(k.bounce_mult, 0.8);
    let mut n = 1;
    let rods = rods::of(w, a);
    for &(x, z) in rods.as_slice() {
        if n >= most || len2(x - p.x, z - p.z) > reach * reach {
            continue;
        }
        let at = 0.1 * n as f32;
        let out = PendingKind::Arc {
            from: (p.x, p.z),
            to: (x, z),
        };
        later(w, at - 0.05, ctx, out);
        let back = PendingKind::Hop {
            target,
            mult,
            x,
            z,
            jumped: true,
        };
        later(w, at, ctx, back);
        n += 1;
    }
}
