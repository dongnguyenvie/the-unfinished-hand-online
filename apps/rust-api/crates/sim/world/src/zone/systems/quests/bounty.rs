// Offer shapes from Brushwild (MIT) src/game/systems/bounties.ts — see THIRD_PARTY_NOTICES.md
//! The warden's board (`docs/specs/mmo.md` §12.6) and the daily pools. Each board slot offers
//! a template's quest with the target, need and pay filled from the character's level and
//! bounties done (the reference's `offer`); daily and weekly pools pick per character and
//! period from a hash, so the offer is the same all day on every node.

use rb_sim_content::events::{BountyDef, BountyTarget, Formula, Need, PoolPick, SitePick};
use rb_sim_content::ids::SiteKindId;
use rb_sim_content::quests::{Giver, QuestDef, Repeat};
use rb_sim_math::{len2, sqrt};

use crate::zone::state::NONE;
use crate::zone::systems::discover;
use crate::zone::world::ZoneWorld;

use super::log::{Fill, day_of, week_of};
use super::{USE_RANGE, areas, engine, now_ms, refuse, refused};

/// Offer slots of the board.
pub const BOARD_SLOTS: usize = 4;
/// Where the board's distances are measured from: Hearthmere's square.
const HOME: (f32, f32) = (0.0, 0.0);

/// One board offer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Offer {
    pub quest: u16,
    pub bounty: u16,
    pub fill: Fill,
}

/// The reference's `pick`: `tier = min(len − back, ⌊level / div⌋)`, index
/// `(tier + slot + done) mod min(len, tier + width)`.
fn pool_index(len: usize, p: &PoolPick, level: u8, slot: usize, done: u32) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let tier = (len.saturating_sub(usize::from(p.back)))
        .min(usize::from(level) / usize::from(p.div.max(1)));
    let span = len.min(tier + usize::from(p.width)).max(1);
    Some((tier + slot + done as usize) % span)
}

fn need(n: &Need, level: u8, slot: usize) -> u16 {
    let by_level = if n.level_div == 0 {
        0
    } else {
        u16::from(level) / u16::from(n.level_div)
    };
    n.base
        .saturating_add(n.per_slot.saturating_mul(slot as u16))
        .saturating_add(by_level)
}

/// The gold: `round(base + per_need·n + per_far·far + per_level·L + def_need·def·n)`.
fn pay(f: &Formula, n: u16, far: f32, level: u8, def: f32) -> u32 {
    let (n, l) = (f32::from(n), f32::from(level));
    let v = f.base + f.per_need * n + f.per_far * far + f.per_level * l + f.def_need * def * n;
    v.round().max(0.0) as u32
}

/// The xp template `b` pays a character of `level`: its share of the level times the band
/// multiplier of repeatable xp.
fn share(w: &ZoneWorld, b: &BountyDef, level: u8) -> u32 {
    let p = &w.db.progression;
    let xp = f64::from(p.xp_to_next(level)) * f64::from(b.xp_pct);
    (xp * f64::from(p.repeat_xp_mul(level))).round().max(0.0) as u32
}

/// The xp bounty `b`, filled with `xp`, pays avatar `a` if it is handed in now: nothing once the
/// day's paid bounties are done, and never more than the rule gives at the avatar's level (a
/// save can hold a fill of the old, larger formula).
pub(crate) fn xp_now(w: &ZoneWorld, a: usize, b: &BountyDef, xp: u32) -> u32 {
    if let Some(d) = &w.db.progression.repeat_xp.board
        && super::cond::counter(w, a, d.counter.index()) >= d.per_day
    {
        return 0;
    }
    xp.min(share(w, b, w.avatars.sheet[a].level))
}

/// `o` with the xp it pays now ([`xp_now`]), for the journal.
pub(crate) fn shown(w: &ZoneWorld, a: usize, mut o: Offer) -> Offer {
    if let Some(b) = w.db.bounties.get(usize::from(o.bounty)) {
        o.fill.xp = xp_now(w, a, b, o.fill.xp);
    }
    o
}

/// Counts a finished bounty of avatar `a` toward the day's limit.
pub(crate) fn count_paid(w: &mut ZoneWorld, a: usize) {
    if let Some(d) = w.db.progression.repeat_xp.board {
        super::act::counter_add(w, a as u16, d.counter.index(), 1);
    }
}

/// Terrain sites matching `pick`, the `k`-th nearest to Hearthmere within its radius
/// (`k = done mod max(1, min(n, base + ⌊level / level_div⌋))`).
fn site_for(w: &ZoneWorld, a: usize, pick: &SitePick, level: u8, done: u32) -> Option<(u16, f32)> {
    let sites = w.terrain.sites();
    let journey = discover::journey(w, a as u16);
    let ok = |i: usize| {
        let s = &sites[i];
        let d2 = len2(s.x - HOME.0, s.z - HOME.1);
        d2 <= pick.radius * pick.radius
            && (!pick.den || s.den)
            && pick.kind.is_none_or(|k| areas::site_is(w, s, k))
            && (!pick.unfound || journey.is_none_or(|j| !j.sites.has(i)))
    };
    let n = (0..sites.len()).filter(|i| ok(*i)).count();
    if n == 0 {
        return None;
    }
    let by_level = if pick.level_div == 0 {
        0
    } else {
        usize::from(level) / usize::from(pick.level_div)
    };
    let k = (done as usize) % n.min(usize::from(pick.base) + by_level).max(1);
    // The k-th nearest by (distance, index), without sorting.
    let mut last: Option<(f32, usize)> = None;
    for _ in 0..=k {
        let mut best: Option<(f32, usize)> = None;
        for i in 0..sites.len() {
            if !ok(i) {
                continue;
            }
            let d = len2(sites[i].x - HOME.0, sites[i].z - HOME.1);
            let after = last.is_none_or(|(ld, li)| d > ld || (d == ld && i > li));
            if after && best.is_none_or(|(bd, bi)| d < bd || (d == bd && i < bi)) {
                best = Some((d, i));
            }
        }
        last = Some(best?);
    }
    last.map(|(d, i)| (i as u16, sqrt(d)))
}

/// Fills template `b` for avatar `a` in board slot `slot`.
fn fill(w: &ZoneWorld, a: usize, b: &BountyDef, slot: usize) -> Option<Fill> {
    let level = w.avatars.sheet[a].level;
    let done = w.quests.logs[a].bounties_done;
    let n = need(&b.need, level, slot).max(1);
    let (target, site, far, def) = match &b.target {
        BountyTarget::Monsters { pool, pick } => {
            let m = pool[pool_index(pool.len(), pick, level, slot, done)?];
            let xp = w.db.monsters.get(m.index()).map_or(0, |d| d.xp);
            (m.0, NONE, 0.0, xp as f32)
        }
        BountyTarget::Materials { pool, pick } => {
            let m = pool[pool_index(pool.len(), pick, level, slot, done)?];
            let v = w.db.materials.get(m.index()).map_or(0, |d| d.value);
            (m.0, NONE, 0.0, v as f32)
        }
        BountyTarget::Sites(pick) => {
            let (s, far) = site_for(w, a, pick, level, done)?;
            (s, s, far, 0.0)
        }
    };
    Some(Fill {
        target,
        site,
        need: n,
        xp: share(w, b, level),
        gold: pay(&b.gold, n, far, level, def),
    })
}

/// The board's offers for avatar `a`: slot `i` rotates `rotate[done mod len]`, else the first
/// fallback with a target. A quest already active leaves its slot empty. The xp is the fill's:
/// [`shown`] applies the day's limit.
pub(crate) fn offers(w: &ZoneWorld, a: usize) -> [Option<Offer>; BOARD_SLOTS] {
    let mut out = [None; BOARD_SLOTS];
    if a >= w.avatars.used.len() || !w.avatars.used[a] {
        return out;
    }
    let done = w.quests.logs[a].bounties_done as usize;
    for (i, slot) in w.db.board.iter().enumerate().take(BOARD_SLOTS) {
        if slot.rotate.is_empty() {
            continue;
        }
        let first = slot.rotate[done % slot.rotate.len()];
        for b in core::iter::once(first).chain(slot.fallback.iter().copied()) {
            let quest = w
                .quests
                .bounty_quest
                .get(b.index())
                .copied()
                .unwrap_or(NONE);
            let Some(def) = w.db.bounties.get(b.index()) else {
                continue;
            };
            if quest == NONE || w.quests.logs[a].slot_of(quest).is_some() {
                continue;
            }
            if let Some(f) = fill(w, a, def, i) {
                out[i] = Some(Offer {
                    quest,
                    bounty: b.0,
                    fill: f,
                });
                break;
            }
        }
    }
    out
}

/// [`offers`] for an avatar standing at a board, else nothing. The nearness is checked first:
/// filling the offers walks the terrain's sites.
pub(crate) fn offers_here(w: &ZoneWorld, a: usize) -> [Option<Offer>; BOARD_SLOTS] {
    let none = [None; BOARD_SLOTS];
    if a >= w.avatars.used.len() || !w.avatars.used[a] {
        return none;
    }
    let at_board = |q: u16| {
        engine::def(w, q).is_some_and(|d| match d.giver {
            Giver::Board(k) => near_board(w, a, k, d),
            _ => false,
        })
    };
    if !w
        .quests
        .bounty_quest
        .iter()
        .any(|&q| q != NONE && at_board(q))
    {
        return none;
    }
    offers(w, a).map(|o| o.filter(|o| at_board(o.quest)).map(|o| shown(w, a, o)))
}

/// Takes the board's offer `slot`.
pub(crate) fn accept(w: &mut ZoneWorld, a: usize, slot: u8) {
    let Some(o) = offers(w, a).get(usize::from(slot)).copied().flatten() else {
        refuse(w, a as u16, NONE, refused::NOT_OFFERED);
        return;
    };
    let Some(d) = engine::def(w, o.quest) else {
        return;
    };
    let ok = match d.giver {
        Giver::Board(k) => near_board(w, a, k, d),
        _ => false,
    };
    if !ok {
        refuse(w, a as u16, o.quest, refused::FAR);
        return;
    }
    if let Err(why) = engine::accept(w, a, o.quest, o.fill) {
        refuse(w, a as u16, o.quest, why);
    }
}

/// Avatar `a` stands at a board of site kind `k`: a terrain site of that kind, an area placed
/// on one, or (a board with no terrain twin) the quest's turn-in NPC.
pub(crate) fn near_board(w: &ZoneWorld, a: usize, k: SiteKindId, d: &QuestDef) -> bool {
    let (x, z) = (w.avatars.mv[a].x, w.avatars.mv[a].z);
    let at_site = w.terrain.sites().iter().any(|s| {
        let r = s.plaza.max(6.0) + USE_RANGE;
        areas::site_is(w, s, k) && len2(s.x - x, s.z - z) <= r * r
    });
    at_site || d.turn_in.is_some_and(|n| engine::npc_def_near(w, a, n.0))
}

/// The pool's pick for avatar `a` this period contains `q` (a quest in no pool always passes).
pub(crate) fn in_pool_today(w: &ZoneWorld, a: usize, q: u16) -> bool {
    let now = now_ms(w);
    let mut pooled = false;
    for (pi, p) in w.db.daily_pools.rows().iter().enumerate() {
        let Some(at) = p.quests.iter().position(|x| x.0 == q) else {
            continue;
        };
        pooled = true;
        if !super::cond::eval(w, a, &p.requires, None) {
            continue;
        }
        let period = match p.period {
            Repeat::Weekly => week_of(now),
            _ => day_of(now),
        };
        if picked(
            w.quests.logs[a].seed ^ (pi as u64) << 32,
            period,
            p.quests.len(),
            p.pick,
            at,
        ) {
            return true;
        }
    }
    !pooled
}

/// Element `at` is among the `pick` drawn from `len` by `hash(seed, period)` (a partial
/// Fisher–Yates walk, no allocation).
fn picked(seed: u64, period: u32, len: usize, pick: u8, at: usize) -> bool {
    let mut rng = rb_sim_rng::Pcg32::new(
        seed ^ u64::from(period).wrapping_mul(0x9E37_79B9),
        0x504f_4f4c,
    );
    // Draw `pick` distinct indices by rejection (pools are small).
    let mut got = [usize::MAX; 32];
    let want = usize::from(pick).min(len).min(32);
    let mut n = 0;
    let mut tries = 0;
    while n < want && tries < 1024 {
        tries += 1;
        let i = rng.below(len as u32) as usize;
        if !got[..n].contains(&i) {
            got[n] = i;
            n += 1;
        }
    }
    got[..n].contains(&at)
}
