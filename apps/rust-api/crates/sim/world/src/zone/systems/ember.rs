//! Hooks of the Emberwright's branches (`docs/content/class-branches.md`, issue #403):
//! - **Chill eaten**: a blow with `consumeChill` or `consumeFreeze` takes the Chill and Freeze off
//!   its foe first and is that much harder (`moreVsSlowed` reads the foe before). `healPerEat`
//!   mends the caster for each foe eaten, `thawReady` readies its fire core skills on a Freeze.
//! - **Lance split**: a missile with `frozenSplit` that passes through a Frozen foe sends two more
//!   to the sides.
//! - **Hot cooldowns**: while Overheated, a skill with `hotTick` recovers that many ticks more a
//!   tick.
//!
//! No allocation: the per-avatar state is in [`SwitchState`](super::switches::SwitchState).

use rb_sim_content::combat::SkillDef;
use rb_sim_content::common::{Element, SkillCategory};
use rb_sim_content::ids::StatusId;

use crate::zone::state::Statuses;
use crate::zone::systems::combat;
use crate::zone::systems::skills::{self, CastCtx};
use crate::zone::world::ZoneWorld;

/// What a foe held that a blow of `ctx` eats: the damage multiplier, and the two statuses.
fn read(w: &ZoneWorld, ctx: &CastCtx, held: &Statuses) -> (f32, Option<StatusId>, bool) {
    let k = w.skills.keys;
    let ids = w.keys.s;
    let (chill, freeze) = (held.has(ids.chill), held.has(ids.freeze));
    let mut more = 0.0;
    if chill || held.has(ids.slow) {
        more += ctx.val(k.more_vs_slowed);
    }
    let (eat_chill, eat_freeze) = (ctx.val(k.consume_chill), ctx.val(k.consume_freeze));
    if eat_chill <= 0.0 && eat_freeze <= 0.0 {
        return (1.0 + more, None, false);
    }
    let froze = freeze && eat_freeze > 0.0;
    more += if froze {
        eat_freeze
    } else if chill {
        eat_chill
    } else {
        0.0
    };
    (1.0 + more, (chill || froze).then_some(ids.chill), froze)
}

/// Before a blow of `ctx` on monster `m`: what it eats goes, and the blow is this much harder.
pub(crate) fn eat_monster(w: &mut ZoneWorld, ctx: &CastCtx, m: usize) -> f32 {
    let (mult, chill, froze) = read(w, ctx, &w.monsters.statuses[m]);
    if let Some(chill) = chill {
        let freeze = w.keys.s.freeze;
        w.monsters.statuses[m].remove(chill);
        if froze {
            w.monsters.statuses[m].remove(freeze);
        }
        ate(w, ctx, froze);
    }
    mult
}

/// As [`eat_monster`], on avatar `b`.
pub(crate) fn eat_avatar(w: &mut ZoneWorld, ctx: &CastCtx, b: usize) -> f32 {
    let (mult, chill, froze) = read(w, ctx, &w.avatars.statuses[b]);
    if let Some(chill) = chill {
        let freeze = w.keys.s.freeze;
        w.avatars.statuses[b].remove(chill);
        if froze {
            w.avatars.statuses[b].remove(freeze);
        }
        w.avatars.dirty[b] = true;
        ate(w, ctx, froze);
    }
    mult
}

fn ate(w: &mut ZoneWorld, ctx: &CastCtx, froze: bool) {
    let a = usize::from(ctx.owner);
    let k = w.skills.keys;
    let heal = ctx.val(k.heal_per_eat);
    if heal > 0.0 {
        let max = w.avatars.life[a].max_hp;
        combat::heal_avatar(w, a, max * heal, false);
    }
    let wait = ctx.val(k.thaw_ready);
    if froze && wait > 0.0 && w.tick >= w.skills.switches[a].thaw_ready {
        w.skills.switches[a].thaw_ready = w.tick + u64::from(skills::short_ticks(w, wait));
        skills::cut_cooldowns(w, a, f32::MAX, |def: &SkillDef, _| {
            def.element == Element::Fire && def.category == SkillCategory::Core
        });
    }
}

/// `hotTick`: while avatar `a` is Overheated, the cooldowns of its bar skills that have it run
/// that many ticks more.
pub(crate) fn hot_cooldowns(w: &mut ZoneWorld, a: usize) {
    if w.avatars.life[a].overflow <= 0.0 {
        return;
    }
    let key = w.skills.keys.hot_tick;
    let bar = w.avatars.sheet[a].bar;
    for skill in bar.into_iter().flatten() {
        let more = w.avatars.build[a]
            .skill(skill)
            .and_then(|s| s.params.get(key))
            .unwrap_or(0.0);
        if more <= 0.0 {
            continue;
        }
        let ord = usize::from(w.skills.ordinal[skill.index()]);
        let c = &mut w.skills.avatars[a].cooldowns[ord];
        *c = c.saturating_sub(more.round() as u16);
    }
}

/// Whether a missile of `ctx` that meets monster `m` is to split: it has `frozenSplit` and the
/// foe is Frozen (read before the blow).
pub(crate) fn splits(w: &ZoneWorld, ctx: &CastCtx, m: usize) -> bool {
    ctx.val(w.skills.keys.frozen_split) > 0.0 && w.monsters.statuses[m].has(w.keys.s.freeze)
}
