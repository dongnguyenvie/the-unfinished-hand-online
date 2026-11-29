//! The game mode table (§5.7): every mode is a zone mode (mmo.md §6.1, ids 5..=11). A
//! `ZoneRoom` runs it: state sync at 20 Hz, `slots` is the hard cap, the zone world comes from
//! `rb_sim_netcode::online_zone`. `rb_mod_zones` places them, except the arena modes 8–10
//! (`arena1`..`arena3`, P28, §15.8): those are matchmaking modes, and a match's players enter
//! through `POST /v1/mmo/arena/enter`. Ids 1–4 were the arena shooter's (removed).

use rb_game_room::ModeSpec;
use rb_sim_netcode::NetMode;

pub static MODES: &[ModeSpec] = &[
    ModeSpec {
        id: 5,
        name: "zone",
        net: NetMode::StateSync,
        tick_hz: 20,
        slots: 120,
        byte_budget: 800,
        view_radius_cells: 8,
    },
    ModeSpec {
        id: 6,
        name: "dungeon",
        net: NetMode::StateSync,
        tick_hz: 20,
        slots: 5,
        byte_budget: 800,
        view_radius_cells: 8,
    },
    ModeSpec {
        id: 7,
        name: "raid",
        net: NetMode::StateSync,
        tick_hz: 20,
        slots: 20,
        byte_budget: 800,
        view_radius_cells: 8,
    },
    ModeSpec {
        id: 8,
        name: "arena1",
        net: NetMode::StateSync,
        tick_hz: 20,
        slots: 2,
        byte_budget: 800,
        view_radius_cells: 8,
    },
    ModeSpec {
        id: 9,
        name: "arena2",
        net: NetMode::StateSync,
        tick_hz: 20,
        slots: 4,
        byte_budget: 800,
        view_radius_cells: 8,
    },
    ModeSpec {
        id: 10,
        name: "arena3",
        net: NetMode::StateSync,
        tick_hz: 20,
        slots: 6,
        byte_budget: 800,
        view_radius_cells: 8,
    },
    ModeSpec {
        id: 11,
        name: "rift",
        net: NetMode::StateSync,
        tick_hz: 20,
        slots: 5,
        byte_budget: 800,
        view_radius_cells: 8,
    },
];

pub fn mode(id: u16) -> Option<&'static ModeSpec> {
    MODES.iter().find(|m| m.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every row matches `online_zone` (tick, hard cap).
    #[test]
    fn rows_match_netcode() {
        for m in MODES {
            let z = rb_sim_netcode::online_zone(m.id);
            assert_eq!(
                z.map(|z| u32::from(z.tick_hz)),
                Some(m.tick_hz),
                "{}",
                m.name
            );
            assert_eq!(z.map(|z| z.max_avatars), Some(u16::from(m.slots)));
            assert_eq!(m.net, NetMode::StateSync, "{}", m.name);
        }
    }
}
