//! The matchmaking modes and the game mode each one starts (`rb_game_app::modes`): the zone
//! PvP arenas (mmo.md §15.8). Every queue is human-only and forms a full match.

/// One queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mode {
    /// The API name (`POST /v1/matchmaking/requests { mode }`).
    pub name: &'static str,
    /// The game mode id the room is built with.
    pub id: u16,
    /// Players in a full match.
    pub size: u8,
    /// Players per side of an arena queue (mmo.md §15.8): its match is a zone room that the
    /// players enter with a character (`/v1/mmo/arena/enter`). 0: not an arena.
    pub team_size: u8,
}

pub const MODES: &[Mode] = &[
    Mode {
        name: "arena1",
        id: 8,
        size: 2,
        // Ranked: only humans, in the order they queued; odd slots are side 1.
        team_size: 1,
    },
    Mode {
        name: "arena2",
        id: 9,
        size: 4,
        // Ranked: only humans, in the order they queued; odd slots are side 1.
        team_size: 2,
    },
    Mode {
        name: "arena3",
        id: 10,
        size: 6,
        // Ranked: only humans, in the order they queued; odd slots are side 1.
        team_size: 3,
    },
];

/// Game mode ids of zone rooms (mmo.md §6.1: 5 `zone`, 6 `dungeon`, 7 `raid`, 11 `rift`).
/// `rb_mod_zones` places them; no queue may start one. The arena modes 8–10 are zone rooms
/// too, but matchmaking modes (`arena1`..`arena3` in [`MODES`], §15.8).
pub const ZONE_GAME_MODES: &[u16] = &[5, 6, 7, 11];

/// The mode of `name`.
pub fn mode(name: &str) -> Option<&'static Mode> {
    MODES.iter().find(|m| m.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_queue_starts_a_zone_room() {
        for m in MODES {
            assert!(!ZONE_GAME_MODES.contains(&m.id), "{}", m.name);
        }
    }
}
