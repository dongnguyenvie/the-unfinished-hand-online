//! The game mode table (§5.7). The mode worlds have no decorations, no bots and nobody connected
//! (D11); players enter through `Join` system commands. The bots of a match come from its spec
//! (`MatchSpec::bots`, set by matchmaking for `arena8`, `arena8-sync` and `open`) and are spawned in
//! the room's world of tick 0 (`RoomConfig::with_bots`); `duel` matches have none.
//!
//! Zone modes (mmo.md §6.1, ids 5..=11) run a `ZoneRoom`: state sync at 20 Hz, `slots` is the
//! hard cap, the zone world comes from `rb_sim_netcode::online_zone`. `rb_mod_zones` places
//! them, except the arena modes 8–10 (`arena1`..`arena3`, P28, §15.8): those are matchmaking
//! modes, and a match's players enter through `POST /v1/mmo/arena/enter`.

use rb_game_room::{ModeSpec, RoomKind};
use rb_sim_netcode::NetMode;
use rb_sim_world::WorldConfig;

const fn world(tick_hz: u32) -> WorldConfig {
    WorldConfig {
        seed: 0,
        tick_hz,
        deco_count: 0,
        projectile_cap: 256,
        bot_mask: 0,
        connected_mask: 0,
    }
}

pub static MODES: &[ModeSpec] = &[
    ModeSpec {
        id: 1,
        name: "arena8",
        kind: RoomKind::Match,
        net: NetMode::Relay,
        world: world(60),
        slots: 8,
        match_ticks: 60 * 60 * 5,
        byte_budget: 0,
        view_radius_cells: 0,
        open: false,
    },
    ModeSpec {
        id: 2,
        name: "duel",
        kind: RoomKind::Match,
        net: NetMode::Relay,
        world: world(60),
        slots: 2,
        match_ticks: 60 * 60 * 3,
        byte_budget: 0,
        view_radius_cells: 0,
        open: false,
    },
    ModeSpec {
        id: 3,
        name: "arena8-sync",
        kind: RoomKind::Match,
        net: NetMode::StateSync,
        world: world(30),
        slots: 8,
        match_ticks: 30 * 60 * 5,
        byte_budget: 600,
        view_radius_cells: 24,
        open: false,
    },
    // The drop-in room (docs/specs/open-room.md): 8 bots at tick 0 (the API writes `bots: 0xFF`),
    // a session takes a bot slot over, a slot a human leaves goes back to a bot. 30 min, then the
    // match ends like any other and the clients ask for an open room again.
    ModeSpec {
        id: 4,
        name: "open",
        kind: RoomKind::Match,
        net: NetMode::Relay,
        world: world(60),
        slots: 8,
        match_ticks: 60 * 60 * 30,
        byte_budget: 0,
        view_radius_cells: 0,
        open: true,
    },
    ModeSpec {
        id: 5,
        name: "zone",
        kind: RoomKind::Zone,
        net: NetMode::StateSync,
        world: world(20),
        slots: 120,
        match_ticks: 0,
        byte_budget: 800,
        view_radius_cells: 8,
        open: false,
    },
    ModeSpec {
        id: 6,
        name: "dungeon",
        kind: RoomKind::Zone,
        net: NetMode::StateSync,
        world: world(20),
        slots: 5,
        match_ticks: 0,
        byte_budget: 800,
        view_radius_cells: 8,
        open: false,
    },
    ModeSpec {
        id: 7,
        name: "raid",
        kind: RoomKind::Zone,
        net: NetMode::StateSync,
        world: world(20),
        slots: 20,
        match_ticks: 0,
        byte_budget: 800,
        view_radius_cells: 8,
        open: false,
    },
    ModeSpec {
        id: 8,
        name: "arena1",
        kind: RoomKind::Zone,
        net: NetMode::StateSync,
        world: world(20),
        slots: 2,
        match_ticks: 0,
        byte_budget: 800,
        view_radius_cells: 8,
        open: false,
    },
    ModeSpec {
        id: 9,
        name: "arena2",
        kind: RoomKind::Zone,
        net: NetMode::StateSync,
        world: world(20),
        slots: 4,
        match_ticks: 0,
        byte_budget: 800,
        view_radius_cells: 8,
        open: false,
    },
    ModeSpec {
        id: 10,
        name: "arena3",
        kind: RoomKind::Zone,
        net: NetMode::StateSync,
        world: world(20),
        slots: 6,
        match_ticks: 0,
        byte_budget: 800,
        view_radius_cells: 8,
        open: false,
    },
    ModeSpec {
        id: 11,
        name: "rift",
        kind: RoomKind::Zone,
        net: NetMode::StateSync,
        world: world(20),
        slots: 5,
        match_ticks: 0,
        byte_budget: 800,
        view_radius_cells: 8,
        open: false,
    },
];

pub fn mode(id: u16) -> Option<&'static ModeSpec> {
    MODES.iter().find(|m| m.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every zone row matches `online_zone` (tick, hard cap) and every match row `online_world`.
    #[test]
    fn rows_match_netcode() {
        for m in MODES {
            match m.kind {
                RoomKind::Match => {
                    assert!(rb_sim_netcode::online_zone(m.id).is_none(), "{}", m.name);
                    let w = rb_sim_netcode::online_world(m.id);
                    assert_eq!(w.map(|w| w.tick_hz), Some(m.world.tick_hz), "{}", m.name);
                    assert!(m.slots <= 8, "{}", m.name);
                }
                RoomKind::Zone => {
                    assert!(rb_sim_netcode::online_world(m.id).is_none(), "{}", m.name);
                    let z = rb_sim_netcode::online_zone(m.id);
                    assert_eq!(z.map(|z| u32::from(z.tick_hz)), Some(m.world.tick_hz));
                    assert_eq!(z.map(|z| z.max_avatars), Some(u16::from(m.slots)));
                    assert_eq!(m.net, NetMode::StateSync, "{}", m.name);
                }
            }
        }
    }
}
