//! Zone rules without IO: refusals, the zone keys the API places (overworld, dungeon, raid, jail)
//! and the placement choice (mmo.md §6.4, §7).

mod errors;
mod place;
mod war;

pub use errors::ZonesError;
pub use place::{Candidate, pick};
use rb_game_ticket::mmo::{TRANSFER_TOKEN_BYTES, ZoneEntryDto, ZoneKey};
pub use war::{HOUSE_KEYS, SCORE_MAX, SETTLE_GRACE_S, cup_winner, winner};

/// Game mode ids of the zone rooms (mmo.md §6.1): overworld, dungeon, raid.
pub const ZONE_MODE: u16 = 5;
pub const DUNGEON_MODE: u16 = 6;
pub const RAID_MODE: u16 = 7;
pub const RIFT_MODE: u16 = 11;
/// `zone_instances.kind`.
pub const KIND_OVERWORLD: u8 = 0;
pub const KIND_DUNGEON: u8 = 1;
pub const KIND_RAID: u8 = 2;
pub const KIND_ARENA: u8 = 3;
/// The level an arena asks for (PvP opens at 20, §15.2).
pub const ARENA_MIN_LEVEL: u16 = 20;
pub const KIND_JAIL: u8 = 4;
pub const KIND_RIFT: u8 = 5;
pub const KIND_LAIR: u8 = 6;
pub const KIND_EVENT: u8 = 7;

/// The tier every rift instance is placed on, whatever tiers its party plays: one value, so
/// a party lands together, and not 1, so no rift owns zone state. The node sets the tier a
/// rift plays on from `rifts.json` (§14.3).
pub const RIFT_PLACEMENT_TIER: u8 = 3;

/// The instance whose world flags and counters are saved (§5.4): channel 1 of world tier 1.
/// The game node applies the same rule (`rb_game_host`).
pub const fn owns_zone_state(channel: u16, tier: u8) -> bool {
    channel == 1 && tier == 1
}
/// Where a character with no valid zone goes (`rb_mod_characters` starter zone).
pub const START_ZONE: &str = "ow:0:0";
/// Placement fills an instance the node has not published yet up to this (2/3 of the zone
/// mode's hard cap of 120, as the node's soft cap).
pub const DEFAULT_SOFT_CAP: u32 = 80;
/// The same for a dungeon (a party of 5) and a raid (20) instance.
pub const DUNGEON_SOFT_CAP: u32 = 5;
pub const RAID_SOFT_CAP: u32 = 20;
/// The default region of new instances (as matchmaking).
pub const DEFAULT_REGION: &str = "local";
/// A live row the node never published is taken as gone after this long.
pub const UNSEEN_GONE_S: i64 = 20;
/// How long `/enter` waits for another live character of the account to leave (§4.3 step 2).
pub const KICK_WAIT_MS: u64 = 3_000;

/// What placement needs to know about a zone key (§5.1, §6.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZoneClass {
    pub kind: u8,
    pub mode: u16,
    pub soft_cap: u32,
}

/// The rift level of a rift key (`zone_instances.rift_level`; 0: a normal rift).
pub fn rift_level_of(key: &str) -> Option<u8> {
    match ZoneKey::parse(key)? {
        ZoneKey::Rift { level, .. } => Some(level),
        _ => None,
    }
}

/// The class of a key this API places, `None` for any other key.
pub fn class_of(key: &str) -> Option<ZoneClass> {
    let (kind, mode, soft_cap) = match ZoneKey::parse(key)? {
        ZoneKey::Overworld { .. } => (KIND_OVERWORLD, ZONE_MODE, DEFAULT_SOFT_CAP),
        ZoneKey::Dungeon { raid: false, .. } => (KIND_DUNGEON, DUNGEON_MODE, DUNGEON_SOFT_CAP),
        ZoneKey::Dungeon { raid: true, .. } => (KIND_RAID, RAID_MODE, RAID_SOFT_CAP),
        ZoneKey::Event { max_players, .. } => {
            let cap = u32::from(max_players.clamp(1, 20));
            let mode = if cap <= DUNGEON_SOFT_CAP {
                DUNGEON_MODE
            } else {
                RAID_MODE
            };
            (KIND_EVENT, mode, cap)
        }
        // The jail reuses dungeon mode 6 (P27): instances of five, as many as it takes.
        ZoneKey::Jail => (KIND_JAIL, DUNGEON_MODE, DUNGEON_SOFT_CAP),
        // Matchmaking makes arena rooms; placement never does.
        ZoneKey::Arena { .. } => return None,
        // A boss lair takes a party or a raid group (§5.2).
        ZoneKey::Lair { .. } => (KIND_LAIR, RAID_MODE, RAID_SOFT_CAP),
        ZoneKey::Rift { .. } => (KIND_RIFT, RIFT_MODE, DUNGEON_SOFT_CAP),
    };
    Some(ZoneClass {
        kind,
        mode,
        soft_cap,
    })
}

/// Where `/enter` puts a character saved in `saved`, and where in it: an overworld zone as
/// saved (`None`: the saved position); a dungeon or raid at the door of its overworld site
/// (an instance belongs to its party and does not outlive it, §7.1); an event instance, a
/// boss lair or a rift at the
/// waystone of its overworld zone; the jail at its entrance (P27); any other key at the start
/// zone's waystone.
pub fn enter_target(saved: &str) -> (String, Option<ZoneEntryDto>) {
    match ZoneKey::parse(saved) {
        Some(ZoneKey::Overworld { .. }) => (saved.to_owned(), None),
        Some(ZoneKey::Dungeon { zx, zz, site, .. }) => (
            ZoneKey::Overworld { zx, zz }.to_string(),
            Some(ZoneEntryDto::Door { site }),
        ),
        Some(
            ZoneKey::Event { zx, zz, .. }
            | ZoneKey::Lair { zx, zz, .. }
            | ZoneKey::Rift { zx, zz, .. },
        ) => (
            ZoneKey::Overworld { zx, zz }.to_string(),
            Some(ZoneEntryDto::Waystone),
        ),
        // A sentence outlives the session (mmo.md §15.6): back into the jail's entrance.
        Some(ZoneKey::Jail) => (saved.to_owned(), Some(ZoneEntryDto::Start)),
        // Never saved: an arena room saves nothing.
        Some(ZoneKey::Arena { .. }) => (START_ZONE.to_owned(), Some(ZoneEntryDto::Waystone)),
        None => (START_ZONE.to_owned(), Some(ZoneEntryDto::Waystone)),
    }
}

/// A transfer token: [`TRANSFER_TOKEN_BYTES`] lowercase hex chars.
pub fn valid_token(t: &str) -> bool {
    t.len() == TRANSFER_TOKEN_BYTES
        && t.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The most affixes one dungeon key carries (§14.2).
const KEY_AFFIX_MAX: usize = 3;

/// The key affixes of a transfer into `zone_key`: only a dungeon or raid takes a key, of one
/// to [`KEY_AFFIX_MAX`] content keys. Anything else is no key.
pub fn key_affixes_of<'a>(zone_key: &str, keys: &'a [String]) -> &'a [String] {
    let dungeon = matches!(ZoneKey::parse(zone_key), Some(ZoneKey::Dungeon { .. }));
    let ok = keys.len() <= KEY_AFFIX_MAX
        && keys.iter().all(|k| {
            (1..=32).contains(&k.len()) && k.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
        });
    if dungeon && ok { keys } else { &[] }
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
        assert_eq!(class_of("ow:-2:7").map(|c| c.mode), Some(ZONE_MODE));
        assert_eq!(class_of("dg:0:0:3:1").map(|c| c.kind), Some(KIND_DUNGEON));
        assert_eq!(
            class_of("rd:1:0:2:0").map(|c| c.soft_cap),
            Some(RAID_SOFT_CAP)
        );
        assert_eq!(
            class_of("lr:0:0:2:30000").map(|c| (c.kind, c.mode)),
            Some((KIND_LAIR, RAID_MODE))
        );
        assert_eq!(
            class_of("rf:0:0:12:30000").map(|c| (c.kind, c.mode, c.soft_cap)),
            Some((KIND_RIFT, RIFT_MODE, DUNGEON_SOFT_CAP))
        );
        assert_eq!(rift_level_of("rf:0:0:12:30000"), Some(12));
        assert_eq!(rift_level_of("lr:0:0:2:30000"), None);
        assert_eq!(
            enter_target("rf:3:1:0:7"),
            ("ow:3:1".to_owned(), Some(ZoneEntryDto::Waystone))
        );
        assert_eq!(class_of("ow:1"), None);
        assert_eq!(class_of("dg:crypt:1"), None);
        assert_eq!(enter_target("ow:3:1"), ("ow:3:1".to_owned(), None));
        assert_eq!(
            enter_target("dg:3:1:4:0"),
            ("ow:3:1".to_owned(), Some(ZoneEntryDto::Door { site: 4 }))
        );
        assert_eq!(
            enter_target("raid:old"),
            (START_ZONE.to_owned(), Some(ZoneEntryDto::Waystone))
        );
        assert!(valid_token(&"0a".repeat(16)));
        assert!(!valid_token(&"0A".repeat(16)));
        assert!(!valid_token("0a"));
        assert_eq!(tier_of(0), 1);
        assert_eq!(tier_of(9), 4);
        assert!(valid_region("eu-1"));
        assert!(!valid_region("EU"));
    }
}
