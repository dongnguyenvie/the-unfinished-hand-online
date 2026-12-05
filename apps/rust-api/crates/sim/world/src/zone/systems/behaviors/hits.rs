// Ported from Brushwild (MIT) src/game/systems/behaviors.ts and skills.ts (missiles, blasts,
// areas, traps) — see THIRD_PARTY_NOTICES.md

use rb_sim_content::combat::{SkillDef, TriggerOn};
use rb_sim_content::common::{Element, SkillTag};
use rb_sim_content::ids::ParamId;
use rb_sim_math::len2;

use crate::rpg::damage::StatusInstance;
use crate::zone::state::MonsterRef;
use crate::zone::systems::ember;
use crate::zone::systems::movement::AVATAR_RADIUS;
use crate::zone::systems::skills::{CastCtx, foe};
use crate::zone::systems::{
    combat, laid, openings, pets, pvp, quarry, riders, skills, status, tally,
};
use crate::zone::world::{ZoneEvent, ZoneEventKind, ZoneWorld, event_flags};

use super::*;

/// Monster `m` is a foe of `a` within `r` of `(x, z)`, counting its radius.
#[inline]
pub(crate) fn near(w: &ZoneWorld, a: u16, m: usize, x: f32, z: f32, r: f32) -> bool {
    if !foe(w, a, m) {
        return false;
    }
    let p = &w.monsters.pos[m];
    let reach = r + w.monsters.info[m].radius;
    len2(p.x - x, p.z - z) < reach * reach
}

/// The foe closest to `(x, z)` among those `keep` accepts.
pub(crate) fn closest(
    w: &ZoneWorld,
    a: u16,
    x: f32,
    z: f32,
    keep: impl Fn(&ZoneWorld, usize, f32) -> bool,
) -> Option<usize> {
    let mut best = None;
    let mut best_d2 = f32::MAX;
    for m in 0..w.monsters.used.len() {
        if !foe(w, a, m) {
            continue;
        }
        let p = &w.monsters.pos[m];
        let d2 = len2(p.x - x, p.z - z);
        if d2 < best_d2 && keep(w, m, d2) {
            best = Some(m);
            best_d2 = d2;
        }
    }
    best
}

/// One hit of a cast on monster `m`, with the coefficient `coef` names (`Skills.hit`). `plain`
/// leaves the skill's statuses and knock out.
pub(crate) fn hit(
    w: &mut ZoneWorld,
    ctx: &CastCtx,
    m: usize,
    coef: ParamId,
    mult: f32,
    from: Option<(f32, f32)>,
    plain: bool,
) {
    let a = ctx.owner as usize;
    if w.monsters.life[m].dead {
        return;
    }
    let Some(def) = w.db.skills.get(ctx.skill.index()) else {
        return;
    };
    // `consumeChill`: what the blow eats goes first.
    let mult = if plain {
        mult
    } else {
        mult * ember::eat_monster(w, ctx, m)
    };
    // `heldCut` reads the foe before the blow.
    if !plain {
        let held = laid::holds(w, &w.monsters.statuses[m]);
        laid::held_cut(w, ctx, held);
    }
    // What the caster wrote on the foe is collected before the blow: a death would pass it on.
    let had = !plain && tally::wrote_on_monster(w, a, m);
    let mut cashed = 0.0;
    if had && ctx.val(w.skills.keys.cash) > 0.0 && !w.monsters.life[m].under {
        let Some(who) = w.monster_ref(m as u16) else {
            return;
        };
        let (points, raw) = tally::collect(w, ctx, tally::Debtor::Monster(who));
        cashed = points;
        tally::splash(w, ctx, m, points);
        if raw > 0.0 && land_raw(w, ctx, m, def, raw, ctx.element) {
            return;
        }
    }
    let Some(who) = w.monster_ref(m as u16) else {
        return;
    };
    // The kinds it wrote there decide the blow before it lands.
    let finish = if plain {
        tally::Finish::NONE
    } else {
        tally::finish(w, ctx, tally::Debtor::Monster(who))
    };
    // Read before the blow: what it leaves opens nothing for itself.
    let struck_in = openings::blow(w, ctx, tally::Debtor::Monster(who));
    let coef = openings::coef(w, ctx, &struck_in, coef);
    let base = combat::weapon_roll(w, a)
        * ctx.val(coef)
        * mult
        * finish.mul
        * openings::more(w, ctx, &struck_in);
    if base <= 0.0 {
        if !plain {
            touch(w, ctx, m);
            tally::touch_monster(w, a, m);
            tally::struck(w, ctx, m, had, cashed);
        }
        return;
    }
    // The damage over time the foe already holds goes first, so the blow's own stays on it.
    if !plain
        && let Some(dots) = consumed(w, ctx, m)
        && consume_dots(w, ctx, m, def, dots)
    {
        return;
    }
    // Quarry's End reads the Mark before the blow: a death clears it.
    let refunds = ctx.val(w.skills.keys.mark_refund) > 0.0 && quarry::marked_by(w, m, a);
    let (from_x, from_z) = from.unwrap_or((w.avatars.mv[a].x, w.avatars.mv[a].z));
    let mut tags = [SkillTag::Basic; MAX_CAST_TAGS];
    let blow = combat::HeroHit {
        skill: Some(ctx.skill),
        element: ctx.element,
        tags: cast_tags(def, ctx.element, &mut tags),
        base,
        more: ctx.more,
        crit_bonus: struck_in.crit,
        crit_more: struck_in.crit_more,
        from_x,
        from_z,
        params: (!plain).then_some(&ctx.params),
        triggers: true,
    };
    openings::take(w, ctx, &struck_in);
    combat::hero_hit(w, a, m, &blow);
    if finish.twice && !w.monsters.life[m].dead {
        combat::hero_hit(w, a, m, &blow);
    }
    if !plain {
        tally::struck(w, ctx, m, had, cashed);
    }
    if refunds && w.monsters.life[m].dead {
        let owed = core::mem::take(&mut w.skills.avatars[a].owed);
        combat::gain(w, a, owed, false);
    }
}

/// The damage over time a blow on monster `m` consumes first: `consumeDot` takes the Bleed
/// and the Poison (Red Harvest), `consumeMarkedPoison` the Poison of a Marked foe (Venom
/// Burst).
fn consumed(w: &ZoneWorld, ctx: &CastCtx, m: usize) -> Option<Dots> {
    let k = w.skills.keys;
    if ctx.val(k.consume_dot) > 0.0 {
        Some(Dots::All)
    } else if ctx.val(k.consume_marked_poison) > 0.0 && w.monsters.statuses[m].has(w.skills.marked)
    {
        Some(Dots::Poison)
    } else {
        None
    }
}

/// What [`consume_dots`] takes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Dots {
    All,
    Poison,
}

/// What is left of the bleed and the poison on monster `m` (or, with [`Dots::Poison`], of the
/// poison only) lands at once. True when that killed it (the cast's kill triggers then fire
/// here).
fn consume_dots(
    w: &mut ZoneWorld,
    ctx: &CastCtx,
    m: usize,
    def: &'static SkillDef,
    dots: Dots,
) -> bool {
    let k = w.keys;
    // Under the ground it takes no damage, and keeps what it holds.
    if w.monsters.life[m].under {
        return false;
    }
    for (id, element) in [
        (k.s.bleed, Element::Physical),
        (k.s.poison, Element::Poison),
    ] {
        if dots == Dots::Poison && element != Element::Poison {
            continue;
        }
        let Some(dot) = w.monsters.statuses[m].get(id).copied() else {
            continue;
        };
        let rest = dot.potency * dot.left.max(0.0);
        if rest <= 0.0 {
            continue;
        }
        // It is still on the foe while the damage lands, so a death can spread it.
        if land_raw(w, ctx, m, def, rest, element) {
            return true;
        }
        w.monsters.statuses[m].remove(id);
    }
    false
}

/// [`land_raw`] in the element of `ctx`: waiting doses that landed ([`laid`]).
pub(crate) fn payout(w: &mut ZoneWorld, ctx: &CastCtx, m: usize, raw: f32) {
    if let Some(def) = w.db.skills.get(ctx.skill.index())
        && raw > 0.0
    {
        land_raw(w, ctx, m, def, raw, ctx.element);
    }
}

/// A payout of `raw` damage on monster `m`, as damage over time lands it: past its resistance, not
/// its armor, and never a crit. True when that killed it (the cast's kill triggers then fire here).
fn land_raw(
    w: &mut ZoneWorld,
    ctx: &CastCtx,
    m: usize,
    def: &'static SkillDef,
    raw: f32,
    element: Element,
) -> bool {
    let resist = status::monster_resist(w, m, element).min(0.7);
    let vuln = if w.monsters.statuses[m].has(w.keys.s.vulnerable) {
        1.2
    } else {
        1.0
    };
    let amount = (raw * (1.0 - resist) * vuln * (1.0 - w.monsters.info[m].dr))
        .round()
        .max(1.0) as u32;
    let target = w.monster_ref(m as u16);
    combat::damage_monster(w, m, amount, Some(ctx.owner), element, event_flags::DOT);
    let dead = w.monsters.life[m].dead;
    if dead {
        let a = ctx.owner as usize;
        let mut tags = [SkillTag::Basic; MAX_CAST_TAGS];
        let tags = cast_tags(def, ctx.element, &mut tags);
        skills::fire_triggers(w, a, TriggerOn::Kill, Some(ctx.skill), tags, target);
    }
    dead
}

/// Copies the status `from` of the dead monster `dead` onto the `count` foes of avatar `a`
/// nearest it within `radius` (`spread`).
pub(crate) fn spread(
    w: &mut ZoneWorld,
    a: usize,
    dead: usize,
    from: &StatusInstance,
    count: u8,
    radius: f32,
) {
    let at = w.monsters.pos[dead];
    let mut taken = MonsterSet::EMPTY;
    taken.insert(dead);
    for _ in 0..count {
        let Some(m) = closest(w, a as u16, at.x, at.z, |w, m, _| {
            !taken.has(m) && near(w, a as u16, m, at.x, at.z, radius)
        }) else {
            break;
        };
        taken.insert(m);
        // A copy, never a sum: a foe that holds the status keeps the stronger of the two, so
        // a pack passing it round does not grow it.
        if let Some(held) = w.monsters.statuses[m].find_mut(from.id) {
            held.potency = held.potency.max(from.potency);
            held.stacks = held.stacks.max(from.stacks);
            held.left = held.left.max(from.dur);
            held.dur = held.dur.max(held.left);
            held.src = Some(a as u16);
        } else {
            let (dur, potency, stacks) = (from.dur, from.potency, from.stacks);
            status::apply_monster(w, m, from.id, dur, potency, stacks, Some(a as u16));
        }
    }
}

/// A skill without damage still angers its victim and leaves its statuses (`touch`).
pub(super) fn touch(w: &mut ZoneWorld, ctx: &CastCtx, m: usize) {
    let a = ctx.owner;
    let was_chilled = w.monsters.statuses[m].has(w.keys.s.chill);
    provoke(w, a, m);
    combat::leave_statuses(w, a as usize, m, &ctx.params, 0.0, was_chilled);
}

/// Monster `m` turns on avatar `a`.
pub(crate) fn provoke(w: &mut ZoneWorld, a: u16, m: usize) {
    w.monsters.threat[m].add(a, 1.0);
    let ai = &mut w.monsters.ai[m];
    ai.target = a;
    ai.provoked = true;
}

/// Hits every foe within `r` of `(x, z)`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn hit_around(
    w: &mut ZoneWorld,
    ctx: &CastCtx,
    x: f32,
    z: f32,
    r: f32,
    coef: ParamId,
    mult: f32,
    from: Option<(f32, f32)>,
) {
    for m in 0..w.monsters.used.len() {
        if near(w, ctx.owner, m, x, z, r) {
            hit(w, ctx, m, coef, mult, from, false);
        }
    }
    for b in 0..w.avatars.used.len() {
        if avatar_near(w, ctx.owner as usize, b, x, z, r) {
            hit_player(w, ctx, b, coef, mult, false);
        }
    }
    for p in 0..w.pets.list.len() {
        if pet_near(w, ctx.owner as usize, p, x, z, r) {
            hit_pet(w, ctx, p, coef, mult);
        }
    }
}

/// Companion `p` of another avatar is within `r` of `(x, z)` (PvP: the owner's rules decide
/// in [`pets::hit_by_avatar`]).
pub(crate) fn pet_near(w: &ZoneWorld, a: usize, p: usize, x: f32, z: f32, r: f32) -> bool {
    let pet = &w.pets.list[p];
    if !pet.live() || pet.owner as usize == a || w.pets.is_companion(p) {
        return false;
    }
    let reach = r + pet.radius;
    len2(pet.x - x, pet.z - z) < reach * reach
}

/// One hit of a cast on another avatar's companion (PvP): damage only.
pub(super) fn hit_pet(w: &mut ZoneWorld, ctx: &CastCtx, p: usize, coef: ParamId, mult: f32) {
    let a = ctx.owner as usize;
    let base = combat::weapon_roll(w, a) * ctx.val(coef) * mult;
    pets::hit_by_avatar(w, a, p, base, ctx.element);
}

/// Avatar `b` is within `r` of `(x, z)` and avatar `a` may hurt it (PvP, P27).
pub(crate) fn avatar_near(w: &ZoneWorld, a: usize, b: usize, x: f32, z: f32, r: f32) -> bool {
    if b == a || !w.avatars.used[b] || w.avatars.life[b].dead {
        return false;
    }
    let mv = &w.avatars.mv[b];
    let reach = r + AVATAR_RADIUS;
    len2(mv.x - x, mv.z - z) < reach * reach && pvp::can_damage(w, a, b)
}

/// One hit of a cast on avatar `b` (PvP, P27): damage only, no knock or triggers. A skill with
/// `players` leaves its statuses too ([`riders`]), without damage as well; not when `plain`.
pub(crate) fn hit_player(
    w: &mut ZoneWorld,
    ctx: &CastCtx,
    b: usize,
    coef: ParamId,
    mult: f32,
    plain: bool,
) {
    hit_player_part(w, ctx, b, coef, mult, plain, 1);
}

/// [`hit_player`] for a hit that is one of `of` parts of one blow: it takes at most that share of
/// the most a blow may (`riders::blow_max`).
pub(super) fn hit_player_part(
    w: &mut ZoneWorld,
    ctx: &CastCtx,
    b: usize,
    coef: ParamId,
    mult: f32,
    plain: bool,
    of: u32,
) {
    let a = ctx.owner as usize;
    let Some(def) = w.db.skills.get(ctx.skill.index()) else {
        return;
    };
    let finish = if def.players && !plain && pvp::can_damage(w, a, b) {
        tally::finish(w, ctx, tally::Debtor::Avatar(b as u16))
    } else {
        tally::Finish::NONE
    };
    let eaten = if plain {
        1.0
    } else {
        ember::eat_avatar(w, ctx, b)
    };
    let struck_in = openings::blow(w, ctx, tally::Debtor::Avatar(b as u16));
    let coef = openings::coef(w, ctx, &struck_in, coef);
    let base = combat::weapon_roll(w, a)
        * ctx.val(coef)
        * mult
        * finish.mul
        * eaten
        * openings::more(w, ctx, &struck_in);
    let mut tags = [SkillTag::Basic; MAX_CAST_TAGS];
    let tags = cast_tags(def, ctx.element, &mut tags);
    let most = match riders::blow_max(w, b, def) {
        u32::MAX => u32::MAX,
        most => (most / of.max(1)).max(1),
    };
    let held = laid::holds(w, &w.avatars.statuses[b]);
    // A player takes the crit damage an opening makes, not the cast's own bonus to it.
    let crit_more = (1.0 + struck_in.crit_more) / (1.0 + ctx.crit_more) - 1.0;
    let (el, more, crit) = (ctx.element, ctx.more, struck_in.crit);
    let landed = pvp::hit_avatar_up_to(w, a, b, base, el, tags, more, crit, crit_more, most);
    if finish.twice && landed.is_some() && !w.avatars.life[b].dead {
        pvp::hit_avatar_up_to(w, a, b, base, el, tags, more, crit, crit_more, most);
    }
    if landed.is_some() {
        openings::take(w, ctx, &struck_in);
    }
    if !def.players || plain {
        return;
    }
    if let Some(amount) = landed {
        laid::held_cut(w, ctx, held);
        riders::struck(w, ctx, b, amount);
    } else if base <= 0.0 {
        riders::leave(w, a, b, &ctx.params, 0.0);
    } else {
        return;
    }
    tally::struck_player(w, ctx, b);
}

/// A Blast event with `flags` ([`crate::zone::world::blast_flags`]): a blow of the caster's that
/// is not a Word going off carries 0.
pub(crate) fn blast_event(
    w: &mut ZoneWorld,
    a: u16,
    x: f32,
    z: f32,
    r: f32,
    el: Element,
    flags: u8,
) {
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Blast, a, crate::zone::state::NONE)
            .at(x, z)
            .ab(r, 0.0)
            .value(el as u32)
            .flags(flags),
    );
}

pub(crate) fn chain_event(w: &mut ZoneWorld, a: u16, other: u16, from: (f32, f32), to: (f32, f32)) {
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Chain, a, other)
            .at(from.0, from.1)
            .ab(to.0, to.1),
    );
}

#[inline]
pub(crate) const fn element_tag(el: Element) -> SkillTag {
    match el {
        Element::Physical => SkillTag::Physical,
        Element::Fire => SkillTag::Fire,
        Element::Frost => SkillTag::Frost,
        Element::Storm => SkillTag::Storm,
        Element::Poison => SkillTag::Poison,
        Element::Shadow => SkillTag::Shadow,
    }
}

/// The tags of a cast of `def` that deals `element`: the skill's own, with its element tag
/// swapped for that element's when a build converts it. `buf` holds the swapped copy.
pub(crate) fn cast_tags<'a>(
    def: &'a SkillDef,
    element: Element,
    buf: &'a mut [SkillTag; MAX_CAST_TAGS],
) -> &'a [SkillTag] {
    if element == def.element {
        return &def.tags;
    }
    let n = def.tags.len().min(MAX_CAST_TAGS);
    let own = element_tag(def.element);
    for (into, &tag) in buf.iter_mut().zip(&def.tags) {
        *into = if tag == own {
            element_tag(element)
        } else {
            tag
        };
    }
    &buf[..n]
}

/// The `explode` trigger action: a burst on the target (or the avatar) that fires no triggers.
pub(crate) fn explode(
    w: &mut ZoneWorld,
    a: usize,
    target: Option<MonsterRef>,
    radius: f32,
    coef: f32,
    element: Element,
) {
    let (x, z) = match target {
        Some(t) => {
            let p = &w.monsters.pos[t.slot as usize];
            (p.x, p.z)
        }
        None => (w.avatars.mv[a].x, w.avatars.mv[a].z),
    };
    blast_event(w, a as u16, x, z, radius, element, 0);
    let base = combat::weapon_roll(w, a) * coef;
    let tags = [SkillTag::Area, element_tag(element)];
    for m in 0..w.monsters.used.len() {
        if near(w, a as u16, m, x, z, radius) {
            combat::hero_hit(
                w,
                a,
                m,
                &combat::HeroHit {
                    skill: None,
                    element,
                    tags: &tags,
                    base,
                    more: 0.0,
                    crit_bonus: 0.0,
                    crit_more: 0.0,
                    from_x: x,
                    from_z: z,
                    params: None,
                    triggers: false,
                },
            );
        }
    }
    for b in 0..w.avatars.used.len() {
        if avatar_near(w, a, b, x, z, radius) {
            pvp::hit_avatar(w, a, b, base, element, &tags, 0.0, 0.0);
        }
    }
}
