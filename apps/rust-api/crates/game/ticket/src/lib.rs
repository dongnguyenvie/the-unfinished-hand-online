//! The join ticket (`docs/specs/server.md` §4.7): Ed25519-signed claims the API mints and a game
//! node verifies, plus the directory DTOs both sides read from Redis (§4.8, D9) and the MMO
//! character and save DTOs ([`mmo`], `docs/specs/mmo.md` M12). No async, no JSON library, no
//! clock: time is passed in.

mod claims;
pub mod directory;
pub mod mmo;
#[cfg(feature = "sign")]
mod sign;
mod verify;

pub use claims::{
    JoinClaims, KIND_MATCH, KIND_ZONE, SERVER_ID_MAX, TICKET_EXPIRY_MS, TICKET_MAX, TICKET_VERSION,
    TICKET_VERSION_V2, TicketBody, TicketBodyV2, ZONE_SLOT, ZoneClaims,
};
#[cfg(feature = "sign")]
pub use sign::TicketSigner;
pub use verify::{MAX_KEYS, TicketError, TicketVerifier};
