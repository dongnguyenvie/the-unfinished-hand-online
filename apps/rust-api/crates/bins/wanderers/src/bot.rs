//! One wanderer session: the account of its slot, a character of the target's realm (made again
//! with a new name once it is older than `WANDERERS_RESET_S`), set up near a real player at about
//! their level, then the full `ZoneClient` over a real WebSocket as `rb_bin_loadbot` drives it,
//! with a brain that plays like a quiet player: hunts the monsters around, picks up its own
//! loot, rests, walks between spots, talks to the NPCs it passes (takes and hands in bounties),
//! says a line now and then and answers a whisper or a duel invite the way a person would.
//! A Scraper (mmo.md §11.9) is the same session and calm loop with a [`Hunter`] on top, and says
//! none of those lines but its own.
//!
//! A player in Free-kill may hurt it, and it hits back; it takes some duels ([`crate::rivals`]).
//!
//! It never trades, lists, mails, asks for a duel or turns PK; the zone sim refuses those for a wanderer
//! anyway (`PvpSlot::wanderer`). Party and guild invites are REST and simply run out.

use std::sync::Arc;

use bytes::Bytes;
use futures_util::SinkExt;
use rb_sim_netcode::zone::{
    ActionOp, ZKind, ZoneClient, ZoneClientState, ZoneCloseCause, ZoneWelcome,
};
use rb_sim_netcode::{Chat, ChatChannel, InputFrame, MsgTag, decode_control, peek_tag};
use rb_sim_world::zone::ZoneEventKind;
use rb_sim_world::zone::systems::pvp::duel_code;
use rb_sim_world::zone::systems::trade::trade_event;
use tokio::sync::watch;
use tokio::time::{Duration, Instant};
use tokio_tungstenite::connect_async_with_config;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::protocol::WebSocketConfig;

use crate::api::{Char, Entry, Setup};
use crate::cast::{Behaviour, Cast};
use crate::director::{Shared, Target};
use crate::hunter::{self, Hunter};
use crate::levels::{Held, Plan};
use crate::pool::{Kind, Lang};
use crate::rivals::{self, Blow, Rivals};
use crate::rng::Rng;
use crate::ws::{CONNECT_TIMEOUT, Ws, next_binary};

/// How often the brain looks at the world.
const BRAIN_US: u64 = 250_000;
/// The longest wait of the session loop while nothing is due.
const IDLE_US: u64 = 20_000;
/// A monster this close is worth a fight.
const FIGHT_RANGE: f32 = 26.0;
/// Monsters this many levels above the wanderer are left alone.
const FIGHT_LEVELS_ABOVE: u8 = 3;
/// Bar slot 0 this often, slot 1 now and then.
const CAST_US: u64 = 1_300_000;
const CAST_SECOND_US: u64 = 6_000_000;
/// Health below which the wanderer drinks (a tonic every so often) or rests after the fight.
const POTION_AT: f32 = 0.35;
const POTION_EVERY_US: u64 = 12_000_000;
const REST_BELOW: f32 = 0.5;
/// Loot the wanderer's own drops within this, giving up after a while.
const LOOT_RANGE: f32 = 12.0;
const LOOT_REACH: f32 = 1.2;
const LOOT_GIVE_UP_US: u64 = 8_000_000;
const OWN_DROPS: usize = 8;
/// Roam this far around the spot, and move the spot this far now and then (never further than
/// [`HOME_RADIUS`] from where it came in).
const ROAM_RADIUS: f32 = 22.0;
const SPOT_STEP: f32 = 45.0;
const HOME_RADIUS: f32 = 140.0;
const SPOT_EVERY_US: u64 = 150_000_000;
/// A rest every so often, as long as this.
const REST_EVERY_US: u64 = 300_000_000;
const REST_US: u64 = 40_000_000;
/// A walk to an NPC in sight now and then.
const VISIT_EVERY_US: u64 = 240_000_000;
const VISIT_RANGE: f32 = 70.0;
const TALK_REACH: f32 = 2.4;
const VISIT_GIVE_UP_US: u64 = 40_000_000;
/// The wanderer's own lines: one every this (mean), when the zone's turn allows.
/// A newcomer within this is greeted, sometimes.
const GREET_RANGE: f32 = 18.0;
const GREETED: usize = 32;
/// Answers wait a little, as a typing person does.
const ANSWER_MIN_US: u64 = 3_000_000;
const ANSWER_MAX_US: u64 = 10_000_000;
/// After one answer, the next answer waits at least this.
const ANSWER_GAP_US: u64 = 45_000_000;
/// A transfer that came this long after the socket was lost is not followed.
const LOST_IN_ROW: u32 = 3;
/// Most waypoints a wanderer holds of one route; past them it asks again from where it is.
const ROUTE_POINTS: usize = 64;
/// A waypoint this near counts as reached.
const WAYPOINT_REACH: f32 = 1.5;
/// No step nearer the waypoint for this long: stuck, a sidestep and a new route.
const STUCK_US: u64 = 4_000_000;
/// At most one route asked per this long (a goal it cannot reach does not cost a search a tick).
const ROUTE_EVERY_US: u64 = 2_000_000;
const STICK: f32 = 32_000.0;
/// The classes and looks a new wanderer picks from (`rb_mod_characters` `CLASSES`, `LOOKS`).
const CLASSES: [&str; 5] = ["warden", "emberwright", "strider", "glossator", "tamer"];
const TUNICS: [&str; 6] = [
    "tunic_brick",
    "tunic_slate",
    "tunic_moss",
    "tunic_ochre",
    "tunic_teal",
    "tunic_indigo",
];
const HAIRS: [&str; 6] = [
    "hair_ink",
    "hair_straw",
    "hair_umber",
    "hair_wheat",
    "hair_auburn",
    "hair_silver",
];

/// How a session ended.
enum End {
    /// Logged off (the session's time, the director, or the service stopping).
    Done,
    /// `ZoneTransfer`: its token (ASCII hex).
    Transfer(String),
    Lost(&'static str),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Roam,
    Rest { until_us: u64 },
    Loot { drop: u32, since_us: u64 },
    Visit { npc: u16, since_us: u64 },
}

/// Something to say or do a little later (an answer).
#[derive(Clone, Copy)]
enum Later {
    Whisper { to: [u8; 16] },
    SayReply,
    DeclineDuel { from: u16 },
    DeclineTrade,
}

/// The brain: lives across the transfers of one session.
pub struct Mind {
    pub rng: Rng,
    pub lang: Lang,
    pub name: String,
    pub zone: String,
    slot: u16,
    realm: u16,
    /// Where the real player this wanderer was sent to stood on entry (its zone only).
    player_at: Option<(f32, f32)>,
    pub next_us: u64,
    pub held: InputFrame,
    hold_until_us: u64,
    pub home: Option<(f32, f32)>,
    spot: Option<(f32, f32)>,
    /// The radius of the camp it keeps to; `None`: it wanders about its ground.
    camp_r: Option<f32>,
    next_spot_us: u64,
    pub mode: Mode,
    next_rest_us: u64,
    next_visit_us: u64,
    pub target: Option<(u16, u8)>,
    next_cast_us: u64,
    /// The last blow between it and a monster.
    pub blow_us: u64,
    next_second_us: u64,
    next_potion_us: u64,
    drops: [u32; OWN_DROPS],
    drops_len: usize,
    pub next_chat_us: u64,
    last_line: [u64; Kind::COUNT],
    greeted: [u16; GREETED],
    greeted_len: usize,
    later: Option<(Later, u64)>,
    answered_us: u64,
    /// The last player answered: never twice in a row.
    last_answered: Option<[u8; 16]>,
    pub talking_until_us: u64,
    pub leave_at_us: Option<u64>,
    /// The mean wait between its own lines (two thirds of the zone's turn, so a turn is rarely idle).
    pub own_chat_us: u64,
    kills: u32,
    route: Route,
    /// The next debug line of where it is.
    next_where_us: u64,
    /// A Scraper's hunts; `None`: a plain wanderer, with its greetings and answers.
    pub hunter: Option<Hunter>,
    /// A plain wanderer's fights with players.
    pub rivals: Rivals,
}

/// The route a wanderer walks (waypoints of the zone's A*, held in place: no allocation).
struct Route {
    to: Option<(f32, f32)>,
    points: [(f32, f32); ROUTE_POINTS],
    len: usize,
    at: usize,
    asked_us: u64,
    /// The nearest it came to the current waypoint, and when.
    best: f32,
    best_us: u64,
    sidestep_until_us: u64,
}

impl Default for Route {
    fn default() -> Self {
        Self {
            to: None,
            points: [(0.0, 0.0); ROUTE_POINTS],
            len: 0,
            at: 0,
            asked_us: 0,
            best: f32::MAX,
            best_us: 0,
            sidestep_until_us: 0,
        }
    }
}

impl Mind {
    fn new(
        seed: u64,
        lang: Lang,
        name: &str,
        zone: &str,
        chat_every_s: u64,
        behaviour: Behaviour,
        now: u64,
    ) -> Self {
        let mut rng = Rng::new(seed);
        let own_chat_us = (chat_every_s.saturating_mul(1_000_000) / 3 * 2).max(10_000_000);
        let next_chat_us = now + rng.between(own_chat_us / 6, own_chat_us);
        let next_rest_us = now + rng.around(REST_EVERY_US);
        let next_visit_us = now + rng.around(VISIT_EVERY_US / 2);
        let next_spot_us = now + rng.around(SPOT_EVERY_US);
        let hunter = match behaviour {
            Behaviour::Quiet => None,
            Behaviour::Hunter { look_s } => Some(Hunter::new(look_s, now, &mut rng)),
        };
        Self {
            rng,
            lang,
            name: name.to_owned(),
            zone: zone.to_owned(),
            slot: 0,
            realm: 0,
            player_at: None,
            next_us: 0,
            held: InputFrame::default(),
            hold_until_us: 0,
            home: None,
            spot: None,
            camp_r: None,
            next_spot_us,
            mode: Mode::Roam,
            next_rest_us,
            next_visit_us,
            target: None,
            next_cast_us: 0,
            blow_us: 0,
            next_second_us: 0,
            next_potion_us: 0,
            drops: [0; OWN_DROPS],
            drops_len: 0,
            next_chat_us,
            last_line: [u64::MAX; Kind::COUNT],
            greeted: [0; GREETED],
            greeted_len: 0,
            later: None,
            answered_us: 0,
            last_answered: None,
            talking_until_us: 0,
            leave_at_us: None,
            own_chat_us,
            next_where_us: 0,
            route: Route::default(),
            kills: 0,
            hunter,
            rivals: Rivals::default(),
        }
    }

    /// In a fight with a player: it does not log off of its own.
    fn engaged(&self) -> bool {
        self.rivals.engaged() || self.hunter.as_ref().is_some_and(Hunter::engaged)
    }

    /// A line that turns something down, near by (Say).
    pub fn say_decline(&mut self, cast: &Cast, client: &mut ZoneClient) {
        if let Some(l) = self.line(cast, Kind::Decline) {
            send_line(client, &self.name, ChatChannel::Say, None, l);
        }
    }

    /// The next blow comes a moment from now.
    pub fn pause(&mut self, now: u64, lo: u64, hi: u64) {
        self.next_cast_us = now + self.rng.between(lo, hi);
    }

    fn own_drop(&mut self, drop: u32) {
        if self.drops_len < OWN_DROPS {
            self.drops[self.drops_len] = drop;
            self.drops_len += 1;
        } else {
            self.drops.rotate_left(1);
            self.drops[OWN_DROPS - 1] = drop;
        }
    }

    fn forget_drop(&mut self, drop: u32) {
        if let Some(i) = self.drops[..self.drops_len].iter().position(|d| *d == drop) {
            self.drops.copy_within(i + 1..self.drops_len, i);
            self.drops_len -= 1;
        }
    }

    fn greeted(&mut self, id: u16) -> bool {
        if self.greeted[..self.greeted_len].contains(&id) {
            return true;
        }
        if self.greeted_len < GREETED {
            self.greeted[self.greeted_len] = id;
            self.greeted_len += 1;
        } else {
            self.greeted.rotate_left(1);
            self.greeted[GREETED - 1] = id;
        }
        false
    }

    /// A line of `kind`, not the one this wanderer said last of that kind.
    fn line<'p>(&mut self, cast: &'p Cast, kind: Kind) -> Option<&'p str> {
        let n = cast.pool.len(self.lang, kind).max(1) as u64;
        let k = kind as usize;
        let mut pick = self.rng.below(n);
        if n > 1 && pick == self.last_line[k] {
            pick = (pick + 1) % n;
        }
        self.last_line[k] = pick;
        cast.pool.line(self.lang, kind, pick)
    }
}

pub fn dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

fn stick(x: f32, z: f32) -> InputFrame {
    InputFrame {
        buttons: 0,
        move_x: (x * STICK) as i16,
        move_y: (z * STICK) as i16,
        aim: 0,
    }
}

/// The stick toward `to` (slower close in, so a brain tick does not overshoot).
fn toward(me: (f32, f32), to: (f32, f32)) -> InputFrame {
    let d = dist(me, to).max(1e-3);
    let k = (d / 4.0).clamp(0.3, 1.0);
    stick((to.0 - me.0) / d * k, (to.1 - me.1) / d * k)
}

/// One session of `cast`'s slot `slot` in `target`'s zone: sign in, find or make the character,
/// set it up, play until the session's time is up or `stop` turns true, log off.
pub async fn run(
    sh: Arc<Shared>,
    cast: Arc<Cast>,
    slot: u16,
    lang: Lang,
    target: Target,
    stop: watch::Receiver<bool>,
) {
    let seed = sh.now_us() ^ (u64::from(slot) << 32);
    let mut rng = Rng::new(seed);
    let Some((token, character)) = prepare(&sh, &cast, slot, &target, &mut rng).await else {
        return;
    };
    let mut entry = match sh.api.enter(&token, &character.id).await {
        Ok(e) => e,
        Err(e) => {
            tracing::warn!(slot, error = %e, "{}: enter", cast.name);
            return;
        }
    };
    tracing::info!(slot, name = %character.name, zone = %target.zone_key, "{}: enters", cast.name);
    let now = sh.now_us();
    let mut mind = Mind::new(
        rng.next_u64(),
        lang,
        &character.name,
        &target.zone_key,
        sh.cfg.chat_every_s,
        cast.behaviour,
        now,
    );
    mind.slot = slot;
    mind.realm = target.realm;
    mind.player_at = Some(target.near);
    let session_us = rng.around(
        sh.cfg
            .session_min
            .saturating_mul(60_000_000)
            .max(60_000_000),
    );
    let ends_us = now + session_us;
    let mut client = ZoneClient::new(sh.content_hash);
    let mut lost = 0u32;
    loop {
        let end = session(
            &sh,
            &cast,
            &mut client,
            &mut mind,
            &entry,
            ends_us,
            stop.clone(),
        )
        .await;
        match end {
            End::Done => break,
            End::Transfer(t) => match sh.api.transfer(&token, &t).await {
                Ok(e) => {
                    mind.zone.clone_from(&e.zone_key);
                    mind.home = None;
                    mind.player_at = None;
                    mind.spot = None;
                    entry = e;
                }
                Err(e) => {
                    tracing::warn!(slot, error = %e, "{}: transfer", cast.name);
                    break;
                }
            },
            End::Lost(why) => {
                lost += 1;
                if lost > LOST_IN_ROW || *stop.borrow() || sh.now_us() >= ends_us {
                    tracing::info!(slot, why, "{}: lost, logs off", cast.name);
                    break;
                }
                tokio::time::sleep(Duration::from_secs(3)).await;
                match sh.api.enter(&token, &character.id).await {
                    Ok(e) => entry = e,
                    Err(e) => {
                        tracing::warn!(slot, error = %e, "{}: re-enter", cast.name);
                        break;
                    }
                }
                continue;
            }
        }
        lost = 0;
    }
    // Levels gained by playing are kept: the slot's character never goes down.
    cast.roster()
        .observe(slot, u16::from(client.owner().level), sh.now_us());
    cast.release_ground(slot);
    tracing::info!(slot, name = %character.name, "{}: logs off", cast.name);
}

/// The slot's token (a new session when the held one is refused), the reset when the
/// characters are old or the character cannot fit the level wanted, a character of the target's
/// realm, and its setup. `None` on failure (logged).
async fn prepare(
    sh: &Shared,
    cast: &Cast,
    slot: u16,
    target: &Target,
    rng: &mut Rng,
) -> Option<(String, Char)> {
    let mut token = match sh.token(slot) {
        Some(t) => t,
        None => fresh_token(sh, slot).await?,
    };
    let mut chars = match sh.api.characters(&token).await {
        Ok(c) => c,
        Err(e) if e.status == 401 => {
            token = fresh_token(sh, slot).await?;
            match sh.api.characters(&token).await {
                Ok(c) => c,
                Err(e) => return warn(slot, "characters", &e.to_string()),
            }
        }
        Err(e) => return warn(slot, "characters", &e.to_string()),
    };
    let now = sh.now_us();
    let now_s = chrono::Utc::now().timestamp();
    let reset_s = i64::try_from(sh.cfg.reset_s).unwrap_or(i64::MAX);
    if chars.iter().any(|c| now_s - c.created_s >= reset_s) {
        match sh.api.reset(&token).await {
            Ok(n) => tracing::info!(slot, removed = n, "{}: reset", cast.name),
            Err(e) => return warn(slot, "reset", &e.to_string()),
        }
        let mut roster = cast.roster();
        for c in &chars {
            roster.retire(slot, &c.name, now);
        }
        chars.clear();
    }
    let want = cast.levels.wanted(target.level, slot);
    // The character and the level it enters at; a level above its own is a level gained.
    let (character, level, last_up) = match chars.into_iter().find(|c| c.realm == target.realm) {
        Some(c) => {
            let last_up = cast.roster().seen(slot, c.realm, &c.name, c.level, now);
            match cast.levels.plan(c.level, target.level, slot, last_up, now) {
                Plan::Enter(level) => {
                    let last_up = if level > c.level { Some(now) } else { last_up };
                    (c, level, last_up)
                }
                Plan::Retire => {
                    match sh.api.reset(&token).await {
                        Ok(n) => tracing::info!(
                            slot,
                            name = %c.name,
                            old_level = c.level,
                            new_level = want,
                            removed = n,
                            "{}: retired",
                            cast.name
                        ),
                        Err(e) => return warn(slot, "retire", &e.to_string()),
                    }
                    cast.roster().retire(slot, &c.name, now);
                    let made = create(sh, cast, &token, target.realm, rng)
                        .await
                        .or_else(|| {
                            tracing::warn!(slot, "{}: no character made", cast.name);
                            None
                        })?;
                    (made, want, Some(now))
                }
            }
        }
        None => {
            let made = create(sh, cast, &token, target.realm, rng)
                .await
                .or_else(|| {
                    tracing::warn!(slot, "{}: no character made", cast.name);
                    None
                })?;
            (made, want, Some(now))
        }
    };
    if character.realm != target.realm {
        return warn(slot, "create", "the season changed: another realm");
    }
    let at = place_near(&target.zone_key, target.near, rng)?;
    let setup = Setup {
        level,
        zone: &target.zone_key,
        at,
        scraper: matches!(cast.behaviour, Behaviour::Hunter { .. }),
    };
    // A save of the last session may still be on its way (409 while the presence clears).
    let mut tries = 0;
    loop {
        match sh.api.setup(&token, &character.id, &setup).await {
            Ok(()) => break,
            Err(e) if e.status == 409 && tries < 8 => {
                tries += 1;
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
            Err(e) => return warn(slot, "setup", &e.to_string()),
        }
    }
    cast.roster().record(
        slot,
        Held {
            realm: character.realm,
            level,
            name: character.name.clone(),
            last_up_us: last_up,
        },
    );
    Some((token, character))
}

fn warn<T>(slot: u16, what: &'static str, error: &str) -> Option<T> {
    tracing::warn!(slot, what, error, "wanderer: setup failed");
    None
}

async fn fresh_token(sh: &Shared, slot: u16) -> Option<String> {
    match sh.api.session(slot).await {
        Ok(t) => {
            sh.set_token(slot, Some(t.clone()));
            Some(t)
        }
        Err(e) => {
            sh.set_token(slot, None);
            warn(slot, "session", &e.to_string())
        }
    }
}

/// A new character with a name from the pool: not one retired in the last day, nor one a slot
/// holds (the longest-retired when none else is left); another when the API says it is taken.
async fn create(sh: &Shared, cast: &Cast, token: &str, realm: u16, rng: &mut Rng) -> Option<Char> {
    let now = sh.now_us();
    let mut names = cast.roster().candidates(&cast.pool.names, now);
    for _ in 0..8 {
        if names.is_empty() {
            break;
        }
        let name = names.swap_remove(rng.below(names.len() as u64) as usize);
        let class = CLASSES[rng.below(CLASSES.len() as u64) as usize];
        let look = (
            TUNICS[rng.below(TUNICS.len() as u64) as usize],
            HAIRS[rng.below(HAIRS.len() as u64) as usize],
        );
        match sh.api.create(token, name, class, look, realm != 0).await {
            Ok(c) => {
                tracing::info!(name = %c.name, class, realm = c.realm, "{}: new character", cast.name);
                return Some(c);
            }
            // The name is taken (or reserved): another.
            Err(e) if e.status == 409 || e.status == 400 || e.status == 422 => {}
            Err(e) => {
                tracing::warn!(error = %e, "{}: create", cast.name);
                return None;
            }
        }
    }
    None
}

/// A point 12 to 60 m from `near`, inside zone `zone`: wanderers sent to one player spread out.
fn place_near(zone: &str, near: (f32, f32), rng: &mut Rng) -> Option<(f32, f32)> {
    let (zx, zz) = parse_zone(zone)?;
    let (cx, cz) = (f32::from(zx) * 1024.0, f32::from(zz) * 1024.0);
    let angle = rng.unit() * core::f32::consts::TAU;
    let r = 12.0 + rng.unit() * 48.0;
    let x = (near.0 + angle.cos() * r).clamp(cx - 500.0, cx + 500.0);
    let z = (near.1 + angle.sin() * r).clamp(cz - 500.0, cz + 500.0);
    Some((x, z))
}

/// A hunting ground of the content (`spots`): its overworld zone, monster levels and centre.
#[derive(Clone, Copy, Debug)]
pub struct Ground {
    zone: (i8, i8),
    level: [u8; 2],
    at: (f32, f32),
}

/// The day hunting grounds of every placed overworld zone.
pub fn grounds(content: &rb_sim_content::Content) -> Vec<Ground> {
    content
        .db
        .spots
        .rows()
        .iter()
        .filter(|s| !s.night)
        .filter_map(|s| {
            let z = content.db.zones.get(s.zone.index())?.at?;
            Some(Ground {
                zone: (z[0], z[1]),
                level: s.level,
                at: (s.at[0], s.at[1]),
            })
        })
        .collect()
}

/// A hunting ground within this of the player a wanderer was sent to is theirs: the wanderer
/// goes there only when no other ground fits as well.
const PLAYER_GROUND_M: f32 = 90.0;
/// A ground whose monsters are this many levels further from the wanderer's than the best fit
/// still counts, to spread wanderers out.
const SPREAD_LEVELS: u8 = 2;

/// What [`pick_ground`] weighs.
struct Pick<'a> {
    zone: (i8, i8),
    /// The wanderer's level.
    level: u8,
    me: (f32, f32),
    /// Where the real player stands: wanderers stay off the ground they hunt on.
    avoid: Option<(f32, f32)>,
    /// The grounds other wanderers of the realm hunt on now.
    taken: &'a [(f32, f32)],
}

/// Where a wanderer hunts in `p.zone`: of the grounds whose monster levels are closest to its own
/// (or up to [`SPREAD_LEVELS`] further), the ones with the fewest wanderers and not under the
/// player's feet, the nearer of two at random. Several wanderers in a zone thus hunt different
/// monsters instead of taking every kill a player is after. None: the zone has none.
fn pick_ground(grounds: &[Ground], p: &Pick<'_>, rng: &mut Rng) -> Option<(f32, f32)> {
    let gap = |g: &Ground| {
        if p.level < g.level[0] {
            g.level[0] - p.level
        } else {
            p.level.saturating_sub(g.level[1])
        }
    };
    let here = || grounds.iter().filter(|g| g.zone == p.zone);
    let best = here().map(gap).min()?;
    // Lower is better: each wanderer already there counts two levels, the player's ground three.
    let cost = |g: &Ground| {
        let crowd = p.taken.iter().filter(|t| **t == g.at).count() as u32;
        let player = p.avoid.is_some_and(|a| dist(a, g.at) < PLAYER_GROUND_M);
        (gap(g) - best) as u32 + crowd * 2 + if player { 3 } else { 0 }
    };
    let fit = |g: &&Ground| gap(g) - best <= SPREAD_LEVELS;
    let least = here().filter(fit).map(cost).min()?;
    let mut near: [Option<(f32, (f32, f32))>; 2] = [None, None];
    for g in here().filter(fit).filter(|g| cost(g) == least) {
        let d = dist(p.me, g.at);
        if near[0].is_none_or(|n| d < n.0) {
            near[1] = near[0];
            near[0] = Some((d, g.at));
        } else if near[1].is_none_or(|n| d < n.0) {
            near[1] = Some((d, g.at));
        }
    }
    let pick = match near {
        [Some(a), Some(b)] => {
            if rng.chance(0.5) {
                a
            } else {
                b
            }
        }
        [Some(a), None] => a,
        _ => return None,
    };
    Some(pick.1)
}

/// `ow:<zx>:<zz>`.
pub fn parse_zone(key: &str) -> Option<(i8, i8)> {
    let mut p = key.strip_prefix("ow:")?.split(':');
    let zx = p.next()?.parse().ok()?;
    let zz = p.next()?.split('/').next()?.parse().ok()?;
    Some((zx, zz))
}

async fn session(
    sh: &Shared,
    cast: &Cast,
    client: &mut ZoneClient,
    mind: &mut Mind,
    entry: &Entry,
    ends_us: u64,
    mut stop: watch::Receiver<bool>,
) -> End {
    client.hello(&entry.ticket, sh.now_us());
    let config = WebSocketConfig::default()
        .read_buffer_size(16 * 1024)
        .write_buffer_size(0);
    let url = sh.cfg.game_url.as_deref().unwrap_or(&entry.server_url);
    let Ok(mut request) = url.into_client_request() else {
        return End::Lost("bad server url");
    };
    if let Some(origin) = sh.cfg.origin.as_deref()
        && let Ok(v) = HeaderValue::from_str(origin)
    {
        request.headers_mut().insert("origin", v);
    }
    let open = connect_async_with_config(request, Some(config), true);
    let mut ws: Ws = match tokio::time::timeout(CONNECT_TIMEOUT, open).await {
        Ok(Ok((ws, _))) => ws,
        Ok(Err(e)) => {
            tracing::warn!(error = %e, "wanderer: connect");
            return End::Lost("connect");
        }
        Err(_) => return End::Lost("connect timed out"),
    };
    if !flush(&mut ws, client).await {
        return End::Lost("send");
    }
    let opened = Instant::now();
    let mut welcomed = false;
    let end = loop {
        let at = client.next_wakeup_us();
        let now = sh.now_us();
        let wake_us = if at == 0 {
            now + IDLE_US
        } else {
            at.min(mind.next_us.max(now)).min(now + IDLE_US)
        };
        let wake = Instant::now() + Duration::from_micros(wake_us.saturating_sub(now));
        tokio::select! {
            _ = stop.wait_for(|s| *s), if mind.leave_at_us.is_none() => {
                leave(cast, client, mind, sh.now_us(), 0.4);
            }
            m = next_binary(&mut ws) => {
                let Some(m) = m else { break End::Lost("closed") };
                let now = sh.now_us();
                if matches!(client.state(), ZoneClientState::AwaitWelcome)
                    && peek_tag(&m) == Ok(MsgTag::ZoneWelcome)
                    && let Ok(w) = decode_control::<ZoneWelcome>(&m)
                {
                    client.preload_terrain(w.world_seed, w.terrain, sh.terrain(w.world_seed, w.terrain));
                }
                if peek_tag(&m) == Ok(MsgTag::Chat)
                    && let Ok(c) = decode_control::<Chat>(&m)
                {
                    heard(mind, &c, now);
                }
                let _ = client.on_message(&m, now);
                if !welcomed && matches!(client.state(), ZoneClientState::Running) {
                    welcomed = true;
                    mind.target = None;
                    mind.mode = Mode::Roam;
                    mind.rivals.reset();
                    if let Some(h) = mind.hunter.as_mut() {
                        h.reset();
                    }
                }
                read_events(client, mind, now);
            }
            _ = tokio::time::sleep_until(wake) => {
                let now = sh.now_us();
                if matches!(client.state(), ZoneClientState::Running | ZoneClientState::Resyncing) {
                    if mind.leave_at_us.is_some_and(|t| now >= t) {
                        break End::Done;
                    }
                    let over = now >= ends_us
                        || cast.levels.outgrown(u16::from(client.owner().level));
                    if mind.leave_at_us.is_none() && over && !mind.engaged() {
                        leave(cast, client, mind, now, 0.6);
                    }
                    if now >= mind.next_us {
                        mind.next_us = now + BRAIN_US;
                        think(sh, cast, client, mind, now);
                    }
                    if at != 0 && now >= at {
                        client.advance(now, mind.held);
                    }
                } else if !welcomed && opened.elapsed() > CONNECT_TIMEOUT {
                    break End::Lost("no welcome");
                }
            }
        }
        if let ZoneClientState::Closed(cause) = *client.state() {
            break closed(cause, client);
        }
        if !flush(&mut ws, client).await {
            // The server closes right after a transfer's last frame: read what came first.
            let _ = tokio::time::timeout(Duration::from_millis(500), async {
                while let Some(m) = next_binary(&mut ws).await {
                    let _ = client.on_message(&m, sh.now_us());
                    if matches!(client.state(), ZoneClientState::Closed(_)) {
                        break;
                    }
                }
            })
            .await;
            break match *client.state() {
                ZoneClientState::Closed(cause) => closed(cause, client),
                _ => End::Lost("send"),
            };
        }
    };
    let _ = tokio::time::timeout(Duration::from_secs(1), async {
        let _ = ws.close(None).await;
        while next_binary(&mut ws).await.is_some() {}
    })
    .await;
    end
}

fn closed(cause: ZoneCloseCause, client: &ZoneClient) -> End {
    match cause {
        ZoneCloseCause::Transfer => match client.transfer() {
            Some(t) => End::Transfer(String::from_utf8_lossy(&t.token).into_owned()),
            None => End::Lost("transfer"),
        },
        ZoneCloseCause::Rejected(_) => End::Lost("rejected"),
        ZoneCloseCause::Kicked(_) => End::Done,
        ZoneCloseCause::Protocol => End::Lost("protocol"),
    }
}

/// Logging off: maybe a bye line (it is the zone's line, so it waits its turn like any), then
/// the socket closes a few seconds later.
fn leave(cast: &Cast, client: &mut ZoneClient, mind: &mut Mind, now: u64, bye: f32) {
    mind.held = InputFrame::default();
    mind.leave_at_us = Some(now + mind.rng.between(2_000_000, 5_000_000));
    if mind.hunter.is_some() {
        hunter::leave(client, mind);
        return;
    }
    if mind.rng.chance(bye)
        && cast.chat_turn(&mind.zone, now, mind.rng.unit())
        && let Some(line) = mind.line(cast, Kind::Bye)
    {
        let channel = if mind.rng.chance(0.5) {
            ChatChannel::Zone
        } else {
            ChatChannel::Say
        };
        send_line(client, &mind.name, channel, None, line);
    }
}

/// A chat line heard: a whisper (or a Say line naming the wanderer) may get a short answer
/// later, never to the same player twice in a row.
fn heard(mind: &mut Mind, c: &Chat<'_>, now: u64) {
    if mind.hunter.is_some()
        || c.from.eq_ignore_ascii_case(&mind.name)
        || mind.later.is_some()
        || mind.leave_at_us.is_some()
    {
        return;
    }
    if now.saturating_sub(mind.answered_us) < ANSWER_GAP_US
        || mind.last_answered == Some(c.from_character)
    {
        return;
    }
    let to_me = match c.channel {
        ChatChannel::Whisper => true,
        ChatChannel::Say => contains_ignore_case(c.text, &mind.name),
        _ => false,
    };
    // Some go unanswered, as with a busy player.
    if !to_me || !mind.rng.chance(0.7) {
        return;
    }
    let what = if c.channel == ChatChannel::Whisper {
        Later::Whisper {
            to: c.from_character,
        }
    } else {
        Later::SayReply
    };
    mind.last_answered = Some(c.from_character);
    mind.later = Some((what, now + mind.rng.between(ANSWER_MIN_US, ANSWER_MAX_US)));
}

/// Sends a chat line and logs it (the e2e flow reads the log; a line is rare).
fn send_line(
    client: &mut ZoneClient,
    name: &str,
    channel: ChatChannel,
    to: Option<[u8; 16]>,
    line: &str,
) {
    tracing::info!(wanderer = name, ?channel, line, "wanderer: said");
    client.send_chat(channel, to, line, None);
}

fn contains_ignore_case(text: &str, name: &str) -> bool {
    let (t, n) = (text.as_bytes(), name.as_bytes());
    !n.is_empty() && t.windows(n.len()).any(|w| w.eq_ignore_ascii_case(n))
}

fn read_events(client: &mut ZoneClient, mind: &mut Mind, now: u64) {
    if !matches!(client.state(), ZoneClientState::Running) {
        client.clear_events();
        return;
    }
    let own = client.welcome().own_id;
    let n = client.events().len();
    for i in 0..n {
        let Some(&e) = client.events().get(i) else {
            break;
        };
        if e.kind == ZoneEventKind::Damage as u8 {
            match rivals::blow(e.flags, e.actor, e.other, own) {
                Some(Blow::Player(foe)) => rivals::struck(mind, foe, now),
                Some(Blow::Monster) => mind.blow_us = now,
                None => {}
            }
        } else if e.kind == ZoneEventKind::Kill as u8 && e.actor == own {
            mind.kills = mind.kills.saturating_add(1);
            let at = client.predictor().drawn();
            tracing::info!(
                wanderer = %mind.name,
                kills = mind.kills,
                x = at.0.round() as i32,
                z = at.1.round() as i32,
                "wanderer: kill"
            );
        } else if e.kind == ZoneEventKind::LootDropped as u8 && e.actor == own {
            mind.own_drop(e.value);
        } else if e.kind == ZoneEventKind::Pickup as u8 {
            if e.actor == own {
                tracing::debug!(wanderer = %mind.name, "wanderer: picked up");
            }
            mind.forget_drop(e.value);
        } else if e.kind == ZoneEventKind::Duel as u8
            && e.value == duel_code::INVITED
            && e.other == own
            && mind.hunter.is_none()
        {
            rivals::invited(client, mind, e.actor, now);
        } else if e.kind == ZoneEventKind::Duel as u8
            && e.value == duel_code::INVITED
            && e.other == own
            && mind.later.is_none()
        {
            // A Scraper turns it down.
            mind.later = Some((
                Later::DeclineDuel { from: e.actor },
                now + mind.rng.between(2_000_000, 6_000_000),
            ));
        } else if e.kind == ZoneEventKind::Hunt as u8 && e.other == own {
            hunter::heard(client, mind, e.actor, e.value, now);
        } else if e.kind == ZoneEventKind::Trade as u8
            && e.value == trade_event::ASKED
            && e.other == own
            && mind.later.is_none()
            && mind.rng.chance(0.4)
        {
            mind.later = Some((
                Later::DeclineTrade,
                now + mind.rng.between(ANSWER_MIN_US, ANSWER_MAX_US),
            ));
        }
    }
    client.clear_events();
}

fn think(sh: &Shared, cast: &Cast, client: &mut ZoneClient, mind: &mut Mind, now: u64) {
    if client.state() != &ZoneClientState::Running {
        return;
    }
    if mind.leave_at_us.is_some() {
        mind.held = InputFrame::default();
        return;
    }
    // What it sees now: the replica's views at the render tick (reused, no allocation).
    client.sample();
    let own = client.welcome().own_id;
    let me = client.predictor().drawn();
    let me = (me.0, me.1);
    if client.predictor().started() && mind.home.is_none() {
        // Off to a hunting ground of the zone that fits its level, as a player walks out of town.
        let (slot, realm) = (mind.slot, mind.realm);
        let zone = parse_zone(&mind.zone);
        let camp = zone.and_then(|z| cast.claim_camp(slot, realm, z));
        let ground = camp.map(|c| c.at).or_else(|| {
            let taken = cast.grounds_taken(slot, realm);
            let pick = Pick {
                zone: zone?,
                level: client.owner().level,
                me,
                avoid: mind.player_at,
                taken: &taken,
            };
            pick_ground(&sh.grounds, &pick, &mut mind.rng)
        });
        if let Some(at) = ground {
            cast.claim_ground(slot, realm, at);
        }
        mind.camp_r = camp.map(|c| c.r);
        mind.home = Some(ground.unwrap_or(me));
        mind.spot = mind.home;
    }
    if tracing::enabled!(tracing::Level::DEBUG) && now >= mind.next_where_us {
        mind.next_where_us = now + 10_000_000;
        let monster = nearest(client, ZKind::Monster, own, me, 400.0).map(|m| dist(me, m.1));
        tracing::debug!(wanderer = %mind.name, x = me.0, z = me.1, home = ?mind.home, spot = ?mind.spot, mode = ?mind.mode, ?monster, views = client.replica().views().len(), "wanderer: where");
    }
    answer(cast, client, mind, now);
    // Dead: the server brings the avatar back after its delay.
    let owner = client.owner();
    let (hp, max_hp, level) = (owner.hp, owner.max_hp, owner.level);
    if max_hp > 0.0 && hp <= 0.0 {
        mind.held = InputFrame::default();
        mind.target = None;
        mind.mode = Mode::Roam;
        mind.rivals.reset();
        if let Some(h) = mind.hunter.as_mut() {
            h.reset();
        }
        return;
    }
    let health = if max_hp > 0.0 { hp / max_hp } else { 1.0 };
    if mind.hunter.is_none() {
        chat(cast, client, mind, own, me, now);
    }
    // A drink when the fight goes badly, and never in a duel.
    if health < POTION_AT
        && !mind.rivals.duelling()
        && now >= mind.next_potion_us
        && client.owner().potions > 0
    {
        mind.next_potion_us = now + POTION_EVERY_US;
        client.send_action(ActionOp::Potion { tonic: 0 });
    }
    if hunter::think(sh, cast, client, mind, me, now)
        || rivals::think(sh, cast, client, mind, me, now)
    {
        return;
    }
    match mind.mode {
        Mode::Rest { until_us } => {
            mind.held = InputFrame::default();
            // Up again once rested, or when a monster comes close.
            if now >= until_us && health > 0.9 || near_monster(client, own, me, 6.0, level) {
                mind.mode = Mode::Roam;
                mind.next_rest_us = now + mind.rng.around(REST_EVERY_US);
            }
            if !matches!(mind.mode, Mode::Roam) {
                return;
            }
        }
        Mode::Loot { drop, since_us } => {
            if loot(client, mind, me, drop, since_us, now) {
                return;
            }
            mind.mode = Mode::Roam;
        }
        Mode::Visit { npc, since_us } => {
            if visit(sh, client, mind, me, npc, since_us, now) {
                return;
            }
            mind.mode = Mode::Roam;
            mind.next_visit_us = now + mind.rng.around(VISIT_EVERY_US);
        }
        Mode::Roam => {}
    }
    if fight(client, mind, own, me, level, now) {
        return;
    }
    // Between fights: the own loot first, then a rest when hurt or tired, now and then a visit.
    if mind.drops_len > 0 {
        let drop = mind.drops[0];
        mind.mode = Mode::Loot {
            drop,
            since_us: now,
        };
        return;
    }
    if health < REST_BELOW || now >= mind.next_rest_us {
        let long = if health < REST_BELOW {
            REST_US / 2
        } else {
            REST_US
        };
        mind.mode = Mode::Rest {
            until_us: now + mind.rng.around(long),
        };
        mind.held = InputFrame::default();
        return;
    }
    if now >= mind.next_visit_us {
        mind.next_visit_us = now + mind.rng.around(VISIT_EVERY_US);
        if let Some(npc) = nearest(client, ZKind::Npc, own, me, VISIT_RANGE) {
            mind.mode = Mode::Visit {
                npc: npc.0,
                since_us: now,
            };
            return;
        }
    }
    roam(sh, client, mind, me, now);
}

/// The answers that were waiting: a whisper back, a Say reply, a declined duel or trade.
fn answer(cast: &Cast, client: &mut ZoneClient, mind: &mut Mind, now: u64) {
    let Some((what, at)) = mind.later else {
        return;
    };
    if now < at {
        return;
    }
    mind.later = None;
    mind.answered_us = now;
    match what {
        Later::Whisper { to } => {
            if let Some(l) = mind.line(cast, Kind::Reply) {
                send_line(client, &mind.name, ChatChannel::Whisper, Some(to), l);
            }
        }
        Later::SayReply => {
            if let Some(l) = mind.line(cast, Kind::Reply) {
                send_line(client, &mind.name, ChatChannel::Say, None, l);
            }
        }
        Later::DeclineDuel { from } => rivals::decline(cast, client, mind, from),
        Later::DeclineTrade => mind.say_decline(cast, client),
    }
}

/// The wanderer's own lines: a greeting for a newcomer close by, or a line of its own now and
/// then, each only when the zone's shared turn allows (`WANDERERS_CHAT_EVERY_S`).
fn chat(cast: &Cast, client: &mut ZoneClient, mind: &mut Mind, own: u16, me: (f32, f32), now: u64) {
    let newcomer = client
        .replica()
        .views()
        .iter()
        .filter(|v| v.kind == ZKind::Avatar as u8 && v.id != own)
        .filter(|v| dist(me, (v.x, v.z)) <= GREET_RANGE)
        .map(|v| v.id)
        .find(|id| !mind.greeted[..mind.greeted_len].contains(id));
    if let Some(id) = newcomer {
        mind.greeted(id);
        if mind.rng.chance(0.25)
            && cast.chat_turn(&mind.zone, now, mind.rng.unit())
            && let Some(l) = mind.line(cast, Kind::Greet)
        {
            send_line(client, &mind.name, ChatChannel::Say, None, l);
            return;
        }
    }
    if now < mind.next_chat_us {
        return;
    }
    mind.next_chat_us = now + mind.rng.around(mind.own_chat_us);
    if !cast.chat_turn(&mind.zone, now, mind.rng.unit()) {
        return;
    }
    let (channel, kind) = if mind.rng.chance(0.3) {
        (ChatChannel::Zone, Kind::World)
    } else {
        (ChatChannel::Say, Kind::Say)
    };
    if let Some(l) = mind.line(cast, kind) {
        send_line(client, &mind.name, channel, None, l);
    }
}

/// The nearest entity of `kind` (not the own avatar) within `range`: its wire id and place.
fn nearest(
    client: &ZoneClient,
    kind: ZKind,
    own: u16,
    me: (f32, f32),
    range: f32,
) -> Option<(u16, (f32, f32))> {
    client
        .replica()
        .views()
        .iter()
        .filter(|v| v.kind == kind as u8 && v.id != own)
        .map(|v| (dist(me, (v.x, v.z)), v.id, (v.x, v.z)))
        .filter(|(d, _, _)| *d <= range)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, id, at)| (id, at))
}

fn near_monster(client: &ZoneClient, own: u16, me: (f32, f32), range: f32, level: u8) -> bool {
    client.replica().views().iter().any(|v| {
        v.kind == ZKind::Monster as u8
            && v.hp > 0.0
            && v.id != own
            && dist(me, (v.x, v.z)) <= range
            && client
                .replica()
                .info(v.id)
                .is_none_or(|i| i.level <= level.saturating_add(FIGHT_LEVELS_ABOVE))
    })
}

/// True while there is a monster to fight: target it (the server walks the avatar there) and
/// cast the bar's first slots.
fn fight(
    client: &mut ZoneClient,
    mind: &mut Mind,
    own: u16,
    me: (f32, f32),
    level: u8,
    now: u64,
) -> bool {
    let current = mind.target.and_then(|(id, g)| {
        client
            .replica()
            .views()
            .iter()
            .find(|v| v.id == id && v.generation == g && v.hp > 0.0)
            .map(|v| (v.id, v.generation))
    });
    let target = match current {
        Some(t) => Some(t),
        // It is about to take a duel.
        None if mind.rivals.accepting().is_some() => None,
        None => {
            let pick = client
                .replica()
                .views()
                .iter()
                .filter(|v| v.kind == ZKind::Monster as u8 && v.hp > 0.0 && v.id != own)
                .filter(|v| {
                    client
                        .replica()
                        .info(v.id)
                        .is_none_or(|i| i.level <= level.saturating_add(FIGHT_LEVELS_ABOVE))
                })
                .map(|v| (dist(me, (v.x, v.z)), v.id, v.generation))
                .filter(|(d, _, _)| *d <= FIGHT_RANGE)
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, id, g)| (id, g));
            if let Some((id, g)) = pick {
                tracing::debug!(wanderer = %mind.name, monster = id, "wanderer: fights");
                client.send_action(ActionOp::Target {
                    entity: id,
                    generation: g,
                    pursue: true,
                });
                // A short pause before the first swing, as a person reacts.
                mind.next_cast_us = now + mind.rng.between(300_000, 900_000);
            }
            pick
        }
    };
    mind.target = target;
    let Some((id, g)) = target else {
        return false;
    };
    mind.held = InputFrame::default();
    swing(client, mind, (id, g), now);
    true
}

/// Casts at `target` when the next cast is due: bar slot 0, now and then slot 1.
pub fn swing(client: &mut ZoneClient, mind: &mut Mind, target: (u16, u8), now: u64) {
    cast_due(client, mind, Some(target), None, now);
}

/// [`swing`] at a place: a player is aimed at by where they stand.
pub fn swing_at(client: &mut ZoneClient, mind: &mut Mind, at: (f32, f32), now: u64) {
    cast_due(client, mind, None, Some(at), now);
}

fn cast_due(
    client: &mut ZoneClient,
    mind: &mut Mind,
    target: Option<(u16, u8)>,
    point: Option<(f32, f32)>,
    now: u64,
) {
    if now < mind.next_cast_us {
        return;
    }
    let slot = if now >= mind.next_second_us {
        mind.next_second_us = now + mind.rng.around(CAST_SECOND_US);
        1
    } else {
        0
    };
    mind.next_cast_us = now + mind.rng.around(CAST_US);
    client.send_action(ActionOp::Cast {
        slot,
        target,
        point,
    });
}

/// Walking to the own drop `drop` and taking it; false once taken, gone or given up.
fn loot(
    client: &mut ZoneClient,
    mind: &mut Mind,
    me: (f32, f32),
    drop: u32,
    since_us: u64,
    now: u64,
) -> bool {
    let at = client
        .replica()
        .views()
        .iter()
        .filter(|v| v.kind == ZKind::Drop as u8)
        .find(|v| client.replica().info(v.id).is_some_and(|i| i.value == drop))
        .map(|v| (v.x, v.z));
    let Some(at) = at.filter(|a| dist(me, *a) <= LOOT_RANGE) else {
        mind.forget_drop(drop);
        return false;
    };
    if now.saturating_sub(since_us) > LOOT_GIVE_UP_US {
        mind.forget_drop(drop);
        return false;
    }
    if dist(me, at) > LOOT_REACH {
        mind.held = toward(me, at);
        return true;
    }
    mind.held = InputFrame::default();
    client.send_action(ActionOp::PickUp { drop });
    mind.forget_drop(drop);
    false
}

/// Walking to NPC `npc`, talking, then the quest business at hand: a bounty from the board in
/// reach, a ready quest handed in, an open one taken. False when done or given up.
fn visit(
    sh: &Shared,
    client: &mut ZoneClient,
    mind: &mut Mind,
    me: (f32, f32),
    npc: u16,
    since_us: u64,
    now: u64,
) -> bool {
    if mind.talking_until_us != 0 {
        if now < mind.talking_until_us {
            mind.held = InputFrame::default();
            return true;
        }
        mind.talking_until_us = 0;
        client.send_action(ActionOp::CloseDialogue);
        quest_business(client);
        return false;
    }
    let at = client
        .replica()
        .views()
        .iter()
        .find(|v| v.id == npc && v.kind == ZKind::Npc as u8)
        .map(|v| (v.x, v.z));
    let Some(at) = at else {
        return false;
    };
    if now.saturating_sub(since_us) > VISIT_GIVE_UP_US {
        return false;
    }
    if dist(me, at) > TALK_REACH {
        walk(sh, client, mind, me, at, now);
        return true;
    }
    mind.held = InputFrame::default();
    client.send_action(ActionOp::Talk { npc });
    mind.talking_until_us = now + mind.rng.between(2_500_000, 6_000_000);
    true
}

fn quest_business(client: &mut ZoneClient) {
    let mut ops: [Option<ActionOp>; 3] = [None; 3];
    {
        let (journal, _) = client.journal();
        let held = journal.taken.as_slice().len();
        if held < 2
            && let Some(offer) = journal.offers.as_slice().first()
        {
            ops[0] = Some(ActionOp::BoardTake { slot: offer.slot });
        }
        let open = journal
            .open
            .words
            .iter()
            .enumerate()
            .find(|(_, w)| **w != 0)
            .map(|(i, w)| i * 64 + w.trailing_zeros() as usize);
        if let Some(q) = open.and_then(|q| u16::try_from(q).ok()) {
            ops[1] = Some(ActionOp::QuestAccept { quest: q });
        }
        let ready = client
            .owner()
            .quests
            .iter()
            .find(|q| q.quest != rb_sim_netcode::zone::NO_QUEST && q.state == 1)
            .map(|q| q.quest);
        if let Some(quest) = ready {
            ops[2] = Some(ActionOp::QuestTurnIn { quest, pick: 0 });
        }
    }
    for op in ops.into_iter().flatten() {
        client.send_action(op);
    }
}

/// Steers toward `to` along a route around walls, fences and trees, as the auto-walk does: a
/// new route when the goal moved, the route ran out or a few seconds brought it no nearer (then
/// first a short sidestep).
pub fn walk(
    sh: &Shared,
    client: &ZoneClient,
    mind: &mut Mind,
    me: (f32, f32),
    to: (f32, f32),
    now: u64,
) {
    let r = &mut mind.route;
    if now < r.sidestep_until_us {
        return;
    }
    let stuck = now.saturating_sub(r.best_us) > STUCK_US;
    if stuck {
        r.best = f32::MAX;
        r.best_us = now;
        r.len = 0;
        r.sidestep_until_us = now + mind.rng.between(600_000, 1_400_000);
        let angle = mind.rng.unit() * core::f32::consts::TAU;
        mind.held = stick(angle.cos(), angle.sin());
        return;
    }
    let moved = r.to.is_none_or(|t| dist(t, to) > 2.0);
    if (moved || r.at >= r.len) && now.saturating_sub(r.asked_us) >= ROUTE_EVERY_US {
        r.to = Some(to);
        r.at = 0;
        r.asked_us = now;
        r.best = f32::MAX;
        r.best_us = now;
        r.len = client
            .terrain()
            .map_or(0, |t| sh.route(t.collision(), me, to, &mut r.points));
    }
    while r.at < r.len && dist(me, r.points[r.at]) <= WAYPOINT_REACH {
        r.at += 1;
        r.best = f32::MAX;
        r.best_us = now;
    }
    let next = if r.at < r.len { r.points[r.at] } else { to };
    let d = dist(me, next);
    if d < r.best - 0.3 {
        r.best = d;
        r.best_us = now;
    }
    mind.held = if r.at + 1 < r.len {
        let d = d.max(1e-3);
        stick((next.0 - me.0) / d * 0.85, (next.1 - me.1) / d * 0.85)
    } else {
        toward(me, next)
    };
}

/// Wandering around the spot (a stick held 1–4 s, a quarter of the time none), back toward it
/// past [`ROAM_RADIUS`]; now and then the spot moves on, staying near where it came in. One that
/// keeps a camp stays within it.
fn roam(sh: &Shared, client: &ZoneClient, mind: &mut Mind, me: (f32, f32), now: u64) {
    if mind.camp_r.is_none()
        && now >= mind.next_spot_us
        && let Some(home) = mind.home
    {
        mind.next_spot_us = now + mind.rng.around(SPOT_EVERY_US);
        let angle = mind.rng.unit() * core::f32::consts::TAU;
        let from = mind.spot.unwrap_or(home);
        let mut next = (
            from.0 + angle.cos() * SPOT_STEP,
            from.1 + angle.sin() * SPOT_STEP,
        );
        if dist(next, home) > HOME_RADIUS {
            next = ((next.0 + home.0) / 2.0, (next.1 + home.1) / 2.0);
        }
        mind.spot = Some(next);
    }
    if let Some(spot) = mind.spot
        && dist(me, spot) > mind.camp_r.map_or(ROAM_RADIUS, |r| r.min(ROAM_RADIUS))
    {
        walk(sh, client, mind, me, spot, now);
        mind.hold_until_us = now + 1_000_000;
        return;
    }
    if now < mind.hold_until_us {
        return;
    }
    mind.hold_until_us = now + 1_000_000 + mind.rng.below(3_000_000);
    if mind.rng.chance(0.3) {
        mind.held = InputFrame::default();
        return;
    }
    let angle = mind.rng.unit() * core::f32::consts::TAU;
    // A walk, not a sprint.
    mind.held = stick(angle.cos() * 0.7, angle.sin() * 0.7);
}

/// Sends what the client queued; false when the socket is gone.
async fn flush(ws: &mut Ws, client: &mut ZoneClient) -> bool {
    let mut rest = client.outgoing();
    if rest.is_empty() {
        return true;
    }
    let mut ok = true;
    while let [a, b, tail @ ..] = rest {
        let len = usize::from(u16::from_le_bytes([*a, *b]));
        let Some((msg, next)) = tail.split_at_checked(len) else {
            break;
        };
        ok &= ws
            .feed(Message::Binary(Bytes::copy_from_slice(msg)))
            .await
            .is_ok();
        rest = next;
    }
    client.clear_outgoing();
    ok && ws.flush().await.is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pick(zone: (i8, i8), level: u8) -> Pick<'static> {
        Pick {
            zone,
            level,
            me: (0.0, 0.0),
            avoid: None,
            taken: &[],
        }
    }

    #[test]
    fn wanderers_spread_over_the_grounds_and_leave_the_players_alone() {
        let g = |level, at| Ground {
            zone: (0, 0),
            level,
            at,
        };
        let a = (-300.0, 0.0);
        let b = (300.0, 0.0);
        let c = (0.0, 400.0);
        let grounds = [g([3, 5], a), g([3, 5], b), g([5, 7], c)];
        let mut rng = Rng::new(5);
        // The player hunts on a: a wanderer of the same level goes to b.
        for _ in 0..20 {
            let p = Pick {
                avoid: Some((-290.0, 10.0)),
                ..pick((0, 0), 4)
            };
            assert_eq!(pick_ground(&grounds, &p, &mut rng), Some(b));
        }
        // a and b are taken: the next goes to c, a little further in level, not a third on one.
        for _ in 0..20 {
            let p = Pick {
                taken: &[a, b],
                ..pick((0, 0), 4)
            };
            assert_eq!(pick_ground(&grounds, &p, &mut rng), Some(c));
        }
        // Everything near the player and taken: still somewhere, never nothing.
        let p = Pick {
            avoid: Some(a),
            taken: &[a, b, c],
            ..pick((0, 0), 4)
        };
        assert!(pick_ground(&grounds, &p, &mut rng).is_some());
        // A ground too far in level is not used just to spread.
        let far = [g([3, 5], a), g([20, 22], c)];
        let p = Pick {
            taken: &[a, a],
            ..pick((0, 0), 4)
        };
        assert_eq!(pick_ground(&far, &p, &mut rng), Some(a));
    }

    #[test]
    fn a_ground_that_fits_the_level() {
        let g = |zone, level, at| Ground { zone, level, at };
        let grounds = [
            g((0, 0), [1, 3], (-96.0, -32.0)),
            g((0, 0), [2, 4], (96.0, 32.0)),
            g((0, 0), [6, 8], (224.0, -128.0)),
            g((1, 0), [1, 3], (1000.0, 0.0)),
        ];
        let mut rng = Rng::new(7);
        for _ in 0..20 {
            let at = pick_ground(&grounds, &pick((0, 0), 1), &mut rng);
            assert_eq!(at, Some((-96.0, -32.0)));
            let at = pick_ground(&grounds, &pick((0, 0), 3), &mut rng);
            assert!(at == Some((-96.0, -32.0)) || at == Some((96.0, 32.0)));
            let at = pick_ground(&grounds, &pick((0, 0), 12), &mut rng);
            assert_eq!(at, Some((224.0, -128.0)));
        }
        assert_eq!(pick_ground(&grounds, &pick((5, 5), 1), &mut rng), None);
    }

    #[test]
    fn places_stay_in_the_zone() {
        let mut rng = Rng::new(9);
        for _ in 0..50 {
            let Some((x, z)) = place_near("ow:1:-1", (1024.0 + 510.0, -1024.0), &mut rng) else {
                continue;
            };
            assert!((x - 1024.0).abs() <= 500.0);
            assert!((z + 1024.0).abs() <= 500.0);
        }
        assert!(place_near("dg:3", (0.0, 0.0), &mut rng).is_none());
        // Away from the edges, a ring 12 to 60 m wide: they do not pile on the player.
        let mut far = 0;
        for _ in 0..200 {
            let (x, z) = place_near("ow:0:0", (0.0, 0.0), &mut rng).unwrap_or_default();
            let d = x.hypot(z);
            assert!((11.9..=60.1).contains(&d), "{d}");
            far += usize::from(d > 40.0);
        }
        assert!(far > 20, "{far}");
    }

    #[test]
    fn names_are_found_in_lines() {
        assert!(contains_ignore_case("oi bao ngoc oi", "Bao Ngoc"));
        assert!(!contains_ignore_case("hello", "Bao"));
    }
}
