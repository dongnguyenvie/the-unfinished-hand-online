//! Ally effects for written Words and automatic support (`docs/specs/mmo.md` §15.14, issue #403):
//! Words that mend party members standing on them when read (capped per person per reading),
//! automatic targeting of the party member within reach with the least life, drying ink soaking
//! into the oldest Word, cycling Word inks, and the Scholiast/fork rules.
//!
//! No allocation: all per-avatar state lives in fixed arrays on `AvatarSkills`.

use rb_sim_content::combat::ResourceRule;
use rb_sim_math::len2;

use crate::rpg::stats::StatId;
use crate::zone::systems::behaviors::Blast;
use crate::zone::systems::glyphs::Glyph;
use crate::zone::systems::movement::AVATAR_RADIUS;
use crate::zone::systems::skills::CastCtx;
use crate::zone::systems::{combat, status};
use crate::zone::world::ZoneWorld;

/// Most Words that can mend or cleanse one avatar in a single reading.
pub const WORD_MEND_CAP: u8 = 2;

/// Number of recent readings tracked per avatar for [`WORD_MEND_CAP`].
pub(crate) const MEND_READ_SLOTS: usize = 4;

#[derive(Clone, Copy, Debug, Default)]
struct ReadEntry {
    id: u32,
    mends: u8,
    cleanses: u8,
    foe_mend_pct: f32,
}

impl ReadEntry {
    const EMPTY: Self = Self {
        id: 0,
        mends: 0,
        cleanses: 0,
        foe_mend_pct: 0.0,
    };
}

/// Tracks per-reading caps on an avatar across recent readings.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct MendReads {
    entries: [ReadEntry; MEND_READ_SLOTS],
    next: u8,
}

impl MendReads {
    pub(crate) const EMPTY: Self = Self {
        entries: [ReadEntry::EMPTY; MEND_READ_SLOTS],
        next: 0,
    };

    fn slot_mut(&mut self, read_id: u32) -> &mut ReadEntry {
        if let Some(pos) = self.entries.iter().position(|e| e.id == read_id) {
            return &mut self.entries[pos];
        }
        let slot = usize::from(self.next) % MEND_READ_SLOTS;
        self.entries[slot] = ReadEntry {
            id: read_id,
            ..ReadEntry::EMPTY
        };
        self.next = ((slot + 1) % MEND_READ_SLOTS) as u8;
        &mut self.entries[slot]
    }

    fn take_mend(&mut self, read_id: u32) -> bool {
        let e = self.slot_mut(read_id);
        if e.mends >= WORD_MEND_CAP {
            return false;
        }
        e.mends += 1;
        true
    }

    fn take_cleanse(&mut self, read_id: u32) -> bool {
        let e = self.slot_mut(read_id);
        if e.cleanses >= WORD_MEND_CAP {
            return false;
        }
        e.cleanses += 1;
        true
    }

    fn take_foe_mend(&mut self, read_id: u32, add_pct: f32, max_pct: f32) -> f32 {
        let e = self.slot_mut(read_id);
        let cap = if max_pct > 0.0 { max_pct } else { f32::MAX };
        let next = (e.foe_mend_pct + add_pct).min(cap);
        let delta = (next - e.foe_mend_pct).max(0.0);
        e.foe_mend_pct = next;
        delta
    }
}

/// Living party member of `a` within `reach` metres with the lowest life share, or `a` itself.
pub(crate) fn least_life(w: &ZoneWorld, a: usize, reach: f32) -> usize {
    if reach <= 0.0 {
        return a;
    }
    let party = w.avatars.party[a];
    if party == 0 {
        return a;
    }
    let mv_a = w.avatars.mv[a];
    let r2 = reach * reach;
    let mut best: Option<(f32, usize)> = None;
    for b in 0..w.avatars.used.len() {
        if !w.avatars.used[b] || w.avatars.life[b].dead || w.avatars.party[b] != party {
            continue;
        }
        let mv_b = w.avatars.mv[b];
        if len2(mv_b.x - mv_a.x, mv_b.z - mv_a.z) > r2 {
            continue;
        }
        let l = w.avatars.life[b];
        let share = if l.max_hp > 0.0 { l.hp / l.max_hp } else { 1.0 };
        if best.is_none_or(|(best_share, _)| share < best_share) {
            best = Some((share, b));
        }
    }
    best.map_or(a, |(_, b)| b)
}

/// `(mend_share, strike_share)` of a Word blast, respecting `FullWords`.
pub(crate) fn word_shares(w: &ZoneWorld, ctx: &CastCtx) -> (f32, f32) {
    let k = w.skills.keys;
    let a = usize::from(ctx.owner);
    let full = w.avatars.build[a].totals.add_of(StatId::FullWords) > 0.0;
    let mend = ctx.val(k.word_mend).max(if full { 1.0 } else { 0.0 });
    let strike = ctx.or(k.word_strike, 1.0).max(if full { 1.0 } else { 0.0 });
    (mend, strike)
}

/// Mends and/or cleanses party members standing on a Word when it is read, capped at
/// [`WORD_MEND_CAP`] per reading. Only the caster or living party members are healed, never
/// bystanders; `heal_avatar` applies `pvp::heal_share` (`halve_healing`).
pub(crate) fn mend_on_word(
    w: &mut ZoneWorld,
    blast: &Blast,
    read_id: u32,
    coef: f32,
    mend_share: f32,
) {
    let ctx = blast.ctx;
    let a = usize::from(ctx.owner);
    let k = w.skills.keys;
    let party = w.avatars.party[a];
    let reach = blast.r + AVATAR_RADIUS;
    let r2 = reach * reach;
    let cleanse_all = ctx.val(k.cleanse) > 0.0;
    let word_cleanse = ctx.val(k.word_cleanse) > 0.0;
    for b in 0..w.avatars.used.len() {
        if !w.avatars.used[b] || w.avatars.life[b].dead {
            continue;
        }
        if b != a && (party == 0 || w.avatars.party[b] != party) {
            continue;
        }
        let mv = w.avatars.mv[b];
        if len2(mv.x - blast.x, mv.z - blast.z) >= r2 {
            continue;
        }
        if mend_share > 0.0 && w.skills.avatars[b].mend_reads.take_mend(read_id) {
            let amount = combat::weapon_roll(w, a) * coef * (1.0 + ctx.more.max(-0.9)) * mend_share;
            combat::heal_avatar(w, b, amount, true);
            if cleanse_all {
                status::cleanse_avatar(w, b);
            }
        }
        if word_cleanse && w.skills.avatars[b].mend_reads.take_cleanse(read_id) {
            status::cleanse_one_harmful(w, b);
        }
    }
}

/// Heals the caster `a` for `mendPerFoe` of max life per foe struck (capped at `mendPerFoeMax` per
/// reading) when standing within `mendReach` of the Word.
pub(crate) fn heal_per_foe(w: &mut ZoneWorld, blast: &Blast, read_id: u32, foes_struck: u32) {
    if foes_struck == 0 {
        return;
    }
    let ctx = blast.ctx;
    let a = usize::from(ctx.owner);
    let k = w.skills.keys;
    let per_foe = ctx.val(k.mend_per_foe);
    if per_foe <= 0.0 || w.avatars.life[a].dead {
        return;
    }
    let reach = ctx.val(k.mend_reach);
    if reach > 0.0 {
        let mv = w.avatars.mv[a];
        if len2(mv.x - blast.x, mv.z - blast.z) > reach * reach {
            return;
        }
    }
    let max_pct = ctx.val(k.mend_per_foe_max);
    let pct = w.skills.avatars[a].mend_reads.take_foe_mend(
        read_id,
        per_foe * foes_struck as f32,
        max_pct,
    );
    if pct > 0.0 {
        let amount = w.avatars.life[a].max_hp * pct;
        combat::heal_avatar(w, a, amount, true);
    }
}

/// Soaks `dried` resource into avatar `a`'s oldest written Word when `rules` include `DrySoak`.
pub(crate) fn soak_dried_ink(w: &mut ZoneWorld, a: usize, dried: f32, rules: &[ResourceRule]) {
    if dried <= 0.0 {
        return;
    }
    let Some((per_point, max)) = rules.iter().find_map(|r| match *r {
        ResourceRule::DrySoak { per_point, max } => Some((per_point, max)),
        _ => None,
    }) else {
        return;
    };
    if per_point <= 0.0 || max <= 0.0 {
        return;
    }
    let per_point = per_point * (1.0 + w.avatars.build[a].totals.add_of(StatId::DrySoak));
    if let Some(g) = w
        .skills
        .glyphs
        .iter_mut()
        .find(|g| usize::from(g.ctx.owner) == a)
    {
        g.soak = (g.soak + dried * per_point).min(max);
    }
}

/// True when `g` is within avatar `a`'s `ReadReach` (and optional `param_reach` if `> 0`).
#[inline]
pub(crate) fn in_read_reach(w: &ZoneWorld, a: usize, g: &Glyph, param_reach: f32) -> bool {
    let stat_reach = w.avatars.build[a].totals.add_of(StatId::ReadReach);
    let reach = match (stat_reach > 0.0, param_reach > 0.0) {
        (true, true) => stat_reach.min(param_reach),
        (true, false) => stat_reach,
        (false, true) => param_reach,
        (false, false) => return true,
    };
    let mv = w.avatars.mv[a];
    len2(g.x - mv.x, g.z - mv.z) <= reach * reach
}

/// True when `inscribe` Words without a fixed ink cycle Night, Fire, and Iron in turn.
#[inline]
pub(crate) fn cycles_words(w: &ZoneWorld, a: usize, ctx: &CastCtx) -> bool {
    ctx.val(w.skills.keys.word_cycle) > 0.0
        || w.avatars.build[a].totals.add_of(StatId::WordCycle) > 0.0
}
