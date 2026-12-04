//! A Scraper's hunts and taunts (`docs/specs/mmo.md` §11.9), on top of the calm wanderer's loop:
//! now and then it asks to hunt a player of a higher level in view (`ActionOp::Hunt`), follows
//! through the warning, fights, sometimes runs when nearly dead, and says its lines. The sim
//! decides who may hurt whom; the hunt's events (`ZoneEventKind::Hunt`) start and end a fight, and
//! a Scraper attacks a player at no other time.
//!
//! The rules are [`Hunter`], which knows nothing of the client; [`heard`], [`think`] and [`leave`]
//! join it to the mind.

use rb_sim_netcode::ChatChannel;
use rb_sim_netcode::zone::{ActionOp, ZKind, ZoneClient, zflags};
use rb_sim_world::zone::systems::scrapers::hunt_code;

use crate::bot::{Mind, Mode, dist, swing, walk};
use crate::cast::Cast;
use crate::director::Shared;
use crate::pool::Kind;
use crate::rng::Rng;

/// The sim takes a target within 40 m; a little less, as both move.
const HUNT_RANGE: f32 = 38.0;
/// The sim takes a target above this share of life; a Scraper under it does not look either.
const HUNT_HEALTH: f32 = 0.5;
/// No warning this long after asking: refused (a plain wanderer, or a player the sim spares).
const ANSWER_US: u64 = 3_000_000;
/// A refused avatar is not asked again for this long: the first time, as a player may only have been
/// at a shop or hurt, and from the second on, as it is likely a plain wanderer.
const REFUSED_ONCE_US: u64 = 45_000_000;
const REFUSED_US: u64 = 600_000_000;
const REFUSED: usize = 8;
/// Through the warning it stays this near.
const FOLLOW_M: f32 = 8.0;
/// Under this share of life it cries out and, once a fight, may run.
const LOSING_AT: f32 = 0.2;
const FLEE_CHANCE: f32 = 0.35;
/// A provoked Scraper above its attacker's level lets them go this far away.
const LET_GO_M: f32 = 25.0;
/// The foe out of sight this long: given up.
const LOST_US: u64 = 10_000_000;
/// Running, home counts as reached this near; then it runs this far from the foe.
const HOME_REACH: f32 = 8.0;
const FLEE_STEP: f32 = 30.0;
/// A pursuit that stopped is asked again this often.
const AIM_US: u64 = 2_000_000;
/// Lines: so many a fight, this far apart; one that waited longer than this is dropped.
const LINES_PER_FIGHT: u8 = 3;
const LINE_GAP_US: u64 = 4_000_000;
const LINE_KEPT_US: u64 = 8_000_000;
/// The players it remembers having fought.
const REMEMBERED: usize = 16;
/// `ActionOp::Hunt` and `ActionOp::Target` naming nobody.
const NOBODY: u16 = u16::MAX;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    /// Warned: it follows and does not strike.
    Warned,
    Strike,
    /// Running for home.
    Flee,
}

#[derive(Clone, Copy, Debug)]
struct Fight {
    foe: u16,
    phase: Phase,
    /// The player attacked first.
    provoked: bool,
    /// Whether to run was decided.
    rolled: bool,
    seen_us: u64,
    last_at: Option<(f32, f32)>,
    /// The pursuit was asked, and when it may be asked again.
    aimed: bool,
    aim_us: u64,
    /// Running: home is reached or lies past the foe, so away from the foe.
    past_home: bool,
}

/// Another avatar in view.
#[derive(Clone, Copy, Debug)]
pub struct Avatar {
    pub id: u16,
    pub generation: u8,
    pub level: u8,
    pub flags: u16,
    /// Share of life.
    pub health: f32,
    pub at: (f32, f32),
}

/// The foe as seen now.
#[derive(Clone, Copy, Debug)]
pub struct Foe {
    pub generation: u8,
    pub at: (f32, f32),
    pub level: Option<u8>,
}

/// What [`Hunter::step`] weighs.
#[derive(Clone, Copy, Debug)]
pub struct Sight {
    pub me: (f32, f32),
    pub home: (f32, f32),
    /// Share of life.
    pub health: f32,
    pub level: u8,
    pub foe: Option<Foe>,
    /// The server walks the avatar at its target.
    pub pursuing: bool,
}

/// What a fighting Scraper does now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Order {
    /// No fight: the calm loop.
    Calm,
    Stand,
    /// Walk to there.
    Close((f32, f32)),
    /// Cast at the foe; `aim`: ask the pursuit first.
    Strike {
        foe: u16,
        generation: u8,
        aim: bool,
    },
    /// Run to `goal`; `stop`: end the pursuit first.
    Flee {
        goal: (f32, f32),
        stop: bool,
    },
    /// Tell the sim it is over.
    GiveUp,
}

/// The lines of a fight: which kind waits, how many were said and when, and the last one.
#[derive(Clone, Copy, Debug, Default)]
struct Taunts {
    said: u8,
    last_us: Option<u64>,
    /// The kind waiting to be said, and until when.
    pending: Option<(Kind, u64)>,
    /// The hash of the last line.
    last: u64,
}

impl Taunts {
    fn new_fight(&mut self) {
        self.said = 0;
        self.pending = None;
    }

    /// A line of `kind` is to be said (the newest wins).
    fn want(&mut self, kind: Kind, now: u64) {
        if self.said < LINES_PER_FIGHT {
            self.pending = Some((kind, now + LINE_KEPT_US));
        }
    }

    fn rested(&self, now: u64) -> bool {
        self.last_us.is_none_or(|t| now >= t + LINE_GAP_US)
    }

    /// The kind to say now, if one waits and the last line is long enough ago.
    fn due(&mut self, now: u64) -> Option<Kind> {
        let (kind, until) = self.pending?;
        if now > until || self.said >= LINES_PER_FIGHT {
            self.pending = None;
            return None;
        }
        if !self.rested(now) {
            return None;
        }
        self.pending = None;
        self.said += 1;
        Some(kind)
    }

    /// The line of `list` from `pick` on that is not the one said last; `None` when there is no
    /// other.
    fn word<'p>(&mut self, list: &'p [String], pick: u64, now: u64) -> Option<&'p str> {
        let n = list.len() as u64;
        let line = (0..n)
            .filter_map(|i| list.get(((pick % n + i) % n) as usize))
            .find(|l| hash(l.as_bytes()) != self.last)?;
        self.last = hash(line.as_bytes());
        self.last_us = Some(now);
        Some(line)
    }
}

/// FNV-1a: names and lines are remembered by it.
pub fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// A Scraper's state beside the calm loop. Lives across the transfers of a session.
#[derive(Clone, Copy, Debug)]
pub struct Hunter {
    fight: Option<Fight>,
    /// The avatar asked to be hunted (id, generation) and when, until answered.
    asked: Option<(u16, u8, u64)>,
    /// Avatars the sim refused, and until when they are left alone.
    refused: [(u16, u8, u64); REFUSED],
    refused_next: usize,
    next_look_us: u64,
    /// The shortest and longest wait between two looks (µs).
    look_us: (u64, u64),
    /// A fight the sim ended left the pursuit on: to be ended.
    release: bool,
    /// Name hashes of the players fought, the latest first; 0: none.
    fought: [u64; REMEMBERED],
    taunts: Taunts,
}

impl Hunter {
    /// A calm Scraper looks for somebody to hunt every `look_s` seconds on average, 4/7 to 10/7
    /// of it.
    pub fn new(look_s: u64, now: u64, rng: &mut Rng) -> Self {
        let mean = look_s.saturating_mul(1_000_000);
        let look_us = (mean.saturating_mul(4) / 7, mean.saturating_mul(10) / 7);
        Self {
            look_us,
            fight: None,
            asked: None,
            refused: [(NOBODY, 0, 0); REFUSED],
            refused_next: 0,
            next_look_us: now + rng.between(look_us.0, look_us.1),
            release: false,
            fought: [0; REMEMBERED],
            taunts: Taunts::default(),
        }
    }

    /// In a hunt: warned, fighting or running.
    pub fn engaged(&self) -> bool {
        self.fight.is_some()
    }

    fn foe(&self) -> Option<u16> {
        self.fight.map(|f| f.foe)
    }

    /// The zone, or the life, is new: wire ids mean nothing now. The memory of players stays.
    pub fn reset(&mut self) {
        self.fight = None;
        self.asked = None;
        self.refused = [(NOBODY, 0, 0); REFUSED];
        self.release = false;
        self.taunts.pending = None;
    }

    /// Remembers fighting the player of name hash `name`: true when it already had.
    fn remember(&mut self, name: Option<u64>) -> bool {
        let Some(name) = name else {
            return false;
        };
        let at = self.fought.iter().position(|n| *n == name);
        let end = at.unwrap_or(REMEMBERED - 1);
        self.fought.copy_within(0..end, 1);
        self.fought[0] = name;
        at.is_some()
    }

    fn begin(&mut self, foe: u16, phase: Phase, provoked: bool, now: u64) {
        self.asked = None;
        self.release = false;
        self.taunts.new_fight();
        self.fight = Some(Fight {
            foe,
            phase,
            provoked,
            rolled: false,
            seen_us: now,
            last_at: None,
            aimed: false,
            aim_us: 0,
            past_home: false,
        });
    }

    /// A `Hunt` event about this Scraper: `code` its `hunt_code`, `foe` the player's wire id,
    /// `name` their name's hash, `on_monster`: it was fighting a monster.
    pub fn on_hunt(&mut self, code: u32, foe: u16, name: Option<u64>, on_monster: bool, now: u64) {
        let current = self.fight.filter(|f| f.foe == foe);
        match code {
            hunt_code::WARNED => {
                let again = self.remember(name);
                self.begin(foe, Phase::Warned, false, now);
                self.taunts
                    .want(if again { Kind::Again } else { Kind::Hunt }, now);
            }
            hunt_code::FIGHT => {
                if let Some(f) = self.fight.as_mut().filter(|f| f.foe == foe) {
                    if f.phase == Phase::Warned {
                        f.phase = Phase::Strike;
                    }
                } else {
                    let again = self.remember(name);
                    self.begin(foe, Phase::Strike, false, now);
                    self.taunts
                        .want(if again { Kind::Again } else { Kind::Hunt }, now);
                }
            }
            hunt_code::PROVOKED => {
                if current.is_some() {
                    return;
                }
                let again = self.remember(name);
                self.begin(foe, Phase::Strike, true, now);
                let kind = if on_monster {
                    Kind::Ambushed
                } else if again {
                    Kind::Again
                } else {
                    Kind::Provoked
                };
                self.taunts.want(kind, now);
            }
            hunt_code::ESCAPED | hunt_code::SLAIN | hunt_code::FELL => {
                let Some(f) = current else {
                    return;
                };
                self.fight = None;
                // A fled Scraper ended its pursuit as it turned.
                self.release = f.aimed && f.phase != Phase::Flee;
                self.taunts.pending = None;
                if code == hunt_code::FELL {
                    self.taunts.want(Kind::Won, now);
                } else if code == hunt_code::ESCAPED && f.phase != Phase::Flee {
                    self.taunts.want(Kind::Fled, now);
                }
            }
            _ => {}
        }
    }

    /// While calm: every few minutes, one of the `avatars` in view to ask to hunt, any of those
    /// that may be as likely. Asking that draws no warning is taken as refused.
    pub fn look(
        &mut self,
        avatars: impl Iterator<Item = Avatar>,
        me: (f32, f32),
        level: u8,
        health: f32,
        now: u64,
        rng: &mut Rng,
    ) -> Option<u16> {
        if let Some((id, g, at)) = self.asked {
            if now < at + ANSWER_US {
                return None;
            }
            self.asked = None;
            let known = self.refused.iter().position(|r| (r.0, r.1) == (id, g));
            if let Some(i) = known {
                self.refused[i].2 = now + REFUSED_US;
            } else {
                self.refused[self.refused_next] = (id, g, now + REFUSED_ONCE_US);
                self.refused_next = (self.refused_next + 1) % REFUSED;
            }
        }
        if self.fight.is_some() || now < self.next_look_us {
            return None;
        }
        self.next_look_us = now + rng.between(self.look_us.0, self.look_us.1);
        if health < HUNT_HEALTH {
            return None;
        }
        let refused = self.refused;
        let mut n = 0u64;
        let mut pick = None;
        for a in avatars.filter(|a| may_hunt(a, me, level)) {
            if refused
                .iter()
                .any(|r| r.0 == a.id && r.1 == a.generation && now < r.2)
            {
                continue;
            }
            n += 1;
            if rng.below(n) == 0 {
                pick = Some((a.id, a.generation));
            }
        }
        let (id, g) = pick?;
        self.asked = Some((id, g, now));
        Some(id)
    }

    /// What the fight asks for now.
    pub fn step(&mut self, s: &Sight, now: u64, rng: &mut Rng) -> Order {
        let Some(mut f) = self.fight else {
            return Order::Calm;
        };
        let order = match s.foe {
            None if now.saturating_sub(f.seen_us) > LOST_US => {
                self.fight = None;
                return Order::GiveUp;
            }
            None if f.phase == Phase::Flee => Order::Flee {
                goal: s.home,
                stop: false,
            },
            None => f.last_at.map_or(Order::Stand, Order::Close),
            Some(foe) => {
                f.seen_us = now;
                f.last_at = Some(foe.at);
                let d = dist(s.me, foe.at);
                if f.provoked && foe.level.is_some_and(|l| l < s.level) && d >= LET_GO_M {
                    self.fight = None;
                    return Order::GiveUp;
                }
                let mut stop = false;
                if f.phase == Phase::Strike && s.health < LOSING_AT && !f.rolled {
                    f.rolled = true;
                    self.taunts.want(Kind::Losing, now);
                    if rng.chance(FLEE_CHANCE) {
                        f.phase = Phase::Flee;
                        stop = true;
                    }
                }
                match f.phase {
                    Phase::Warned if d > FOLLOW_M => Order::Close(foe.at),
                    Phase::Warned => Order::Stand,
                    Phase::Strike => {
                        let aim = !f.aimed || (!s.pursuing && now >= f.aim_us);
                        if aim {
                            f.aimed = true;
                            f.aim_us = now + AIM_US;
                        }
                        Order::Strike {
                            foe: f.foe,
                            generation: foe.generation,
                            aim,
                        }
                    }
                    Phase::Flee => {
                        f.past_home |=
                            dist(s.me, s.home) <= HOME_REACH || dist(s.home, foe.at) <= d;
                        let goal = if f.past_home {
                            away(s.me, foe.at)
                        } else {
                            s.home
                        };
                        Order::Flee { goal, stop }
                    }
                }
            }
        };
        self.fight = Some(f);
        order
    }
}

/// A calm Scraper of `level` at `me` may ask to hunt `a`: a higher level, alive, outside a safe
/// area, healthy, near, and not a Scraper. A plain wanderer looks like a player: the sim refuses
/// it.
fn may_hunt(a: &Avatar, me: (f32, f32), level: u8) -> bool {
    a.level > level
        && a.flags & (zflags::SCRAPER | zflags::SAFE | zflags::DEAD) == 0
        && a.health > HUNT_HEALTH
        && dist(me, a.at) <= HUNT_RANGE
}

/// A point [`FLEE_STEP`] further from `foe`.
fn away(me: (f32, f32), foe: (f32, f32)) -> (f32, f32) {
    let d = dist(me, foe);
    let (x, z) = if d > 1e-3 {
        ((me.0 - foe.0) / d, (me.1 - foe.1) / d)
    } else {
        (1.0, 0.0)
    };
    (me.0 + x * FLEE_STEP, me.1 + z * FLEE_STEP)
}

/// A `Hunt` event with this avatar as the Scraper.
pub fn heard(client: &ZoneClient, mind: &mut Mind, player: u16, code: u32, now: u64) {
    let on_monster = mind.target.is_some_and(|(id, g)| {
        client
            .replica()
            .views()
            .iter()
            .any(|v| v.id == id && v.generation == g && v.hp > 0.0)
    });
    let Some(hunter) = mind.hunter.as_mut() else {
        return;
    };
    let name = client
        .replica()
        .info(player)
        .map(|i| i.name())
        .filter(|n| !n.is_empty())
        .map(hash);
    hunter.on_hunt(code, player, name, on_monster, now);
    tracing::info!(scraper = %mind.name, player, code, "scraper: hunt");
    // At once, not at the next look.
    mind.next_us = now;
}

/// The brain's step for a Scraper, before the calm loop: true when a hunt took this tick. Does
/// nothing for a mind that does not hunt.
pub fn think(
    sh: &Shared,
    cast: &Cast,
    client: &mut ZoneClient,
    mind: &mut Mind,
    me: (f32, f32),
    now: u64,
) -> bool {
    let Some(mut hunter) = mind.hunter.take() else {
        return false;
    };
    if std::mem::take(&mut hunter.release) {
        stop_pursuit(client);
    }
    let busy = if hunter.engaged() {
        fight(sh, client, mind, &mut hunter, me, now)
    } else {
        calm(cast, client, mind, &mut hunter, me, now);
        false
    };
    speak(cast, client, mind, &mut hunter, now);
    mind.hunter = Some(hunter);
    busy
}

/// Logging off: a hunt is given up.
pub fn leave(client: &mut ZoneClient, mind: &mut Mind) {
    if let Some(h) = mind.hunter.as_mut() {
        if h.engaged() {
            give_up(client);
        }
        h.reset();
    }
}

fn give_up(client: &mut ZoneClient) {
    client.send_action(ActionOp::Hunt { target: NOBODY });
    stop_pursuit(client);
}

pub fn stop_pursuit(client: &mut ZoneClient) {
    client.send_action(ActionOp::Target {
        entity: NOBODY,
        generation: 0,
        pursue: false,
    });
}

/// Calm: now and then somebody to hunt, or a line of its own.
fn calm(
    cast: &Cast,
    client: &mut ZoneClient,
    mind: &mut Mind,
    hunter: &mut Hunter,
    me: (f32, f32),
    now: u64,
) {
    let own = client.welcome().own_id;
    let (hp, max_hp, level) = {
        let o = client.owner();
        (o.hp, o.max_hp, o.level)
    };
    let health = if max_hp > 0.0 { hp / max_hp } else { 0.0 };
    let replica = client.replica();
    let avatars = replica
        .views()
        .iter()
        .filter(|v| v.kind == ZKind::Avatar as u8 && v.id != own)
        .filter_map(|v| {
            Some(Avatar {
                id: v.id,
                generation: v.generation,
                level: replica.info(v.id)?.level,
                flags: v.flags,
                health: v.hp,
                at: (v.x, v.z),
            })
        });
    if let Some(target) = hunter.look(avatars, me, level, health, now, &mut mind.rng) {
        tracing::debug!(scraper = %mind.name, target, "scraper: asks to hunt");
        client.send_action(ActionOp::Hunt { target });
    }
    if now >= mind.next_chat_us {
        mind.next_chat_us = now + mind.rng.around(mind.own_chat_us);
        if hunter.taunts.pending.is_none()
            && hunter.taunts.rested(now)
            && cast.chat_turn(&mind.zone, now, mind.rng.unit())
        {
            say(cast, client, mind, hunter, Kind::Calm, now);
        }
    }
}

fn fight(
    sh: &Shared,
    client: &mut ZoneClient,
    mind: &mut Mind,
    hunter: &mut Hunter,
    me: (f32, f32),
    now: u64,
) -> bool {
    // Whatever the calm loop was at is over.
    if mind.talking_until_us != 0 {
        mind.talking_until_us = 0;
        client.send_action(ActionOp::CloseDialogue);
    }
    mind.mode = Mode::Roam;
    if mind.target.take().is_some() {
        stop_pursuit(client);
    }
    let replica = client.replica();
    let foe = hunter.foe().and_then(|id| {
        replica
            .views()
            .iter()
            .find(|v| v.id == id && v.kind == ZKind::Avatar as u8)
            .filter(|v| v.hp > 0.0 && v.flags & zflags::DEAD == 0)
            .map(|v| Foe {
                generation: v.generation,
                at: (v.x, v.z),
                level: replica.info(id).map(|i| i.level),
            })
    });
    let owner = client.owner();
    let sight = Sight {
        me,
        home: mind.home.unwrap_or(me),
        health: if owner.max_hp > 0.0 {
            owner.hp / owner.max_hp
        } else {
            1.0
        },
        level: owner.level,
        foe,
        pursuing: owner.pursuit.active().is_some(),
    };
    match hunter.step(&sight, now, &mut mind.rng) {
        Order::Calm => return false,
        Order::Stand => mind.held = Default::default(),
        Order::Close(to) => walk(sh, client, mind, me, to, now),
        Order::Strike {
            foe,
            generation,
            aim,
        } => {
            mind.held = Default::default();
            if aim {
                client.send_action(ActionOp::Target {
                    entity: foe,
                    generation,
                    pursue: true,
                });
            }
            swing(client, mind, (foe, generation), now);
        }
        Order::Flee { goal, stop } => {
            if stop {
                stop_pursuit(client);
            }
            walk(sh, client, mind, me, goal, now);
        }
        Order::GiveUp => {
            mind.held = Default::default();
            give_up(client);
        }
    }
    true
}

/// Says the fight line that waits, when its time has come.
fn speak(cast: &Cast, client: &mut ZoneClient, mind: &mut Mind, hunter: &mut Hunter, now: u64) {
    if let Some(kind) = hunter.taunts.due(now) {
        say(cast, client, mind, hunter, kind, now);
    }
}

/// A line of `kind` near by (Say).
fn say(
    cast: &Cast,
    client: &mut ZoneClient,
    mind: &mut Mind,
    hunter: &mut Hunter,
    kind: Kind,
    now: u64,
) {
    let list = cast.pool.lines(mind.lang, kind);
    let pick = mind.rng.below(list.len() as u64);
    if let Some(line) = hunter.taunts.word(list, pick, now) {
        tracing::info!(scraper = %mind.name, ?kind, line, "scraper: said");
        client.send_chat(ChatChannel::Say, None, line, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: u64 = 1_000_000;
    const FOE: u16 = 7;
    /// The default `SCRAPERS_LOOK_S` and its shortest and longest wait.
    const LOOK_S: u64 = 210;
    const LOOK_MIN_US: u64 = 120 * S;
    const LOOK_MAX_US: u64 = 300 * S;

    fn hunter() -> (Hunter, Rng) {
        let mut rng = Rng::new(11);
        (Hunter::new(LOOK_S, 0, &mut rng), rng)
    }

    fn avatar(id: u16, level: u8) -> Avatar {
        Avatar {
            id,
            generation: 1,
            level,
            flags: 0,
            health: 1.0,
            at: (10.0, 0.0),
        }
    }

    fn sight(foe_at: Option<(f32, f32)>) -> Sight {
        Sight {
            me: (0.0, 0.0),
            home: (-100.0, 0.0),
            health: 1.0,
            level: 12,
            foe: foe_at.map(|at| Foe {
                generation: 1,
                at,
                level: Some(15),
            }),
            pursuing: false,
        }
    }

    #[test]
    fn only_a_healthy_higher_player_in_the_open_is_hunted() {
        let me = (0.0, 0.0);
        assert!(may_hunt(&avatar(1, 13), me, 12));
        assert!(!may_hunt(&avatar(1, 12), me, 12));
        for flag in [zflags::SCRAPER, zflags::SAFE, zflags::DEAD] {
            let a = Avatar {
                flags: flag,
                ..avatar(1, 20)
            };
            assert!(!may_hunt(&a, me, 12));
        }
        let hurt = Avatar {
            health: 0.5,
            ..avatar(1, 20)
        };
        let far = Avatar {
            at: (39.0, 0.0),
            ..avatar(1, 20)
        };
        assert!(!may_hunt(&hurt, me, 12) && !may_hunt(&far, me, 12));
    }

    #[test]
    fn the_waits_between_looks_follow_the_mean() {
        let mut rng = Rng::new(3);
        for _ in 0..200 {
            let h = Hunter::new(LOOK_S, 0, &mut rng);
            assert!((LOOK_MIN_US..=LOOK_MAX_US).contains(&h.next_look_us));
            let h = Hunter::new(14, 100 * S, &mut rng);
            assert!((108 * S..=120 * S).contains(&h.next_look_us));
        }
    }

    #[test]
    fn it_looks_every_few_minutes_and_leaves_a_refused_one_alone() {
        let (mut h, mut rng) = hunter();
        let two = [avatar(1, 20), avatar(2, 20)];
        let mut asked: [Vec<u64>; 3] = Default::default();
        let mut last = 0;
        let mut now = 0;
        while now < 3600 * S {
            if let Some(id) = h.look(two.iter().copied(), (0.0, 0.0), 12, 1.0, now, &mut rng) {
                assert!(now >= LOOK_MIN_US && now - last >= LOOK_MIN_US);
                last = now;
                asked[usize::from(id)].push(now);
            }
            now += S / 4;
        }
        // No warning came: each was soon asked once more, then left alone for the refusal's time.
        for a in &asked[1..] {
            assert!(a.len() >= 3, "{a:?}");
            assert!(a[1] - a[0] < REFUSED_US, "{a:?}");
            assert!(
                a[1..].windows(2).all(|w| w[1] - w[0] >= REFUSED_US),
                "{a:?}"
            );
        }
        // Hurt, it does not look.
        let (mut h, mut rng) = hunter();
        let got = h.look(two.iter().copied(), (0.0, 0.0), 12, 0.4, 301 * S, &mut rng);
        assert_eq!(got, None);
    }

    #[test]
    fn it_follows_through_the_warning_then_strikes() {
        let (mut h, mut rng) = hunter();
        assert_eq!(h.step(&sight(None), 0, &mut rng), Order::Calm);
        h.on_hunt(hunt_code::WARNED, FOE, Some(5), false, S);
        assert_eq!(
            h.step(&sight(Some((20.0, 0.0))), S, &mut rng),
            Order::Close((20.0, 0.0))
        );
        assert_eq!(
            h.step(&sight(Some((5.0, 0.0))), 2 * S, &mut rng),
            Order::Stand
        );
        h.on_hunt(hunt_code::FIGHT, FOE, Some(5), false, 8 * S);
        let strike = |aim| Order::Strike {
            foe: FOE,
            generation: 1,
            aim,
        };
        let at = sight(Some((5.0, 0.0)));
        assert_eq!(h.step(&at, 8 * S, &mut rng), strike(true));
        assert_eq!(h.step(&at, 9 * S, &mut rng), strike(false));
        // The pursuit stopped: asked again.
        assert_eq!(h.step(&at, 11 * S, &mut rng), strike(true));
        h.on_hunt(hunt_code::FELL, FOE, Some(5), false, 20 * S);
        // It lets the pursuit go.
        assert!(!h.engaged() && h.release);
        assert_eq!(h.taunts.due(20 * S), Some(Kind::Won));
    }

    #[test]
    fn a_hunt_about_another_player_does_not_end_this_one() {
        let (mut h, _) = hunter();
        h.on_hunt(hunt_code::PROVOKED, FOE, Some(5), false, S);
        h.on_hunt(hunt_code::ESCAPED, FOE + 1, Some(6), false, 2 * S);
        assert!(h.engaged());
        h.on_hunt(hunt_code::SLAIN, FOE, Some(5), false, 3 * S);
        assert!(!h.engaged());
        assert_eq!(h.taunts.due(30 * S), None);
    }

    #[test]
    fn provoked_it_names_how_it_was_met() {
        let (mut h, _) = hunter();
        h.on_hunt(hunt_code::PROVOKED, FOE, Some(5), false, 0);
        assert_eq!(h.taunts.due(0), Some(Kind::Provoked));
        h.on_hunt(hunt_code::ESCAPED, FOE, Some(5), false, 10 * S);
        assert_eq!(h.taunts.due(10 * S), Some(Kind::Fled));
        h.on_hunt(hunt_code::PROVOKED, FOE, Some(5), false, 20 * S);
        assert_eq!(h.taunts.due(20 * S), Some(Kind::Again));
        h.on_hunt(hunt_code::SLAIN, FOE, Some(5), false, 30 * S);
        h.on_hunt(hunt_code::PROVOKED, FOE, Some(5), true, 40 * S);
        assert_eq!(h.taunts.due(40 * S), Some(Kind::Ambushed));
        h.reset();
        // A hunt of its own against one it knows.
        h.on_hunt(hunt_code::WARNED, FOE, Some(5), false, 50 * S);
        assert_eq!(h.taunts.due(50 * S), Some(Kind::Again));
    }

    #[test]
    fn it_remembers_the_last_sixteen_players() {
        let (mut h, _) = hunter();
        for n in 1..=16 {
            assert!(!h.remember(Some(n)));
        }
        // 1 is the oldest and still known; asking moves it to the front.
        assert!(h.remember(Some(1)));
        assert!(!h.remember(Some(17)));
        assert!(h.remember(Some(1)));
        assert!(!h.remember(Some(2)));
        assert!(!h.remember(None));
    }

    #[test]
    fn lines_are_few_apart_and_never_twice_running() {
        let mut t = Taunts::default();
        let list = vec!["a".to_owned(), "b".to_owned()];
        t.new_fight();
        t.want(Kind::Hunt, 0);
        assert_eq!(t.due(0), Some(Kind::Hunt));
        assert_eq!(t.word(&list, 0, 0), Some("a"));
        // Too soon: it waits.
        t.want(Kind::Losing, S);
        assert_eq!(t.due(3 * S), None);
        assert_eq!(t.due(4 * S), Some(Kind::Losing));
        assert_eq!(t.word(&list, 0, 4 * S), Some("b"));
        t.want(Kind::Won, 20 * S);
        assert_eq!(t.due(20 * S), Some(Kind::Won));
        // Three a fight.
        t.want(Kind::Fled, 40 * S);
        assert_eq!(t.due(40 * S), None);
        t.new_fight();
        t.want(Kind::Hunt, 60 * S);
        assert_eq!(t.due(60 * S), Some(Kind::Hunt));
        // One that waited too long is dropped.
        t.want(Kind::Won, 100 * S);
        assert_eq!(t.due(109 * S), None);
        // The only line, just said, is not said again.
        let one = vec!["c".to_owned()];
        assert_eq!(t.word(&one, 3, 120 * S), Some("c"));
        assert_eq!(t.word(&one, 3, 130 * S), None);
    }

    #[test]
    fn nearly_dead_it_runs_about_one_time_in_three() {
        let mut runs = 0;
        for seed in 0..1000 {
            let mut rng = Rng::new(seed);
            let mut h = Hunter::new(LOOK_S, 0, &mut rng);
            h.on_hunt(hunt_code::PROVOKED, FOE, None, false, 0);
            let low = Sight {
                health: 0.19,
                ..sight(Some((5.0, 0.0)))
            };
            let first = h.step(&low, S, &mut rng);
            if let Order::Flee { goal, stop } = first {
                assert!(stop && goal == low.home);
                runs += 1;
                // Decided once: it keeps running.
                let next = h.step(&low, 2 * S, &mut rng);
                assert!(matches!(next, Order::Flee { stop: false, .. }));
                // Its running away is not the player's.
                h.on_hunt(hunt_code::ESCAPED, FOE, None, false, 20 * S);
                assert_eq!(h.taunts.due(20 * S), None);
            } else {
                assert!(matches!(first, Order::Strike { .. }));
                let next = h.step(&low, 2 * S, &mut rng);
                assert!(matches!(next, Order::Strike { .. }));
            }
        }
        assert!((280..=420).contains(&runs), "{runs}");
    }

    #[test]
    fn home_past_the_foe_it_runs_from_the_foe() {
        let (mut h, mut rng) = hunter();
        h.on_hunt(hunt_code::PROVOKED, FOE, None, false, 0);
        if let Some(f) = h.fight.as_mut() {
            f.phase = Phase::Flee;
            f.rolled = true;
        }
        let s = Sight {
            home: (20.0, 0.0),
            ..sight(Some((10.0, 0.0)))
        };
        let want = Order::Flee {
            goal: (-FLEE_STEP, 0.0),
            stop: false,
        };
        assert_eq!(h.step(&s, S, &mut rng), want);
    }

    #[test]
    fn a_stronger_provoked_scraper_lets_go_and_a_lost_foe_is_given_up() {
        let (mut h, mut rng) = hunter();
        h.on_hunt(hunt_code::PROVOKED, FOE, None, false, 0);
        let weak = Sight {
            level: 18,
            ..sight(Some((26.0, 0.0)))
        };
        assert_eq!(h.step(&weak, S, &mut rng), Order::GiveUp);
        assert!(!h.engaged());
        // A weaker one follows however far.
        h.on_hunt(hunt_code::PROVOKED, FOE, None, false, 2 * S);
        let far = sight(Some((26.0, 0.0)));
        assert!(matches!(
            h.step(&far, 3 * S, &mut rng),
            Order::Strike { .. }
        ));
        assert_eq!(
            h.step(&sight(None), 5 * S, &mut rng),
            Order::Close((26.0, 0.0))
        );
        assert_eq!(h.step(&sight(None), 14 * S, &mut rng), Order::GiveUp);
        assert_eq!(h.step(&sight(None), 15 * S, &mut rng), Order::Calm);
    }
}
