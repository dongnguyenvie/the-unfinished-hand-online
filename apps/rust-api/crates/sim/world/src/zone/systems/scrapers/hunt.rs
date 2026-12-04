//! Hunts, provoking, and the steps and ends of a fight.

use rb_sim_content::common::PvpPolicy;
use rb_sim_math::len2;

use super::{Phase, Rest, Wish, hunt_code, is, reward};
use crate::zone::state::{MonsterRef, NONE};
use crate::zone::systems::skills::MAX_TARGET_RANGE;
use crate::zone::systems::vendors::VENDOR_RANGE;
use crate::zone::systems::{pvp, quests, riders, spawner, zones};
use crate::zone::world::{ZoneEvent, ZoneEventKind, ZoneWorld, event_flags};

/// Avatar `a` asks to hunt avatar `target` ([`NONE`] gives up). Run by the next tick; refused for
/// anyone but a Scraper.
pub(crate) fn want_hunt(w: &mut ZoneWorld, a: usize, target: u16) {
    if is(w, a) {
        w.scrapers.per[a].wish = Wish::Hunt(target);
    }
}

/// The last step of a tick: wishes, warnings, ends, and the bodies the rewards left.
pub(crate) fn run(w: &mut ZoneWorld) {
    while let Some(MonsterRef { slot, .. }) = w.scrapers.bodies.pop() {
        spawner::free_monster(w, usize::from(slot));
    }
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] {
            continue;
        }
        match core::mem::take(&mut w.scrapers.per[a].wish) {
            Wish::None => {}
            Wish::Hunt(NONE) => end(w, a, hunt_code::ESCAPED),
            Wish::Hunt(b) => begin(w, a, usize::from(b)),
            Wish::Provoke(b) => {
                provoke(w, a, usize::from(b));
                if w.scrapers.per[usize::from(b)].foe != a as u16 {
                    // Refused: it stays selected, and nobody walks to it.
                    w.avatars.act[a].pursue = false;
                }
            }
        }
        super::damage::recover(w, a);
        if w.scrapers.per[a].foe != NONE {
            step(w, a);
        }
    }
}

/// Avatar `a` stands where a Scraper and a player may fight: no safe area, dungeon, duel ground
/// or arena. Hearthmere's zone row is `safe` for players among themselves; its country beyond the
/// town's ring and the areas with a rule of their own is open to the Scrapers.
pub(super) fn open(w: &ZoneWorld, a: usize) -> bool {
    match pvp::policy(w, a) {
        PvpPolicy::Normal | PvpPolicy::War => true,
        PvpPolicy::Safe => {
            let mv = &w.avatars.mv[a];
            !w.avatars.life[a].safe && quests::place_pvp(w, mv.x, mv.z).is_none()
        }
        _ => false,
    }
}

fn present(w: &ZoneWorld, a: usize) -> bool {
    w.avatars.used.get(a).copied().unwrap_or(false)
        && !w.avatars.life[a].dead
        && !zones::leaving(w, a)
}

fn within(w: &ZoneWorld, a: usize, b: usize, r: f32) -> bool {
    let (p, q) = (&w.avatars.mv[a], &w.avatars.mv[b]);
    len2(p.x - q.x, p.z - q.z) <= r * r
}

/// How many Scrapers are engaged with player `p`.
fn hunters(w: &ZoneWorld, p: usize) -> usize {
    let p = p as u16;
    w.scrapers.per.iter().filter(|s| s.foe == p).count()
}

/// Player `p` is at somebody's side (a dialogue, a shop), at a trade table, in a duel, or fighting
/// a boss.
fn busy(w: &ZoneWorld, p: usize) -> bool {
    let me = p as u16;
    let at = &w.avatars.mv[p];
    quests::talking(w, p)
        || w.trade.slots[p].partner != NONE
        || w.pvp.per[p].duel.phase != pvp::DuelPhase::None
        || w.npcs
            .list
            .iter()
            .any(|n| !n.is_free() && len2(n.x - at.x, n.z - at.z) <= VENDOR_RANGE * VENDOR_RANGE)
        || (0..w.monsters.used.len()).any(|m| {
            w.monsters.used[m]
                && !w.monsters.life[m].dead
                && w.monsters.info[m].boss()
                && (w.monsters.ai[m].target == me || w.monsters.threat[m].get(me) > 0.0)
        })
}

fn rested(w: &ZoneWorld, p: usize) -> bool {
    let key = w.pvp.key_of(p);
    !w.scrapers
        .rest
        .iter()
        .enumerate()
        .any(|(i, r)| r.until > w.tick && r.key == key && (key != 0 || i == p))
}

fn leave_alone(w: &mut ZoneWorld, p: usize) {
    let key = w.pvp.key_of(p);
    let until = w.tick + (w.db.scrapers.rest_s / w.dt) as u64;
    let known = w
        .scrapers
        .rest
        .iter()
        .position(|r| key != 0 && r.key == key);
    w.scrapers.rest[known.unwrap_or(p)] = Rest { key, until };
}

/// The provoked Scraper whose fight with player `p` calm Scraper `a` may join now.
fn joins(w: &ZoneWorld, a: usize, p: usize) -> Option<usize> {
    let near = w.db.scrapers.join_range;
    (0..w.scrapers.per.len()).find(|&s| {
        let x = &w.scrapers.per[s];
        x.foe == p as u16 && x.provoked && !x.joined && within(w, a, p, near)
    })
}

/// Scraper `a` asks to hunt avatar `p`.
fn begin(w: &mut ZoneWorld, a: usize, p: usize) {
    let r = &w.db.scrapers;
    let (level, theirs) = (
        w.avatars.sheet[a].level,
        w.avatars.sheet.get(p).map_or(0, |s| s.level),
    );
    if w.scrapers.per[a].foe != NONE
        || !present(w, a)
        || !present(w, p)
        || pvp::wanderer(w, p)
        || !(r.levels[0]..=r.levels[1]).contains(&level)
        || theirs <= level
        || !within(w, a, p, r.hunt_range)
        || !open(w, a)
        || !open(w, p)
        || w.pvp.per[p].protect > 0.0
        || w.avatars.life[p].hp <= w.avatars.life[p].max_hp * r.target_life
        || hunters(w, p) >= usize::from(r.hunters)
        || busy(w, p)
    {
        return;
    }
    let joined = joins(w, a, p);
    if joined.is_none() && !rested(w, p) {
        return;
    }
    let code = if let Some(first) = joined {
        w.scrapers.per[first].joined = true;
        engage(w, a, p, Phase::Fight);
        hunt_code::FIGHT
    } else {
        engage(w, a, p, Phase::Warned);
        hunt_code::WARNED
    };
    leave_alone(w, p);
    tell(w, a, p, code);
}

fn engage(w: &mut ZoneWorld, s: usize, p: usize, phase: Phase) {
    let warn = w.db.scrapers.warn_s;
    let at = &w.avatars.mv[p];
    let stood = (at.x, at.z);
    let x = &mut w.scrapers.per[s];
    x.calm();
    x.foe = p as u16;
    x.phase = phase;
    x.warn = warn;
    x.stood = stood;
}

/// Player `p` goes for Scraper `s` by name: a calm one is provoked, one that warned them fights
/// now. Nothing when the two may not fight.
pub(super) fn provoke(w: &mut ZoneWorld, p: usize, s: usize) {
    if !is(w, s) || pvp::wanderer(w, p) || !present(w, p) || !present(w, s) {
        return;
    }
    let x = w.scrapers.per[s];
    if x.foe == p as u16 {
        if x.phase == Phase::Warned {
            fight(w, s);
        }
        return;
    }
    if x.foe != NONE
        || !within(w, p, s, MAX_TARGET_RANGE)
        || !open(w, p)
        || !open(w, s)
        || w.pvp.per[s].protect > 0.0
    {
        return;
    }
    engage(w, s, p, Phase::Fight);
    w.scrapers.per[s].provoked = true;
    tell(w, s, p, hunt_code::PROVOKED);
}

/// The warning of Scraper `s` is over.
pub(super) fn fight(w: &mut ZoneWorld, s: usize) {
    let x = &mut w.scrapers.per[s];
    x.phase = Phase::Fight;
    x.warn = 0.0;
    x.quiet = 0.0;
    let p = usize::from(x.foe);
    tell(w, s, p, hunt_code::FIGHT);
}

fn step(w: &mut ZoneWorld, s: usize) {
    let dt = w.dt;
    let r = &w.db.scrapers;
    let p = usize::from(w.scrapers.per[s].foe);
    let apart = !within(w, s, p, r.escape_range);
    let at = &w.avatars.mv[p];
    let stood = w.scrapers.per[s].stood;
    // A Scraper runs as fast as its foe: who heeds the warning and only runs is let go.
    let ran = len2(at.x - stood.0, at.z - stood.1) > r.retreat_range * r.retreat_range;
    let x = &mut w.scrapers.per[s];
    x.far = if apart { x.far + dt } else { 0.0 };
    x.quiet += dt;
    let x = *x;
    let outmatched = x.provoked
        && w.avatars.sheet[s].level > w.avatars.sheet[p].level
        && !within(w, s, p, r.outmatched_range);
    if !present(w, s)
        || !present(w, p)
        || !open(w, s)
        || !open(w, p)
        || x.far >= r.escape_s
        || ran
        || outmatched
        || (x.phase == Phase::Fight && x.quiet >= r.quiet_s)
    {
        return end(w, s, hunt_code::ESCAPED);
    }
    if x.phase == Phase::Warned {
        w.scrapers.per[s].warn -= dt;
        if x.warn <= dt {
            fight(w, s);
        }
    }
}

/// Avatar `a` fell to `src` with the `flags` of its last blow. A player's hunters are calm again;
/// a Scraper its foe had hurt pays, whatever finished it.
pub(crate) fn fell(w: &mut ZoneWorld, a: usize, src: u16, flags: u8) {
    let killer = if flags & event_flags::FROM_AVATAR != 0 {
        src
    } else {
        NONE
    };
    if is(w, a) {
        let x = w.scrapers.per[a];
        let slain = x.foe != NONE && x.hurt;
        end(
            w,
            a,
            if slain {
                hunt_code::SLAIN
            } else {
                hunt_code::ESCAPED
            },
        );
        if slain {
            reward::pay(w, a, x.foe);
        }
        return;
    }
    for s in 0..w.scrapers.per.len() {
        if w.scrapers.per[s].foe == a as u16 {
            let code = if killer == s as u16 {
                hunt_code::FELL
            } else {
                hunt_code::ESCAPED
            };
            end(w, s, code);
        }
    }
}

/// The engagement of Scraper `s` is over, if it has one: nothing the two put on each other stays,
/// and neither goes after the other.
fn end(w: &mut ZoneWorld, s: usize, code: u32) {
    let x = w.scrapers.per[s];
    if x.foe == NONE {
        return;
    }
    let p = usize::from(x.foe);
    w.scrapers.per[s].calm();
    if !x.provoked {
        leave_alone(w, p);
    }
    riders::lift(w, s, p);
    riders::lift(w, p, s);
    super::aim::drop_name(w, s, p);
    super::aim::drop_name(w, p, s);
    tell(w, s, p, code);
}

/// Both are told a step of the hunt, where the Scraper stands.
fn tell(w: &mut ZoneWorld, s: usize, p: usize, code: u32) {
    let mv = w.avatars.mv[s];
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Hunt, p as u16, s as u16)
            .at(mv.x, mv.z)
            .value(code),
    );
}
