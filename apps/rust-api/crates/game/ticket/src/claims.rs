use serde::{Deserialize, Serialize};

/// The match ticket (server.md §4.7).
pub const TICKET_VERSION: u8 = 1;
/// The ticket with a kind, a character and its lease epoch (mmo.md M12): zone rooms. A node
/// accepts both versions.
pub const TICKET_VERSION_V2: u8 = 2;
/// Largest ticket in bytes.
pub const TICKET_MAX: usize = 256;
/// How long a fresh ticket is valid.
pub const TICKET_EXPIRY_MS: u64 = 30_000;
/// Largest `server_id`.
pub const SERVER_ID_MAX: usize = 32;
/// The `slot` of a zone ticket: zone rooms place avatars themselves.
pub const ZONE_SLOT: u8 = 0xFF;
pub(crate) const DOMAIN: &[u8; 5] = b"rbgt1";
pub(crate) const HEADER: usize = 4;
pub(crate) const SIG_LEN: usize = 64;

/// What a verified ticket says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JoinClaims {
    pub match_id: [u8; 16],
    pub user_id: [u8; 16],
    pub slot: u8,
    pub exp_unix_ms: u64,
    /// `Some` for a zone ticket (v2, kind 1): `match_id` is then the zone instance id.
    pub zone: Option<ZoneClaims>,
}

/// The zone part of a v2 ticket (mmo.md M12, §4.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZoneClaims {
    pub character_id: [u8; 16],
    /// The node loads `mmo:char:<character_id>:<lease_epoch>`.
    pub lease_epoch: u64,
}

/// The kind byte of a v2 body.
pub const KIND_MATCH: u8 = 0;
pub const KIND_ZONE: u8 = 1;

/// The signed body of a v1 ticket (postcard).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TicketBody<'a> {
    pub match_id: [u8; 16],
    pub user_id: [u8; 16],
    pub slot: u8,
    #[serde(borrow)]
    pub server_id: &'a str,
    pub exp_unix_ms: u64,
    pub nonce: u64,
}

/// The signed body of a v2 ticket (postcard): v1's fields, then the kind, the character and the
/// lease epoch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TicketBodyV2<'a> {
    pub match_id: [u8; 16],
    pub user_id: [u8; 16],
    pub slot: u8,
    #[serde(borrow)]
    pub server_id: &'a str,
    pub exp_unix_ms: u64,
    pub nonce: u64,
    pub kind: u8,
    pub character_id: [u8; 16],
    pub lease_epoch: u64,
}

/// The signed message: `b"rbgt1" ‖ version ‖ kid ‖ body_len ‖ body`, into a stack buffer.
pub(crate) fn signed_message<'b>(
    head: &[u8],
    body: &[u8],
    buf: &'b mut [u8; TICKET_MAX],
) -> &'b [u8] {
    let n = DOMAIN.len() + head.len() + body.len();
    buf[..DOMAIN.len()].copy_from_slice(DOMAIN);
    buf[DOMAIN.len()..DOMAIN.len() + head.len()].copy_from_slice(head);
    buf[DOMAIN.len() + head.len()..n].copy_from_slice(body);
    &buf[..n]
}
