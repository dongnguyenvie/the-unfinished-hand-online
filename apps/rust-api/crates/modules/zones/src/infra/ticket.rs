//! The ticket key (`MATCHMAKING_TICKET_KEY`, shared with matchmaking): v2 zone tickets.

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use rb_game_ticket::{JoinClaims, TicketSigner, ZONE_SLOT, ZoneClaims};
use uuid::Uuid;

use crate::app::ZoneTicketMinter;

pub struct Ed25519ZoneMinter(TicketSigner);

impl Ed25519ZoneMinter {
    /// From the base64 32-byte seed of `MATCHMAKING_TICKET_KEY`.
    pub fn from_base64_seed(kid: u8, seed_b64: &str) -> Result<Self, String> {
        let raw = STANDARD
            .decode(seed_b64.trim())
            .map_err(|e| format!("MATCHMAKING_TICKET_KEY: {e}"))?;
        let seed: [u8; 32] = raw
            .try_into()
            .map_err(|_| "MATCHMAKING_TICKET_KEY: expected 32 bytes".to_owned())?;
        Ok(Self::from_seed(kid, &seed))
    }

    pub fn from_seed(kid: u8, seed: &[u8; 32]) -> Self {
        Self(TicketSigner::from_seed(kid, seed))
    }
}

impl ZoneTicketMinter for Ed25519ZoneMinter {
    fn mint(
        &self,
        instance: Uuid,
        user: Uuid,
        character: Uuid,
        epoch: u64,
        server_id: &str,
        exp_unix_ms: u64,
    ) -> String {
        let claims = JoinClaims {
            match_id: *instance.as_bytes(),
            user_id: *user.as_bytes(),
            slot: ZONE_SLOT,
            exp_unix_ms,
            zone: Some(ZoneClaims {
                character_id: *character.as_bytes(),
                lease_epoch: epoch,
            }),
        };
        URL_SAFE_NO_PAD.encode(self.0.sign(&claims, server_id, rand::random()))
    }
}
