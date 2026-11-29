//! The zone client in the browser behind wasm-bindgen (docs/specs/client.md §7, mmo.md §9.4):
//! `ZoneSim` (the predicted zone sim fed by a zone room) and `ZoneChunks` (terrain). JS reads and
//! writes wasm memory through the `*_ptr` addresses; no `unsafe` here, the pointers are plain
//! pointer-to-int casts.

// SoA packing indexes several parallel arrays with one entity index.
#![allow(clippy::needless_range_loop)]

#[cfg(feature = "parity")]
mod parity;
mod statics;
#[cfg(feature = "zone")]
mod zone;
#[cfg(all(feature = "zone", feature = "net"))]
mod zone_net;

use rb_sim_contract::{Command, Event, Layout, registry};
use wasm_bindgen::prelude::*;

#[cfg(feature = "parity")]
pub use parity::{parity_zone_trace, zone_rules_trace};
pub use statics::STATIC_BYTES;
#[cfg(feature = "zone")]
pub use zone::ZoneChunks;
#[cfg(all(feature = "zone", feature = "net"))]
pub use zone_net::{
    ZONE_EVENT_WORDS, ZONE_INBOX_BYTES, ZONE_INFO_WORDS, ZONE_OWNER_WORDS, ZoneSim,
};

/// Commands JS may stage per `push_inputs` call (the input ring's size).
pub const INPUT_STAGE: u32 = 256;
#[cfg_attr(not(all(feature = "zone", feature = "net")), allow(dead_code))]
const CMD_WORDS: usize = Command::WORDS as usize;
#[cfg_attr(not(all(feature = "zone", feature = "net")), allow(dead_code))]
const EVENT_WORDS: usize = Event::WORDS as usize;

/// Camera rect in world units, margin included.
#[derive(Clone, Copy, Debug)]
pub struct CullRect {
    pub cx: f32,
    pub cy: f32,
    pub half_w: f32,
    pub half_h: f32,
}

impl CullRect {
    #[inline]
    #[cfg_attr(not(all(feature = "zone", feature = "net")), allow(dead_code))]
    pub(crate) fn contains(&self, x: f32, y: f32) -> bool {
        (x - self.cx).abs() <= self.half_w && (y - self.cy).abs() <= self.half_h
    }
}

#[cfg_attr(not(feature = "zone"), allow(dead_code))]
fn ptr<T>(v: &[T]) -> u32 {
    v.as_ptr() as usize as u32
}

#[wasm_bindgen]
pub fn contract_version() -> u32 {
    registry::RENDER_CONTRACT_VERSION
}

#[wasm_bindgen]
pub fn contract_fingerprint_lo() -> u32 {
    registry::fingerprint_lo()
}

#[wasm_bindgen]
pub fn contract_fingerprint_hi() -> u32 {
    registry::fingerprint_hi()
}

#[wasm_bindgen]
pub fn wasm_memory() -> JsValue {
    wasm_bindgen::memory()
}

#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
}
