//! The social bus on a game node (mmo.md §11, M11, phase P14). Side runtime only.
//!
//! - **Subscriptions** follow the characters in the world here: each holds its kick, whisper
//!   and mail topics, its party, guild and house, plus its zone's chat and `mmo:world`. A topic
//!   is subscribed once per node (reference counted) and dropped with its last character.
//! - **Delivery** of chat bypasses the shard: each zone session has a social queue
//!   ([`SOCIAL_DEPTH`]) that its writer selects on; a full queue drops the line (counted).
//!   Party changes and kicks go to the room as [`SocialCtl`].
//! - **`ChatSend`** from a session (already rate-limited by its reader) is checked here (length,
//!   NFC, control characters, mute, the house rate), then injected into the room (say, yell) or
//!   published; every accepted line also goes to the `chat.log` batch ([`CHAT_LOG_EVERY`]).
//! - **History** (issue 114): every accepted zone, party and guild line, and the World line of a
//!   hero coming online (`CharacterDto::announce_login`), is kept by [`ChatHistory`] (the newest
//!   50 per scope in the shared cache); a joining client reads it from the API. Off the room loop.

use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Duration;

use bytes::Bytes;
use rb_game_net::{SOCIAL_DEPTH, SocialLink};
use rb_game_room::zone::{InlineStr, LocalChat, NewsNotice, SocialCtl};
use rb_game_shard::ShardCtl;
use rb_game_ticket::mmo::{CharacterDto, LOGIN_TAG, NEWS_TAG};
use rb_sim_content::ContentDb;
use rb_sim_netcode::{
    CHAT_FROM_MAX, CHAT_MAX, CHAT_SHARE_BYTES, CHAT_TAG_MAX, CHAT_TEXT_BYTES, CHAT_TEXT_CHARS,
    Chat, ChatChannel, ChatSend, MatchId, SessionId, decode_control, encode_control,
};
use tokio::sync::{mpsc, watch};
use unicode_normalization::UnicodeNormalization;

use crate::ports::{BusChat, ChatLogLine, SocialEvent, SocialProviders, SocialTopic};
use crate::share::{share_due, share_token};
use crate::state::HostState;

/// The tag of the marker frame that tells a client an invite arrived (a control character: no player can type it).
pub const INVITE_TAG: &str = "\u{1}invite";
/// The `chat.log` batch period (§11.1).
pub const CHAT_LOG_EVERY: Duration = Duration::from_secs(2);
/// A lost subscription is tried again after this.
const RESUBSCRIBE: Duration = Duration::from_secs(1);
/// How long presence waits for the kick channel before it names this node anyway.
const KICK_READY: Duration = Duration::from_secs(2);
/// House chat: one line per this many ms (§11.1).
const FACTION_EVERY_MS: u64 = 10_000;
/// A full shard queue is tried again this often, this many times, for kicks and mail.
const CTL_RETRY: Duration = Duration::from_millis(20);
const CTL_RETRIES: u32 = 50;

/// A chat line as a client may send it: NFC, no control characters, trimmed, not empty, at
/// most [`CHAT_TEXT_CHARS`] characters and [`CHAT_TEXT_BYTES`] bytes.
pub fn clean_text(text: &str) -> Option<String> {
    let s: String = text.nfc().filter(|c| !c.is_control()).collect();
    let s = s.trim();
    if s.is_empty() || s.chars().count() > CHAT_TEXT_CHARS || s.len() > CHAT_TEXT_BYTES {
        return None;
    }
    Some(s.to_owned())
}

fn id_bytes(id: &str) -> Option<[u8; 16]> {
    uuid::Uuid::parse_str(id).ok().map(|u| *u.as_bytes())
}

fn id_str(id: &[u8; 16]) -> String {
    uuid::Uuid::from_bytes(*id).hyphenated().to_string()
}

/// `s` cut to `max` bytes at a character boundary.
fn cut(s: &str, max: usize) -> &str {
    let mut end = s.len().min(max);
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

/// One `Chat` frame, shared by every session it goes to.
fn chat_frame(c: &BusChat) -> Option<Bytes> {
    let msg = Chat {
        channel: c.channel,
        from_character: id_bytes(&c.from_character).unwrap_or([0; 16]),
        from: cut(&c.from, CHAT_FROM_MAX),
        guild_tag: cut(&c.guild_tag, CHAT_TAG_MAX),
        text: cut(&c.text, CHAT_TEXT_BYTES),
    };
    let mut buf = vec![0u8; CHAT_MAX];
    let n = encode_control(&msg, &mut buf).ok()?;
    buf.truncate(n);
    Some(Bytes::from(buf))
}

/// A character in the world here (its newest lease).
struct Member {
    id: String,
    user_id: String,
    name: String,
    level: u16,
    /// Say on the World channel that the hero came online, at `Entered` (once).
    announce: bool,
    epoch: u64,
    instance: MatchId,
    zone_key: String,
    session: Option<(SessionId, mpsc::Sender<Bytes>)>,
    party: Option<String>,
    guild: Option<String>,
    faction: Option<u8>,
    /// Holds its topics (from `Entered` until `Left`).
    entered: bool,
    last_faction_ms: u64,
    /// The last shared location (issue 305), Unix ms; 0 never.
    last_share_ms: u64,
}

impl Member {
    fn topics(&self) -> Vec<SocialTopic> {
        let mut t = vec![
            SocialTopic::Kick(self.id.clone()),
            SocialTopic::Whisper(self.id.clone()),
            SocialTopic::Mail(self.id.clone()),
            SocialTopic::Gm(self.id.clone()),
            SocialTopic::ZoneChat(self.zone_key.clone()),
            SocialTopic::World,
        ];
        t.extend(self.party.clone().map(SocialTopic::Party));
        t.extend(self.guild.clone().map(SocialTopic::Guild));
        t.extend(self.faction.map(SocialTopic::Faction));
        t
    }
}

struct Topic {
    refs: u32,
    ready: watch::Receiver<bool>,
    task: tokio::task::AbortHandle,
}

/// A party with a member here: its node-local number (the sim's party id) and version.
struct Party {
    local: u16,
    version: i64,
}

#[derive(Default)]
struct Hub {
    members: HashMap<[u8; 16], Member>,
    sessions: HashMap<SessionId, [u8; 16]>,
    topics: HashMap<SocialTopic, Topic>,
    parties: HashMap<String, Party>,
    /// Guild tags and versions, from `GuildChanged`.
    guilds: HashMap<String, (String, i64)>,
    next_party: u16,
    news: crate::news::NewsGate,
}

/// Room messages to send once the hub lock is released: (instance, message).
type Out = Vec<(MatchId, SocialCtl)>;

/// Per character: its party id, guild id and guild tag (the online list's marks, mmo.md §11.6).
pub(crate) type Marks = HashMap<[u8; 16], (Option<String>, Option<String>, String)>;

#[derive(Default)]
pub(crate) struct SocialHub {
    hub: Mutex<Hub>,
    chat_tx: OnceLock<mpsc::Sender<(SessionId, Bytes)>>,
    log: Mutex<Vec<ChatLogLine>>,
}

fn providers(host: &HostState) -> Option<SocialProviders> {
    host.providers.zones.as_ref()?.social.clone()
}

impl SocialHub {
    fn hub(&self) -> MutexGuard<'_, Hub> {
        self.hub.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Starts the `ChatSend` and `chat.log` tasks on the side runtime (a node with social
    /// providers only).
    pub(crate) fn start(host: &Arc<HostState>, stop: watch::Receiver<bool>) {
        let Some(p) = providers(host) else { return };
        let (tx, mut rx) = mpsc::channel::<(SessionId, Bytes)>(rb_game_net::CHAT_QUEUE);
        if host.social.chat_tx.set(tx).is_err() {
            return;
        }
        let h = host.clone();
        host.side.spawn(async move {
            while let Some((session, msg)) = rx.recv().await {
                let h2 = h.clone();
                // One task per line: a slow mute check does not hold up the others.
                tokio::spawn(async move { h2.social.on_chat(&h2, session, &msg).await });
            }
        });
        let h = host.clone();
        host.side.spawn(flush_log(h, p, stop));
    }

    /// A zone session was admitted: its social queue, and the character as a member (topics
    /// come at `Entered`). `None` without social providers.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn session(
        &self,
        host: &Arc<HostState>,
        session: SessionId,
        dto: &CharacterDto,
        character: [u8; 16],
        epoch: u64,
        instance: MatchId,
        zone_key: &str,
    ) -> Option<SocialLink> {
        providers(host)?;
        let chat = self.chat_tx.get()?.clone();
        let (tx, rx) = mpsc::channel(SOCIAL_DEPTH);
        let mut hub = self.hub();
        let hub = &mut *hub;
        match hub.members.get_mut(&character) {
            Some(m) if m.epoch <= epoch => {
                if let Some((old, _)) = m.session.take() {
                    hub.sessions.remove(&old);
                }
                m.session = Some((session, tx));
                if m.epoch < epoch || m.instance != instance {
                    // A newer lease here: it replaces the old one in the same room (M7).
                    m.epoch = epoch;
                    m.announce = dto.announce_login && !m.entered;
                }
                // A house joined since this member came (§11.4): no event tells the node, so a
                // newer record does.
                let (old, house, entered) = (m.faction, dto.state.faction, m.entered);
                m.faction = house;
                if entered && old != house {
                    if let Some(f) = old {
                        release(hub, &SocialTopic::Faction(f));
                    }
                    if let Some(f) = house {
                        acquire(hub, host, &SocialTopic::Faction(f));
                    }
                }
            }
            Some(_) => return None,
            None => {
                hub.members.insert(
                    character,
                    Member {
                        id: dto.character_id.clone(),
                        user_id: dto.user_id.clone(),
                        name: dto.name.clone(),
                        level: dto.state.level,
                        announce: dto.announce_login,
                        epoch,
                        instance,
                        zone_key: zone_key.to_owned(),
                        session: Some((session, tx)),
                        party: dto.party_id.clone(),
                        guild: dto.guild_id.clone(),
                        faction: dto.state.faction,
                        entered: false,
                        last_faction_ms: 0,
                        last_share_ms: 0,
                    },
                );
            }
        }
        hub.sessions.insert(session, character);
        Some(SocialLink { rx, chat })
    }

    /// The session is gone; the member stays (reconnect grace) until `Left`.
    pub(crate) fn session_closed(&self, session: SessionId) {
        let mut hub = self.hub();
        if let Some(c) = hub.sessions.remove(&session)
            && let Some(m) = hub.members.get_mut(&c)
            && m.session.as_ref().is_some_and(|(s, _)| *s == session)
        {
            m.session = None;
        }
    }

    /// The join never reached the world.
    pub(crate) fn join_failed(&self, session: SessionId) {
        let mut hub = self.hub();
        if let Some(c) = hub.sessions.remove(&session)
            && hub.members.get(&c).is_some_and(|m| !m.entered)
        {
            hub.members.remove(&c);
        }
    }

    /// The avatar is in the world: subscribe its topics and give the room its party. The
    /// returned future ends once the kick channel is live (or after [`KICK_READY`]), so
    /// presence names this node only when a kick can reach it.
    pub(crate) fn entered(
        &self,
        host: &Arc<HostState>,
        character: [u8; 16],
        epoch: u64,
        instance: MatchId,
    ) -> impl Future<Output = ()> + Send + 'static {
        let mut kick_ready = None;
        let mut out = Out::new();
        let mut login = None;
        if providers(host).is_some() {
            let mut hub = self.hub();
            let topics = match hub.members.get_mut(&character) {
                Some(m) if m.epoch == epoch && !m.entered => {
                    m.entered = true;
                    if std::mem::take(&mut m.announce) {
                        login = Some(login_line(m));
                    }
                    Some((m.topics(), m.party.clone()))
                }
                _ => None,
            };
            if let Some((topics, party)) = topics {
                for t in topics {
                    let ready = acquire(&mut hub, host, &t);
                    if matches!(t, SocialTopic::Kick(_)) {
                        kick_ready = Some(ready);
                    }
                }
                if let Some(p) = party {
                    let local = party_local(&mut hub, &p);
                    out.push((
                        instance,
                        SocialCtl::Party {
                            character_id: character,
                            party: local,
                        },
                    ));
                }
            }
        }
        send_all(host, out);
        if let Some((line, user)) = login
            && let Some(p) = providers(host)
        {
            let h = host.clone();
            host.side.spawn(async move {
                let now = (h.providers.unix_ms)();
                publish(&h, &p, SocialTopic::World, line.clone()).await;
                keep(&p, &SocialTopic::World, &line, &user, now).await;
            });
        }
        async move {
            if let Some(mut r) = kick_ready {
                let _ = tokio::time::timeout(KICK_READY, r.wait_for(|ok| *ok)).await;
            }
        }
    }

    /// Publishes a server news line on `mmo:world` (mmo.md §11.1) when the gate accepts it.
    /// Runs off the room loop on the side runtime.
    pub(crate) fn on_news(
        &self,
        host: &Arc<HostState>,
        content: &ContentDb,
        notice: NewsNotice,
    ) {
        let Some(p) = providers(host) else { return };
        let now = (host.providers.unix_ms)();
        let line = {
            let mut hub = self.hub();
            let Some((id, user_id, name)) = hub
                .members
                .get(&notice.character_id)
                .map(|m| (m.id.clone(), m.user_id.clone(), m.name.clone()))
            else {
                return;
            };
            let Some(text) = hub.news.accept(content, &notice, now) else {
                return;
            };
            (
                BusChat {
                    channel: ChatChannel::World,
                    from_character: id,
                    from: name,
                    guild_tag: NEWS_TAG.to_owned(),
                    text,
                    to: None,
                },
                user_id,
            )
        };
        let h = host.clone();
        host.side.spawn(async move {
            publish(&h, &p, SocialTopic::World, line.0.clone()).await;
            keep(&p, &SocialTopic::World, &line.0, &line.1, now).await;
        });
    }

    /// The party of a character here (`/v1/mmo/transfer` places dungeon instances by it).
    pub(crate) fn party_of(&self, character: &[u8; 16]) -> Option<String> {
        self.hub()
            .members
            .get(character)
            .and_then(|m| m.party.clone())
    }

    /// Party id, guild id and guild tag of every character here, for the roster (§11.6).
    pub(crate) fn marks(&self) -> Marks {
        let hub = self.hub();
        hub.members
            .iter()
            .map(|(id, m)| {
                let tag = m
                    .guild
                    .as_ref()
                    .and_then(|g| hub.guilds.get(g))
                    .map(|g| g.0.clone())
                    .unwrap_or_default();
                (*id, (m.party.clone(), m.guild.clone(), tag))
            })
            .collect()
    }

    /// The lease left the world (or its room closed): its topics go.
    pub(crate) fn left(&self, character: [u8; 16], epoch: u64) {
        let mut hub = self.hub();
        if hub
            .members
            .get(&character)
            .is_some_and(|m| m.epoch == epoch)
        {
            remove_member(&mut hub, &character);
        }
    }

    /// Every member of a closed room.
    pub(crate) fn closed(&self, instance: MatchId) {
        let mut hub = self.hub();
        let gone: Vec<[u8; 16]> = hub
            .members
            .iter()
            .filter(|(_, m)| m.instance == instance)
            .map(|(c, _)| *c)
            .collect();
        for c in gone {
            remove_member(&mut hub, &c);
        }
    }

    /// One message of `topic` (pump task).
    fn deliver(&self, host: &Arc<HostState>, topic: &SocialTopic, ev: SocialEvent) {
        match (topic, ev) {
            (SocialTopic::Kick(id), SocialEvent::Kick { reason }) => {
                let Some(c) = id_bytes(id) else { return };
                let mut by_room: HashMap<MatchId, (u64, u16)> = HashMap::new();
                for (epoch, instance, shard) in host.zones.leases_of(&c) {
                    let e = by_room.entry(instance).or_insert((epoch, shard));
                    e.0 = e.0.max(epoch);
                }
                if by_room.is_empty() {
                    return;
                }
                tracing::info!(character = %id, ?reason, "kick delivered");
                for (instance, (max_epoch, shard)) in by_room {
                    send_ctl(
                        host,
                        shard,
                        instance,
                        SocialCtl::Kick {
                            character_id: c,
                            max_epoch,
                            reason,
                        },
                    );
                }
            }
            (SocialTopic::Mail(id), SocialEvent::Mail(mail)) => {
                let Some(c) = id_bytes(id) else { return };
                let Some(content) = host.providers.zones.as_ref().map(|z| z.content) else {
                    return;
                };
                let Some(mail) = crate::zone::convert::mail_delivery_of(&mail, content) else {
                    // It stays unclaimed in Postgres and comes at the next entry.
                    tracing::warn!(character = %id, mail = %mail.id, "mail not deliverable to the sim");
                    return;
                };
                if let Some((_, instance, shard)) =
                    host.zones.leases_of(&c).into_iter().max_by_key(|l| l.0)
                {
                    send_ctl(
                        host,
                        shard,
                        instance,
                        SocialCtl::Mail {
                            character_id: c,
                            mail,
                        },
                    );
                }
            }
            (SocialTopic::Gm(id), SocialEvent::Teleport { x, z }) => {
                let Some(c) = id_bytes(id) else { return };
                if let Some((_, instance, shard)) =
                    host.zones.leases_of(&c).into_iter().max_by_key(|l| l.0)
                {
                    tracing::info!(character = %id, x, z, "gm teleport delivered");
                    send_ctl(
                        host,
                        shard,
                        instance,
                        SocialCtl::Teleport {
                            character_id: c,
                            x: x as f32,
                            z: z as f32,
                        },
                    );
                }
            }
            #[cfg(feature = "debug-tools")]
            (SocialTopic::Gm(id), SocialEvent::Debug(dto)) => {
                let Some(c) = id_bytes(id) else { return };
                let Some(op) = crate::debug::to_op(&dto) else {
                    tracing::warn!(character = %id, ?dto, "debug op rejected: bad name");
                    return;
                };
                let Some((_, instance, shard)) =
                    host.zones.leases_of(&c).into_iter().max_by_key(|l| l.0)
                else {
                    tracing::warn!(character = %id, ?dto, "debug op dropped: character not online");
                    return;
                };
                tracing::info!(character = %id, ?dto, "debug op delivered");
                send_ctl(
                    host,
                    shard,
                    instance,
                    SocialCtl::Debug {
                        character_id: c,
                        op,
                    },
                );
            }
            (
                SocialTopic::Party(_) | SocialTopic::Whisper(_),
                SocialEvent::Party {
                    party_id,
                    version,
                    members,
                },
            ) => self.party_changed(host, &party_id, version, &members),
            (
                SocialTopic::Guild(_) | SocialTopic::Whisper(_),
                SocialEvent::Guild {
                    guild_id,
                    version,
                    tag,
                    members,
                },
            ) => self.guild_changed(host, &guild_id, version, tag, &members),
            (SocialTopic::Whisper(id), SocialEvent::Invite) => self.invite_in(id),
            (SocialTopic::World, SocialEvent::Territory(t)) => {
                for (instance, shard) in host.zones.rooms_of(&t.zone_key, t.realm) {
                    send_ctl(
                        host,
                        shard,
                        instance,
                        SocialCtl::Territory { owner: t.owner },
                    );
                }
            }
            (topic, SocialEvent::Chat(c)) => self.chat_in(host, topic, &c),
            _ => {}
        }
    }

    /// An invite arrived for character `id`: a marker frame (a system line tagged [`INVITE_TAG`], no text) tells its
    /// session to read the social overview. The client does not show it.
    fn invite_in(&self, id: &str) {
        let marker = BusChat {
            channel: ChatChannel::System,
            from_character: String::new(),
            from: String::new(),
            guild_tag: INVITE_TAG.to_owned(),
            text: String::new(),
            to: None,
        };
        let Some(frame) = chat_frame(&marker) else {
            return;
        };
        let hub = self.hub();
        if let Some(m) = hub.members.values().find(|m| m.id == id)
            && let Some((_, tx)) = m.session.as_ref()
        {
            let _ = tx.try_send(frame);
        }
    }

    /// A chat line from the bus to the members it is for.
    fn chat_in(&self, host: &HostState, topic: &SocialTopic, c: &BusChat) {
        let Some(frame) = chat_frame(c) else { return };
        let hub = self.hub();
        let mut sent = 0u64;
        let mut dropped = 0u64;
        for m in hub.members.values() {
            let for_it = match topic {
                SocialTopic::Whisper(id) => m.id == *id,
                SocialTopic::Party(p) => m.party.as_ref() == Some(p),
                SocialTopic::Guild(g) => m.guild.as_ref() == Some(g),
                SocialTopic::ZoneChat(k) => m.zone_key == *k,
                SocialTopic::Faction(f) => m.faction == Some(*f),
                SocialTopic::World => true,
                SocialTopic::Kick(_) | SocialTopic::Mail(_) | SocialTopic::Gm(_) => false,
            };
            if !for_it {
                continue;
            }
            match m.session.as_ref().map(|(_, tx)| tx.try_send(frame.clone())) {
                Some(Ok(())) => sent += 1,
                Some(Err(_)) => dropped += 1,
                None => {}
            }
        }
        drop(hub);
        host.metrics
            .chat_delivered
            .fetch_add(sent, Ordering::Relaxed);
        host.metrics
            .chat_dropped
            .fetch_add(dropped, Ordering::Relaxed);
    }

    /// `PartyChanged` (§11.2): members here join or leave the party; older versions are
    /// ignored.
    fn party_changed(&self, host: &Arc<HostState>, pid: &str, version: i64, list: &[String]) {
        let mut out = Out::new();
        {
            let mut hub = self.hub();
            let hub = &mut *hub;
            if hub.parties.get(pid).is_some_and(|p| version <= p.version) {
                return;
            }
            let ids: Vec<[u8; 16]> = hub.members.keys().copied().collect();
            for c in ids {
                let Some(m) = hub.members.get(&c) else {
                    continue;
                };
                let listed = list.contains(&m.id);
                let has = m.party.as_deref() == Some(pid);
                let (entered, instance, old) = (m.entered, m.instance, m.party.clone());
                if has && !listed {
                    if let Some(m) = hub.members.get_mut(&c) {
                        m.party = None;
                    }
                    if entered {
                        release(hub, &SocialTopic::Party(pid.to_owned()));
                    }
                    out.push((
                        instance,
                        SocialCtl::Party {
                            character_id: c,
                            party: 0,
                        },
                    ));
                } else if !has && listed {
                    if let Some(old) = old
                        && entered
                    {
                        release(hub, &SocialTopic::Party(old));
                    }
                    if let Some(m) = hub.members.get_mut(&c) {
                        m.party = Some(pid.to_owned());
                    }
                    let local = party_local(hub, pid);
                    if entered {
                        acquire(hub, host, &SocialTopic::Party(pid.to_owned()));
                        out.push((
                            instance,
                            SocialCtl::Party {
                                character_id: c,
                                party: local,
                            },
                        ));
                    }
                }
            }
            forget_parties(hub);
            if let Some(p) = hub.parties.get_mut(pid) {
                p.version = version;
            }
        }
        send_all(host, out);
    }

    /// `GuildChanged` (§11.3): members here join or leave the guild; its tag for chat.
    fn guild_changed(
        &self,
        host: &Arc<HostState>,
        gid: &str,
        version: i64,
        tag: String,
        list: &[String],
    ) {
        let mut hub = self.hub();
        let hub = &mut *hub;
        if hub.guilds.get(gid).is_some_and(|g| version <= g.1) {
            return;
        }
        let ids: Vec<[u8; 16]> = hub.members.keys().copied().collect();
        let mut here = false;
        for c in ids {
            let Some(m) = hub.members.get(&c) else {
                continue;
            };
            let listed = list.contains(&m.id);
            let has = m.guild.as_deref() == Some(gid);
            let (entered, old) = (m.entered, m.guild.clone());
            here |= listed;
            if has && !listed {
                if let Some(m) = hub.members.get_mut(&c) {
                    m.guild = None;
                }
                if entered {
                    release(hub, &SocialTopic::Guild(gid.to_owned()));
                }
            } else if !has && listed {
                if let Some(old) = old
                    && entered
                {
                    release(hub, &SocialTopic::Guild(old));
                }
                if let Some(m) = hub.members.get_mut(&c) {
                    m.guild = Some(gid.to_owned());
                }
                if entered {
                    acquire(hub, host, &SocialTopic::Guild(gid.to_owned()));
                }
            }
        }
        if here {
            hub.guilds.insert(gid.to_owned(), (tag, version));
        } else {
            hub.guilds.remove(gid);
        }
    }

    /// A `ChatSend` of `session` (§11.1).
    async fn on_chat(&self, host: &Arc<HostState>, session: SessionId, msg: &[u8]) {
        let dropped = || {
            host.metrics.chat_dropped.fetch_add(1, Ordering::Relaxed);
        };
        let Some(p) = providers(host) else { return };
        let Ok(send) = decode_control::<ChatSend<'_>>(msg) else {
            return dropped();
        };
        if !send.channel.client_may_send() {
            return dropped();
        }
        // A shared location (issue 305) may come with no words, and leaves room for its token.
        let words = match send.loc {
            Some(_) if send.text.trim().is_empty() => Some(String::new()),
            Some(_) => {
                clean_text(send.text).filter(|s| s.len() <= CHAT_TEXT_BYTES - CHAT_SHARE_BYTES)
            }
            None => clean_text(send.text),
        };
        let Some(mut text) = words else {
            return dropped();
        };
        let now = (host.providers.unix_ms)();
        // A snapshot of the speaker (the lock is not held across an await).
        let who = {
            let mut hub = self.hub();
            let hub = &mut *hub;
            let Some(c) = hub.sessions.get(&session).copied() else {
                return dropped();
            };
            let Some(m) = hub.members.get_mut(&c) else {
                return dropped();
            };
            if send.channel == ChatChannel::Faction {
                if now.saturating_sub(m.last_faction_ms) < FACTION_EVERY_MS {
                    return dropped();
                }
                m.last_faction_ms = now;
            }
            if let Some(loc) = send.loc {
                if !share_due(m.last_share_ms, now) {
                    return dropped();
                }
                let Some(token) = share_token(&m.zone_key, loc) else {
                    return dropped();
                };
                m.last_share_ms = now;
                text.insert_str(0, &token);
            }
            let tag = m
                .guild
                .as_ref()
                .and_then(|g| hub.guilds.get(g))
                .map(|g| g.0.clone())
                .unwrap_or_default();
            (c, m.clone_view(), tag)
        };
        let (c, m, guild_tag) = who;
        match p.mutes.muted(&m.user_id).await {
            Ok(true) => return dropped(),
            Ok(false) => {}
            // Moderation works on reports too: a cache outage does not silence everyone.
            Err(e) => tracing::warn!(error = %e, "mute check failed"),
        }
        let line = BusChat {
            channel: send.channel,
            from_character: m.id.clone(),
            from: m.name.clone(),
            guild_tag,
            text,
            to: None,
        };
        let scope = match send.channel {
            ChatChannel::Say | ChatChannel::Yell => {
                let Some(shard) = host.zones.shard_of(m.instance) else {
                    return dropped();
                };
                let local = LocalChat {
                    channel: send.channel,
                    from_character: c,
                    from: InlineStr::new(&line.from),
                    guild_tag: InlineStr::new(&line.guild_tag),
                    text: InlineStr::new(&line.text),
                };
                let ok = host.shard_ctl(shard).is_some_and(|ctl| {
                    ctl.try_send(ShardCtl::Social {
                        instance: m.instance,
                        msg: SocialCtl::Chat(local),
                    })
                    .is_ok()
                });
                if !ok {
                    return dropped();
                }
                id_str(&m.instance.0)
            }
            ChatChannel::Whisper => {
                let Some(target) = send.target.map(|t| id_str(&t)) else {
                    return dropped();
                };
                if !presence_online(host, &target).await {
                    self.offline_answer(host, session, &target);
                    return;
                }
                let mut line = line.clone();
                line.to = Some(target.clone());
                publish(host, &p, SocialTopic::Whisper(target.clone()), line.clone()).await;
                self.log(&line, &target, now);
                return;
            }
            ChatChannel::Zone => {
                let topic = SocialTopic::ZoneChat(m.zone_key.clone());
                publish(host, &p, topic.clone(), line.clone()).await;
                keep(&p, &topic, &line, &m.user_id, now).await;
                m.zone_key.clone()
            }
            ChatChannel::Party | ChatChannel::Raid => {
                let Some(party) = m.party.clone() else {
                    return dropped();
                };
                let topic = SocialTopic::Party(party.clone());
                publish(host, &p, topic.clone(), line.clone()).await;
                keep(&p, &topic, &line, &m.user_id, now).await;
                party
            }
            ChatChannel::Guild => {
                let Some(guild) = m.guild.clone() else {
                    return dropped();
                };
                let topic = SocialTopic::Guild(guild.clone());
                publish(host, &p, topic.clone(), line.clone()).await;
                keep(&p, &topic, &line, &m.user_id, now).await;
                guild
            }
            ChatChannel::Faction => {
                let Some(house) = m.faction else {
                    return dropped();
                };
                publish(host, &p, SocialTopic::Faction(house), line.clone()).await;
                house.to_string()
            }
            ChatChannel::System | ChatChannel::World | ChatChannel::Offline => {
                return dropped();
            }
        };
        self.log(&line, &scope, now);
    }

    /// "Not online" for a whisper to `target`.
    fn offline_answer(&self, host: &HostState, session: SessionId, target: &str) {
        let line = BusChat {
            channel: ChatChannel::Offline,
            from_character: target.to_owned(),
            from: String::new(),
            guild_tag: String::new(),
            text: String::new(),
            to: None,
        };
        let Some(frame) = chat_frame(&line) else {
            return;
        };
        let hub = self.hub();
        let tx = hub
            .sessions
            .get(&session)
            .and_then(|c| hub.members.get(c))
            .and_then(|m| m.session.as_ref())
            .filter(|(s, _)| *s == session);
        if let Some((_, tx)) = tx
            && tx.try_send(frame).is_err()
        {
            host.metrics.chat_dropped.fetch_add(1, Ordering::Relaxed);
        }
    }

    fn log(&self, line: &BusChat, scope: &str, unix_ms: u64) {
        self.log
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(ChatLogLine {
                channel: line.channel,
                scope: scope.to_owned(),
                from_character: line.from_character.clone(),
                text: line.text.clone(),
                unix_ms,
            });
    }

    fn take_log(&self) -> Vec<ChatLogLine> {
        std::mem::take(&mut *self.log.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Topics this node holds (tests and diagnostics).
    #[cfg(test)]
    fn topic_count(&self) -> usize {
        self.hub().topics.len()
    }
}

/// What `on_chat` reads of a member.
struct MemberView {
    id: String,
    user_id: String,
    name: String,
    instance: MatchId,
    zone_key: String,
    party: Option<String>,
    guild: Option<String>,
    faction: Option<u8>,
}

impl Member {
    fn clone_view(&self) -> MemberView {
        MemberView {
            id: self.id.clone(),
            user_id: self.user_id.clone(),
            name: self.name.clone(),
            instance: self.instance,
            zone_key: self.zone_key.clone(),
            party: self.party.clone(),
            guild: self.guild.clone(),
            faction: self.faction,
        }
    }
}

/// A presence outage counts as online: the whisper is published (at most once anyway).
async fn presence_online(host: &HostState, character: &str) -> bool {
    let Some(z) = host.providers.zones.as_ref() else {
        return true;
    };
    z.presence.is_online(character).await.unwrap_or(true)
}

/// The World line of a hero coming online: the hero as the speaker, [`LOGIN_TAG`] as its tag
/// and its level as the text (the client words it), with the account it belongs to.
fn login_line(m: &Member) -> (BusChat, String) {
    let line = BusChat {
        channel: ChatChannel::World,
        from_character: m.id.clone(),
        from: m.name.clone(),
        guild_tag: LOGIN_TAG.to_owned(),
        text: m.level.to_string(),
        to: None,
    };
    (line, m.user_id.clone())
}

/// Keeps a public line for players who join later; a cache outage only loses history.
async fn keep(
    p: &SocialProviders,
    topic: &SocialTopic,
    line: &BusChat,
    from_user: &str,
    unix_ms: u64,
) {
    if let Err(e) = p.history.keep(topic, line, from_user, unix_ms).await {
        tracing::warn!(error = %e, ?topic, "chat history not kept");
    }
}

async fn publish(host: &HostState, p: &SocialProviders, topic: SocialTopic, line: BusChat) {
    if let Err(e) = p.bus.publish(&topic, &line).await {
        host.metrics.chat_dropped.fetch_add(1, Ordering::Relaxed);
        tracing::warn!(error = %e, ?topic, "chat publish failed");
    }
}

/// Takes one reference to `topic`, subscribing it on first use. The receiver turns true once
/// the subscription is live.
fn acquire(hub: &mut Hub, host: &Arc<HostState>, topic: &SocialTopic) -> watch::Receiver<bool> {
    if let Some(t) = hub.topics.get_mut(topic) {
        t.refs += 1;
        return t.ready.clone();
    }
    let (tx, rx) = watch::channel(false);
    let task = host
        .side
        .spawn(pump(host.clone(), topic.clone(), tx))
        .abort_handle();
    hub.topics.insert(
        topic.clone(),
        Topic {
            refs: 1,
            ready: rx.clone(),
            task,
        },
    );
    rx
}

fn release(hub: &mut Hub, topic: &SocialTopic) {
    let gone = match hub.topics.get_mut(topic) {
        Some(t) => {
            t.refs = t.refs.saturating_sub(1);
            t.refs == 0
        }
        None => false,
    };
    if gone && let Some(t) = hub.topics.remove(topic) {
        t.task.abort();
    }
}

fn remove_member(hub: &mut Hub, character: &[u8; 16]) {
    let Some(m) = hub.members.remove(character) else {
        return;
    };
    if let Some((s, _)) = &m.session {
        hub.sessions.remove(s);
    }
    if m.entered {
        for t in m.topics() {
            release(hub, &t);
        }
    }
    forget_parties(hub);
    let guilds: Vec<String> = hub.guilds.keys().cloned().collect();
    for g in guilds {
        if !hub.members.values().any(|m| m.guild.as_ref() == Some(&g)) {
            hub.guilds.remove(&g);
        }
    }
}

/// The local number of party `pid`, given on first use.
fn party_local(hub: &mut Hub, pid: &str) -> u16 {
    if let Some(p) = hub.parties.get(pid) {
        return p.local;
    }
    // 0 is "no party"; numbers in use are skipped after a wrap.
    let mut local = hub.next_party;
    loop {
        local = local.wrapping_add(1).max(1);
        if !hub.parties.values().any(|p| p.local == local) {
            break;
        }
    }
    hub.next_party = local;
    hub.parties.insert(
        pid.to_owned(),
        Party {
            local,
            version: i64::MIN,
        },
    );
    local
}

/// Parties with no member here are forgotten.
fn forget_parties(hub: &mut Hub) {
    let members = &hub.members;
    hub.parties
        .retain(|pid, _| members.values().any(|m| m.party.as_deref() == Some(pid)));
}

/// One topic's subscription for as long as the node holds it; a lost one is tried again.
async fn pump(host: Arc<HostState>, topic: SocialTopic, ready: watch::Sender<bool>) {
    let Some(p) = providers(&host) else { return };
    loop {
        match p.bus.subscribe(&topic).await {
            Ok(mut sub) => {
                let _ = ready.send(true);
                while let Some(ev) = sub.recv().await {
                    host.social.deliver(&host, &topic, ev);
                }
                let _ = ready.send(false);
                tracing::warn!(?topic, "social subscription ended, subscribing again");
            }
            Err(e) => tracing::warn!(error = %e, ?topic, "social subscribe failed"),
        }
        tokio::time::sleep(RESUBSCRIBE).await;
    }
}

fn send_all(host: &Arc<HostState>, out: Out) {
    for (instance, msg) in out {
        if let Some(shard) = host.zones.shard_of(instance) {
            send_ctl(host, shard, instance, msg);
        }
    }
}

/// `ShardCtl::Social`; a full shard queue is tried again for a while (kicks must arrive).
fn send_ctl(host: &Arc<HostState>, shard: u16, instance: MatchId, msg: SocialCtl) {
    let Some(ctl) = host.shard_ctl(shard).cloned() else {
        return;
    };
    let first = ctl.try_send(ShardCtl::Social { instance, msg });
    let Err(crossbeam_channel::TrySendError::Full(back)) = first else {
        return;
    };
    host.side.spawn(async move {
        let mut back = back;
        for _ in 0..CTL_RETRIES {
            tokio::time::sleep(CTL_RETRY).await;
            match ctl.try_send(back) {
                Ok(()) => return,
                Err(crossbeam_channel::TrySendError::Full(b)) => back = b,
                Err(_) => return,
            }
        }
        tracing::warn!(?msg, "social message lost: shard queue full");
    });
}

/// Every [`CHAT_LOG_EVERY`]: one `chat.log` batch of the lines since the last.
async fn flush_log(host: Arc<HostState>, p: SocialProviders, mut stop: watch::Receiver<bool>) {
    let mut every = tokio::time::interval(CHAT_LOG_EVERY);
    every.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        let last = tokio::select! {
            _ = every.tick() => false,
            _ = stop.changed() => *stop.borrow(),
        };
        let lines = host.social.take_log();
        if !lines.is_empty()
            && let Err(e) = p.log.append(&lines).await
        {
            tracing::warn!(error = %e, lines = lines.len(), "chat.log batch lost");
        }
        if last {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chat_text_is_normalised_and_bounded() {
        // NFC: e + combining acute becomes one character.
        assert_eq!(clean_text("cafe\u{301}").as_deref(), Some("caf\u{e9}"));
        assert_eq!(
            clean_text("  hi\u{7}\n there \t").as_deref(),
            Some("hi there")
        );
        assert_eq!(clean_text(" \u{0} "), None);
        let long: String = std::iter::repeat_n('a', CHAT_TEXT_CHARS + 1).collect();
        assert_eq!(clean_text(&long), None);
        let max: String = std::iter::repeat_n('\u{e9}', CHAT_TEXT_CHARS).collect();
        assert_eq!(
            clean_text(&max).map(|s| s.chars().count()),
            Some(CHAT_TEXT_CHARS)
        );
    }

    #[test]
    fn names_are_cut_at_a_character_boundary() {
        assert_eq!(cut("abc", 2), "ab");
        assert_eq!(cut("\u{e9}\u{e9}", 3), "\u{e9}");
    }

    #[test]
    fn party_numbers_skip_zero_and_those_in_use() {
        let mut hub = Hub {
            next_party: u16::MAX - 1,
            ..Hub::default()
        };
        assert_eq!(party_local(&mut hub, "a"), u16::MAX);
        assert_eq!(party_local(&mut hub, "b"), 1);
        assert_eq!(party_local(&mut hub, "a"), u16::MAX);
        let _ = SocialHub::default().topic_count();
    }
}
