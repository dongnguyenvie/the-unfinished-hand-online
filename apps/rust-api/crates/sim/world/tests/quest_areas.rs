//! Every fixed area (circle or box) in an overworld zone stands mostly on ground a player can
//! walk to from a gate.
//!
//! The server only counts a player inside the area, so a fixed area under the sea or cut off
//! from every gate is a quest nobody can finish (the Ghost Road was one: 94% underwater).

#![allow(clippy::expect_used)]

use std::collections::{BTreeMap, VecDeque};
use std::sync::LazyLock;

use rb_sim_content::world::AreaShape;
use rb_sim_content::{Content, ContentDb};
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};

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

/// Areas known to fail, with the follow-up that fixes them. Shrink this list, never grow it.
const KNOWN_BAD: &[&str] = &[
    // reink_near (larkmeadow): 37% walkable, its centre is in the sea.
    "faded_cells",
    // The Hush Poser world event (the_hush): 0% walkable.
    "hush_poser_arena",
];

/// One-metre cells of the zone that a player walking in from any gate can reach.
fn reachable(t: &ZoneTerrain, zx: i32, zz: i32) -> (Vec<bool>, i32, i32) {
    let (x0, z0, _, _) = ZoneTerrain::zone_bounds(zx, zz);
    let n = 1024i32;
    let walk =
        |a: i32, b: i32| t.is_walkable(x0 as f32 + a as f32 + 0.5, z0 as f32 + b as f32 + 0.5);
    let mut seen = vec![false; (n * n) as usize];
    let mut q = VecDeque::new();
    for g in t.gates() {
        let (ga, gb) = (g.x as i32 - x0, g.z as i32 - z0);
        for b in gb - 4..=gb + 4 {
            for a in ga - 4..=ga + 4 {
                if (0..n).contains(&a)
                    && (0..n).contains(&b)
                    && !seen[(b * n + a) as usize]
                    && walk(a, b)
                {
                    seen[(b * n + a) as usize] = true;
                    q.push_back((a, b));
                }
            }
        }
    }
    while let Some((a, b)) = q.pop_front() {
        for (na, nb) in [(a + 1, b), (a - 1, b), (a, b + 1), (a, b - 1)] {
            if (0..n).contains(&na)
                && (0..n).contains(&nb)
                && !seen[(nb * n + na) as usize]
                && walk(na, nb)
            {
                seen[(nb * n + na) as usize] = true;
                q.push_back((na, nb));
            }
        }
    }
    (seen, x0, z0)
}

/// The share of an area's ground (sampled every metre) a player can walk to.
fn reachable_share(seen: &[bool], x0: i32, z0: i32, shape: &AreaShape) -> f32 {
    let (lo_x, lo_z, hi_x, hi_z) = match *shape {
        AreaShape::Circle { x, z, r } => (x - r, z - r, x + r, z + r),
        AreaShape::Rect { x0, z0, x1, z1 } => (x0.min(x1), z0.min(z1), x0.max(x1), z0.max(z1)),
        _ => return 1.0,
    };
    let (mut all, mut ok) = (0u32, 0u32);
    for z in lo_z.floor() as i32..=hi_z.ceil() as i32 {
        for x in lo_x.floor() as i32..=hi_x.ceil() as i32 {
            let (px, pz) = (x as f32 + 0.5, z as f32 + 0.5);
            if let AreaShape::Circle { x: cx, z: cz, r } = *shape {
                if (px - cx) * (px - cx) + (pz - cz) * (pz - cz) > r * r {
                    continue;
                }
            } else if px < lo_x || px > hi_x || pz < lo_z || pz > hi_z {
                continue;
            }
            all += 1;
            let (a, b) = (x - x0, z - z0);
            if (0..1024).contains(&a) && (0..1024).contains(&b) && seen[(b * 1024 + a) as usize] {
                ok += 1;
            }
        }
    }
    if all == 0 {
        0.0
    } else {
        ok as f32 / all as f32
    }
}

/// At least this share of a fixed area must be walkable from a gate.
const MIN_SHARE: f32 = 0.5;

#[test]
fn fixed_overworld_areas_are_mostly_walkable() {
    let db = db();
    let mut maps: BTreeMap<(i32, i32), (Vec<bool>, i32, i32)> = BTreeMap::new();
    let mut bad = Vec::new();
    for a in db.areas.rows() {
        if !matches!(a.shape, AreaShape::Circle { .. } | AreaShape::Rect { .. }) {
            continue;
        }
        let Some([zx, zz]) = db.zones.get(a.zone.0 as usize).and_then(|z| z.at) else {
            continue;
        };
        let (zx, zz) = (i32::from(zx), i32::from(zz));
        let (seen, x0, z0) = maps.entry((zx, zz)).or_insert_with(|| {
            reachable(
                &ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, zx, zz),
                zx,
                zz,
            )
        });
        let share = reachable_share(seen, *x0, *z0, &a.shape);
        if (share >= MIN_SHARE) == KNOWN_BAD.contains(&a.key.as_str()) {
            bad.push(format!("{} walkable {:.0}%", a.key, share * 100.0));
        }
    }
    assert!(
        bad.is_empty(),
        "fixed areas mostly off the walkable map (or fixed: drop from KNOWN_BAD): {bad:?}"
    );
}
