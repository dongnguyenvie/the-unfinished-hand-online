//! One zone bot: an account and a character through the REST API, then the full `ZoneClient`
//! (handshake, one `Input` per tick, the replica, prediction) over a real WebSocket, and a small
//! brain on top: wander, fight, chat, trade at the market clerk, travel between zones.
//! `ZoneTransfer` closes are followed through `/v1/mmo/transfer` as the web client does.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use bytes::Bytes;
use futures_util::SinkExt;
use rb_sim_netcode::zone::{
    ActionOp, ActionResult, MarketAction, ZKind, ZView, ZoneClient, ZoneClientState,
    ZoneCloseCause, ZoneWelcome, item_flags,
};
use rb_sim_netcode::{ChatChannel, InputFrame, MsgTag, decode_control, peek_tag};
use rb_sim_world::zone::ZoneEventKind;
use serde_json::json;
use tokio::sync::{mpsc, watch};
use tokio::time::{Duration, Instant};
use tokio_tungstenite::connect_async_with_config;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::protocol::WebSocketConfig;

use super::api::{Account, Entry, Listing};
use super::stats::ZoneBotStats;
use super::ws::{CONNECT_TIMEOUT, Ws, next_binary};
use super::{MarketRole, Plan, Shared};

/// How often the brain looks at the world.
const BRAIN_US: u64 = 250_000;
/// The longest wait of the session loop while nothing is due.
const IDLE_US: u64 = 10_000;
/// Wander this far from the anchor (world units), then turn back.
const WANDER_RADIUS: f32 = 40.0;
/// Market bots stay this close to the clerk.
const CLERK_RADIUS: f32 = 6.0;
/// A monster this close is worth a fight.
const FIGHT_RANGE: f32 = 30.0;
const CAST_EVERY_US: u64 = 1_200_000;
/// No monster seen this long: ask the debug kit for some.
const SPAWN_AFTER_US: u64 = 15_000_000;
const SPAWN_EVERY_US: u64 = 30_000_000;
/// A requested transfer that did not come.
const TRANSFER_TIMEOUT_US: u64 = 20_000_000;
/// The setup preset's level (`ch1-done`): the zones around the town need it.
const SETUP_LEVEL: u8 = 10;
/// The setup ops go again when the level has not shown by then. The node subscribes a
/// character's debug channel after its welcome, so ops published right away can be lost.
const SETUP_RETRY_US: u64 = 3_000_000;
/// Close enough to the clerk to trade (`VENDOR_RANGE` is 2.6).
const CLERK_REACH: f32 = 1.8;
/// Market op codes (`MarketOp::code`, `0x0500..=0x050F`).
const MARKET_OPS: core::ops::RangeInclusive<u32> = 0x0500..=0x050F;
const STICK: f32 = 32_000.0;

/// The answer of a REST call the session loop did not wait for.
enum Rest {
    Op { ok: bool },
    Listings(Option<Vec<Listing>>),
}

/// How a session ended.
enum End {
    Stop,
    /// `ZoneTransfer`: its token (ASCII hex) and when it came.
    Transfer(String, u64),
    Lost(&'static str),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Trade {
    Idle,
    /// Waiting for the debug kit's item (seller) or the market list (buyer).
    Waiting,
    /// Walking to the clerk to list bag slot `bag` (seller) or buy `listing` (buyer).
    Walk,
}

/// What the bot decided so far; lives across reconnects and transfers.
struct Brain {
    rng: u64,
    next_us: u64,
    held: InputFrame,
    hold_until_us: u64,
    anchor: Option<(f32, f32)>,
    target: Option<(u16, u8)>,
    next_cast_us: u64,
    monster_seen_us: u64,
    spawn_at_us: u64,
    next_chat_us: u64,
    chat_n: u32,
    /// Transfer bots: in the away zone now.
    away_now: bool,
    next_transfer_us: u64,
    transfer_asked_us: Option<u64>,
    /// The setup ops were sent then and the level has not shown yet; the zone the bot is in.
    setup_at_us: Option<u64>,
    setup_zone: Option<(i8, i8)>,
    /// The `ZoneTransfer` that is being followed: when it came.
    transfer_came_us: Option<u64>,
    trade: Trade,
    trade_at_us: u64,
    trade_bag: u16,
    trade_listing: Option<Listing>,
    clerk_teleport_us: u64,
    /// Where the walk to the clerk last made progress, and when.
    walk_mark: ((f32, f32), u64),
}

impl Brain {
    fn new(seed: u64) -> Self {
        Self {
            rng: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
            next_us: 0,
            held: InputFrame::default(),
            hold_until_us: 0,
            anchor: None,
            target: None,
            next_cast_us: 0,
            monster_seen_us: 0,
            spawn_at_us: 0,
            next_chat_us: 0,
            chat_n: 0,
            away_now: false,
            next_transfer_us: 0,
            transfer_asked_us: None,
            setup_at_us: None,
            setup_zone: None,
            transfer_came_us: None,
            trade: Trade::Idle,
            trade_at_us: 0,
            trade_bag: 0,
            trade_listing: None,
            clerk_teleport_us: 0,
            walk_mark: ((0.0, 0.0), 0),
        }
    }

    fn next_u64(&mut self) -> u64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        self.rng
    }

    /// Uniform in `0..1`.
    fn unit(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// `mean_us` × 0.5..1.5.
    fn around(&mut self, mean_us: u64) -> u64 {
        (mean_us as f64 * (0.5 + f64::from(self.unit()))) as u64
    }
}

fn dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

/// The ticket of the run's first entry, or `None` when setup failed (reason in the stats).
async fn setup(sh: &Shared, plan: &Plan, st: &mut ZoneBotStats) -> Option<(Account, String)> {
    let email = format!("{}-{}@load.test", sh.args.tag, plan.index);
    let xff = format!(
        "10.{}.{}.{}",
        (plan.index >> 16) & 0xFF,
        (plan.index >> 8) & 0xFF,
        plan.index & 0xFF
    );
    let t = Instant::now();
    let account = match sh.api.sign_in(&email, &xff).await {
        Ok(a) => a,
        Err(e) => {
            st.fail("sign_in", &e.to_string());
            return None;
        }
    };
    st.sign_in_us = t.elapsed().as_micros() as u64;
    let character = match sh
        .api
        .character(&account, &bot_name(&sh.args.tag, plan.index))
        .await
    {
        Ok(c) => c,
        Err(e) => {
            st.fail("character", &e.to_string());
            return None;
        }
    };
    Some((account, character))
}

/// A name the character rules accept: letters only, 3–16 of them.
fn bot_name(tag: &str, index: u32) -> String {
    let mut n = String::from("Lb");
    for c in tag.chars().filter(char::is_ascii_alphabetic).take(4) {
        n.push(c.to_ascii_lowercase());
    }
    let mut i = index;
    let mut letters = [b'a'; 4];
    for l in letters.iter_mut().rev() {
        *l = b'a' + (i % 26) as u8;
        i /= 26;
    }
    n.extend(letters.iter().map(|b| char::from(*b)));
    n
}

pub async fn run(sh: Arc<Shared>, plan: Plan, stop: watch::Receiver<bool>) -> ZoneBotStats {
    let mut st = ZoneBotStats::default();
    let permit = sh.setup.acquire().await.ok();
    let Some((account, character)) = setup(&sh, &plan, &mut st).await else {
        sh.failed.fetch_add(1, Ordering::Relaxed);
        return st;
    };
    let t = Instant::now();
    let mut entry = match sh.api.enter(&account, &character).await {
        Ok(e) => e,
        Err(e) => {
            st.fail("enter", &e.to_string());
            sh.failed.fetch_add(1, Ordering::Relaxed);
            return st;
        }
    };
    st.enter_rest_us = t.elapsed().as_micros() as u64;
    let mut client = ZoneClient::new(sh.content_hash);
    let mut brain = Brain::new(sh.args.seed ^ (u64::from(plan.index) << 20));
    let mut bot = Bot {
        sh: &sh,
        plan: &plan,
        account: &account,
        character: &character,
        st: &mut st,
        permit,
        ready: false,
        entered_at: Some(t),
        redo_setup: false,
        rest_tx: None,
    };
    let mut lost_in_row = 0u32;
    loop {
        let end = bot
            .session(&mut client, &mut brain, &entry, stop.clone())
            .await;
        match end {
            End::Stop => break,
            End::Transfer(token, came_us) => {
                brain.transfer_came_us = Some(came_us);
                match sh.api.transfer(&account, &token).await {
                    Ok(e) => entry = e,
                    Err(e) => {
                        bot.st.count_error("transfer", &e.to_string());
                        bot.st.transfers_failed += 1;
                        brain.transfer_came_us = None;
                        // Refused before the bot was ready: its setup may not have landed.
                        bot.redo_setup |= !bot.ready;
                        match sh.api.enter(&account, &character).await {
                            Ok(e) => entry = e,
                            Err(_) => break,
                        }
                    }
                }
            }
            End::Lost(why) => {
                if !bot.ready {
                    bot.st.count_error("lost_before_ready", why);
                    bot.redo_setup = true;
                }
                bot.st.lost(why, sh.measuring());
                lost_in_row += 1;
                if *stop.borrow() || lost_in_row > 5 {
                    break;
                }
                tokio::time::sleep(Duration::from_secs(1)).await;
                match sh.api.enter(&account, &character).await {
                    Ok(e) => {
                        bot.st.reentered += 1;
                        entry = e;
                    }
                    Err(e) => {
                        bot.st.count_error("reenter", &e.to_string());
                        break;
                    }
                }
                continue;
            }
        }
        lost_in_row = 0;
    }
    if !bot.ready {
        sh.failed.fetch_add(1, Ordering::Relaxed);
        bot.st.fail("session", "closed before it was ready");
    }
    drop(bot);
    st
}

struct Bot<'a> {
    sh: &'a Shared,
    plan: &'a Plan,
    account: &'a Account,
    character: &'a str,
    st: &'a mut ZoneBotStats,
    /// The setup slot, given back once the bot is ready.
    permit: Option<tokio::sync::SemaphorePermit<'a>>,
    ready: bool,
    /// When the first `/mmo/enter` was sent: `enter_us` ends at its `ZoneWelcome`.
    entered_at: Option<Instant>,
    /// A session was lost before the bot was ready: the next welcome sends the setup ops again.
    redo_setup: bool,
    rest_tx: Option<mpsc::UnboundedSender<Rest>>,
}

impl Bot<'_> {
    /// Fire and forget a debug op; its answer comes back on the session's REST channel.
    fn debug_op(&mut self, name: &'static str, fields: serde_json::Value) {
        self.st.debug_ops += 1;
        let api = self.sh.api.clone();
        let character = self.character.to_owned();
        let tx = self.rest_tx.clone();
        tokio::spawn(async move {
            let ok = api.debug_op(&character, name, fields).await.is_ok();
            if let Some(tx) = tx {
                let _ = tx.send(Rest::Op { ok });
            }
        });
    }

    /// Debug ops that must run in order (`preset` first): one task, one after the other.
    fn debug_chain(
        &mut self,
        preset: Option<&'static str>,
        ops: Vec<(&'static str, serde_json::Value)>,
    ) {
        self.st.debug_ops += ops.len() as u64 + u64::from(preset.is_some());
        let api = self.sh.api.clone();
        let character = self.character.to_owned();
        let tx = self.rest_tx.clone();
        tokio::spawn(async move {
            let mut ok = true;
            if let Some(p) = preset {
                ok &= api.debug_preset(&character, p).await.is_ok();
            }
            for (name, fields) in ops {
                ok &= api.debug_op(&character, name, fields).await.is_ok();
            }
            if let Some(tx) = tx {
                let _ = tx.send(Rest::Op { ok });
            }
        });
    }

    fn browse(&mut self) {
        self.st.market_browses += 1;
        let api = self.sh.api.clone();
        let account = self.account.clone();
        let tx = self.rest_tx.clone();
        tokio::spawn(async move {
            let l = api.market(&account).await.ok();
            if let Some(tx) = tx {
                let _ = tx.send(Rest::Listings(l));
            }
        });
    }

    fn mark_ready(&mut self) {
        if !self.ready {
            self.ready = true;
            self.permit = None;
            self.sh.ready.fetch_add(1, Ordering::Relaxed);
        }
    }

    async fn session(
        &mut self,
        client: &mut ZoneClient,
        brain: &mut Brain,
        entry: &Entry,
        mut stop: watch::Receiver<bool>,
    ) -> End {
        let (tx, mut rx) = mpsc::unbounded_channel();
        self.rest_tx = Some(tx);
        let sh = self.sh;
        client.hello(&entry.ticket, sh.now_us());
        let config = WebSocketConfig::default()
            .read_buffer_size(16 * 1024)
            .write_buffer_size(0);
        let Ok(mut request) = entry.server_url.as_str().into_client_request() else {
            self.st.count_error("connect", "bad serverUrl");
            return End::Lost("connect");
        };
        if let Some(origin) = sh.args.origin.as_deref()
            && let Ok(v) = HeaderValue::from_str(origin)
        {
            request.headers_mut().insert("origin", v);
        }
        let open = connect_async_with_config(request, Some(config), true);
        let mut ws: Ws = match tokio::time::timeout(CONNECT_TIMEOUT, open).await {
            Ok(Ok((ws, _))) => ws,
            Ok(Err(e)) => {
                self.st.count_error("connect", &e.to_string());
                return End::Lost("connect");
            }
            Err(_) => {
                self.st.count_error("connect", "timed out");
                return End::Lost("connect");
            }
        };
        if !flush(&mut ws, client, self.st, sh.measuring()).await {
            return End::Lost("send");
        }
        let opened = Instant::now();
        let mut welcomed = false;
        let mut last_delta_us = 0u64;
        let resyncs0 = client.stats().resyncs;
        let corrections0 = client.stats().corrections;
        let end = 'session: loop {
            let at = client.next_wakeup_us();
            let now = sh.now_us();
            let wake_us = if at == 0 {
                now + IDLE_US
            } else {
                at.min(brain.next_us.max(now)).min(now + IDLE_US)
            };
            let wake = Instant::now() + Duration::from_micros(wake_us.saturating_sub(now));
            tokio::select! {
                _ = stop.wait_for(|s| *s) => break End::Stop,
                m = next_binary(&mut ws) => {
                    let Some(m) = m else { break End::Lost("closed") };
                    let now = sh.now_us();
                    let measuring = sh.measuring();
                    if measuring {
                        self.st.bytes_in += m.len() as u64;
                        self.st.msgs_in += 1;
                    }
                    match peek_tag(&m) {
                        Ok(MsgTag::ZoneDelta) => {
                            if measuring && last_delta_us != 0 {
                                self.st.delta_gap_us
                                    .saturating_record(now.saturating_sub(last_delta_us).max(1));
                            }
                            last_delta_us = now;
                            self.st.deltas += u64::from(measuring);
                        }
                        Ok(MsgTag::ActionResult) => {
                            if let Ok(r) = decode_control::<ActionResult>(&m) {
                                self.st.action_result(r.code);
                            }
                        }
                        Ok(MsgTag::Chat) => self.st.chat_in += u64::from(measuring),
                        _ => {}
                    }
                    if matches!(client.state(), ZoneClientState::AwaitWelcome)
                        && peek_tag(&m) == Ok(MsgTag::ZoneWelcome)
                        && let Ok(w) = decode_control::<ZoneWelcome>(&m)
                    {
                        client.preload_terrain(w.world_seed, w.terrain, sh.terrain(w.world_seed, w.terrain));
                    }
                    if client.on_message(&m, now).is_err() {
                        self.st.decode_errors += 1;
                    } else if measuring && welcomed && matches!(peek_tag(&m), Ok(MsgTag::ZoneDelta)) {
                        let cs = client.stats();
                        let lead = cs.lead_us;
                        self.st.lead_negative += u64::from(lead < 0);
                        self.st.lead_us.saturating_record(u64::from(lead.max(0).unsigned_abs()));
                        let ahead = i64::from(cs.input_tick) - i64::from(cs.server_tick) + 100;
                        self.st.ahead_ticks.saturating_record(ahead.clamp(1, 10_000) as u64);
                    }
                    if !welcomed && matches!(client.state(), ZoneClientState::Running) {
                        welcomed = true;
                        self.on_welcome(brain, entry, now);
                    }
                    self.read_events(client);
                }
                r = rx.recv() => {
                    if let Some(r) = r {
                        self.on_rest(r, brain);
                    }
                }
                _ = tokio::time::sleep_until(wake) => {
                    let now = sh.now_us();
                    if matches!(client.state(), ZoneClientState::Running | ZoneClientState::Resyncing) {
                        if now >= brain.next_us {
                            brain.next_us = now + BRAIN_US;
                            self.think(client, brain, now);
                        }
                        if at != 0 && now >= at {
                            if sh.measuring() {
                                self.st.wake_late_us.saturating_record(now - at);
                            }
                            client.advance(now, brain.held);
                        }
                    } else if !welcomed && opened.elapsed() > CONNECT_TIMEOUT {
                        break End::Lost("no_welcome");
                    }
                }
            }
            if let ZoneClientState::Closed(cause) = *client.state() {
                break 'session self.closed(cause, client);
            }
            if !flush(&mut ws, client, self.st, sh.measuring()).await {
                // The server closes the socket right after a transfer's or a kick's last frame:
                // an input written in between fails. Read what came first, as a browser would
                // (its `send` on a closing socket does not fail), so a transfer is not a lost
                // socket that re-enters without its token.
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
                    ZoneClientState::Closed(cause) => self.closed(cause, client),
                    _ => End::Lost("send"),
                };
            }
        };
        let s = client.stats();
        // `hello` starts a session's counts again; a count below its start was reset.
        let since = |now: u32, start: u32| u64::from(if now >= start { now - start } else { now });
        self.st.resyncs += since(s.resyncs, resyncs0);
        self.st.corrections += since(s.corrections, corrections0);
        self.rest_tx = None;
        let _ = tokio::time::timeout(Duration::from_secs(1), async {
            let _ = ws.close(None).await;
            while next_binary(&mut ws).await.is_some() {}
        })
        .await;
        end
    }

    /// How a session the server closed ends.
    fn closed(&mut self, cause: ZoneCloseCause, client: &ZoneClient) -> End {
        match cause {
            ZoneCloseCause::Transfer => match client.transfer() {
                Some(t) => End::Transfer(
                    String::from_utf8_lossy(&t.token).into_owned(),
                    self.sh.now_us(),
                ),
                None => End::Lost("transfer"),
            },
            ZoneCloseCause::Rejected(code) => {
                self.st.count_error("rejected", code.name());
                End::Lost("rejected")
            }
            ZoneCloseCause::Kicked(_) => End::Lost("kicked"),
            ZoneCloseCause::Protocol => End::Lost("protocol"),
        }
    }

    fn on_welcome(&mut self, brain: &mut Brain, entry: &Entry, now: u64) {
        let sh = self.sh;
        let zone = parse_zone(&entry.zone_key);
        let first = self.entered_at.take();
        if let Some(t) = first {
            self.st.enter_us = t.elapsed().as_micros() as u64;
        }
        if let Some(came) = brain.transfer_came_us.take() {
            self.st.transfers += 1;
            if sh.measuring() {
                self.st.transfers_measured += 1;
                self.st
                    .transfer_us
                    .saturating_record(now.saturating_sub(came).max(1));
            }
        }
        brain.transfer_asked_us = None;
        brain.anchor = None;
        brain.target = None;
        brain.trade = Trade::Idle;
        self.st.instances.insert(entry.instance_id.clone());
        // The setup ops on the first welcome, and again after a socket lost before the bot was
        // ready: they may not have landed (or been saved), and a level-1 traveller is refused
        // the level-10 zones. They are idempotent. The bot goes on once its level shows
        // (`think`).
        if first.is_some() || std::mem::take(&mut self.redo_setup) {
            self.send_setup(brain, now);
        }
        if brain.setup_at_us.is_some() {
            brain.setup_zone = zone;
            return;
        }
        self.settle(brain, zone, now);
    }

    /// Level 10 with chapter 1 done (the zones around the town are level 10), god mode (nobody
    /// dies), gold for the buyers.
    fn send_setup(&mut self, brain: &mut Brain, now: u64) {
        let mut ops = vec![("god", json!({ "on": true }))];
        if self.plan.market == Some(MarketRole::Buyer) {
            ops.push(("setGold", json!({ "gold": 10_000_000 })));
        }
        self.debug_chain(Some("ch1-done"), ops);
        brain.setup_at_us = Some(now);
    }

    /// Set up and in zone `zone`: off to the home zone, or ready.
    fn settle(&mut self, brain: &mut Brain, zone: Option<(i8, i8)>, now: u64) {
        let sh = self.sh;
        if !self.ready && zone != Some(self.plan.home) {
            // Not home yet (a new character starts in the town, a re-entry in its saved zone).
            brain.transfer_asked_us = Some(now);
            let (zx, zz) = self.plan.home;
            self.debug_op("zone", json!({ "zx": zx, "zz": zz }));
            return;
        }
        brain.away_now = zone.is_some() && zone == self.plan.away && zone != Some(self.plan.home);
        brain.next_chat_us = now + brain.around(sh.args.chat_every_us);
        brain.next_transfer_us = now + brain.around(sh.args.transfer_every_us);
        brain.trade_at_us = now + brain.around(sh.args.market_every_us) / 4;
        self.mark_ready();
    }

    fn on_rest(&mut self, r: Rest, brain: &mut Brain) {
        match r {
            Rest::Op { ok } => {
                if !ok {
                    self.st.debug_op_errors += 1;
                }
            }
            Rest::Listings(l) => {
                if brain.trade != Trade::Waiting {
                    return;
                }
                let picked = l.and_then(|l| {
                    if l.is_empty() {
                        return None;
                    }
                    let i = (brain.next_u64() % l.len() as u64) as usize;
                    l.get(i).copied()
                });
                match picked {
                    Some(p) => {
                        brain.trade_listing = Some(p);
                        brain.trade = Trade::Walk;
                    }
                    None => {
                        brain.trade = Trade::Idle;
                        brain.trade_at_us = self.sh.now_us() + 5_000_000;
                    }
                }
            }
        }
    }

    fn read_events(&mut self, client: &mut ZoneClient) {
        let own = client.welcome().own_id;
        for e in client.events() {
            if e.kind == ZoneEventKind::OpResult as u8
                && e.actor == own
                && MARKET_OPS.contains(&e.value)
            {
                if e.flags == 0 {
                    self.st.market_ok += 1;
                } else {
                    self.st.market_refused += 1;
                }
            }
        }
        client.clear_events();
    }

    fn think(&mut self, client: &mut ZoneClient, brain: &mut Brain, now: u64) {
        if client.state() != &ZoneClientState::Running {
            return;
        }
        let sh = self.sh;
        let own = client.welcome().own_id;
        let me = client.predictor().drawn();
        let me = (me.0, me.1);
        if brain.anchor.is_none() && client.predictor().started() {
            brain.anchor = Some(me);
        }
        // Waiting for the setup's level (it gates the travel); the ops again if they were lost.
        if let Some(at) = brain.setup_at_us {
            if client.owner().level >= SETUP_LEVEL {
                brain.setup_at_us = None;
                let zone = brain.setup_zone.take();
                self.settle(brain, zone, now);
            } else if now.saturating_sub(at) > SETUP_RETRY_US {
                self.st.setup_resent += 1;
                self.send_setup(brain, now);
            }
            brain.held = InputFrame::default();
            return;
        }
        // Dead: the server respawns the avatar after its delay (`Respawn` is not a client op).
        if client.owner().max_hp > 0.0 && client.owner().hp <= 0.0 {
            brain.held = InputFrame::default();
            return;
        }
        if sh.measuring() {
            let rtt = client.stats().rtt_us;
            if rtt > 0 {
                self.st.rtt_us.saturating_record(u64::from(rtt));
            }
        }
        // A transfer that was asked for and did not come.
        if let Some(asked) = brain.transfer_asked_us
            && now.saturating_sub(asked) > TRANSFER_TIMEOUT_US
        {
            brain.transfer_asked_us = None;
            self.st.transfers_failed += 1;
            self.mark_ready();
        }
        // Chat.
        if now >= brain.next_chat_us && brain.next_chat_us != 0 {
            brain.next_chat_us = now + brain.around(sh.args.chat_every_us);
            brain.chat_n += 1;
            let channel = if brain.unit() < 0.1 {
                ChatChannel::Yell
            } else {
                ChatChannel::Say
            };
            let text = format!("load {} line {}", self.plan.index, brain.chat_n);
            if client.send_chat(channel, None, &text, None) {
                self.st.chat_out += u64::from(sh.measuring());
            }
        }
        // Travel.
        if let Some(away) = self.plan.away
            && brain.transfer_asked_us.is_none()
            && now >= brain.next_transfer_us
            && brain.next_transfer_us != 0
        {
            let to = if brain.away_now { self.plan.home } else { away };
            brain.transfer_asked_us = Some(now);
            brain.next_transfer_us = now + brain.around(sh.args.transfer_every_us);
            self.debug_op("zone", json!({ "zx": to.0, "zz": to.1 }));
        }
        let seen = client.sample().len() as u32;
        self.st.max_entities = self.st.max_entities.max(seen);
        if let Some(role) = self.plan.market {
            self.trade(client, brain, role, me, now);
            return;
        }
        if self.plan.fight && self.fight(client, brain, own, me, now) {
            return;
        }
        wander(brain, me, WANDER_RADIUS, now);
    }

    /// True while there is something to fight (the stick is let go: the server walks the
    /// avatar to its target).
    fn fight(
        &mut self,
        client: &mut ZoneClient,
        brain: &mut Brain,
        own: u16,
        me: (f32, f32),
        now: u64,
    ) -> bool {
        let views = client.replica().views();
        let alive = |v: &&ZView| v.kind == ZKind::Monster as u8 && v.hp > 0.0 && v.id != own;
        let current = brain.target.and_then(|(id, g)| {
            views
                .iter()
                .filter(alive)
                .find(|v| v.id == id && v.generation == g)
                .map(|v| (v.id, v.generation))
        });
        let target = match current {
            Some(t) => Some(t),
            None => {
                let nearest = views
                    .iter()
                    .filter(alive)
                    .map(|v| (dist(me, (v.x, v.z)), v.id, v.generation))
                    .filter(|(d, _, _)| *d <= FIGHT_RANGE)
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                nearest.map(|(_, id, g)| {
                    client.send_action(ActionOp::Target {
                        entity: id,
                        generation: g,
                        pursue: true,
                    });
                    self.st.actions_sent += 1;
                    (id, g)
                })
            }
        };
        brain.target = target;
        let Some((id, g)) = target else {
            let no_monster = now.saturating_sub(brain.monster_seen_us.max(brain.spawn_at_us));
            if no_monster > SPAWN_AFTER_US && now.saturating_sub(brain.spawn_at_us) > SPAWN_EVERY_US
            {
                brain.spawn_at_us = now;
                self.st.spawns += 1;
                self.debug_op(
                    "spawn",
                    json!({ "monster": self.sh.args.monster, "level": 1, "count": 2 }),
                );
            }
            return false;
        };
        brain.monster_seen_us = now;
        brain.held = InputFrame::default();
        if now >= brain.next_cast_us {
            brain.next_cast_us = now + CAST_EVERY_US;
            client.send_action(ActionOp::Cast {
                slot: 0,
                target: Some((id, g)),
                point: None,
            });
            self.st.actions_sent += 1;
            self.st.casts += u64::from(self.sh.measuring());
        }
        true
    }

    fn trade(
        &mut self,
        client: &mut ZoneClient,
        brain: &mut Brain,
        role: MarketRole,
        me: (f32, f32),
        now: u64,
    ) {
        let clerk = self.sh.clerk_def.and_then(|def| {
            client
                .replica()
                .views()
                .iter()
                .filter(|v| v.kind == ZKind::Npc as u8)
                .find(|v| client.replica().info(v.id).is_some_and(|i| i.def == def))
                .map(|v| (v.id, v.x, v.z))
        });
        match brain.trade {
            Trade::Idle if now >= brain.trade_at_us => {
                brain.trade_at_us = now + brain.around(self.sh.args.market_every_us);
                brain.trade = Trade::Waiting;
                match role {
                    MarketRole::Seller => {
                        self.debug_op("giveItem", json!({ "base": "axe", "ilvl": 5, "rarity": 2 }));
                    }
                    MarketRole::Buyer => self.browse(),
                }
            }
            Trade::Waiting if role == MarketRole::Seller => {
                let bag = client.gear().items[..rb_sim_netcode::zone::SLOT_EQUIP]
                    .iter()
                    .position(|b| b[0] & item_flags::PRESENT != 0 && b[0] & item_flags::BOUND == 0);
                if let Some(bag) = bag {
                    brain.trade_bag = bag as u16;
                    brain.trade = Trade::Walk;
                } else if now.saturating_sub(
                    brain
                        .trade_at_us
                        .saturating_sub(self.sh.args.market_every_us),
                ) > 20_000_000
                {
                    brain.trade = Trade::Idle;
                }
            }
            Trade::Walk => {
                let Some((npc, x, z)) = clerk else {
                    if now.saturating_sub(brain.clerk_teleport_us) > 10_000_000 {
                        brain.clerk_teleport_us = now;
                        self.debug_op("teleportArea", json!({ "area": self.sh.args.market_area }));
                    }
                    wander(brain, me, CLERK_RADIUS, now);
                    return;
                };
                brain.anchor = Some((x, z));
                let d = dist(me, (x, z));
                if d > CLERK_REACH {
                    // A straight walk can stall on the market's fence: after 2 s without a metre
                    // of progress the debug kit puts the bot inside the market.
                    if dist(me, brain.walk_mark.0) > 1.0 || brain.walk_mark.1 == 0 {
                        brain.walk_mark = (me, now);
                    } else if now.saturating_sub(brain.walk_mark.1) > 2_000_000
                        && now.saturating_sub(brain.clerk_teleport_us) > 5_000_000
                    {
                        brain.clerk_teleport_us = now;
                        brain.walk_mark = (me, now);
                        self.debug_op("teleportArea", json!({ "area": self.sh.args.market_area }));
                    }
                    // The stick, as a player walks up (the server has no click-to-move); slower
                    // close in so a brain tick does not overshoot the clerk.
                    let (dx, dz) = ((x - me.0) / d, (z - me.1) / d);
                    let k = (d / 4.0).clamp(0.25, 1.0);
                    brain.held = stick(dx * k, dz * k);
                    brain.hold_until_us = now + BRAIN_US;
                    return;
                }
                brain.held = InputFrame::default();
                brain.walk_mark = ((0.0, 0.0), 0);
                let op = match role {
                    MarketRole::Seller => {
                        let price = 50 + (brain.next_u64() % 100) as u32;
                        MarketAction::List {
                            npc,
                            bag: brain.trade_bag,
                            price,
                        }
                    }
                    MarketRole::Buyer => match brain.trade_listing.take() {
                        Some(l) => MarketAction::Buy {
                            npc,
                            listing: l.id,
                            price: l.price,
                        },
                        None => {
                            brain.trade = Trade::Idle;
                            return;
                        }
                    },
                };
                client.send_action(ActionOp::Market(op));
                self.st.actions_sent += 1;
                self.st.market_sent += 1;
                brain.trade = Trade::Idle;
            }
            _ => {
                let r = if brain.anchor.is_some() && clerk.is_some() {
                    CLERK_RADIUS
                } else {
                    WANDER_RADIUS
                };
                wander(brain, me, r, now);
            }
        }
    }
}

/// Holds a stick direction for 1–4 s (a quarter of the time: none), back toward the anchor when
/// past `radius`.
fn wander(brain: &mut Brain, me: (f32, f32), radius: f32, now: u64) {
    if let Some(a) = brain.anchor
        && dist(me, a) > radius
    {
        let (dx, dz) = (a.0 - me.0, a.1 - me.1);
        let len = (dx * dx + dz * dz).sqrt().max(1e-3);
        brain.held = stick(dx / len, dz / len);
        brain.hold_until_us = now + 1_000_000;
        return;
    }
    if now < brain.hold_until_us {
        return;
    }
    brain.hold_until_us = now + 1_000_000 + brain.next_u64() % 3_000_000;
    if brain.unit() < 0.25 {
        brain.held = InputFrame::default();
        return;
    }
    let angle = brain.unit() * core::f32::consts::TAU;
    brain.held = stick(angle.cos(), angle.sin());
}

fn stick(x: f32, z: f32) -> InputFrame {
    InputFrame {
        buttons: 0,
        move_x: (x * STICK) as i16,
        move_y: (z * STICK) as i16,
        aim: 0,
    }
}

/// `ow:<zx>:<zz>`.
fn parse_zone(key: &str) -> Option<(i8, i8)> {
    let mut p = key.strip_prefix("ow:")?.split(':');
    let zx = p.next()?.parse().ok()?;
    let zz = p.next()?.split('/').next()?.parse().ok()?;
    Some((zx, zz))
}

/// Sends what the client queued; false when the socket is gone.
async fn flush(
    ws: &mut Ws,
    client: &mut ZoneClient,
    st: &mut ZoneBotStats,
    measuring: bool,
) -> bool {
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
        if measuring {
            st.bytes_out += msg.len() as u64;
            st.msgs_out += 1;
        }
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
    use rb_sim_netcode::zone::ActionCode;

    #[test]
    fn names_and_zone_keys() {
        assert_eq!(bot_name("t2", 0), "Lbtaaaa");
        assert_eq!(bot_name("t2", 27), "Lbtaabb");
        assert!(bot_name("run", 456_975).len() <= 16);
        assert_eq!(parse_zone("ow:0:-1"), Some((0, -1)));
        assert_eq!(parse_zone("dg:3"), None);
    }

    #[test]
    fn action_codes_are_counted() {
        let mut s = ZoneBotStats::default();
        s.action_result(ActionCode::RateLimited);
        assert_eq!(s.actions_limited, 1);
    }
}
