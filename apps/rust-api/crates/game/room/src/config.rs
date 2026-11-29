use rb_sim_netcode::NetMode;

/// A zone game mode (the table lives in `rb_game_app::modes`; mmo.md §6.1). Its world comes from
/// `rb_sim_netcode::online_zone`.
#[derive(Clone, Copy, Debug)]
pub struct ModeSpec {
    pub id: u16,
    pub name: &'static str,
    /// Always `StateSync` (the `Welcome` carries it).
    pub net: NetMode,
    pub tick_hz: u32,
    /// The hard cap of a zone room (≤ 128).
    pub slots: u8,
    /// State sync (C12): bytes per client per tick and view radius.
    pub byte_budget: u32,
    pub view_radius_cells: u16,
}
