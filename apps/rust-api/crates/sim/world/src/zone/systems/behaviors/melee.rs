// Ported from Brushwild (MIT) src/game/systems/behaviors.ts and skills.ts (missiles, blasts,
// areas, traps) — see THIRD_PARTY_NOTICES.md

use rb_sim_content::common::Element;
use rb_sim_math::{len2, sqrt};

use crate::zone::state::MonsterRef;
use crate::zone::systems::movement::{AVATAR_RADIUS, yaw_from_dir};
use crate::zone::systems::skills::{CastCtx, foe};
use crate::zone::systems::{
    combat, monster_ref_live, openings, pets, placed, pvp, scrapers, tally, tether, wave,
};
use crate::zone::world::ZoneWorld;

use super::*;

pub(super) fn melee(w: &mut ZoneWorld, ctx: &CastCtx) {
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    w.avatars.mv[a].yaw = yaw_from_dir(ctx.aim.dir_x, ctx.aim.dir_z);
    // `lineDur`: no swing, it lands as a mark where it was aimed, within its reach (Blotch).
    if ctx.val(k.line_dur) > 0.0 {
        puddle(w, ctx);
        return;
    }
    let hits = count_of(ctx, k.hits, 1.0);
    // `tallySpill` is the last cut's.
    let mut cut = *ctx;
    if hits > 1 && ctx.val(k.tally_spill) > 0.0 {
        cut.params.set(k.tally_spill, 0.0);
    }
    let (struck, first) = strike(w, &cut, 1.0);
    if let Some(first) = first {
        pack_strike(w, ctx, &struck, first);
        tally::copy(w, ctx, first);
    }
    tally::double(w, ctx);
    wave::throw(w, ctx);
    torn(w, ctx);
    rebuke(w, ctx);
    let jumps = first.filter(|_| ctx.val(k.stroke_jump) > 0.0);
    for i in 1..hits {
        let swing = if i + 1 < hits { &cut } else { ctx };
        let kind = match jumps.and_then(|m| w.monster_ref(m as u16)) {
            Some(first) => PendingKind::Flick { first },
            None => PendingKind::Swing { mult: 1.0 },
        };
        later(w, 0.09 * i as f32, swing, kind);
    }
    let echo = ctx.val(k.echo);
    if echo != 0.0 {
        later(w, 0.22, ctx, PendingKind::Swing { mult: echo });
    }
    if ctx.val(k.finals) > 0.0 {
        later(w, FINALS_AFTER, ctx, PendingKind::Finals);
    }
}

/// `strokeJump`: the second cut leaves the foe `first` for the nearest one within that many metres
/// of it that lacks the cut's kind. With none it stays.
pub(super) fn flick(w: &mut ZoneWorld, ctx: &CastCtx, first: MonsterRef) {
    let k = w.skills.keys;
    let a = ctx.owner as usize;
    if !monster_ref_live(w, first) {
        strike(w, ctx, 1.0);
        return;
    }
    let from = w.monsters.pos[usize::from(first.slot)];
    let reach = ctx.val(k.stroke_jump);
    let bit = 1_u8 << (ctx.val(k.tally_kind).round().clamp(1.0, 3.0) as u8 - 1);
    let next = closest(w, ctx.owner, from.x, from.z, |w, m, _| {
        if m == usize::from(first.slot) || !near(w, ctx.owner, m, from.x, from.z, reach) {
            return false;
        }
        w.monster_ref(m as u16)
            .is_some_and(|who| tally::kinds_on(w, a, tally::Debtor::Monster(who)) & bit == 0)
    });
    let m = next.unwrap_or(usize::from(first.slot));
    if next.is_some() {
        let to = w.monsters.pos[m];
        chain_event(w, ctx.owner, m as u16, (from.x, from.z), (to.x, to.z));
    }
    hit(w, ctx, m, k.coef, 1.0, None, false);
}

/// The seconds between a sweep and its last strikes.
const FINALS_AFTER: f32 = 0.35;
/// `finalOne`: the strikes on the one foe before what the other corrected ones add, and the most.
const FINAL_ONE: usize = 3;
const FINAL_ONE_MAX: usize = 6;

/// `finals`: every foe within `finalReach` that the caster holds a kind on is struck once for
/// `coefFinal`, that many at most, as a finisher: its kinds multiply the strike and are spent. With
/// `finalOne` all strikes fall on the foe with the most kinds: 3, and 1 more for each other, 6 at
/// most. `finalHeal` mends the caster that share of max life for each foe struck.
pub(super) fn finals(w: &mut ZoneWorld, ctx: &CastCtx) {
    let k = w.skills.keys;
    let a = ctx.owner as usize;
    let mv = w.avatars.mv[a];
    let reach = ctx.val(k.final_reach);
    let most = ctx.val(k.finals).round().max(0.0) as usize;
    let mut found = [(tally::Debtor::Avatar(0), 0_u8); tally::TALLY_SLOTS];
    let n = tally::marked(w, a, &mut found);
    let mut near_by = 0;
    for i in 0..n {
        let inside = tally::spot(w, found[i].0)
            .is_some_and(|(x, z)| len2(x - mv.x, z - mv.z) <= reach * reach);
        if inside {
            found[near_by] = found[i];
            near_by += 1;
        }
    }
    if near_by == 0 {
        return;
    }
    let mut blow = *ctx;
    blow.params.set(k.coef, ctx.val(k.coef_final));
    blow.params.set(k.kind_clear, 1.0);
    blow.params.set(k.tally_kind, 0.0);
    let struck = if ctx.val(k.final_one) > 0.0 {
        let mut best = 0;
        for i in 1..near_by {
            if found[i].1 > found[best].1 {
                best = i;
            }
        }
        let strikes = (FINAL_ONE + near_by - 1).min(FINAL_ONE_MAX);
        for _ in 0..strikes {
            final_strike(w, &blow, found[best].0);
        }
        1
    } else {
        let struck = near_by.min(most);
        for f in &found[..struck] {
            final_strike(w, &blow, f.0);
        }
        struck
    };
    tally::wipe(w, &blow);
    let heal = ctx.val(k.final_heal) * struck as f32;
    if heal > 0.0 && !w.avatars.life[a].dead {
        let max = w.avatars.life[a].max_hp;
        combat::heal_avatar(w, a, max * heal, true);
    }
}

fn final_strike(w: &mut ZoneWorld, ctx: &CastCtx, who: tally::Debtor) {
    let k = w.skills.keys;
    let a = ctx.owner as usize;
    let Some((x, z)) = tally::spot(w, who) else {
        return;
    };
    blast_event(w, ctx.owner, x, z, 0.8, ctx.element, 0);
    match who {
        tally::Debtor::Monster(m) => hit(w, ctx, usize::from(m.slot), k.coef, 1.0, None, false),
        tally::Debtor::Avatar(b) => {
            if pvp::can_damage(w, a, usize::from(b)) {
                hit_player(w, ctx, usize::from(b), k.coef, 1.0, false);
            }
        }
    }
}

/// A melee with `lineDur`: a point mark at the aim, no farther than its reach.
fn puddle(w: &mut ZoneWorld, ctx: &CastCtx) {
    let mv = w.avatars.mv[ctx.owner as usize];
    let reach = ctx.or(w.keys.p.reach, 1.9);
    let aimed = ctx
        .aim
        .target
        .filter(|&t| monster_ref_live(w, t))
        .map(|t| w.monsters.pos[usize::from(t.slot)])
        .map_or((ctx.aim.x, ctx.aim.z), |p| (p.x, p.z));
    let (dx, dz) = (aimed.0 - mv.x, aimed.1 - mv.z);
    let d = sqrt(len2(dx, dz));
    let at = if d > reach {
        (mv.x + dx / d * reach, mv.z + dz / d * reach)
    } else {
        aimed
    };
    placed::lay(w, ctx, at, at);
}

/// A melee's `zoneDur`: its arc stays that long as ground that slows by `zoneSlow`, a circle as wide
/// as the swing reaches.
fn torn(w: &mut ZoneWorld, ctx: &CastCtx) {
    let k = w.skills.keys;
    let duration = ctx.val(k.zone_dur);
    if duration <= 0.0 {
        return;
    }
    let mv = w.avatars.mv[ctx.owner as usize];
    let r = ctx.or(w.keys.p.reach, 1.9) * 0.5;
    add_area(
        w,
        Area {
            x: mv.x + ctx.aim.dir_x * r,
            z: mv.z + ctx.aim.dir_z * r,
            r,
            left: duration,
            element: Element::Physical,
            follow: false,
            tick: 0.4,
            next: 0.05,
            damage: false,
            slow: ctx.val(k.zone_slow),
            volley: false,
            fired: 0,
            trail: false,
            drained: 0.0,
            ctx: *ctx,
        },
    );
}

/// What a swing asks of the companions, aimed at the first foe it struck: `point` makes it
/// Pointed (Lash); `petStrike` has every companion in reach of a struck foe strike too, for
/// `genPerPet` resource each (Whipcrack).
fn pack_strike(w: &mut ZoneWorld, ctx: &CastCtx, struck: &MonsterSet, first: usize) {
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    let point = ctx.val(k.point);
    if point > 0.0 {
        pets::point(w, a, first, point);
        if ctx.val(k.call_in) > 0.0 {
            pets::orders::call_in(w, a, ctx.val(k.call_in));
        }
    }
    let coef = ctx.val(k.pet_strike);
    if coef <= 0.0 {
        return;
    }
    let n = pets::pet_strike(w, a, struck, first, coef);
    let per = ctx.val(k.gen_per_pet);
    if per > 0.0 && n > 0 {
        combat::gain(w, a, per * n as f32, true);
    }
}

/// `genPerTaunted`: resource for each foe near that the caster holds Taunted, at most
/// [`TAUNT_BARRIER_FOES`] of them (Rebuke).
fn rebuke(w: &mut ZoneWorld, ctx: &CastCtx) {
    let per = ctx.val(w.skills.keys.gen_per_taunted);
    if per <= 0.0 {
        return;
    }
    let a = ctx.owner as usize;
    let mv = w.avatars.mv[a];
    let taunted = (0..w.monsters.used.len())
        .filter(|&m| near(w, ctx.owner, m, mv.x, mv.z, TAUNTED_SEEK) && taunted_by(w, m, ctx.owner))
        .count();
    if taunted > 0 {
        combat::gain(w, a, per * taunted.min(TAUNT_BARRIER_FOES) as f32, true);
    }
}

/// One swing: the aimed foe first, then the closest in the arc, up to `targets`. Returns the
/// monsters it struck and the first of them.
pub(super) fn strike(w: &mut ZoneWorld, ctx: &CastCtx, mult: f32) -> (MonsterSet, Option<usize>) {
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    // `strikeLines`: it falls along the caster's lines, with one that near.
    if ctx.val(k.strike_lines) > 0.0
        && let Some(done) = placed::strike_lines(w, ctx, mult)
    {
        return done;
    }
    let reach = ctx.or(w.keys.p.reach, 1.9);
    let arc = ctx.or(k.arc, 0.3);
    let targets = count_of(ctx, k.targets, 1.0);
    let mv = w.avatars.mv[a];
    // `onTether`: all round the held foe, as far as its `radius` or its reach.
    let centre = tether::centre(w, ctx);
    let (x, z) = centre.unwrap_or((mv.x, mv.z));
    let reach = centre.map_or(reach, |_| ctx.or(k.radius, reach));
    let aim = ctx.aim;
    let mut struck = MonsterSet::EMPTY;
    let mut spared = MonsterSet::EMPTY;
    let mut first = None;
    // A Scraper (or its foe) the cast is for comes before any monster.
    let rival = scrapers::aimed(w, a).filter(|&b| strike_rival(w, ctx, mult, b));
    let named = u32::from(rival.is_some());
    let mut n = named;
    for _ in named..targets {
        let mut best = openings::forks::cut(w, ctx, reach, arc);
        let mut best_d = if best.is_some() { f32::MIN } else { f32::MAX };
        for m in 0..w.monsters.used.len() {
            if !foe(w, ctx.owner, m) || struck.has(m) {
                continue;
            }
            let p = &w.monsters.pos[m];
            let (dx, dz) = (p.x - x, p.z - z);
            let d = sqrt(len2(dx, dz));
            if d > reach + w.monsters.info[m].radius
                || (centre.is_none() && d > 0.6 && (dx * aim.dir_x + dz * aim.dir_z) / d < arc)
            {
                continue;
            }
            let aimed = aim
                .target
                .is_some_and(|t| t.slot as usize == m && t.generation == w.monsters.generation[m]);
            let order = if aimed { -1.0 } else { d };
            if order < best_d {
                best = Some(m);
                best_d = order;
            }
        }
        let Some(m) = best else {
            // No monster left in the arc: the rest of the swing may find players (P27).
            strike_players(w, ctx, mult, targets - n, rival);
            break;
        };
        n += 1;
        struck.insert(m);
        // `tetherKeepTurn`: a foe the caster turned is not hurt, nor struck by the companions.
        if tether::spared(w, ctx, m) {
            spared.insert(m);
            continue;
        }
        first = first.or(Some(m));
        let burning = w.monsters.statuses[m].has(w.keys.s.burn);
        hit(w, ctx, m, k.coef, mult, None, false);
        let radius = ctx.val(k.explode);
        if burning && radius > 0.0 {
            burst(w, ctx, m, radius, mult);
        }
    }
    struck.remove_all(&spared);
    (struck, first)
}

/// A melee skill's `explode`: a Burning foe it strikes bursts on every foe within `radius`,
/// itself included, for `explodeCoef` (Flare).
fn burst(w: &mut ZoneWorld, ctx: &CastCtx, m: usize, radius: f32, mult: f32) {
    let at = w.monsters.pos[m];
    blast_event(w, ctx.owner, at.x, at.z, radius, Element::Fire, 0);
    let coef = w.skills.keys.explode_coef;
    for o in 0..w.monsters.used.len() {
        if near(w, ctx.owner, o, at.x, at.z, radius) {
            hit(w, ctx, o, coef, mult, Some((at.x, at.z)), true);
        }
    }
}

/// A swing at avatar `b`, the one it is for. False when it does not reach.
fn strike_rival(w: &mut ZoneWorld, ctx: &CastCtx, mult: f32, b: usize) -> bool {
    let k = w.skills.keys;
    let mv = w.avatars.mv[ctx.owner as usize];
    let p = w.avatars.mv[b];
    let reach = ctx.or(w.keys.p.reach, 1.9) + AVATAR_RADIUS;
    let (dx, dz) = (p.x - mv.x, p.z - mv.z);
    let d = sqrt(len2(dx, dz));
    let aside = (dx * ctx.aim.dir_x + dz * ctx.aim.dir_z) / d.max(0.01) < ctx.or(k.arc, 0.3);
    if d > reach || (d > 0.6 && aside) {
        return false;
    }
    hit_player(w, ctx, b, k.coef, mult, false);
    true
}

/// The players a swing reaches once its monsters ran out, closest first; not `done`.
fn strike_players(w: &mut ZoneWorld, ctx: &CastCtx, mult: f32, targets: u32, done: Option<usize>) {
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    let reach = ctx.or(w.keys.p.reach, 1.9);
    let arc = ctx.or(k.arc, 0.3);
    let mv = w.avatars.mv[a];
    let centre = tether::centre(w, ctx);
    let (x, z) = centre.unwrap_or((mv.x, mv.z));
    let reach = centre.map_or(reach, |_| ctx.or(k.radius, reach));
    let aim = ctx.aim;
    let mut struck: u128 = done.map_or(0, |b| 1 << (b % 128));
    let focus = openings::focus_avatar(w, ctx, reach, arc).filter(|&b| done != Some(b));
    for _ in 0..targets {
        let mut best = focus.filter(|&b| !w.avatars.life[b].dead);
        let mut best_d = if best.is_some() { f32::MIN } else { f32::MAX };
        for b in 0..w.avatars.used.len().min(128) {
            if b == a || struck & (1 << b) != 0 || !w.avatars.used[b] || w.avatars.life[b].dead {
                continue;
            }
            let p = &w.avatars.mv[b];
            let (dx, dz) = (p.x - x, p.z - z);
            let d = sqrt(len2(dx, dz));
            if d > reach + AVATAR_RADIUS
                || (centre.is_none() && d > 0.6 && (dx * aim.dir_x + dz * aim.dir_z) / d < arc)
                || d >= best_d
                || !pvp::can_damage(w, a, b)
            {
                continue;
            }
            best = Some(b);
            best_d = d;
        }
        let Some(b) = best else {
            strike_pet(w, ctx, mult);
            return;
        };
        struck |= 1 << b;
        // The cuts a focused swing puts on one player are one blow under its cap.
        let cuts = if focus == Some(b) { targets } else { 1 };
        hit_player_part(w, ctx, b, k.coef, mult, false, cuts);
    }
}

/// The closest enemy companion in a swing's arc, once its monsters and players ran out.
fn strike_pet(w: &mut ZoneWorld, ctx: &CastCtx, mult: f32) {
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    let reach = ctx.or(w.keys.p.reach, 1.9);
    let arc = ctx.or(k.arc, 0.3);
    let mv = w.avatars.mv[a];
    let aim = ctx.aim;
    let mut best = None;
    let mut best_d = f32::MAX;
    for p in 0..w.pets.companion_base() {
        let pet = &w.pets.list[p];
        if !pet.live() || pet.owner as usize == a {
            continue;
        }
        let (dx, dz) = (pet.x - mv.x, pet.z - mv.z);
        let d = sqrt(len2(dx, dz));
        if d > reach + pet.radius
            || (d > 0.6 && (dx * aim.dir_x + dz * aim.dir_z) / d < arc)
            || d >= best_d
            || !pvp::can_damage(w, a, pet.owner as usize)
        {
            continue;
        }
        best = Some(p);
        best_d = d;
    }
    if let Some(p) = best {
        hit_pet(w, ctx, p, k.coef, mult);
    }
}
