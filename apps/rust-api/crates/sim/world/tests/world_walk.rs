//! Every fixed overworld area can be walked to from Hearthmere's town, through gates only.
//!
//! `quest_areas` checks an area against the ground reachable from *any* gate of its zone. That
//! missed gates standing on an islet cut off by water: the area was reachable from one gate, but a
//! player arriving through the other side never got there (m6_09 "Not Him" across the sea from
//! Hearthmere West). This test walks the world as a player does: land pieces of each zone are nodes,
//! a gate joins the piece it stands on to the piece the player arrives on in the next zone. The client's
//! auto-walk plans with the same pieces: the test also keeps its table (`zone-land.ts`) in step.

#![allow(clippy::expect_used)]

use std::collections::{BTreeMap, VecDeque};
use std::sync::LazyLock;

use rb_sim_content::world::AreaShape;
use rb_sim_content::{Content, ContentDb};
use rb_sim_math::{len2, sqrt};
use rb_sim_world::zone::NONE;
use rb_sim_world::zone::ZoneEntry;
use rb_sim_world::zone::systems::zones::{GATE_INSET, entry_point, walkable_near};
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, GateSide, ZoneTerrain};

static CONTENT: LazyLock<Content> = LazyLock::new(|| {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../../content/gen/content.bin"
    );
    let bytes =
        std::fs::read(path).expect("content/gen/content.bin missing; run `pnpm generate` first");
    Content::decode(&bytes).expect("valid content.bin")
});

fn db() -> &'static ContentDb {
    &CONTENT.db
}

const N: i32 = 1024;
/// A gate or arrival point belongs to the land piece of a walkable cell this close.
const NEAR: i32 = 4;
/// At least this share of a fixed area must stand on ground reached from Hearthmere.
const MIN_SHARE: f32 = 0.5;

/// One overworld zone: its terrain and the land piece of every one-metre cell (0: not walkable).
struct Zone {
    t: ZoneTerrain,
    x0: i32,
    z0: i32,
    piece: Vec<u32>,
}

impl Zone {
    fn new(zx: i32, zz: i32) -> Self {
        let t = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, zx, zz);
        let (x0, z0, _, _) = ZoneTerrain::zone_bounds(zx, zz);
        let walk =
            |a: i32, b: i32| t.is_walkable(x0 as f32 + a as f32 + 0.5, z0 as f32 + b as f32 + 0.5);
        let mut piece = vec![0u32; (N * N) as usize];
        let mut next = 0u32;
        let mut q = VecDeque::new();
        for b in 0..N {
            for a in 0..N {
                if piece[(b * N + a) as usize] != 0 || !walk(a, b) {
                    continue;
                }
                next += 1;
                piece[(b * N + a) as usize] = next;
                q.push_back((a, b));
                while let Some((a, b)) = q.pop_front() {
                    for (na, nb) in [(a + 1, b), (a - 1, b), (a, b + 1), (a, b - 1)] {
                        if (0..N).contains(&na)
                            && (0..N).contains(&nb)
                            && piece[(nb * N + na) as usize] == 0
                            && walk(na, nb)
                        {
                            piece[(nb * N + na) as usize] = next;
                            q.push_back((na, nb));
                        }
                    }
                }
            }
        }
        Self { t, x0, z0, piece }
    }

    /// The land piece at or next to world point `(x, z)`, if any.
    fn piece_at(&self, x: f32, z: f32) -> Option<u32> {
        let (ca, cb) = (x.floor() as i32 - self.x0, z.floor() as i32 - self.z0);
        for r in 0..=NEAR {
            for b in cb - r..=cb + r {
                for a in ca - r..=ca + r {
                    if (0..N).contains(&a) && (0..N).contains(&b) {
                        let p = self.piece[(b * N + a) as usize];
                        if p != 0 {
                            return Some(p);
                        }
                    }
                }
            }
        }
        None
    }

    /// The point on the other side of a gate, as `zones::mirrored`.
    fn mirrored(&self, side: GateSide, gx: f32, gz: f32) -> (f32, f32) {
        let (x0, z0, size) = (self.x0 as f32, self.z0 as f32, N as f32);
        match side {
            GateSide::North => (gx, z0 - GATE_INSET),
            GateSide::South => (gx, z0 + size + GATE_INSET),
            GateSide::West => (x0 - GATE_INSET, gz),
            GateSide::East => (x0 + size + GATE_INSET, gz),
        }
    }
}

/// The table the client's auto-walk plans its gates with (`ZoneRoute`).
const LAND_TS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../../apps/web/src/features/mmo/zone-land.ts"
);
/// Land pieces the client keeps per zone (`LANDS` of `zone-route.ts`).
const MAX_LANDS: usize = 4;

/// The land pieces of `z` the table names, by number: the largest one is 0, then those gates,
/// arrivals and fixed areas stand on, in the order they come.
#[derive(Default)]
struct Lands(Vec<u32>);

impl Lands {
    fn number(&mut self, piece: u32) -> usize {
        if let Some(i) = self.0.iter().position(|&p| p == piece) {
            return i;
        }
        self.0.push(piece);
        self.0.len() - 1
    }
}

/// `zone-land.ts`: which land every gate stands on and leads to, and the fixed areas off a zone's
/// largest land.
fn land_table(db: &ContentDb, zones: &BTreeMap<(i32, i32), Zone>) -> String {
    let mut lands: BTreeMap<(i32, i32), Lands> = BTreeMap::new();
    for (&at, z) in zones {
        let mut cells = BTreeMap::<u32, u32>::new();
        for &p in z.piece.iter().filter(|&&p| p != 0) {
            *cells.entry(p).or_default() += 1;
        }
        let main = cells.iter().max_by_key(|&(_, &n)| n).map_or(0, |(&p, _)| p);
        lands.insert(at, Lands(vec![main]));
    }
    let mut out = String::from(
        "// Generated by crates/sim/world/tests/world_walk.rs; do not edit. After a change of the overworld's terrain, its\n\
         // gates or the fixed areas of content/areas.json, write it again:\n\
         //   UPDATE_ZONE_LAND=1 cargo test -p rb_sim_world --release --test world_walk\n\
         // A zone's walkable ground can be in pieces (an islet, two halves with a river between). Piece 0 is the largest.\n\n\
         /** Per zone, its gates in `zone_gates`'s order: the side (n s w e), the piece it stands on, the piece it leads to. */\n\
         export const GATE_LAND: Readonly<Record<string, string>> = {\n",
    );
    for (&at, z) in zones {
        let mut row = Vec::new();
        for g in z.t.gates() {
            let to = (g.target_zx, g.target_zz);
            let there = zones.get(&to).and_then(|next| {
                let (mx, mz) = z.mirrored(g.side, g.x, g.z);
                let (ax, az) = walkable_near(&next.t, mx, mz);
                next.piece_at(ax, az)
            });
            let (Some(here), Some(there)) = (z.piece_at(g.x, g.z), there) else {
                row.push("-".to_owned());
                continue;
            };
            let side = match g.side {
                GateSide::North => 'n',
                GateSide::South => 's',
                GateSide::West => 'w',
                GateSide::East => 'e',
            };
            let here = lands.get_mut(&at).expect("a zone").number(here);
            let there = lands.get_mut(&to).expect("a zone").number(there);
            assert!(here < MAX_LANDS && there < MAX_LANDS, "{at:?} to {to:?}");
            row.push(format!("{side}{here}{there}"));
        }
        out += &format!("  '{}:{}': '{}',\n", at.0, at.1, row.join(" "));
    }
    out += "};\n\n/** The fixed areas that are not on piece 0 of their zone: the zone, the middle, the radius, the piece. */\n";
    out += "export const OFF_MAIN: readonly { zone: string; x: number; z: number; r: number; land: number }[] = [\n";
    for a in db.areas.rows() {
        let Some([zx, zz]) = db.zones.get(a.zone.0 as usize).and_then(|z| z.at) else {
            continue;
        };
        let (x, z, r) = match a.shape {
            AreaShape::Circle { x, z, r } => (x, z, r),
            AreaShape::Rect { x0, z0, x1, z1 } => (
                (x0 + x1) * 0.5,
                (z0 + z1) * 0.5,
                sqrt(len2(x1 - x0, z1 - z0)) * 0.5,
            ),
            _ => continue,
        };
        let at = (i32::from(zx), i32::from(zz));
        let Some(piece) = zones[&at].piece_at(x, z) else {
            continue;
        };
        let land = lands.get_mut(&at).expect("a zone").number(piece);
        if land != 0 {
            out += &format!(
                "  {{ zone: '{zx}:{zz}', x: {x}, z: {z}, r: {}, land: {land} }}, // {}\n",
                r.ceil(),
                a.key
            );
        }
    }
    out += "];\n";
    out
}

/// The share of an area's ground whose cell is in a reached piece of `z`.
fn reached_share(z: &Zone, reached: &[u32], shape: &AreaShape) -> f32 {
    let (lo_x, lo_z, hi_x, hi_z) = match *shape {
        AreaShape::Circle { x, z, r } => (x - r, z - r, x + r, z + r),
        AreaShape::Rect { x0, z0, x1, z1 } => (x0.min(x1), z0.min(z1), x0.max(x1), z0.max(z1)),
        _ => return 1.0,
    };
    let (mut all, mut ok) = (0u32, 0u32);
    for wz in lo_z.floor() as i32..=hi_z.ceil() as i32 {
        for wx in lo_x.floor() as i32..=hi_x.ceil() as i32 {
            let (px, pz) = (wx as f32 + 0.5, wz as f32 + 0.5);
            if let AreaShape::Circle { x: cx, z: cz, r } = *shape {
                if (px - cx) * (px - cx) + (pz - cz) * (pz - cz) > r * r {
                    continue;
                }
            } else if px < lo_x || px > hi_x || pz < lo_z || pz > hi_z {
                continue;
            }
            all += 1;
            let (a, b) = (wx - z.x0, wz - z.z0);
            if (0..N).contains(&a) && (0..N).contains(&b) {
                let p = z.piece[(b * N + a) as usize];
                if p != 0 && reached.contains(&p) {
                    ok += 1;
                }
            }
        }
    }
    if all == 0 {
        0.0
    } else {
        ok as f32 / all as f32
    }
}

#[test]
fn fixed_overworld_areas_are_walkable_from_hearthmere() {
    let db = db();
    let coords: Vec<(i32, i32)> = db
        .zones
        .rows()
        .iter()
        .filter_map(|z| z.at.map(|[x, z]| (i32::from(x), i32::from(z))))
        .collect();
    let zones: BTreeMap<(i32, i32), Zone> = coords
        .iter()
        .map(|&(x, z)| ((x, z), Zone::new(x, z)))
        .collect();

    let table = land_table(db, &zones);
    if std::env::var_os("UPDATE_ZONE_LAND").is_some() {
        std::fs::write(LAND_TS, &table).expect("zone-land.ts written");
    }
    let saved = std::fs::read_to_string(LAND_TS).unwrap_or_default();
    assert!(
        saved.replace("\r\n", "\n") == table,
        "apps/web/src/features/mmo/zone-land.ts is stale: run this test once with UPDATE_ZONE_LAND=1"
    );

    // Walk from Hearthmere's town waystone, through gates, over land pieces.
    let home = zones.get(&(0, 0)).expect("Hearthmere at (0, 0)");
    let (sx, sz) = entry_point(&home.t, ZoneEntry::Waystone, NONE);
    let start = home.piece_at(sx, sz).expect("Hearthmere's town on land");
    let mut reached: BTreeMap<(i32, i32), Vec<u32>> = BTreeMap::new();
    reached.entry((0, 0)).or_default().push(start);
    let mut q = VecDeque::from([((0, 0), start)]);
    while let Some((at, p)) = q.pop_front() {
        let z = &zones[&at];
        for g in z.t.gates() {
            if z.piece_at(g.x, g.z) != Some(p) {
                continue;
            }
            let to = (g.target_zx, g.target_zz);
            let Some(next) = zones.get(&to) else {
                continue;
            };
            let (mx, mz) = z.mirrored(g.side, g.x, g.z);
            let (ax, az) = walkable_near(&next.t, mx, mz);
            let Some(np) = next.piece_at(ax, az) else {
                continue;
            };
            let seen = reached.entry(to).or_default();
            if !seen.contains(&np) {
                seen.push(np);
                q.push_back((to, np));
            }
        }
    }

    let mut bad = Vec::new();
    for a in db.areas.rows() {
        if !matches!(a.shape, AreaShape::Circle { .. } | AreaShape::Rect { .. }) {
            continue;
        }
        let Some([zx, zz]) = db.zones.get(a.zone.0 as usize).and_then(|z| z.at) else {
            continue;
        };
        let at = (i32::from(zx), i32::from(zz));
        let none = Vec::new();
        let share = reached_share(&zones[&at], reached.get(&at).unwrap_or(&none), &a.shape);
        if share < MIN_SHARE {
            bad.push(format!("{} reached {:.0}%", a.key, share * 100.0));
        }
    }
    assert!(
        bad.is_empty(),
        "fixed areas a player cannot walk to from Hearthmere: {bad:?}"
    );
}
