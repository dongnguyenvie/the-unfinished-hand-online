//! The matchmaking modes and the game mode each one starts (`rb_game_app::modes`).

use std::time::Duration;

/// One queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mode {
    /// The API name (`POST /v1/matchmaking/requests { mode }`).
    pub name: &'static str,
    /// The game mode id the room is built with.
    pub id: u16,
    /// Players in a full match.
    pub size: u8,
    /// The fewest players a match forms with (see [`Mode::fill_wait`]).
    pub min_players: u8,
    /// The slots the matched players leave empty are bots for the whole match (D11).
    pub fill_bots: bool,
    /// A drop-in room (`docs/specs/open-room.md`): no queue, `enqueue` hands out a free slot of
    /// a shared live match at once (`app/join_open.rs`).
    pub open: bool,
    /// Refused in production.
    pub dev_only: bool,
    /// Players per side of an arena queue (mmo.md §15.8): its match is a zone room that the
    /// players enter with a character (`/v1/mmo/arena/enter`). 0: not an arena.
    pub team_size: u8,
}

pub const MODES: &[Mode] = &[
    Mode {
        name: "arena8",
        id: 1,
        size: 8,
        // Alone after the fill wait: the room fills up with bots. Everyone queued by then shares it.
        min_players: 1,
        fill_bots: true,
        open: false,
        dev_only: false,
        team_size: 0,
    },
    Mode {
        name: "duel-dev",
        id: 2,
        size: 2,
        min_players: 2,
        fill_bots: false,
        open: false,
        dev_only: true,
        team_size: 0,
    },
    Mode {
        name: "arena8-sync",
        id: 3,
        size: 8,
        // Alone after the fill wait: the room fills up with bots. Everyone queued by then shares it.
        min_players: 1,
        fill_bots: true,
        open: false,
        dev_only: false,
        team_size: 0,
    },
    Mode {
        name: "open",
        id: 4,
        size: 8,
        // Never queued: the slots of a match nobody holds are bots, a player takes one over.
        min_players: 1,
        fill_bots: true,
        open: true,
        dev_only: false,
        team_size: 0,
    },
    Mode {
        name: "arena1",
        id: 8,
        size: 2,
        // Ranked: only humans, in the order they queued; odd slots are side 1.
        min_players: 2,
        fill_bots: false,
        open: false,
        dev_only: false,
        team_size: 1,
    },
    Mode {
        name: "arena2",
        id: 9,
        size: 4,
        // Ranked: only humans, in the order they queued; odd slots are side 1.
        min_players: 4,
        fill_bots: false,
        open: false,
        dev_only: false,
        team_size: 2,
    },
    Mode {
        name: "arena3",
        id: 10,
        size: 6,
        // Ranked: only humans, in the order they queued; odd slots are side 1.
        min_players: 6,
        fill_bots: false,
        open: false,
        dev_only: false,
        team_size: 3,
    },
];

/// Game mode ids of zone rooms (mmo.md §6.1: 5 `zone`, 6 `dungeon`, 7 `raid`, 11 `rift`).
/// `rb_mod_zones` places them; no queue may start one. The arena modes 8–10 are zone rooms
/// too, but matchmaking modes (`arena1`..`arena3` in [`MODES`], §15.8).
pub const ZONE_GAME_MODES: &[u16] = &[5, 6, 7, 11];

/// The mode of `name`, if this environment serves it.
pub fn mode(name: &str, production: bool) -> Option<&'static Mode> {
    MODES
        .iter()
        .find(|m| m.name == name && !(production && m.dev_only))
}

impl Mode {
    /// How long the oldest request waits before a match forms with fewer than `size` players:
    /// `bot_fill` (`MATCHMAKING_FILL_WAIT_MS`) in a mode that fills with bots, so friends who
    /// queue together share the room; zero in a human-only mode.
    pub fn fill_wait(&self, bot_fill: Duration) -> Duration {
        if self.fill_bots {
            bot_fill
        } else {
            Duration::ZERO
        }
    }

    /// The bot slots of a match of `players` humans in slots `0..players` (bit i: slot i).
    pub fn bot_mask(&self, players: usize) -> u8 {
        if !self.fill_bots {
            return 0;
        }
        let all = |n: usize| if n >= 8 { u8::MAX } else { (1u8 << n) - 1 };
        all(usize::from(self.size)) & !all(players)
    }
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
