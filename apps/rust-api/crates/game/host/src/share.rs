//! Shared locations in chat (issue 305, mmo.md §11.1): a `ChatSend` with a `loc` becomes a line
//! whose text starts with a token the node writes,
//! `\u{2}loc:<zx>:<zz>:<x>:<z>:<instance>\u{3}`, then the player's words.
//!
//! - The **zone** is never the client's: it is the overworld cell of the sender's own session
//!   (`ZoneKey`). A dungeon, rift, lair or event instance names the cell its door stands in and
//!   sets `instance`; the jail and the arena share nothing.
//! - The **point** is clamped into that cell, so a token never points outside the zone the hero
//!   is in (or, from an instance, the zone of its door).
//! - **Rate**: one share per [`SHARE_EVERY_MS`] per character, on top of the chat rate.
//!
//! The token is structured, so each reader's client words it in its own language. It is a
//! one-time snapshot: nothing follows the hero afterwards.

use std::fmt::Write as _;

use rb_game_ticket::mmo::ZoneKey;
use rb_sim_netcode::{CHAT_SHARE_BYTES, CHAT_SHARE_CLOSE, CHAT_SHARE_OPEN, ChatLoc};
use rb_sim_world::zone::terrain::ZoneTerrain;

/// One share per this many ms per character.
pub(crate) const SHARE_EVERY_MS: u64 = 10_000;

/// A share at `now` is allowed when the last one (`last`, 0: never) is old enough.
pub(crate) fn share_due(last: u64, now: u64) -> bool {
    last == 0 || now.saturating_sub(last) >= SHARE_EVERY_MS
}

/// The token for a share by a hero in zone `zone_key` at `loc`; `None` where nothing can be
/// shared (the jail, the arena, a key that does not parse).
pub(crate) fn share_token(zone_key: &str, loc: ChatLoc) -> Option<String> {
    let (zx, zz, instance) = match ZoneKey::parse(zone_key)? {
        ZoneKey::Overworld { zx, zz } => (zx, zz, false),
        ZoneKey::Dungeon { zx, zz, .. }
        | ZoneKey::Rift { zx, zz, .. }
        | ZoneKey::Lair { zx, zz, .. }
        | ZoneKey::Event { zx, zz, .. } => (zx, zz, true),
        ZoneKey::Jail | ZoneKey::Arena { .. } => return None,
    };
    let (x0, z0, x1, z1) = ZoneTerrain::zone_bounds(zx, zz);
    let x = loc.x.clamp(x0, x1 - 1);
    let z = loc.z.clamp(z0, z1 - 1);
    let mut s = String::with_capacity(CHAT_SHARE_BYTES);
    s.push(CHAT_SHARE_OPEN);
    let _ = write!(s, "loc:{zx}:{zz}:{x}:{z}:{}", u8::from(instance));
    s.push(CHAT_SHARE_CLOSE);
    debug_assert!(s.len() <= CHAT_SHARE_BYTES);
    Some(s)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    const fn at(x: i32, z: i32) -> ChatLoc {
        ChatLoc { x, z }
    }

    #[test]
    fn an_overworld_share_keeps_its_point() {
        assert_eq!(
            share_token("ow:0:-1", at(120, -1069)).unwrap(),
            "\u{2}loc:0:-1:120:-1069:0\u{3}"
        );
    }

    #[test]
    fn a_point_outside_the_zone_is_clamped_into_it() {
        // Zone (1, 0) spans x 512..1536, z -512..512.
        assert_eq!(
            share_token("ow:1:0", at(-90_000, 90_000)).unwrap(),
            "\u{2}loc:1:0:512:511:0\u{3}"
        );
        assert_eq!(
            share_token("ow:1:0", at(i32::MAX, i32::MIN)).unwrap(),
            "\u{2}loc:1:0:1535:-512:0\u{3}"
        );
    }

    #[test]
    fn an_instance_names_its_door_zone() {
        assert_eq!(
            share_token("dg:2:-1:3:1", at(2100, -1000)).unwrap(),
            "\u{2}loc:2:-1:2100:-1000:1\u{3}"
        );
        assert!(
            share_token("rf:0:0:4:77", at(0, 0))
                .unwrap()
                .ends_with(":1\u{3}")
        );
        assert!(
            share_token("lr:0:0:2:9", at(0, 0))
                .unwrap()
                .ends_with(":1\u{3}")
        );
    }

    #[test]
    fn the_jail_the_arena_and_bad_keys_share_nothing() {
        assert_eq!(share_token("jail", at(0, 0)), None);
        assert_eq!(share_token("ar:2", at(0, 0)), None);
        assert_eq!(share_token("", at(0, 0)), None);
        assert_eq!(share_token("ow:x:0", at(0, 0)), None);
    }

    #[test]
    fn the_longest_token_fits_its_room() {
        // A cell far past any real world, at its far corner.
        let far = share_token("dg:-99999:-99999:9:9", at(i32::MIN, i32::MIN)).unwrap();
        assert!(far.len() <= CHAT_SHARE_BYTES, "{far}");
    }

    #[test]
    fn one_share_per_ten_seconds() {
        assert!(share_due(0, 5));
        assert!(!share_due(1_000, 1_000 + SHARE_EVERY_MS - 1));
        assert!(share_due(1_000, 1_000 + SHARE_EVERY_MS));
        // A clock that went back does not lock the player out for long: it waits out the rest.
        assert!(!share_due(50_000, 40_000));
    }
}
