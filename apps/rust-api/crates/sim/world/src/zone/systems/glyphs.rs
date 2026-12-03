//! The Glossator's written words (`docs/content/classes.md` §2.2 and §8): glyphs on the ground
//! (`inscribe`), reading them (`speak`), the Blot a finisher leaves at 80+ ink and the free
//! cast of The Red Pen.
//!
//! A glyph is the cast that wrote it, waiting. Going off, it is a [`Blast`] with a
//! [`Wording`]: a step on it ([`run`]) lands it at once, a reading ([`speak`]) queues it.
//! The pool is fixed and sized in `ZoneWorld::new`; nothing here allocates.

use rb_sim_content::combat::{Behavior, SkillDef, Targeting, TriggerAction, TriggerOn};
use rb_sim_content::common::{Element, SkillTag};
use rb_sim_content::ids::{SkillId, StatusId};
use rb_sim_math::{TAU, cos, len2, sin};

use crate::rpg::build::CompiledParams;
use crate::rpg::items::ResolvedTriggerAction;
use crate::zone::state::MonsterRef;
use crate::zone::systems::behaviors::{self, Blast, Partner};
use crate::zone::systems::skills::{self, CastCtx};
use crate::zone::systems::{ally_effects, combat, pets, pvp, riders};
use crate::zone::world::{ZoneWorld, blast_flags};

/// Glyphs on the ground of one zone.
pub const MAX_GLYPHS: usize = 256;
/// The most glyphs one avatar can have down, whatever its `glyphs` says.
pub const GLYPH_SLOTS: usize = 8;
/// A glyph with no `radius` of its own.
const GLYPH_RADIUS: f32 = 2.0;
/// A glyph with no `glyphLife` of its own, in seconds.
const GLYPH_LIFE: f32 = 20.0;
/// How near the middle a foe must step to set a glyph off, as a share of its radius.
const STEP_REACH: f32 = 0.6;
/// Seconds between two readings of the same glyph (`reads`).
const REREAD: f32 = 0.5;
/// Seconds until a Word on an Annotated foe goes off again.
const ANNOTATED_REPEAT: f32 = 0.3;
/// Seconds until a finisher's Blot lands, after what it was written under.
const BLOT_DELAY: f32 = 0.25;
/// The slow of a Blot's pool.
const BLOT_SLOW: f32 = 0.35;

/// What a glyph says: the ink it was written in.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Word {
    /// Shadow ink (Flick of the Nib): slows and leaves Vulnerable.
    #[default]
    Night,
    /// Red ink (Rubric): burns.
    Fire,
    /// Iron ink (Two Strokes): stuns.
    Iron,
    /// The Word of Binding (Footnote): roots.
    Binding,
}

impl Word {
    #[inline]
    pub const fn element(self) -> Element {
        match self {
            Self::Night | Self::Binding => Element::Shadow,
            Self::Fire => Element::Fire,
            Self::Iron => Element::Physical,
        }
    }

    /// The ink of a basic attack of `element`.
    pub(crate) const fn of_basic(element: Element) -> Option<Self> {
        match element {
            Element::Shadow => Some(Self::Night),
            Element::Fire => Some(Self::Fire),
            Element::Physical => Some(Self::Iron),
            _ => None,
        }
    }

    /// The next of the three inks a basic can pick.
    const fn next(self) -> Self {
        match self {
            Self::Night => Self::Fire,
            Self::Fire => Self::Iron,
            Self::Iron | Self::Binding => Self::Night,
        }
    }

    /// The `word` parameter: 1 to 4 name a Word, anything else is the ink of the last basic.
    pub(crate) fn named(value: f32) -> Option<Self> {
        match value.round() as i32 {
            1 => Some(Self::Night),
            2 => Some(Self::Fire),
            3 => Some(Self::Iron),
            4 => Some(Self::Binding),
            _ => None,
        }
    }
}

/// A word written on the ground.
#[derive(Clone, Copy, Debug)]
pub struct Glyph {
    pub x: f32,
    pub z: f32,
    pub r: f32,
    pub word: Word,
    /// Seconds until a step can set it off.
    pub arm: f32,
    /// Seconds until it fades.
    pub left: f32,
    /// A foe stepping on it sets it off.
    pub step: bool,
    /// It has been read once and stays for one more reading (Echoing Voice).
    pub spoken: bool,
    /// Extra power and radius share soaked from drying ink (`DrySoak`).
    pub soak: f32,
    /// Times this Word was deepened in place (`deepenReach`).
    pub deepened: u8,
    /// Extra power share from deepening (`deepenMore`).
    pub deepen_more: f32,
    /// The cast that wrote it.
    pub(crate) ctx: CastCtx,
}

impl Glyph {
    /// The avatar slot that wrote it.
    #[inline]
    pub fn owner(&self) -> u16 {
        self.ctx.owner
    }
}

/// What makes a blast a Word going off.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Wording {
    pub word: Word,
    /// The second time on an Annotated foe: it does not repeat again.
    pub repeat: bool,
    /// More damage on a foe its reader Marked (Scholiast).
    pub marked_ink: f32,
    /// Reading sequence id (`WORD_MEND_CAP`); 0 for a step-triggered Word.
    pub read_id: u32,
}

/// What The Red Pen's forks add while its status holds.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Pen {
    pub status: StatusId,
    /// More jumps for its free casts.
    pub extra_jumps: f32,
    /// Ink a kill writes.
    pub kill_refill: f32,
}

/// A cast of `def` that only reads: it is refused with nothing written.
pub(crate) fn only_reads(def: &SkillDef, params: &CompiledParams, k: &skills::SkillKeys) -> bool {
    let reads = params.get(k.speak).is_some_and(|v| v > 0.0);
    let nova_only = def.behavior == Behavior::Nova && params.get(k.coef).is_none_or(|v| v <= 0.0);
    let inscribe_only =
        def.behavior == Behavior::Inscribe && params.get(k.no_write).is_some_and(|v| v > 0.0);
    reads && (nova_only || inscribe_only)
}

/// Avatar `a` has a glyph on the ground within its reading reach.
#[cfg(test)]
pub(crate) fn has_glyphs(w: &ZoneWorld, a: usize) -> bool {
    has_glyphs_in(w, a, 0.0)
}

/// Avatar `a` has a glyph on the ground within `param_reach` (and `ReadReach`).
pub(crate) fn has_glyphs_in(w: &ZoneWorld, a: usize, param_reach: f32) -> bool {
    w.skills
        .glyphs
        .iter()
        .any(|g| usize::from(g.ctx.owner) == a && ally_effects::in_read_reach(w, a, g, param_reach))
}

/// Next nonzero reading sequence id for `WORD_MEND_CAP`.
fn next_read_id(w: &mut ZoneWorld) -> u32 {
    w.skills.read_seq = w.skills.read_seq.wrapping_add(1);
    if w.skills.read_seq == 0 {
        w.skills.read_seq = 1;
    }
    w.skills.read_seq
}

/// `inscribe`: writes `count` glyphs, one at the aim (under the caster for a self cast), more
/// on a ring of `scatter` around it. With `speak` it reads the page at once.
pub(crate) fn inscribe(w: &mut ZoneWorld, ctx: &CastCtx, def: &SkillDef) {
    let a = usize::from(ctx.owner);
    let k = w.skills.keys;
    let mv = w.avatars.mv[a];
    let least_reach = ctx.val(k.least_life);
    let (cx, cz) = if least_reach > 0.0 {
        let t = ally_effects::least_life(w, a, least_reach);
        (w.avatars.mv[t].x, w.avatars.mv[t].z)
    } else if def.targeting == Targeting::Own {
        (mv.x, mv.z)
    } else {
        (ctx.aim.x, ctx.aim.z)
    };
    let mut warm = [None::<Glyph>; GLYPH_SLOTS];
    let mut warm_n = 0;
    if ctx.val(k.no_write) <= 0.0 {
        let count = (ctx.or(k.count, 1.0).round() as i32).clamp(1, GLYPH_SLOTS as i32) as usize;
        let named = Word::named(ctx.val(k.word));
        let cycles = named.is_none() && ally_effects::cycles_words(w, a, ctx);
        let mut ink = if cycles {
            w.skills.avatars[a].cycle_word
        } else {
            w.skills.avatars[a].last_word()
        };
        let scatter = ctx.val(k.scatter);
        let facing = rb_sim_math::atan2(ctx.aim.dir_z, ctx.aim.dir_x);
        for i in 0..count {
            let (mut x, mut z) = (cx, cz);
            if count > 1 {
                let angle = facing + (i as f32 / count as f32) * TAU;
                let (px, pz) = (cx + cos(angle) * scatter, cz + sin(angle) * scatter);
                if w.terrain.is_line_walkable(cx, cz, px, pz) {
                    (x, z) = (px, pz);
                }
            }
            if let Some(g) = write(w, ctx, x, z, named.unwrap_or(ink))
                && warm_n < GLYPH_SLOTS
            {
                warm[warm_n] = Some(g);
                warm_n += 1;
            }
            ink = ink.next();
        }
        if cycles {
            w.skills.avatars[a].cycle_word = ink;
        }
    }
    let warm_read = ctx.val(k.warm_read);
    if warm_read > 0.0 && warm_n > 0 {
        let read_id = next_read_id(w);
        for g in warm[..warm_n].iter().flatten() {
            let mut g_ctx = worded(w, g);
            g_ctx.more += ctx.more;
            g_ctx.crit = g_ctx.crit.max(ctx.crit);
            let mult = warm_read * (1.0 + g.soak + g.deepen_more);
            behaviors::add_blast(
                w,
                Blast::worded(
                    (g.x, g.z, g.r * (1.0 + g.soak)),
                    0.0,
                    mult,
                    Wording {
                        word: g.word,
                        repeat: false,
                        marked_ink: 0.0,
                        read_id,
                    },
                    g_ctx,
                ),
            );
        }
    }
    if ctx.val(k.speak) > 0.0 {
        speak(w, ctx);
    }
}

/// Writes one glyph of `word` at `(x, z)`, or deepens an existing nearby Word when `deepenReach`
/// is set. Past the writer's `glyphs`, their oldest goes.
pub(crate) fn write(w: &mut ZoneWorld, ctx: &CastCtx, x: f32, z: f32, word: Word) -> Option<Glyph> {
    let k = w.skills.keys;
    let deepen_reach = ctx.val(k.deepen_reach);
    if deepen_reach > 0.0 {
        let r2 = deepen_reach * deepen_reach;
        let max_stacks = ctx.or(k.deepen_max, 2.0).round().max(0.0) as u8;
        let more = ctx.val(k.deepen_more);
        let life = ctx.or(k.glyph_life, GLYPH_LIFE);
        if let Some(g) = w.skills.glyphs.iter_mut().find(|g| {
            g.ctx.owner == ctx.owner && g.deepened < max_stacks && len2(g.x - x, g.z - z) <= r2
        }) {
            g.deepened += 1;
            g.deepen_more += more;
            g.left = life;
            return Some(*g);
        }
    }
    let cap = (ctx.or(k.glyphs, 1.0).round() as i32).clamp(1, GLYPH_SLOTS as i32) as usize;
    let glyphs = &mut w.skills.glyphs;
    let mut have = glyphs.iter().filter(|g| g.ctx.owner == ctx.owner).count();
    while have >= cap {
        let Some(oldest) = glyphs.iter().position(|g| g.ctx.owner == ctx.owner) else {
            break;
        };
        glyphs.remove(oldest);
        have -= 1;
    }
    let glyph = Glyph {
        x,
        z,
        r: ctx.or(k.radius, GLYPH_RADIUS),
        word,
        arm: ctx.val(k.arm),
        left: ctx.or(k.glyph_life, GLYPH_LIFE),
        step: ctx.val(k.step) > 0.0,
        spoken: false,
        soak: 0.0,
        deepened: 0,
        deepen_more: 0.0,
        ctx: *ctx,
    };
    let s = &mut w.skills;
    behaviors::push(&mut s.glyphs, MAX_GLYPHS, &mut s.dropped, glyph);
    Some(glyph)
}

/// The cast a glyph makes when it goes off: the writer's parameters with the statuses of its
/// Word.
fn worded(w: &ZoneWorld, glyph: &Glyph) -> CastCtx {
    let k = w.skills.keys;
    let p = w.keys.p;
    let mut ctx = glyph.ctx;
    let (night_slow, night_vuln) = (ctx.val(k.night_slow), ctx.val(k.night_vuln));
    let (fire_burn, iron_stun) = (ctx.val(k.fire_burn), ctx.val(k.iron_stun));
    // A row carries every Word's numbers under names of their own; only this one's apply.
    match glyph.word {
        Word::Night => {
            ctx.params.set(p.slow, night_slow);
            ctx.params.set(p.vuln, night_vuln);
        }
        Word::Fire => ctx.params.set(p.burn, fire_burn),
        Word::Iron => ctx.params.set(p.stun, iron_stun),
        // Binding keeps the row's own `root` and `vuln` (Op. Cit.).
        Word::Binding => {}
    }
    if glyph.word != Word::Binding {
        if ctx.val(p.root) != 0.0 {
            ctx.params.set(p.root, 0.0);
        }
        if glyph.word != Word::Night && ctx.val(p.vuln) != 0.0 {
            ctx.params.set(p.vuln, 0.0);
        }
    }
    ctx
}

/// `speak`: every glyph of the caster goes off, in the order they were written. The reader's
/// `delay` and `stagger` pace them, `runOn` makes each stronger than the last, `reads` reads
/// each again, `extraWord` repeats the last one and `linger` leaves them for one more reading.
pub(crate) fn speak(w: &mut ZoneWorld, reader: &CastCtx) {
    let k = w.skills.keys;
    let a = reader.owner;
    let delay = reader.or(k.delay, 0.1);
    let stagger = reader.val(k.stagger);
    let run_on = reader.val(k.run_on);
    let reads = (reader.or(k.reads, 1.0).round() as i32).clamp(1, 3);
    let extra = (reader.val(k.extra_word).round() as i32).clamp(0, 4) as usize;
    let linger = reader.val(k.linger) > 0.0;
    let freeze = reader.val(k.word_freeze);
    let word_cleanse = reader.val(k.word_cleanse);
    let marked_ink = reader.ink * reader.val(k.marked_ink);
    // The reading's own rank (Read Aloud).
    let aloud = reader.or(k.coef_read, 1.0);

    // The page as it stands: a reading reads only what was written before it (and within reach).
    let param_reach = reader.val(k.read_reach);
    let read_step = reader.val(k.read_step);
    let mut page = [None::<Glyph>; GLYPH_SLOTS];
    let mut n = 0;
    let mut keep = 0;
    for i in 0..w.skills.glyphs.len() {
        let mut g = w.skills.glyphs[i];
        if g.ctx.owner == a
            && n < GLYPH_SLOTS
            && ally_effects::in_read_reach(w, usize::from(a), &g, param_reach)
        {
            page[n] = Some(g);
            n += 1;
            if !linger || g.spoken {
                continue;
            }
            g.spoken = true;
        }
        w.skills.glyphs[keep] = g;
        keep += 1;
    }
    w.skills.glyphs.truncate(keep);
    if n == 0 {
        return;
    }

    let read_id = next_read_id(w);

    let total = n + extra;
    let mut last = (0.0, 0.0, 0.0);
    for pass in 0..reads {
        let pass_mul = (1.0 + read_step * pass as f32).max(0.0);
        for i in 0..total {
            let Some(g) = page[i.min(n - 1)] else {
                continue;
            };
            let mut ctx = worded(w, &g);
            ctx.more += reader.more;
            ctx.crit = ctx.crit.max(reader.crit);
            if freeze > 0.0 {
                ctx.params.set(w.keys.p.freeze, freeze);
            }
            if word_cleanse > 0.0 {
                ctx.params.set(k.word_cleanse, word_cleanse);
            }
            let at = delay + stagger * i as f32 + REREAD * pass as f32;
            let grow = 1.0 + g.soak + g.deepen_more;
            last = (g.x, g.z, at);
            behaviors::add_blast(
                w,
                Blast::worded(
                    (g.x, g.z, g.r * (1.0 + g.soak)),
                    at,
                    aloud * (1.0 + run_on * i as f32) * grow * pass_mul,
                    Wording {
                        word: g.word,
                        repeat: false,
                        marked_ink,
                        read_id,
                    },
                    ctx,
                ),
            );
        }
    }
    if reader.val(k.blot) > 0.0 {
        blot(w, reader, last.0, last.1, last.2);
    }
}

/// Fires every Word of `ctx.owner` within `reach` immediately at `share` power without removing
/// them from the page (`echoReach`).
pub(crate) fn echo_within(w: &mut ZoneWorld, ctx: &CastCtx, reach: f32, share: f32) {
    let a = usize::from(ctx.owner);
    let mv = w.avatars.mv[a];
    let r2 = reach * reach;
    let mut page = [None::<Glyph>; GLYPH_SLOTS];
    let mut n = 0;
    for g in &w.skills.glyphs {
        if g.ctx.owner == ctx.owner && n < GLYPH_SLOTS && len2(g.x - mv.x, g.z - mv.z) <= r2 {
            page[n] = Some(*g);
            n += 1;
        }
    }
    if n == 0 {
        return;
    }
    let read_id = next_read_id(w);
    for g in page[..n].iter().flatten() {
        let mut g_ctx = worded(w, g);
        g_ctx.more += ctx.more;
        g_ctx.crit = g_ctx.crit.max(ctx.crit);
        let mult = share * (1.0 + g.soak + g.deepen_more);
        behaviors::add_blast(
            w,
            Blast::worded(
                (g.x, g.z, g.r * (1.0 + g.soak)),
                0.0,
                mult,
                Wording {
                    word: g.word,
                    repeat: false,
                    marked_ink: 0.0,
                    read_id,
                },
                g_ctx,
            ),
        );
    }
}

/// A Word goes off: every foe in it takes `coefWord` in the Word's element, with its statuses.
/// On a foe its writer Annotated, it goes off once more.
pub(crate) fn land(w: &mut ZoneWorld, blast: &Blast, wording: Wording) {
    let ctx = blast.ctx;
    let a = usize::from(ctx.owner);
    let k = w.skills.keys;
    let element = wording.word.element();
    behaviors::blast_event(
        w,
        ctx.owner,
        blast.x,
        blast.z,
        blast.r,
        element,
        blast_flags::WORD,
    );
    let tags = [SkillTag::Area, behaviors::element_tag(element)];
    let raw_coef = ctx.val(k.coef_word) * blast.mult;
    let (mend_share, strike_share) = ally_effects::word_shares(w, &ctx);
    if (mend_share > 0.0 || ctx.val(k.word_cleanse) > 0.0)
        && wording.read_id != 0
        && !wording.repeat
    {
        ally_effects::mend_on_word(w, blast, wording.read_id, raw_coef, mend_share);
    }
    if strike_share <= 0.0 {
        return;
    }
    let coef = raw_coef * strike_share;
    let (annotated, marked) = (w.skills.annotated, w.skills.marked);
    let mut again = false;
    let mut foes_struck = 0u32;
    for m in 0..w.monsters.used.len() {
        if !behaviors::near(w, ctx.owner, m, blast.x, blast.z, blast.r) {
            continue;
        }
        foes_struck += 1;
        let by_owner = |w: &ZoneWorld, id: StatusId| {
            w.monsters.statuses[m]
                .as_slice()
                .iter()
                .any(|s| s.id == id && s.src == Some(ctx.owner))
        };
        again |= by_owner(w, annotated);
        let mut more = ctx.more;
        if wording.marked_ink != 0.0 && by_owner(w, marked) {
            more += wording.marked_ink;
        }
        let base = combat::weapon_roll(w, a) * coef;
        combat::hero_hit(
            w,
            a,
            m,
            &combat::HeroHit {
                skill: Some(ctx.skill),
                element,
                tags: &tags,
                base,
                more,
                crit_bonus: ctx.crit,
                crit_more: ctx.crit_more,
                from_x: blast.x,
                from_z: blast.z,
                params: Some(&ctx.params),
                triggers: true,
            },
        );
    }
    for b in 0..w.avatars.used.len() {
        if behaviors::avatar_near(w, a, b, blast.x, blast.z, blast.r) {
            foes_struck += 1;
            let base = combat::weapon_roll(w, a) * coef;
            let most =
                w.db.skills
                    .get(ctx.skill.index())
                    .map_or(u32::MAX, |def| riders::blow_max(w, b, def));
            let landed =
                pvp::hit_avatar_up_to(w, a, b, base, element, &tags, ctx.more, ctx.crit, 0.0, most);
            if let Some(amount) = landed
                && riders::on(w, &ctx)
            {
                riders::struck(w, &ctx, b, amount);
            }
        }
    }
    for p in 0..w.pets.list.len() {
        if behaviors::pet_near(w, a, p, blast.x, blast.z, blast.r) {
            foes_struck += 1;
            let base = combat::weapon_roll(w, a) * coef;
            pets::hit_by_avatar(w, a, p, base, element);
        }
    }
    if foes_struck > 0 && wording.read_id != 0 && !wording.repeat {
        ally_effects::heal_per_foe(w, blast, wording.read_id, foes_struck);
    }
    if again && !wording.repeat {
        let mut second = *blast;
        second.t = 0.0;
        second.delay = ANNOTATED_REPEAT;
        second.word = Some(Wording {
            repeat: true,
            ..wording
        });
        behaviors::add_blast(w, second);
    }
}

/// The Blot a finisher leaves (`blotAt`): after `after` seconds a drop of `coefBlot` lands at
/// `(x, z)` and its ink slows for `blotDur` seconds.
pub(crate) fn blot(w: &mut ZoneWorld, ctx: &CastCtx, x: f32, z: f32, after: f32) {
    let k = w.skills.keys;
    let mut params = CompiledParams::new();
    params.set(k.coef, ctx.val(k.coef_blot));
    params.set(k.zone_dur, ctx.val(k.blot_dur));
    params.set(k.zone_slow, BLOT_SLOW);
    let drop = CastCtx {
        params,
        more: 0.0,
        ink: 0.0,
        serial: 0,
        ..*ctx
    };
    behaviors::add_blast(
        w,
        Blast::plain(
            (x, z, ctx.or(k.blot_radius, GLYPH_RADIUS)),
            after + BLOT_DELAY,
            drop,
        ),
    );
}

/// A free cast of `skill` at what the avatar's cast in progress aims at (the `cast` trigger
/// action): no cost, no cooldown and no cast triggers, so nothing it does casts again.
pub(crate) fn free_cast(w: &mut ZoneWorld, a: usize, skill: SkillId) {
    let db = w.db;
    let Some(def) = db.skills.get(skill.index()) else {
        return;
    };
    // A free cast of a skill that itself casts for free would never end.
    if def.status.is_some_and(|id| casts_for_free(w, id)) {
        return;
    }
    let mut params = w.avatars.build[a]
        .skill(skill)
        .map_or_else(|| CompiledParams::from_params(&def.params), |s| s.params);
    if let Some(pen) = w.skills.avatars[a].pen
        && pen.extra_jumps != 0.0
        && w.avatars.statuses[a].has(pen.status)
    {
        let jumps = params.get(w.skills.keys.jumps).unwrap_or(0.0);
        params.set(w.skills.keys.jumps, jumps + pen.extra_jumps);
    }
    let asked: Option<MonsterRef> = w.avatars.act[a].cast.map(|c| c.target);
    let element = w.avatars.build[a]
        .skill(skill)
        .map_or(def.element, |s| s.element);
    let ctx = CastCtx {
        owner: a as u16,
        skill,
        element,
        params,
        aim: skills::aim(w, a, def, asked, None),
        more: 0.0,
        crit: 0.0,
        crit_more: 0.0,
        pierce: 0,
        partner: Partner::None,
        ink: 0.0,
        serial: 0,
    };
    behaviors::fire(w, &ctx, def);
}

fn casts_for_free(w: &ZoneWorld, status: StatusId) -> bool {
    use rb_sim_content::combat::Effect;
    w.db.statuses.get(status.index()).is_some_and(|d| {
        d.effects.iter().any(|e| {
            matches!(e, Effect::Trigger { actions, .. }
                if actions.iter().any(|x| matches!(x, TriggerAction::Cast { .. })))
        })
    })
}

/// Avatar `a` killed a foe at `(x, z)`: The Red Pen's Final Edit writes ink, and a rule that
/// draws near a soldier looks at the spot next tick (a soldier's own blow can be the kill, so
/// nothing is drawn while the companions are still moving).
pub(crate) fn on_kill(w: &mut ZoneWorld, a: usize, x: f32, z: f32) {
    if let Some(pen) = w.skills.avatars[a].pen
        && pen.kill_refill > 0.0
        && w.avatars.statuses[a].has(pen.status)
    {
        combat::gain(w, a, pen.kill_refill, false);
    }
    let shows = w.avatars.build[a]
        .triggers()
        .iter()
        .any(|t| t.on == TriggerOn::Kill && skills::shows_through(t).is_some());
    if shows && w.skills.shown.len() < skills::MAX_SHOWN {
        w.skills.shown.push((a as u16, x, z));
    }
}

/// Pentimento: a foe killed near a soldier shows through as a soldier where it fell.
fn show_through(w: &mut ZoneWorld) {
    // A drawing kills nothing, so no entry is added while these run.
    for i in 0..w.skills.shown.len() {
        let (owner, x, z) = w.skills.shown[i];
        let a = usize::from(owner);
        if !w.avatars.used[a] || w.avatars.life[a].dead {
            continue;
        }
        let mut n = 0;
        while let Some(t) = w.avatars.build[a].triggers().get(n).copied() {
            n += 1;
            let Some(ResolvedTriggerAction::Sketch {
                pet,
                count,
                cap,
                power,
                duration,
                near,
            }) = skills::shows_through(&t)
            else {
                continue;
            };
            if t.on != TriggerOn::Kill
                || !pets::soldier_near(w, a, x, z, near)
                || !skills::take_rule(w, a, &t)
            {
                continue;
            }
            let soldier = pets::Soldier {
                power,
                ..pets::Soldier::plain(pets::DraftSource::Aspect)
            };
            let (count, cap) = (u32::from(count), usize::from(cap));
            pets::draft(w, a, pet, count, cap, duration, soldier, Some((x, z)));
        }
    }
    w.skills.shown.clear();
}

/// Glyphs fade; one that a foe steps on goes off.
pub(crate) fn run(w: &mut ZoneWorld) {
    show_through(w);
    let dt = w.dt;
    let mut i = 0;
    while i < w.skills.glyphs.len() {
        let mut g = w.skills.glyphs[i];
        g.left -= dt;
        g.arm -= dt;
        let stepped = g.step
            && g.arm <= 0.0
            && (0..w.monsters.used.len()).any(|m| {
                let p = &w.monsters.pos[m];
                let reach = g.r * STEP_REACH + w.monsters.info[m].radius;
                skills::foe(w, g.ctx.owner, m) && len2(p.x - g.x, p.z - g.z) < reach * reach
            });
        if stepped {
            // Removed first: what the blow sets off may write or read.
            w.skills.glyphs.remove(i);
            let wording = Wording {
                word: g.word,
                repeat: false,
                marked_ink: 0.0,
                read_id: 0,
            };
            let ctx = worded(w, &g);
            let grow = 1.0 + g.soak + g.deepen_more;
            let blast = Blast::worded((g.x, g.z, g.r * (1.0 + g.soak)), 0.0, grow, wording, ctx);
            land(w, &blast, wording);
            continue;
        }
        if g.left <= 0.0 {
            w.skills.glyphs.remove(i);
            continue;
        }
        w.skills.glyphs[i] = g;
        i += 1;
    }
}
