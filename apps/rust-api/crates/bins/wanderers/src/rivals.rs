//! A plain wanderer against a player (`docs/specs/mmo.md` §11.7): it never starts, it hits back at
//! the one who hurt it last until that player leaves it alone, runs far enough or falls. The sim
//! decides who may hurt whom (`pvp::can_damage`): a wanderer only its last attacker, for
//! `pvp::STRIKE_BACK_S`.
//!
//! The rules are [`Rivals`], which knows nothing of the client; [`struck`] and [`think`] join it to
//! the mind. A Scraper has its own ([`crate::hunter`]).

use rb_sim_netcode::zone::{ActionOp, ZKind, ZoneClient, zflags};

use crate::bot::{Mind, Mode, dist, swing_at, walk};
use crate::director::Shared;
use crate::hunter::stop_pursuit;

/// It hits back this long after the last blow: a little less than the sim allows it.
const ANGRY_US: u64 = 9_000_000;
/// The foe this far away, or out of sight this long: let go.
const LET_GO_M: f32 = 25.0;
const LOST_US: u64 = 2_000_000;
/// It walks in until this much inside its skill's range, and never nearer than this.
const REACH_INSIDE: f32 = 0.4;
const REACH_MIN: f32 = 1.2;
/// The pause before the first blow, as a person turns round.
const TURN_MIN_US: u64 = 400_000;
const TURN_MAX_US: u64 = 1_100_000;

#[derive(Clone, Copy, Debug)]
struct Fight {
    foe: u16,
    struck_us: u64,
    seen_us: u64,
}

/// What a wanderer in a fight with a player does now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Order {
    /// No fight: the calm loop.
    Calm,
    Stand,
    /// Walk to there.
    Close((f32, f32)),
    /// Cast at there.
    Strike((f32, f32)),
}

/// The foe as seen now.
#[derive(Clone, Copy, Debug)]
pub struct Foe {
    pub at: (f32, f32),
    /// Down, or in a safe area.
    pub out: bool,
}

/// A wanderer's fights with players. Lives across the transfers of a session.
#[derive(Clone, Copy, Debug, Default)]
pub struct Rivals {
    fight: Option<Fight>,
}

impl Rivals {
    /// In a fight with a player: it does not log off of its own.
    pub fn engaged(&self) -> bool {
        self.fight.is_some()
    }

    pub fn foe(&self) -> Option<u16> {
        self.fight.map(|f| f.foe)
    }

    /// The zone, or the life, is new: the fight is over.
    pub fn reset(&mut self) {
        self.fight = None;
    }

    /// Player `foe` hurt it: true when that begins a fight.
    pub fn struck(&mut self, foe: u16, now: u64) -> bool {
        let new = self.foe() != Some(foe);
        self.fight = Some(Fight {
            foe,
            struck_us: now,
            seen_us: now,
        });
        new
    }

    /// What the fight asks for now, with a skill that reaches `range`.
    pub fn step(&mut self, me: (f32, f32), foe: Option<Foe>, range: f32, now: u64) -> Order {
        let Some(f) = self.fight.as_mut() else {
            return Order::Calm;
        };
        let over = now.saturating_sub(f.struck_us) > ANGRY_US
            || match foe {
                Some(s) => s.out || dist(me, s.at) > LET_GO_M,
                None => now.saturating_sub(f.seen_us) > LOST_US,
            };
        if over {
            self.fight = None;
            return Order::Calm;
        }
        let Some(s) = foe else {
            return Order::Stand;
        };
        f.seen_us = now;
        if dist(me, s.at) > (range - REACH_INSIDE).max(REACH_MIN) {
            Order::Close(s.at)
        } else {
            Order::Strike(s.at)
        }
    }
}

/// A blow of avatar `foe` on this wanderer.
pub fn struck(mind: &mut Mind, foe: u16, now: u64) {
    if mind.hunter.is_some() || mind.leave_at_us.is_some() {
        return;
    }
    if mind.rivals.struck(foe, now) {
        tracing::info!(wanderer = %mind.name, foe, "wanderer: hits back");
        mind.pause(now, TURN_MIN_US, TURN_MAX_US);
    }
}

/// The brain's step for a wanderer a player fights, before the calm loop: true when the fight took
/// this tick.
pub fn think(
    sh: &Shared,
    client: &mut ZoneClient,
    mind: &mut Mind,
    me: (f32, f32),
    now: u64,
) -> bool {
    let Some(id) = mind.rivals.foe() else {
        return false;
    };
    let foe = client
        .replica()
        .views()
        .iter()
        .find(|v| v.id == id && v.kind == ZKind::Avatar as u8)
        .map(|v| Foe {
            at: (v.x, v.z),
            out: v.hp <= 0.0 || v.flags & (zflags::DEAD | zflags::SAFE) != 0,
        });
    let range = sh.range(client.owner().bar[0].0);
    let order = mind.rivals.step(me, foe, range, now);
    if order == Order::Calm {
        mind.held = Default::default();
        return false;
    }
    // Whatever the calm loop was at is over.
    if mind.talking_until_us != 0 {
        mind.talking_until_us = 0;
        client.send_action(ActionOp::CloseDialogue);
    }
    mind.mode = Mode::Roam;
    if mind.target.take().is_some() {
        stop_pursuit(client);
    }
    match order {
        Order::Calm | Order::Stand => mind.held = Default::default(),
        Order::Close(to) => walk(sh, client, mind, me, to, now),
        Order::Strike(at) => {
            mind.held = Default::default();
            swing_at(client, mind, at, now);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: u64 = 1_000_000;
    const ME: (f32, f32) = (0.0, 0.0);

    fn at(x: f32) -> Option<Foe> {
        Some(Foe {
            at: (x, 0.0),
            out: false,
        })
    }

    #[test]
    fn it_never_starts_and_hits_back_at_the_last_attacker() {
        let mut r = Rivals::default();
        assert_eq!(r.step(ME, at(1.0), 12.0, S), Order::Calm);
        assert!(r.struck(4, S));
        assert!(!r.struck(4, S), "the same fight");
        assert!(r.engaged());
        assert_eq!(r.step(ME, at(20.0), 12.0, 2 * S), Order::Close((20.0, 0.0)));
        assert_eq!(
            r.step(ME, at(11.0), 12.0, 2 * S),
            Order::Strike((11.0, 0.0))
        );
        // A blade reaches little, and never so little that it walks into them.
        assert_eq!(r.step(ME, at(1.0), 0.0, 2 * S), Order::Strike((1.0, 0.0)));
        assert!(r.struck(5, 3 * S));
        assert_eq!(r.foe(), Some(5));
    }

    #[test]
    fn it_lets_go() {
        let mut r = Rivals::default();
        // Left alone for a while.
        r.struck(4, 0);
        assert_ne!(r.step(ME, at(3.0), 12.0, ANGRY_US), Order::Calm);
        assert_eq!(r.step(ME, at(3.0), 12.0, ANGRY_US + 1), Order::Calm);
        assert!(!r.engaged());
        // Far away, down or in a safe area.
        r.struck(4, 0);
        assert_eq!(r.step(ME, at(LET_GO_M + 1.0), 12.0, S), Order::Calm);
        r.struck(4, 0);
        let out = Some(Foe { at: ME, out: true });
        assert_eq!(r.step(ME, out, 12.0, S), Order::Calm);
        // Out of sight.
        r.struck(4, 0);
        assert_eq!(r.step(ME, None, 12.0, S), Order::Stand);
        assert_eq!(r.step(ME, None, 12.0, LOST_US + 1), Order::Calm);
    }
}
