use ed25519_dalek::{Signer, SigningKey};

use crate::claims::{
    HEADER, JoinClaims, KIND_ZONE, SERVER_ID_MAX, SIG_LEN, TICKET_MAX, TICKET_VERSION,
    TICKET_VERSION_V2, TicketBody, TicketBodyV2, signed_message,
};

pub struct TicketSigner {
    kid: u8,
    key: SigningKey,
}

impl TicketSigner {
    pub fn from_seed(kid: u8, seed: &[u8; 32]) -> Self {
        Self {
            kid,
            key: SigningKey::from_bytes(seed),
        }
    }

    pub fn kid(&self) -> u8 {
        self.kid
    }

    pub fn public_key(&self) -> [u8; 32] {
        self.key.verifying_key().to_bytes()
    }

    /// The ticket bytes (≤ 256). `server_id` longer than 32 bytes is cut at a char boundary.
    /// A match ticket (`zone: None`) is version 1, byte for byte as before; a zone ticket is
    /// version 2 (mmo.md M12).
    pub fn sign(&self, c: &JoinClaims, server_id: &str, nonce: u64) -> Vec<u8> {
        let mut cut = server_id.len().min(SERVER_ID_MAX);
        while !server_id.is_char_boundary(cut) {
            cut -= 1;
        }
        let server_id = &server_id[..cut];
        let mut out = vec![0u8; TICKET_MAX];
        // The largest v2 body (32-byte id, max varints) is about 120 bytes: it always fits.
        let room = &mut out[HEADER..TICKET_MAX - SIG_LEN];
        let (version, written) = match c.zone {
            None => {
                let body = TicketBody {
                    match_id: c.match_id,
                    user_id: c.user_id,
                    slot: c.slot,
                    server_id,
                    exp_unix_ms: c.exp_unix_ms,
                    nonce,
                };
                (
                    TICKET_VERSION,
                    postcard::to_slice(&body, room).map(|b| b.len()),
                )
            }
            Some(z) => {
                let body = TicketBodyV2 {
                    match_id: c.match_id,
                    user_id: c.user_id,
                    slot: c.slot,
                    server_id,
                    exp_unix_ms: c.exp_unix_ms,
                    nonce,
                    kind: KIND_ZONE,
                    character_id: z.character_id,
                    lease_epoch: z.lease_epoch,
                };
                (
                    TICKET_VERSION_V2,
                    postcard::to_slice(&body, room).map(|b| b.len()),
                )
            }
        };
        let body_len = written.unwrap_or(0);
        out[0] = version;
        out[1] = self.kid;
        out[2..4].copy_from_slice(&(body_len as u16).to_le_bytes());
        let mut buf = [0u8; TICKET_MAX];
        let msg = signed_message(&out[..HEADER], &out[HEADER..HEADER + body_len], &mut buf);
        let sig = self.key.sign(msg).to_bytes();
        let end = HEADER + body_len;
        out[end..end + SIG_LEN].copy_from_slice(&sig);
        out.truncate(end + SIG_LEN);
        out
    }
}
