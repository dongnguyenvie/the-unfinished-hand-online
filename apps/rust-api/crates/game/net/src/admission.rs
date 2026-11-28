use std::future::Future;
use std::net::SocketAddr;
use std::sync::Arc;

use bytes::Bytes;
use rb_sim_netcode::{Inbound, Reject, SessionId, TickTimeline};

/// What a session gets once its Hello is accepted.
pub struct Admitted {
    pub session: SessionId,
    pub input: rtrb::Producer<Inbound>,
    pub outbox: tokio::sync::mpsc::Receiver<Bytes>,
    pub timeline: Arc<TickTimeline>,
    /// Zone sessions (mmo.md §11.1): the social queue and the way out for `ChatSend`.
    pub social: Option<SocialLink>,
}

/// A zone session's chat path, beside the room's outbox.
pub struct SocialLink {
    /// Chat frames from the node's social bus: a second queue the writer selects on
    /// ([`SOCIAL_DEPTH`](crate::SOCIAL_DEPTH)); the node drops chat when it is full.
    pub rx: tokio::sync::mpsc::Receiver<Bytes>,
    /// `ChatSend` messages past the session's chat rate, for the node to check and route. A
    /// full queue drops the line.
    pub chat: tokio::sync::mpsc::Sender<(SessionId, Bytes)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseReason {
    /// The client sent `Leave` or closed the socket.
    ClientLeft,
    /// The room dropped the outbox (match over, kicked, replaced).
    RoomClosed,
    Idle,
    Protocol,
    WriteTimeout,
    Io,
    Shutdown,
}

pub trait Admission: Send + Sync + 'static {
    /// Verifies the Hello, finds or creates the room, enqueues the join. `Err` → the Reject is
    /// sent and the socket closed.
    fn admit(
        &self,
        hello: &[u8],
        peer: SocketAddr,
    ) -> impl Future<Output = Result<Admitted, Reject>> + Send;
    fn closed(&self, session: SessionId, why: CloseReason);
    /// A message was rejected (metrics); default no-op.
    fn rejected(&self, _r: &Reject) {}
}
