//! The road gates of the overworld zone `ow:<zx>:<zz>` as JSON, for the debug kit's
//! `transfer` flow (`scripts/e2e/flows/transfer.mjs`): the web client does not expose them, and
//! they come from the default world seed (the one the server runs), so the flow must not copy their coordinates.

use std::io::Write as _;

use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let usage = "usage: zone_gates <zx> <zz>";
    let mut args = std::env::args().skip(1);
    let zx: i32 = args.next().ok_or(usage)?.parse()?;
    let zz: i32 = args.next().ok_or(usage)?.parse()?;
    let terrain = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, zx, zz);
    let gates: Vec<String> = terrain
        .gates()
        .iter()
        .map(|g| {
            format!(
                r#"{{"side":"{:?}","x":{},"z":{},"radius":{},"zx":{},"zz":{}}}"#,
                g.side, g.x, g.z, g.radius, g.target_zx, g.target_zz
            )
        })
        .collect();
    writeln!(std::io::stdout(), "[{}]", gates.join(","))?;
    Ok(())
}
