//! WebSocket transport and per-connection sessions (`docs/specs/server.md` §5.5). Tokio, no
//! threads, no JSON, no HTTP crates. Talks to rooms only through `Admission` and the queues it
//! hands back.

mod admission;
mod limits;
mod session;
mod transport;
mod ws;

pub use admission::{Admission, Admitted, CloseReason, SocialLink};
pub use limits::{SessionConfig, TokenBucket};
pub use rb_sim_netcode::{MatchId, SessionId};
pub use session::serve;
pub use transport::{ConnRx, ConnTx, Connection, DatagramTx, Listener, NetError};
pub use ws::{WsConfig, WsConn, WsListener};

/// The input ring between a session and its room (§5.5).
pub const INPUT_RING: usize = 64;
/// Room → session frames in flight.
pub const OUTBOX_DEPTH: usize = 4;
/// Room → session frames in flight for a zone session. A zone tick sends a client up to 5
/// frames when steady and 7 while it joins (delta, entity info, events, owner state, gear,
/// dialogue, action results; `rb_game_room` `tests/zone_crowd.rs`), so the match depth of 4
/// dropped frames within a single tick under load (mmo T2, `docs/performance.md`). 16 leaves
/// about two ticks of slack for the writer task; a client that stays behind is still kicked
/// after `kick_after_drop_ticks`.
pub const ZONE_OUTBOX_DEPTH: usize = 16;
/// Social bus → session chat frames in flight (mmo.md §11.1).
pub const SOCIAL_DEPTH: usize = 32;
/// `ChatSend` lines of all sessions waiting for the node.
pub const CHAT_QUEUE: usize = 1024;
