//! The 15-byte header of a delta message (§4.6), shared by the zone delta (`zone::delta`): bit-packed
//! entity records follow it.

/// tag · tick · ack_input_tick · lead_100us · own_id · count.
pub const DELTA_HEADER: usize = 15;
/// `DeltaHeader.own_id` of a client without an own entity.
pub const NO_OWN_ID: u16 = 0xFFFF;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeltaHeader {
    pub tick: u32,
    pub ack_input_tick: u32,
    pub lead_100us: i16,
    pub own_id: u16,
    /// Written when the delta is finished.
    pub count: u16,
}
