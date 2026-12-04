//! Message tags and the postcard control messages (§4.1, §4.2). Postcard enum discriminants are
//! varints in declaration order: append only, never reorder.

use serde::{Deserialize, Serialize};

use crate::error::{DecodeError, EncodeError};

/// Byte 0 of every message.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MsgTag {
    Hello = 0x01,
    Welcome = 0x02,
    Reject = 0x03,
    Ping = 0x04,
    Pong = 0x05,
    Leave = 0x06,
    Kick = 0x07,
    ResyncRequest = 0x08,
    StateChunk = 0x09,
    MatchEvent = 0x0A,
    /// S→C chat line (mmo.md §9.1, §11.1).
    Chat = 0x0B,
    /// C→S chat line.
    ChatSend = 0x0C,
    // Zone modes (proto 2, `docs/specs/mmo.md` §9.1).
    ZoneWelcome = 0x0D,
    Dialogue = 0x0E,
    ActionResult = 0x0F,
    ZoneTransfer = 0x10,
    Action = 0x11,
    Input = 0x40,
    Relay = 0x41,
    StateDelta = 0x42,
    ZoneDelta = 0x43,
    EntityInfo = 0x44,
    ZoneEvents = 0x45,
    OwnerState = 0x46,
    /// S→C bag, gear, stock, counts and progress (P29, `zone::gear`).
    OwnerGear = 0x47,
    /// S→C the quests done and open to take (`zone::journal`).
    Journal = 0x48,
    /// S→C the achievements and the collection book (`zone::book`).
    Book = 0x49,
}

impl MsgTag {
    pub fn from_u8(b: u8) -> Option<Self> {
        Some(match b {
            0x01 => Self::Hello,
            0x02 => Self::Welcome,
            0x03 => Self::Reject,
            0x04 => Self::Ping,
            0x05 => Self::Pong,
            0x06 => Self::Leave,
            0x07 => Self::Kick,
            0x08 => Self::ResyncRequest,
            0x09 => Self::StateChunk,
            0x0A => Self::MatchEvent,
            0x0B => Self::Chat,
            0x0C => Self::ChatSend,
            0x0D => Self::ZoneWelcome,
            0x0E => Self::Dialogue,
            0x0F => Self::ActionResult,
            0x10 => Self::ZoneTransfer,
            0x11 => Self::Action,
            0x40 => Self::Input,
            0x41 => Self::Relay,
            0x42 => Self::StateDelta,
            0x43 => Self::ZoneDelta,
            0x44 => Self::EntityInfo,
            0x45 => Self::ZoneEvents,
            0x46 => Self::OwnerState,
            0x47 => Self::OwnerGear,
            0x48 => Self::Journal,
            0x49 => Self::Book,
            _ => return None,
        })
    }

    /// The largest message of this tag, tag byte included (§4.1). The session checks it before
    /// decoding.
    pub const fn max_size(self) -> usize {
        match self {
            Self::Hello => 1024,
            Self::Welcome => 512,
            Self::Reject => 32,
            Self::Ping => 16,
            Self::Pong => 32,
            Self::Leave => 8,
            Self::Kick => 16,
            Self::ResyncRequest => 32,
            // The arena's full-state chunk (8 KiB); the tag stays on the wire.
            Self::StateChunk => 8 * 1024 + 32,
            Self::MatchEvent => 128,
            Self::Chat => crate::chat::CHAT_MAX,
            Self::ChatSend => crate::chat::CHAT_SEND_MAX,
            Self::Input => crate::input::INPUT_HEADER + 8 * crate::input::MAX_REDUNDANCY,
            // The arena's relay frame (16 ticks of 72 bytes); the tag stays on the wire.
            Self::Relay => 25 + 16 * 72,
            Self::StateDelta => 4096,
            Self::ZoneWelcome => 256,
            Self::Dialogue => 64,
            Self::ActionResult => 16,
            Self::ZoneTransfer => 256,
            Self::Action => 128,
            Self::ZoneDelta => crate::zone::ZONE_DELTA_MAX,
            Self::EntityInfo => crate::zone::ENTITY_INFO_MAX,
            Self::ZoneEvents => crate::zone::ZONE_EVENTS_MAX,
            Self::OwnerState => crate::zone::OWNER_STATE_MAX,
            Self::OwnerGear => crate::zone::GEAR_MAX,
            Self::Journal => crate::zone::JOURNAL_MAX,
            Self::Book => crate::zone::BOOK_MAX,
        }
    }
}

/// The tag of a message, or `BadTag` (empty or unknown).
pub fn peek_tag(msg: &[u8]) -> Result<MsgTag, DecodeError> {
    msg.first()
        .copied()
        .and_then(MsgTag::from_u8)
        .ok_or(DecodeError::BadTag)
}

/// A postcard control message and its tag.
pub trait Control {
    const TAG: MsgTag;
}

/// Writes the tag and the postcard body into `out`. No allocation.
pub fn encode_control<T: Control + Serialize>(
    msg: &T,
    out: &mut [u8],
) -> Result<usize, EncodeError> {
    let (head, body) = out.split_first_mut().ok_or(EncodeError::Overflow)?;
    *head = T::TAG as u8;
    let used = postcard::to_slice(msg, body).map_err(|_| EncodeError::Overflow)?;
    Ok(1 + used.len())
}

/// Checks the tag and size, then decodes the body (borrowing from `msg`).
pub fn decode_control<'a, T: Control + Deserialize<'a>>(msg: &'a [u8]) -> Result<T, DecodeError> {
    if msg.len() > T::TAG.max_size() {
        return Err(DecodeError::BadLength);
    }
    match msg.split_first() {
        Some((&tag, body)) if tag == T::TAG as u8 => {
            postcard::from_bytes(body).map_err(|_| DecodeError::Postcard)
        }
        Some(_) => Err(DecodeError::BadTag),
        None => Err(DecodeError::Truncated),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hello<'a> {
    pub proto: u16,
    pub fingerprint: u64,
    #[serde(borrow)]
    pub ticket: &'a [u8],
    pub resume_tick: Option<u32>,
    pub build: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum NetMode {
    #[default]
    Relay,
    StateSync,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RosterEntry {
    pub slot: u8,
    pub user_id: [u8; 16],
    pub connected: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Welcome {
    pub proto: u16,
    pub session: u64,
    pub slot: u8,
    pub mode: NetMode,
    pub tick_hz: u16,
    /// Room tick at send time.
    pub server_tick: u32,
    /// The StateChunk sequence that follows is the state after this tick.
    pub state_tick: u32,
    pub state_len: u32,
    pub seed: u64,
    /// The mode id.
    pub world_cfg: u16,
    pub input_redundancy: u8,
    pub max_predict: u8,
    pub hash_every: u16,
    pub roster_len: u8,
    pub roster: [RosterEntry; 8],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RejectCode {
    ProtoMismatch,
    FingerprintMismatch,
    BadTicket,
    TicketExpired,
    WrongServer,
    MatchNotFound,
    MatchEnded,
    SlotTaken,
    Draining,
    Busy,
    RateLimited,
    Internal,
}

impl RejectCode {
    /// Lower-case name, for metrics labels and logs.
    pub const fn name(self) -> &'static str {
        match self {
            Self::ProtoMismatch => "proto_mismatch",
            Self::FingerprintMismatch => "fingerprint_mismatch",
            Self::BadTicket => "bad_ticket",
            Self::TicketExpired => "ticket_expired",
            Self::WrongServer => "wrong_server",
            Self::MatchNotFound => "match_not_found",
            Self::MatchEnded => "match_ended",
            Self::SlotTaken => "slot_taken",
            Self::Draining => "draining",
            Self::Busy => "busy",
            Self::RateLimited => "rate_limited",
            Self::Internal => "internal",
        }
    }

    pub const ALL: [RejectCode; 12] = [
        Self::ProtoMismatch,
        Self::FingerprintMismatch,
        Self::BadTicket,
        Self::TicketExpired,
        Self::WrongServer,
        Self::MatchNotFound,
        Self::MatchEnded,
        Self::SlotTaken,
        Self::Draining,
        Self::Busy,
        Self::RateLimited,
        Self::Internal,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reject {
    pub code: RejectCode,
    pub retry_after_ms: u32,
}

/// Client clock, wraps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ping {
    pub client_us: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pong {
    pub client_us: u32,
    /// Room tick × 256 at reply time.
    pub server_tick_q8: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Leave {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum KickReason {
    SlowConsumer,
    Replaced,
    Idle,
    Protocol,
    RateLimited,
    MatchEnded,
    RoomFailed,
    ServerShutdown,
    /// A sanction (ban) or a GM ended the session (mmo.md §11.5).
    Banned,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kick {
    pub reason: KickReason,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResyncReason {
    Desync,
    Gap,
    Decode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResyncRequest {
    pub reason: ResyncReason,
    pub tick: u32,
    pub client_hash: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StateChunk<'a> {
    pub state_tick: u32,
    pub total_len: u32,
    pub offset: u32,
    #[serde(borrow)]
    pub bytes: &'a [u8],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MatchEvent {
    PlayerConnected {
        slot: u8,
    },
    PlayerDisconnected {
        slot: u8,
    },
    /// `scores` are kills.
    Ended {
        tick: u32,
        winner: Option<u8>,
        scores: [u32; 8],
    },
}

macro_rules! control {
    ($($t:ty => $tag:ident),* $(,)?) => {
        $(impl Control for $t { const TAG: MsgTag = MsgTag::$tag; })*
    };
}
control!(
    Welcome => Welcome,
    Reject => Reject,
    Ping => Ping,
    Pong => Pong,
    Leave => Leave,
    Kick => Kick,
    ResyncRequest => ResyncRequest,
    MatchEvent => MatchEvent,
);
impl Control for Hello<'_> {
    const TAG: MsgTag = MsgTag::Hello;
}
impl Control for StateChunk<'_> {
    const TAG: MsgTag = MsgTag::StateChunk;
}
