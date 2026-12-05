// Ported from Brushwild (MIT) src/game/systems/behaviors.ts and skills.ts (missiles, blasts,
// areas, traps) — see THIRD_PARTY_NOTICES.md

use rb_sim_content::combat::{SkillDef, Targeting};
use rb_sim_content::common::Element;
use rb_sim_math::{TAU, cos, len2, sin, sin_cos, sqrt};

use crate::zone::systems::glyphs::{self};
use crate::zone::systems::skills::{CastCtx, foe};
use crate::zone::systems::{monster_ref_live, placed, resource, rods, scrapers, tally};
use crate::zone::world::ZoneWorld;

use super::*;

pub(super) fn blast(w: &mut ZoneWorld, ctx: &CastCtx, def: &SkillDef) {
    let k = w.skills.keys;
    let mv = w.avatars.mv[ctx.owner as usize];
    let count = count_of(ctx, k.count, 1.0);
    let scatter = ctx.val(k.scatter);
    let r = ctx.or(k.radius, 3.0);
    let on_self = def.targeting == Targeting::Own;
    // `line`: the circles fall one `line` apart from the caster toward the aim.
    let line = ctx.val(k.line);
    // `onFoes`: the circles fall on the foes within `scatter`, in turn from the nearest. With
    // `onAim`, from the aim and not the caster.
    let seeks = ctx.val(k.on_foes) > 0.0;
    let on_aim = ctx.val(k.on_aim) > 0.0;
    let (foes, n) = if seeks {
        let (x, z) = if on_aim {
            (ctx.aim.x, ctx.aim.z)
        } else {
            (mv.x, mv.z)
        };
        nearest_foes(w, ctx.owner, x, z, scatter)
    } else {
        ([0; STRUCK_FOES], 0)
    };
    // `repeatMult`: a circle with no foe of its own, on one that has a circle, is this share.
    let repeat = ctx.val(k.repeat_mult);
    // `atFeet`: under the caster. `hotAround`: while Overheated, around the caster.
    let at_feet = ctx.val(k.at_feet) > 0.0;
    let around = ctx.val(k.hot_around);
    let around = if w.avatars.life[ctx.owner as usize].overflow > 0.0 && !on_aim {
        around
    } else {
        0.0
    };
    // `rodStrikes`: the first circles fall on the caster's rods.
    let (pins, pinned) = rods::strikes(w, ctx);
    for i in 0..count {
        let pin = (i < pinned).then(|| pins.as_slice()[i as usize % pins.as_slice().len()]);
        let prey = if n > 0 && pin.is_none() {
            w.monster_ref(foes[i as usize % n])
        } else {
            None
        };
        let (mut x, mut z) = if line > 0.0 {
            let d = line * (i + 1) as f32;
            (mv.x + ctx.aim.dir_x * d, mv.z + ctx.aim.dir_z * d)
        } else if around > 0.0 {
            let (s, c) = sin_cos(TAU * i as f32 / count as f32);
            let (dx, dz) = (ctx.aim.dir_x, ctx.aim.dir_z);
            (
                mv.x + (dx * c - dz * s) * around,
                mv.z + (dz * c + dx * s) * around,
            )
        } else if on_self || at_feet {
            (mv.x, mv.z)
        } else {
            (ctx.aim.x, ctx.aim.z)
        };
        // `onLines`: they fall along the marks the caster has down, if any.
        let marked = if ctx.val(k.on_lines) > 0.0 {
            let f = (i as f32 + 0.5) / count as f32;
            placed::along(w, usize::from(ctx.owner), f)
        } else {
            None
        };
        if let Some(at) = pin.or(marked) {
            (x, z) = at;
        } else if let Some(prey) = prey {
            let p = &w.monsters.pos[usize::from(prey.slot)];
            (x, z) = (p.x, p.z);
        } else if scatter != 0.0 && (i > 0 || on_self) {
            let angle = w.rng_combat.next_f32() * TAU;
            let d = scatter * (0.35 + 0.65 * w.rng_combat.next_f32());
            x += cos(angle) * d;
            z += sin(angle) * d;
        }
        add_blast(
            w,
            Blast {
                x,
                z,
                r,
                t: 0.0,
                delay: ctx.or(k.delay, 0.5) + ctx.val(k.stagger) * i as f32,
                mult: if repeat > 0.0 && n > 0 && i as usize >= n {
                    repeat
                } else {
                    1.0
                },
                echo: ctx.val(k.echo) != 0.0,
                seeks: seeks && pin.is_none(),
                prey,
                word: None,
                ctx: *ctx,
            },
        );
    }
}

/// Where an `onFoes` strike lands: on its prey, or when that fell on the foe nearest the
/// caster within `scatter`; with nobody left, where it was aimed.
fn retarget(w: &ZoneWorld, b: &mut Blast) {
    let a = b.ctx.owner;
    let prey = b
        .prey
        .filter(|&t| monster_ref_live(w, t) && foe(w, a, t.slot as usize))
        .map(|t| t.slot as usize)
        .or_else(|| {
            let mv = w.avatars.mv[usize::from(a)];
            let (x, z) = if b.ctx.val(w.skills.keys.on_aim) > 0.0 {
                (b.ctx.aim.x, b.ctx.aim.z)
            } else {
                (mv.x, mv.z)
            };
            let reach = b.ctx.val(w.skills.keys.scatter);
            closest(w, a, x, z, |w, m, _| near(w, a, m, x, z, reach))
        });
    if let Some(m) = prey {
        b.x = w.monsters.pos[m].x;
        b.z = w.monsters.pos[m].z;
    }
}

/// The foes of `a` within `reach` of `(x, z)`, nearest first, at most [`STRUCK_FOES`]: their
/// slots in the front of the list, and how many there are.
pub(super) fn nearest_foes(
    w: &ZoneWorld,
    a: u16,
    x: f32,
    z: f32,
    reach: f32,
) -> ([u16; STRUCK_FOES], usize) {
    let mut found = [(0.0_f32, 0_u16); STRUCK_FOES];
    let mut n = 0;
    for m in 0..w.monsters.used.len() {
        if !near(w, a, m, x, z, reach) {
            continue;
        }
        let p = &w.monsters.pos[m];
        let d2 = len2(p.x - x, p.z - z);
        let mut i = n.min(STRUCK_FOES - 1);
        if n == STRUCK_FOES && found[i].0 <= d2 {
            continue;
        }
        while i > 0 && found[i - 1].0 > d2 {
            found[i] = found[i - 1];
            i -= 1;
        }
        found[i] = (d2, m as u16);
        n = (n + 1).min(STRUCK_FOES);
    }
    (found.map(|(_, m)| m), n)
}

fn land_blast(w: &mut ZoneWorld, b: &Blast) {
    if let Some(wording) = b.word {
        glyphs::land(w, b, wording);
        return;
    }
    let mut b = *b;
    if b.seeks {
        retarget(w, &mut b);
    }
    let ctx = b.ctx;
    let k = w.skills.keys;
    // `strikeVent`: each strike takes that much from the caster (Static Charge).
    let vent = ctx.val(k.strike_vent);
    if vent > 0.0 && !w.avatars.life[usize::from(ctx.owner)].dead {
        resource::vent(w, usize::from(ctx.owner), vent);
    }
    let lane = ctx.val(k.column);
    let haul = ctx.val(k.haul);
    if lane > 0.0 {
        // `column`: a crack from the caster toward the aim in place of the circle (Fault Line).
        column_strike(w, &ctx, lane, b.mult);
    } else {
        let mut caught = MonsterSet::EMPTY;
        if haul > 0.0 {
            for m in 0..w.monsters.used.len() {
                if near(w, ctx.owner, m, b.x, b.z, b.r) {
                    caught.insert(m);
                }
            }
        }
        if ctx.val(k.targets) > 0.0 {
            strike_one(w, &b);
        } else if ctx.val(k.self_ring) > 0.0 {
            two_rings(w, &b);
        } else {
            blast_event(w, ctx.owner, b.x, b.z, b.r, ctx.element, 0);
            hit_around(w, &ctx, b.x, b.z, b.r, k.coef, b.mult, Some((b.x, b.z)));
        }
        spring_all(w, &ctx, b.x, b.z, b.r);
        if haul > 0.0 {
            haul_in(w, ctx.owner, &caught, haul);
        }
    }
    let duration = ctx.val(k.zone_dur);
    if duration != 0.0 {
        let fire = ctx.val(k.zone_fire) != 0.0 || ctx.element == Element::Fire;
        add_area(
            w,
            Area {
                x: b.x,
                z: b.z,
                r: b.r,
                left: duration,
                element: if fire { Element::Fire } else { ctx.element },
                follow: false,
                tick: 0.5,
                next: 0.5,
                damage: ctx.val(k.zone_coef) != 0.0,
                slow: ctx.val(k.zone_slow),
                volley: false,
                fired: 0,
                trail: false,
                drained: 0.0,
                ctx,
            },
        );
    }
    if b.echo {
        add_blast(
            w,
            Blast {
                t: 0.0,
                delay: 0.6,
                mult: ctx.val(k.echo),
                echo: false,
                ..b
            },
        );
    }
}

/// A blast with `targets`: only the foe aimed at, or the one nearest the spot within its radius.
/// `tallyPull` draws kinds onto it first (`pullNone` more damage when there were none to draw),
/// `tallyCopy` copies what it holds as the blow lands, and `tallyShed` then takes its own.
fn strike_one(w: &mut ZoneWorld, b: &Blast) {
    let k = w.skills.keys;
    let mut ctx = b.ctx;
    let a = ctx.owner as usize;
    let aimed = ctx
        .aim
        .target
        .filter(|&t| monster_ref_live(w, t) && foe(w, ctx.owner, usize::from(t.slot)))
        .map(|t| usize::from(t.slot));
    // A Scraper (or its foe) the cast is for comes before any monster.
    let named = scrapers::aimed(w, a).filter(|&o| avatar_near(w, a, o, b.x, b.z, b.r));
    let m = aimed
        .or_else(|| {
            closest(w, ctx.owner, b.x, b.z, |w, m, _| {
                near(w, ctx.owner, m, b.x, b.z, b.r)
            })
        })
        .filter(|_| named.is_none());
    let rival = if named.is_some() {
        named
    } else if m.is_none() {
        (0..w.avatars.used.len()).find(|&o| avatar_near(w, a, o, b.x, b.z, b.r))
    } else {
        None
    };
    let (who, at) = match (m, rival) {
        (Some(m), _) => {
            let Some(who) = w.monster_ref(m as u16) else {
                return;
            };
            let p = w.monsters.pos[m];
            (tally::Debtor::Monster(who), (p.x, p.z))
        }
        (None, Some(o)) => {
            let p = w.avatars.mv[o];
            (tally::Debtor::Avatar(o as u16), (p.x, p.z))
        }
        (None, None) => return,
    };
    blast_event(w, ctx.owner, at.0, at.1, b.r, ctx.element, 0);
    if ctx.val(k.tally_pull) > 0.0 && !tally::pull(w, &ctx, who) {
        ctx.more += ctx.val(k.pull_none);
    }
    // Read before the blow: a death clears it.
    let held = tally::entry_on(w, a, who);
    match who {
        tally::Debtor::Monster(m) => {
            hit(
                w,
                &ctx,
                usize::from(m.slot),
                k.coef,
                b.mult,
                Some(at),
                false,
            );
        }
        tally::Debtor::Avatar(o) => hit_player(w, &ctx, usize::from(o), k.coef, b.mult, false),
    }
    if let Some(held) = held {
        tally::copy_from(w, &ctx, held);
        if ctx.val(k.tally_shed) > 0.0 {
            tally::shed(w, a, who);
        }
    }
}

/// `selfRing`: the blast falls at its spot and around the caster. A foe in both is struck once.
fn two_rings(w: &mut ZoneWorld, b: &Blast) {
    let k = w.skills.keys;
    let ctx = b.ctx;
    let a = ctx.owner as usize;
    let mv = w.avatars.mv[a];
    blast_event(w, ctx.owner, b.x, b.z, b.r, ctx.element, 0);
    blast_event(w, ctx.owner, mv.x, mv.z, b.r, ctx.element, 0);
    for m in 0..w.monsters.used.len() {
        if near(w, ctx.owner, m, b.x, b.z, b.r) || near(w, ctx.owner, m, mv.x, mv.z, b.r) {
            hit(w, &ctx, m, k.coef, b.mult, Some((b.x, b.z)), false);
        }
    }
    for o in 0..w.avatars.used.len() {
        if avatar_near(w, a, o, b.x, b.z, b.r) || avatar_near(w, a, o, mv.x, mv.z, b.r) {
            hit_player(w, &ctx, o, k.coef, b.mult, false);
        }
    }
    for p in 0..w.pets.list.len() {
        if pet_near(w, a, p, b.x, b.z, b.r) || pet_near(w, a, p, mv.x, mv.z, b.r) {
            hit_pet(w, &ctx, p, k.coef, b.mult);
        }
    }
}

/// `haul`: the monsters in `caught` are dragged that far toward avatar `a` at once, and stop short
/// of it. Every mark on their way counts. What cannot be knocked back stays, and players are never
/// moved.
fn haul_in(w: &mut ZoneWorld, a: u16, caught: &MonsterSet, haul: f32) {
    if w.avatars.life[usize::from(a)].dead {
        return;
    }
    let mv = w.avatars.mv[usize::from(a)];
    for m in 0..w.monsters.used.len() {
        if !caught.has(m) || !foe(w, a, m) || w.monsters.life[m].under || rooted(w, m) {
            continue;
        }
        let p = w.monsters.pos[m];
        let d = sqrt(len2(mv.x - p.x, mv.z - p.z));
        let go = haul.min(d - GATHER_GAP);
        if go <= 0.0 {
            continue;
        }
        let (dx, dz) = ((mv.x - p.x) / d * go, (mv.z - p.z) / d * go);
        let radius = w.monsters.info[m].radius;
        let to = w.terrain.move_circle(p.x, p.z, dx, dz, radius);
        (w.monsters.pos[m].x, w.monsters.pos[m].z) = to;
        let ai = &mut w.monsters.ai[m];
        ai.push_x = 0.0;
        ai.push_z = 0.0;
        placed::swept(w, m, (p.x, p.z), to);
    }
}

pub(super) fn run_blasts(w: &mut ZoneWorld) {
    let dt = w.dt;
    let s = &mut w.skills;
    s.landing.clear();
    let mut keep = 0;
    for i in 0..s.blasts.len() {
        let mut b = s.blasts[i];
        b.t += dt;
        if b.t < b.delay - EPSILON {
            s.blasts[keep] = b;
            keep += 1;
        } else {
            s.landing.push(b);
        }
    }
    s.blasts.truncate(keep);
    for i in 0..w.skills.landing.len() {
        let b = w.skills.landing[i];
        land_blast(w, &b);
    }
    w.skills.landing.clear();
}
