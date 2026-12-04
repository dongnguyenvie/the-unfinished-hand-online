//! A plain wanderer against a player (`docs/specs/mmo.md` §11.7): it never starts, it hits back at
//! the one who hurt it last until that player leaves it alone, runs far enough or falls, and it
//! takes about half of the duels it is asked to. The sim decides who may hurt whom
//! (`pvp::can_damage`): a wanderer only its last attacker, for `pvp::STRIKE_BACK_S`, and its duel
//! partner.
//!
//! The rules are [`Rivals`], which knows nothing of the client; [`struck`], [`invited`] and
//! [`think`] join it to the mind. A Scraper has its own ([`crate::hunter`]).

use rb_sim_netcode::zone::{ActionOp, PvpAction, ZKind, ZoneClient, zflags};
use rb_sim_world::zone::event_flags;
use rb_sim_world::zone::systems::pvp::DuelPhase;

use crate::bot::{Mind, Mode, dist, swing_at, walk};
use crate::cast::Cast;
use crate::director::Shared;
use crate::hunter::{hash, stop_pursuit};
use crate::rng::Rng;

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
/// A duel invite is taken this often, and answered after this long, as a person reads it first.
const DUEL_CHANCE: f32 = 0.5;
const READ_MIN_US: u64 = 2_000_000;
const READ_MAX_US: u64 = 6_000_000;
/// It ends the fight with its monster before it takes one, at most this long after the invite
/// (which stays open for `pvp::DUEL_INVITE_S`, 30 s).
const FINISH_US: u64 = 25_000_000;
/// A blow between it and a monster this long ago is a fight; one it only walks to is none.
const BLOW_US: u64 = 4_000_000;
/// The same player gets the same answer for this long.
const ANSWER_KEPT_US: u64 = 600_000_000;
const ANSWERS: usize = 16;
/// Some of those turned down hear nothing: the invite runs out.
const SILENT_CHANCE: f32 = 0.25;
/// Under this share of life it takes no duel.
const DUEL_HEALTH: f32 = 0.6;
/// It walks to the one it will accept until this near (the sim starts a duel within 10 m).
const DUEL_NEAR_M: f32 = 7.0;
/// Blows of a duel that arrive after its end are no attack.
const DUEL_OVER_US: u64 = 3_000_000;

#[derive(Clone, Copy, Debug)]
struct Fight {
    foe: u16,
    struck_us: u64,
    seen_us: u64,
}

/// An invite that waits for its answer.
#[derive(Clone, Copy, Debug)]
struct Invite {
    from: u16,
    yes: bool,
    asked_us: u64,
    /// The answer is ready.
    at_us: u64,
}

/// The duel the server has this avatar in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Duel {
    pub with: u16,
    /// Past the countdown.
    pub fight: bool,
}

/// What an invite is answered with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Accept(u16),
    Decline(u16),
    /// Nothing: it runs out.
    Silent,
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
    invite: Option<Invite>,
    duel: Option<Duel>,
    /// The last duel partner, and until when their blows are the duel's.
    last: Option<(u16, u64)>,
    /// What each player was answered (name hash, 0: none), and until when that holds.
    answers: [(u64, bool, u64); ANSWERS],
    answers_next: usize,
}

impl Rivals {
    /// In a fight with a player, or about to: it does not log off of its own.
    pub fn engaged(&self) -> bool {
        self.fight.is_some() || self.duel.is_some() || self.accepting().is_some()
    }

    /// Whom it fights: the duel partner before an attacker.
    pub fn foe(&self) -> Option<u16> {
        let fight = self.fight.map(|f| f.foe);
        self.duel.map(|d| d.with).or(fight)
    }

    pub fn duelling(&self) -> bool {
        self.duel.is_some()
    }

    /// Whose invite it will take: it begins no new fight with a monster.
    pub fn accepting(&self) -> Option<u16> {
        self.invite.filter(|i| i.yes).map(|i| i.from)
    }

    /// The zone, or the life, is new: fights and invites are over. What it answered whom stays.
    pub fn reset(&mut self) {
        self.fight = None;
        self.invite = None;
        self.duel = None;
        self.last = None;
    }

    /// What the server says of its duel.
    pub fn on_duel(&mut self, duel: Option<Duel>, now: u64) {
        if let Some(d) = duel {
            self.invite = None;
            self.last = Some((d.with, now + DUEL_OVER_US));
        }
        self.duel = duel;
    }

    /// Player `from` of name hash `name` asks for a duel. One invite at a time: another one runs
    /// out.
    pub fn on_invite(&mut self, from: u16, name: u64, now: u64, rng: &mut Rng) {
        if self.invite.is_some() || self.duel.is_some() {
            return;
        }
        let known = self
            .answers
            .iter()
            .find(|a| a.0 == name && name != 0 && now < a.2)
            .map(|a| a.1);
        let yes = known.unwrap_or_else(|| {
            let yes = rng.chance(DUEL_CHANCE);
            self.answers[self.answers_next] = (name, yes, now + ANSWER_KEPT_US);
            self.answers_next = (self.answers_next + 1) % ANSWERS;
            yes
        });
        self.invite = Some(Invite {
            from,
            yes,
            asked_us: now,
            at_us: now + rng.between(READ_MIN_US, READ_MAX_US),
        });
    }

    /// The answer to the invite, once it is due: `health` its share of life, `on_monster` it fights
    /// one.
    pub fn answer(
        &mut self,
        health: f32,
        on_monster: bool,
        now: u64,
        rng: &mut Rng,
    ) -> Option<Answer> {
        let i = self.invite.filter(|i| now >= i.at_us)?;
        let fit = i.yes && self.fight.is_none() && health >= DUEL_HEALTH;
        if fit && on_monster && now < i.asked_us + FINISH_US {
            return None;
        }
        self.invite = None;
        Some(if fit && !on_monster {
            Answer::Accept(i.from)
        } else if !i.yes && rng.chance(SILENT_CHANCE) {
            Answer::Silent
        } else {
            Answer::Decline(i.from)
        })
    }

    /// Player `foe` hurt it: true when that begins a fight. A blow of the duel is none.
    pub fn struck(&mut self, foe: u16, now: u64) -> bool {
        if self
            .last
            .is_some_and(|(id, until)| id == foe && now < until)
        {
            return false;
        }
        let new = self.fight.map(|f| f.foe) != Some(foe);
        self.fight = Some(Fight {
            foe,
            struck_us: now,
            seen_us: now,
        });
        new
    }

    /// What the fight asks for now, with a skill that reaches `range`.
    pub fn step(&mut self, me: (f32, f32), foe: Option<Foe>, range: f32, now: u64) -> Order {
        let near = (range - REACH_INSIDE).max(REACH_MIN);
        let go = |s: Foe| {
            if dist(me, s.at) > near {
                Order::Close(s.at)
            } else {
                Order::Strike(s.at)
            }
        };
        // A duel lasts until the server ends it.
        if let Some(d) = self.duel {
            return foe.filter(|_| d.fight).map_or(Order::Stand, go);
        }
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
        go(s)
    }
}

/// A blow this wanderer is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blow {
    /// A player hurt it.
    Player(u16),
    /// A monster hurt it, or it a monster.
    Monster,
}

/// What a `Damage` event is to avatar `own`. The wire leaves `FROM_AVATAR` out: a source that is
/// neither a monster nor a guard is an avatar, or nobody.
pub fn blow(flags: u8, actor: u16, other: u16, own: u16) -> Option<Blow> {
    let has = |f: u8| flags & f != 0;
    if has(event_flags::TO_MONSTER) {
        return (actor == own).then_some(Blow::Monster);
    }
    if other != own {
        return None;
    }
    if has(event_flags::FROM_MONSTER) {
        return Some(Blow::Monster);
    }
    let player = !has(event_flags::FROM_GUARD) && actor != own && actor != u16::MAX;
    player.then_some(Blow::Player(actor))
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

/// Avatar `from` asks this wanderer for a duel.
pub fn invited(client: &ZoneClient, mind: &mut Mind, from: u16, now: u64) {
    let name = client.replica().info(from).map(|i| i.name());
    let name = name.filter(|n| !n.is_empty()).map_or(0, hash);
    mind.rivals.on_invite(from, name, now, &mut mind.rng);
    let yes = mind.rivals.accepting() == Some(from);
    tracing::info!(wanderer = %mind.name, from, yes, "wanderer: asked for a duel");
}

/// The duel of the owner state, and the answer to an invite. True while it waits beside the one it
/// will accept.
fn duels(
    sh: &Shared,
    cast: &Cast,
    client: &mut ZoneClient,
    mind: &mut Mind,
    me: (f32, f32),
    now: u64,
) -> bool {
    let owner = client.owner();
    let phase = owner.pvp.duel_phase;
    let duel =
        (phase == DuelPhase::Countdown as u8 || phase == DuelPhase::Fight as u8).then_some(Duel {
            with: owner.pvp.duel_with,
            fight: phase == DuelPhase::Fight as u8,
        });
    let health = if owner.max_hp > 0.0 {
        owner.hp / owner.max_hp
    } else {
        0.0
    };
    if mind.rivals.duelling() != duel.is_some() {
        tracing::info!(wanderer = %mind.name, ?duel, health, "wanderer: duel");
        mind.pause(now, TURN_MIN_US, TURN_MAX_US);
    }
    mind.rivals.on_duel(duel, now);
    let on_monster = mind.target.is_some() && now < mind.blow_us + BLOW_US;
    if mind.rivals.accepting().is_some() && !on_monster {
        // The one it was walking to, or any other business, waits.
        mind.mode = Mode::Roam;
        if mind.target.take().is_some() {
            stop_pursuit(client);
        }
    }
    match mind.rivals.answer(health, on_monster, now, &mut mind.rng) {
        Some(Answer::Accept(from)) => {
            tracing::info!(wanderer = %mind.name, from, "wanderer: takes a duel");
            client.send_action(ActionOp::Pvp(PvpAction::DuelAnswer { from, accept: true }));
        }
        Some(Answer::Decline(from)) => {
            tracing::info!(wanderer = %mind.name, from, health, on_monster, "wanderer: declines");
            decline(cast, client, mind, from);
        }
        Some(Answer::Silent) | None => {}
    }
    // To the one it will accept, and no walk away meanwhile.
    let Some(from) = mind.rivals.accepting().filter(|_| !on_monster) else {
        return false;
    };
    let at = client
        .replica()
        .views()
        .iter()
        .find(|v| v.id == from && v.kind == ZKind::Avatar as u8)
        .map(|v| (v.x, v.z));
    match at {
        Some(at) if dist(me, at) > DUEL_NEAR_M => walk(sh, client, mind, me, at, now),
        _ => mind.held = Default::default(),
    }
    true
}

/// Turns the duel of `from` down, half of the time with a line.
pub fn decline(cast: &Cast, client: &mut ZoneClient, mind: &mut Mind, from: u16) {
    client.send_action(ActionOp::Pvp(PvpAction::DuelAnswer {
        from,
        accept: false,
    }));
    if mind.rng.chance(0.5) {
        mind.say_decline(cast, client);
    }
}

/// The brain's step for a wanderer a player fights or asks for a duel, before the calm loop: true
/// when that took this tick.
pub fn think(
    sh: &Shared,
    cast: &Cast,
    client: &mut ZoneClient,
    mind: &mut Mind,
    me: (f32, f32),
    now: u64,
) -> bool {
    if mind.hunter.is_some() {
        return false;
    }
    let waits = duels(sh, cast, client, mind, me, now);
    let Some(id) = mind.rivals.foe() else {
        return waits;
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
    fn a_blow_is_read_as_the_wire_tells_it() {
        use event_flags::{CRIT, FROM_GUARD, FROM_MONSTER, TO_MONSTER};
        let own = 3;
        assert_eq!(blow(CRIT, 5, own, own), Some(Blow::Player(5)));
        assert_eq!(blow(FROM_MONSTER, 5, own, own), Some(Blow::Monster));
        assert_eq!(blow(TO_MONSTER, own, 5, own), Some(Blow::Monster));
        // Nobody's, its own, a guard's, and what others do.
        assert_eq!(blow(0, u16::MAX, own, own), None);
        assert_eq!(blow(0, own, own, own), None);
        assert_eq!(blow(FROM_GUARD, u16::MAX, own, own), None);
        assert_eq!(blow(0, own, 5, own), None);
        assert_eq!(blow(TO_MONSTER, 5, 6, own), None);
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

    const FROM: u16 = 4;

    /// A wanderer asked by the player of name hash 77 at 0 whose answer is `yes`.
    fn asked(yes: bool) -> (Rivals, Rng) {
        for seed in 1.. {
            let mut rng = Rng::new(seed);
            let mut r = Rivals::default();
            r.on_invite(FROM, 77, 0, &mut rng);
            if r.accepting().is_some() == yes {
                return (r, rng);
            }
        }
        unreachable!()
    }

    #[test]
    fn about_half_of_the_invites_are_taken_a_few_seconds_later() {
        let mut rng = Rng::new(3);
        let mut taken = 0;
        for name in 1..=1000 {
            let mut r = Rivals::default();
            r.on_invite(FROM, name, 0, &mut rng);
            assert_eq!(r.answer(1.0, false, READ_MIN_US - 1, &mut rng), None);
            let a = r.answer(1.0, false, READ_MAX_US, &mut rng);
            assert!(a.is_some());
            taken += usize::from(a == Some(Answer::Accept(FROM)));
        }
        assert!((430..=570).contains(&taken), "{taken}");
    }

    #[test]
    fn asking_again_is_no_second_roll() {
        for yes in [true, false] {
            let (mut r, mut rng) = asked(yes);
            for n in 1..30 {
                let now = n * 15 * S;
                assert!(r.answer(1.0, false, now, &mut rng).is_some());
                // Also after a new life or zone, where the wire id is another.
                r.reset();
                r.on_invite(FROM + n as u16, 77, now, &mut rng);
                assert_eq!(r.accepting().is_some(), yes);
            }
        }
    }

    #[test]
    fn it_takes_no_duel_hurt_or_in_a_fight() {
        let declined = Some(Answer::Decline(FROM));
        let (mut r, mut rng) = asked(true);
        assert_eq!(r.answer(0.5, false, 7 * S, &mut rng), declined);
        // A player attacks it.
        let (mut r, mut rng) = asked(true);
        r.struck(9, S);
        assert_eq!(r.answer(1.0, false, 7 * S, &mut rng), declined);
        // A monster first, while the invite lasts.
        let (mut r, mut rng) = asked(true);
        assert_eq!(r.answer(1.0, true, 7 * S, &mut rng), None);
        assert!(r.engaged());
        assert_eq!(
            r.answer(1.0, false, 12 * S, &mut rng),
            Some(Answer::Accept(FROM))
        );
        let (mut r, mut rng) = asked(true);
        assert_eq!(r.answer(1.0, true, FINISH_US, &mut rng), declined);
        // In a duel already: the other invite runs out.
        let mut r = Rivals::default();
        let with = Duel {
            with: 8,
            fight: true,
        };
        r.on_duel(Some(with), 0);
        r.on_invite(FROM, 77, S, &mut rng);
        assert_eq!(r.answer(1.0, false, 8 * S, &mut rng), None);
    }

    #[test]
    fn it_waits_through_the_countdown_and_fights_until_the_server_ends_it() {
        let mut r = Rivals::default();
        let mut duel = Duel {
            with: FROM,
            fight: false,
        };
        r.on_duel(Some(duel), 0);
        assert_eq!(r.foe(), Some(FROM));
        assert_eq!(r.step(ME, at(3.0), 12.0, S), Order::Stand);
        duel.fight = true;
        r.on_duel(Some(duel), 3 * S);
        assert_eq!(r.step(ME, at(3.0), 12.0, 4 * S), Order::Strike((3.0, 0.0)));
        assert_eq!(
            r.step(ME, at(19.0), 12.0, 60 * S),
            Order::Close((19.0, 0.0))
        );
        // The other is out of sight, or left: the server says when it is over.
        assert_eq!(r.step(ME, None, 12.0, 61 * S), Order::Stand);
        r.on_duel(Some(duel), 62 * S);
        // Their blows are the duel's, the last ones too.
        assert!(!r.struck(FROM, 62 * S));
        r.on_duel(None, 63 * S);
        assert!(!r.struck(FROM, 63 * S));
        assert!(!r.engaged());
        assert_eq!(r.step(ME, at(3.0), 12.0, 63 * S), Order::Calm);
        assert!(r.struck(FROM, 66 * S), "an attack of its own");
    }
}
