//! Zone rules without IO: refusals, the zone keys P9 places and the placement choice (mmo.md
//! §6.4).

mod errors;
mod place;

pub use errors::ZonesError;
pub use place::{Candidate, pick};

/// Game mode id of an overworld zone room (mmo.md §6.1).
pub const ZONE_MODE: u16 = 5;
/// `zone_instances.kind` of an overworld zone.
pub const KIND_OVERWORLD: u8 = 0;
/// Where a character with no valid zone goes (`rb_mod_characters` starter zone).
pub const START_ZONE: &str = "ow:0:0";
/// Placement fills an instance the node has not published yet up to this (2/3 of the zone
/// mode's hard cap of 120, as the node's soft cap).
pub const DEFAULT_SOFT_CAP: u32 = 80;
/// The default region of new instances (as matchmaking).
pub const DEFAULT_REGION: &str = "local";
/// A live row the node never published is taken as gone after this long.
pub const UNSEEN_GONE_S: i64 = 20;
/// How long `/enter` waits for another live character of the account to leave (§4.3 step 2).
pub const KICK_WAIT_MS: u64 = 3_000;

/// Is `key` an overworld zone key `ow:<zx>:<zz>`? P9 places overworld zones only; dungeon,
/// raid and arena keys come with P12.
pub fn is_overworld(key: &str) -> bool {
    let mut parts = key.split(':');
    parts.next() == Some("ow")
        && parts.next().is_some_and(|x| x.parse::<i32>().is_ok())
        && parts.next().is_some_and(|z| z.parse::<i32>().is_ok())
        && parts.next().is_none()
}

/// The zone a character enters: its saved zone when P9 can place it, else the start zone.
pub fn target_zone(saved: &str) -> &str {
    if is_overworld(saved) {
        saved
    } else {
        START_ZONE
    }
}

/// World tier 1..=4 from the saved value (0 is a fresh character: tier 1).
pub fn tier_of(saved: u8) -> u8 {
    saved.clamp(1, 4)
}

/// A valid region: 1..32 chars `[a-z0-9-]`.
pub fn valid_region(r: &str) -> bool {
    (1..=32).contains(&r.len())
        && r.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zone_keys() {
        assert!(is_overworld("ow:0:0"));
        assert!(is_overworld("ow:-2:7"));
        assert!(!is_overworld("ow:1"));
        assert!(!is_overworld("ow:1:2:3"));
        assert!(!is_overworld("dg:crypt:1"));
        assert_eq!(target_zone("dg:crypt:1"), START_ZONE);
        assert_eq!(target_zone("ow:3:1"), "ow:3:1");
        assert_eq!(tier_of(0), 1);
        assert_eq!(tier_of(9), 4);
        assert!(valid_region("eu-1"));
        assert!(!valid_region("EU"));
    }
}
