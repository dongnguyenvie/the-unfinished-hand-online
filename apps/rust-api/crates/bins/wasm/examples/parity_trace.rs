//! The native side of `scripts/check-rules-parity.mjs`: prints the zone rules trace of the
//! `content.bin` at the given path.

use std::io::Write as _;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("usage: parity_trace <content.bin>")?;
    let trace = rb_bin_wasm::zone_rules_trace(&std::fs::read(path)?)?;
    std::io::stdout().write_all(trace.as_bytes())?;
    Ok(())
}
