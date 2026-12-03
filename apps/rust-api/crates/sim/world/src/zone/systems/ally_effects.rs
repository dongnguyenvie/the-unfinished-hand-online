//! Ally effects for written Words and automatic support (`docs/specs/mmo.md` §15.14, issue #403):
//! Words that mend party members standing on them when read (capped per person per reading),
//! automatic targeting of the party member within reach with the least life, drying ink soaking
//! into the oldest Word, cycling Word inks, and the Scholiast reach/full-value rules.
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

/// Most Words that can mend one avatar in a single reading.
pub const WORD_MEND_CAP: u8 = 2;

/// Number of recent readings tracked per avatar for [`WORD_MEND_CAP`].
pub(crate) const MEND_READ_SLOTS: usize = 4;

/// Tracks how many Words have mended an avatar during recent readings.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct MendReads {
    entries: [(u32, u8); MEND_READ_SLOTS],
    next: u8,
}

impl MendReads {
    pub(crate) const EMPTY: Self = Self {
        entries: [(0, 0); MEND_READ_SLOTS],
        next: 0,
    };

    /// Records one mend from `read_id`; returns `false` if already at [`WORD_MEND_CAP`].
    fn take(&mut self, read_id: u32) -> bool {
        if let Some(entry) = self.entries.iter_mut().find(|(id, _)| *id == read_id) {
            if entry.1 >= WORD_MEND_CAP {
                return false;
            }
            entry.1 += 1;
            return true;
        }
        let slot = usize::from(self.next) % MEND_READ_SLOTS;
        self.entries[slot] = (read_id, 1);
        self.next = ((slot + 1) % MEND_READ_SLOTS) as u8;
        true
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

/// Mends party members standing on a Word when it is read, up to [`WORD_MEND_CAP`] per reading.
/// Only the caster or living party members are healed, never bystanders; `heal_avatar` applies
/// `pvp::heal_share` (`halve_healing`).
pub(crate) fn mend_on_word(
    w: &mut ZoneWorld,
    blast: &Blast,
    read_id: u32,
    coef: f32,
    mend_share: f32,
) {
    let ctx = blast.ctx;
    let a = usize::from(ctx.owner);
    let party = w.avatars.party[a];
    let reach = blast.r + AVATAR_RADIUS;
    let r2 = reach * reach;
    let cleanse = ctx.val(w.skills.keys.cleanse) > 0.0;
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
        if !w.skills.avatars[b].mend_reads.take(read_id) {
            continue;
        }
        let amount = combat::weapon_roll(w, a) * coef * (1.0 + ctx.more.max(-0.9)) * mend_share;
        combat::heal_avatar(w, b, amount, true);
        if cleanse {
            status::cleanse_avatar(w, b);
        }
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
    if let Some(g) = w
        .skills
        .glyphs
        .iter_mut()
        .find(|g| usize::from(g.ctx.owner) == a)
    {
        g.soak = (g.soak + dried * per_point).min(max);
    }
}

/// True when `g` is within avatar `a`'s `ReadReach` (always true when `ReadReach` is 0).
#[inline]
pub(crate) fn in_read_reach(w: &ZoneWorld, a: usize, g: &Glyph) -> bool {
    let reach = w.avatars.build[a].totals.add_of(StatId::ReadReach);
    if reach <= 0.0 {
        return true;
    }
    let mv = w.avatars.mv[a];
    len2(g.x - mv.x, g.z - mv.z) <= reach * reach
}

/// True when `inscribe` Words without a fixed ink cycle Night, Fire, and Iron in turn.
#[inline]
pub(crate) fn cycles_words(w: &ZoneWorld, a: usize, ctx: &CastCtx) -> bool {
    ctx.val(w.skills.keys.word_cycle) > 0.0
        || w.avatars.build[a].totals.add_of(StatId::WordCycle) > 0.0
}
