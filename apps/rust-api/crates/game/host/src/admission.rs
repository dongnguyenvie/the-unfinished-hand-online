//! `HostAdmission` (§5.6 steps 1–6), on the io runtime.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use rb_game_net::{Admission, Admitted, CloseReason};
use rb_game_shard::ShardCtl;
use rb_sim_netcode::zone::{ZONE_PROTO_VERSION, zone_fingerprint};
use rb_sim_netcode::{Hello, MatchId, Reject, RejectCode, SessionId, decode_control};

use crate::router::{Lookup, Route};
use crate::state::HostState;

pub struct HostAdmission {
    pub(crate) host: Arc<HostState>,
    pub(crate) sessions: Mutex<HashMap<SessionId, Seat>>,
}

/// Where a session plays.
pub(crate) struct Seat {
    pub instance: MatchId,
    pub shard: u16,
}

pub(crate) fn reject(code: RejectCode) -> Reject {
    let retry_after_ms = match code {
        RejectCode::Busy => 1000,
        RejectCode::Draining => 2000,
        _ => 0,
    };
    Reject {
        code,
        retry_after_ms,
    }
}

impl HostAdmission {
    pub(crate) fn new(host: Arc<HostState>) -> Self {
        Self {
            host,
            sessions: Mutex::new(HashMap::new()),
        }
    }

    pub(crate) async fn route(&self, id: MatchId) -> Result<Route, RejectCode> {
        let h = &self.host;
        let cell = match h.router.lookup(id) {
            Lookup::Ended => return Err(RejectCode::MatchEnded),
            Lookup::Cell(c) => c,
        };
        if let Some(r) = cell.get() {
            return Ok(r.clone());
        }
        let r = cell.get_or_try_init(|| self.create(id)).await.cloned();
        if r.is_err() {
            h.router.forget_uninit(id);
        }
        r
    }

    /// First join of an instance on this node: directory lookup, then `create_zone`.
    async fn create(&self, id: MatchId) -> Result<Route, RejectCode> {
        let h = self.host.clone();
        if h.draining.get() {
            return Err(RejectCode::Draining);
        }
        let spec = match h.providers.directory.match_spec(&id).await {
            Ok(Some(s)) => s,
            Ok(None) => return Err(RejectCode::MatchNotFound),
            Err(e) => {
                tracing::warn!(error = %e, "directory lookup failed");
                return Err(RejectCode::Internal);
            }
        };
        if spec.server_id != h.server_id {
            return Err(RejectCode::WrongServer);
        }
        if spec.zone.is_none() {
            // Not a zone instance: the arena shooter's matches are gone.
            return Err(RejectCode::MatchNotFound);
        }
        self.create_zone(spec).await
    }

    async fn admit_inner(&self, hello: &[u8]) -> Result<Admitted, RejectCode> {
        let h = &self.host;
        let started = Instant::now();
        let hello = decode_control::<Hello<'_>>(hello).map_err(|_| RejectCode::ProtoMismatch)?;
        // A zone client speaks the zone protocol (mmo.md §9.1); its fingerprint covers the
        // content bundle, so a node with other content refuses it here.
        let zone_proto = hello.proto == ZONE_PROTO_VERSION;
        if zone_proto {
            let hash = h.providers.zones.as_ref().map(|z| z.content_hash);
            if hash.map(zone_fingerprint) != Some(hello.fingerprint) {
                return Err(RejectCode::FingerprintMismatch);
            }
        } else {
            return Err(RejectCode::ProtoMismatch);
        }
        let claims = h
            .providers
            .verifier
            .verify(hello.ticket, (h.providers.unix_ms)())?;
        let id = MatchId(claims.match_id);
        if h.draining.get() && !h.router.is_live(id) {
            return Err(RejectCode::Draining);
        }
        match claims.zone {
            Some(zone) => self.admit_zone(id, claims.user_id, zone, started).await,
            None => Err(RejectCode::ProtoMismatch),
        }
    }
}

impl Admission for HostAdmission {
    async fn admit(&self, hello: &[u8], peer: SocketAddr) -> Result<Admitted, Reject> {
        match self.admit_inner(hello).await {
            Ok(a) => Ok(a),
            Err(code) => {
                tracing::debug!(%peer, code = code.name(), "join rejected");
                Err(reject(code))
            }
        }
    }

    fn rejected(&self, r: &Reject) {
        self.host.metrics.reject(r.code);
    }

    fn closed(&self, session: SessionId, why: CloseReason) {
        let entry = self
            .sessions
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&session);
        let Some(seat) = entry else {
            return;
        };
        self.host.metrics.sessions.fetch_sub(1, Ordering::Relaxed);
        self.host.social.session_closed(session);
        tracing::debug!(session = session.0, ?why, "session closed");
        let Seat { instance, shard } = seat;
        let msg = ShardCtl::LeaveZone { instance, session };
        if let Some(ctl) = self.host.shard_ctl(shard) {
            let _ = ctl.try_send(msg);
        }
    }
}
