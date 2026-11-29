use rb_sim_netcode::{Inbound, SessionId};

use crate::outbox::Outbox;

/// A session's endpoints, moved out of the room on disconnect so the shard never drops them (D1).
pub struct SessionParts {
    pub session: SessionId,
    pub input: rtrb::Consumer<Inbound>,
    pub outbox: Box<dyn Outbox>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Link {
    /// Never joined, or left the world.
    Empty,
    Connected,
    Disconnected {
        since: u32,
    },
}
