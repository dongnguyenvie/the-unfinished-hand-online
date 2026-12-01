// Ported from Brushwild (MIT) src/world/world.js — see THIRD_PARTY_NOTICES.md

use rb_sim_math::{clampf, len2, sqrt};

use super::dungeon::{DUNGEON_SIZE, DungeonGen, DungeonRoom, DungeonTheme};
use super::finds::{FIND_CELL, Find};
use super::noise::{hypot2, lerp};
use super::sites::{Site, SiteKind};
use super::worldgen::WorldGen;
use super::{CELL_SIZE, LOS_CELL, LOS_CELL_F, ROAD_L, SEA_LEVEL, ZONE_HALF, ZONE_SIZE};

/// 1-unit walkability bitset (`1024 × 1024` bits = `16 384` `u64` words = 128 KiB per overworld
/// zone, `docs/specs/mmo.md` §5.3). Bit `1` = walkable, `0` = blocked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollisionGrid {
    origin_x: i32,
    origin_z: i32,
    width: u32,
    depth: u32,
    words: Vec<u64>,
}

impl CollisionGrid {
    pub fn new(origin_x: i32, origin_z: i32, width: u32, depth: u32, walkable: bool) -> Self {
        let bits = u64::from(width) * u64::from(depth);
        let word_len = bits.div_ceil(64) as usize;
        let fill = if walkable { u64::MAX } else { 0 };
        Self {
            origin_x,
            origin_z,
            width,
            depth,
            words: vec![fill; word_len],
        }
    }

    #[inline]
    pub const fn origin(&self) -> (i32, i32) {
        (self.origin_x, self.origin_z)
    }

    #[inline]
    pub const fn dimensions(&self) -> (u32, u32) {
        (self.width, self.depth)
    }

    /// Raw packed `u64` words (`16 384` words = 128 KiB for a 1024×1024 overworld zone).
    #[inline]
    pub fn words(&self) -> &[u64] {
        &self.words
    }

    #[inline]
    pub fn byte_len(&self) -> u32 {
        (self.words.len() * 8) as u32
    }

    #[inline]
    fn bit_index(&self, lx: i32, lz: i32) -> Option<(usize, u32)> {
        if lx < 0 || lz < 0 || lx >= self.width as i32 || lz >= self.depth as i32 {
            return None;
        }
        let idx = (lz as u64) * u64::from(self.width) + (lx as u64);
        Some(((idx >> 6) as usize, (idx & 63) as u32))
    }

    #[inline]
    pub fn is_cell_walkable(&self, lx: i32, lz: i32) -> bool {
        let Some((word, bit)) = self.bit_index(lx, lz) else {
            return false;
        };
        ((self.words[word] >> bit) & 1) != 0
    }

    #[inline]
    pub fn set_cell_walkable(&mut self, lx: i32, lz: i32, walkable: bool) {
        let Some((word, bit)) = self.bit_index(lx, lz) else {
            return;
        };
        if walkable {
            self.words[word] |= 1_u64 << bit;
        } else {
            self.words[word] &= !(1_u64 << bit);
        }
    }

    #[inline]
    pub fn is_walkable(&self, x: f32, z: f32) -> bool {
        let lx = (x - self.origin_x as f32).floor() as i32;
        let lz = (z - self.origin_z as f32).floor() as i32;
        self.is_cell_walkable(lx, lz)
    }

    /// Stamps a circular obstacle `(px, pz, radius)` into the 1-unit grid.
    pub fn block_circle(&mut self, px: f32, pz: f32, radius: f32) {
        if radius <= 0.0 || radius.is_nan() {
            return;
        }
        let ox = self.origin_x as f32;
        let oz = self.origin_z as f32;
        if radius >= 0.2 {
            let cx = (px - ox).floor() as i32;
            let cz = (pz - oz).floor() as i32;
            self.set_cell_walkable(cx, cz, false);
        }
        let reach = radius + 0.35;
        let reach2 = reach * reach;
        let lx0 = ((px - reach - ox).floor() as i32).max(0);
        let lx1 = ((px + reach - ox).ceil() as i32).min(self.width as i32 - 1);
        let lz0 = ((pz - reach - oz).floor() as i32).max(0);
        let lz1 = ((pz + reach - oz).ceil() as i32).min(self.depth as i32 - 1);
        for lz in lz0..=lz1 {
            let cz = oz + (lz as f32) + 0.5;
            for lx in lx0..=lx1 {
                let cx = ox + (lx as f32) + 0.5;
                if len2(cx - px, cz - pz) <= reach2 {
                    self.set_cell_walkable(lx, lz, false);
                }
            }
        }
    }

    /// True if every cell the straight line from `(x0, z0)` to `(x1, z1)` crosses is walkable:
    /// no wall stands between the two points. A line through the corner of a cell needs both
    /// cells beside that corner, so it cannot slip between two walls. Allocates nothing.
    pub fn is_line_walkable(&self, x0: f32, z0: f32, x1: f32, z1: f32) -> bool {
        let (ax, az) = (x0 - self.origin_x as f32, z0 - self.origin_z as f32);
        let (bx, bz) = (x1 - self.origin_x as f32, z1 - self.origin_z as f32);
        let (mut cx, mut cz) = (ax.floor() as i32, az.floor() as i32);
        let (ex, ez) = (bx.floor() as i32, bz.floor() as i32);
        let (dx, dz) = (bx - ax, bz - az);
        let (sx, sz) = ((ex - cx).signum(), (ez - cz).signum());
        // Where along the line (0..=1) the next cell border lies, and the step between two.
        let border = |a: f32, c: i32, d: f32| {
            if d > 0.0 {
                (c as f32 + 1.0 - a) / d
            } else if d < 0.0 {
                (a - c as f32) / -d
            } else {
                f32::INFINITY
            }
        };
        let (mut tx, mut tz) = (border(ax, cx, dx), border(az, cz, dz));
        let (step_x, step_z) = (1.0 / dx.abs(), 1.0 / dz.abs());
        // Each turn moves at least one cell toward the end.
        let cells = ex.saturating_sub(cx).unsigned_abs() + ez.saturating_sub(cz).unsigned_abs();
        for _ in 0..=cells.min(4096) {
            if !self.is_cell_walkable(cx, cz) {
                return false;
            }
            if cx == ex && cz == ez {
                return true;
            }
            let along_x = cz == ez || (cx != ex && tx < tz);
            let along_z = cx == ex || (cz != ez && tz < tx);
            if along_x {
                cx += sx;
                tx += step_x;
            } else if along_z {
                cz += sz;
                tz += step_z;
            } else {
                if !self.is_cell_walkable(cx + sx, cz) || !self.is_cell_walkable(cx, cz + sz) {
                    return false;
                }
                cx += sx;
                cz += sz;
                tx += step_x;
                tz += step_z;
            }
        }
        false
    }

    /// True if `(x, z)` is walkable and does not overlap any blocked 1-unit cell within `radius`.
    pub fn is_circle_walkable(&self, x: f32, z: f32, radius: f32) -> bool {
        if !self.is_walkable(x, z) {
            return false;
        }
        let r = radius.max(0.0);
        if r == 0.0 {
            return true;
        }
        let ox = self.origin_x as f32;
        let oz = self.origin_z as f32;
        let x_min = ox + r;
        let x_max = ox + (self.width as f32) - r;
        let z_min = oz + r;
        let z_max = oz + (self.depth as f32) - r;
        if x < x_min || x > x_max || z < z_min || z > z_max {
            return false;
        }
        let lx0 = (x - r - ox).floor() as i32;
        let lx1 = (x + r - ox).floor() as i32;
        let lz0 = (z - r - oz).floor() as i32;
        let lz1 = (z + r - oz).floor() as i32;
        let r2 = r * r;
        for lz in lz0..=lz1 {
            let cz0 = oz + (lz as f32);
            let nz = clampf(z, cz0, cz0 + 1.0);
            for lx in lx0..=lx1 {
                if self.is_cell_walkable(lx, lz) {
                    continue;
                }
                let cx0 = ox + (lx as f32);
                let nx = clampf(x, cx0, cx0 + 1.0);
                if len2(x - nx, z - nz) < r2 {
                    return false;
                }
            }
        }
        true
    }

    /// Axis-sliding circle move over the collision grid (`world.js` `moveCircle` + smooth cell
    /// push-out). Allocates nothing.
    pub fn move_circle(&self, x: f32, z: f32, dx: f32, dz: f32, radius: f32) -> (f32, f32) {
        let r = radius.max(0.0);
        let mut nx = x + dx;
        let mut nz = z + dz;
        if !self.is_walkable(nx, nz) {
            if self.is_walkable(nx, z) {
                nz = z;
            } else if self.is_walkable(x, nz) {
                nx = x;
            } else {
                nx = x;
                nz = z;
            }
        }
        if r > 0.0 {
            let ox = self.origin_x as f32;
            let oz = self.origin_z as f32;
            nx = clampf(nx, ox + r, ox + (self.width as f32) - r);
            nz = clampf(nz, oz + r, oz + (self.depth as f32) - r);
            let lx0 = (nx - r - ox).floor() as i32 - 1;
            let lx1 = (nx + r - ox).floor() as i32 + 1;
            let lz0 = (nz - r - oz).floor() as i32 - 1;
            let lz1 = (nz + r - oz).floor() as i32 + 1;
            for lz in lz0..=lz1 {
                let min_z = oz + (lz as f32);
                let max_z = min_z + 1.0;
                for lx in lx0..=lx1 {
                    if self.is_cell_walkable(lx, lz) {
                        continue;
                    }
                    let min_x = ox + (lx as f32);
                    let max_x = min_x + 1.0;
                    let qx = nx - clampf(nx, min_x, max_x);
                    let qz = nz - clampf(nz, min_z, max_z);
                    let d2 = len2(qx, qz);
                    if d2 >= r * r {
                        continue;
                    }
                    if d2 > 1.0e-8 {
                        let d = sqrt(d2);
                        let push = (r - d) / d;
                        nx += qx * push;
                        nz += qz * push;
                    }
                }
            }
            if !self.is_walkable(nx, nz) && self.is_walkable(x, z) {
                return (x, z);
            }
        }
        (nx, nz)
    }
}

/// 4-unit elevation grid used by the server for line-of-sight and height queries (`mmo.md` §5.3).
#[derive(Clone, Debug, PartialEq)]
pub struct HeightGrid {
    origin_x: i32,
    origin_z: i32,
    cols: u32,
    rows: u32,
    samples: Vec<f32>,
}

impl HeightGrid {
    pub fn new(origin_x: i32, origin_z: i32, width: u32, depth: u32) -> Self {
        let cols = width / LOS_CELL + 1;
        let rows = depth / LOS_CELL + 1;
        Self {
            origin_x,
            origin_z,
            cols,
            rows,
            samples: vec![0.0; (cols * rows) as usize],
        }
    }

    #[inline]
    pub fn samples(&self) -> &[f32] {
        &self.samples
    }

    #[inline]
    fn sample(&self, ix: u32, iz: u32) -> f32 {
        let ix = ix.min(self.cols - 1);
        let iz = iz.min(self.rows - 1);
        self.samples[(iz * self.cols + ix) as usize]
    }

    /// Bilinear interpolation on the 4-unit height grid.
    pub fn height_at(&self, x: f32, z: f32) -> f32 {
        let fx = clampf(
            (x - self.origin_x as f32) / LOS_CELL_F,
            0.0,
            (self.cols.saturating_sub(1)) as f32,
        );
        let fz = clampf(
            (z - self.origin_z as f32) / LOS_CELL_F,
            0.0,
            (self.rows.saturating_sub(1)) as f32,
        );
        let ix = (fx.floor() as u32).min(self.cols.saturating_sub(2));
        let iz = (fz.floor() as u32).min(self.rows.saturating_sub(2));
        let tx = clampf(fx - (ix as f32), 0.0, 1.0);
        let tz = clampf(fz - (iz as f32), 0.0, 1.0);
        let a = self.sample(ix, iz);
        let b = self.sample(ix + 1, iz);
        let c = self.sample(ix, iz + 1);
        let d = self.sample(ix + 1, iz + 1);
        lerp(lerp(a, b, tx), lerp(c, d, tx), tz)
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GateSide {
    North = 0,
    South = 1,
    West = 2,
    East = 3,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZoneGate {
    pub side: GateSide,
    pub x: f32,
    pub z: f32,
    pub radius: f32,
    pub target_zx: i32,
    pub target_zz: i32,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoneAreaKind {
    SafeTown = 0,
    SafeSite = 1,
    Waystone = 2,
    DungeonDoor = 3,
    Den = 4,
    Gate = 5,
    DungeonRoom = 6,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZoneArea {
    pub kind: ZoneAreaKind,
    pub x: f32,
    pub z: f32,
    pub radius: f32,
}

/// Server-side terrain representation for one zone or dungeon instance (`docs/specs/mmo.md` §5.3):
/// 1-unit collision bitgrid (128 KiB for overworld), 4-unit height grid for LoS, and generated
/// sites, finds, gates and areas.
#[derive(Clone, Debug)]
pub struct ZoneTerrain {
    seed: i32,
    zx: i32,
    zz: i32,
    collision: CollisionGrid,
    heights: HeightGrid,
    sites: Vec<Site>,
    finds: Vec<Find>,
    gates: Vec<ZoneGate>,
    areas: Vec<ZoneArea>,
    dungeon_rooms: Vec<DungeonRoom>,
    /// `Some` for a dungeon: the client rebuilds the same terrain from the seed and the theme.
    theme: Option<DungeonTheme>,
}

impl ZoneTerrain {
    /// Tests build their own walls.
    #[cfg(test)]
    pub(crate) fn collision_mut(&mut self) -> &mut CollisionGrid {
        &mut self.collision
    }

    /// Bounds `[x_min, x_max)` and `[z_min, z_max)` of overworld zone `(zx, zz)` (`mmo.md` §5.1).
    #[inline]
    pub const fn zone_bounds(zx: i32, zz: i32) -> (i32, i32, i32, i32) {
        let x0 = zx * (ZONE_SIZE as i32) - ZONE_HALF;
        let z0 = zz * (ZONE_SIZE as i32) - ZONE_HALF;
        (x0, z0, x0 + ZONE_SIZE as i32, z0 + ZONE_SIZE as i32)
    }

    /// Generates the server-side terrain of overworld zone `(zx, zz)` (`1024 × 1024` units).
    pub fn generate_overworld(seed: i32, zx: i32, zz: i32) -> Self {
        let (x0, z0, x1, z1) = Self::zone_bounds(zx, zz);
        Self::generate_overworld_rect(seed, zx, zz, x0, z0, (x1 - x0) as u32, (z1 - z0) as u32)
    }

    /// Generates an overworld region `[origin_x, origin_x + width) × [origin_z, origin_z + depth)`
    /// with the exact `world.js` walkability and prop-collider rules.
    pub fn generate_overworld_rect(
        seed: i32,
        zx: i32,
        zz: i32,
        origin_x: i32,
        origin_z: i32,
        width: u32,
        depth: u32,
    ) -> Self {
        let mut wgen = WorldGen::new(seed);
        let w = width as usize;
        let d = depth as usize;

        // Scratch 1-unit height table covering `[origin_x - 1 ..= origin_x + width + 1]` so every
        // cell center's `world.height` and `world.slope(±0.6)` match `world.js` without recomputing
        // noise.
        let stride = w + 3;
        let rows = d + 3;
        let mut h1 = vec![0.0_f32; stride * rows];
        for j in 0..rows {
            let wz = (origin_z + (j as i32) - 1) as f32;
            for i in 0..stride {
                let wx = (origin_x + (i as i32) - 1) as f32;
                h1[j * stride + i] = wgen.height(wx, wz);
            }
        }

        let bilerp = |wx: f32, wz: f32| -> f32 {
            let ix_f = wx.floor();
            let iz_f = wz.floor();
            let fx = wx - ix_f;
            let fz = wz - iz_f;
            let li = ((ix_f as i32) - origin_x + 1).clamp(0, stride as i32 - 2) as usize;
            let lj = ((iz_f as i32) - origin_z + 1).clamp(0, rows as i32 - 2) as usize;
            let a = h1[lj * stride + li];
            let b = h1[lj * stride + li + 1];
            let c = h1[(lj + 1) * stride + li];
            let d0 = h1[(lj + 1) * stride + li + 1];
            let ab = a + (b - a) * fx;
            let cd = c + (d0 - c) * fx;
            ab + (cd - ab) * fz
        };

        let mut collision = CollisionGrid::new(origin_x, origin_z, width, depth, false);
        for lz in 0..(depth as i32) {
            let wz = (origin_z + lz) as f32 + 0.5;
            for lx in 0..(width as i32) {
                let wx = (origin_x + lx) as f32 + 0.5;
                let h = bilerp(wx, wz);
                if h <= SEA_LEVEL - 0.75 {
                    continue;
                }
                let sx = bilerp(wx + 0.6, wz) - bilerp(wx - 0.6, wz);
                let sz = bilerp(wx, wz + 0.6) - bilerp(wx, wz - 0.6);
                let slope = hypot2(sx, sz) / 1.2;
                if slope < 0.95 {
                    collision.set_cell_walkable(lx, lz, true);
                }
            }
        }

        let mut heights = HeightGrid::new(origin_x, origin_z, width, depth);
        for r in 0..heights.rows {
            let hj = (r * LOS_CELL) as usize + 1;
            for c in 0..heights.cols {
                let hi = (c * LOS_CELL) as usize + 1;
                heights.samples[(r * heights.cols + c) as usize] = h1[hj * stride + hi];
            }
        }
        drop(h1);

        let x_max = origin_x + width as i32;
        let z_max = origin_z + depth as i32;

        // Collect sites in and immediately bordering this zone, stamping structure colliders.
        let si0 = ((origin_x as f32 - 48.0) / ROAD_L).floor() as i32;
        let si1 = ((x_max as f32 + 48.0) / ROAD_L).ceil() as i32;
        let sj0 = ((origin_z as f32 - 48.0) / ROAD_L).floor() as i32;
        let sj1 = ((z_max as f32 + 48.0) / ROAD_L).ceil() as i32;
        let mut sites = Vec::new();
        let mut areas = Vec::new();
        for si in si0..=si1 {
            for sj in sj0..=sj1 {
                let Some(site) = wgen.site_at(si, sj) else {
                    continue;
                };
                for (idx, spec) in site.structures().iter().enumerate() {
                    let p = wgen.structure_prop(spec, idx, site.i, site.j, false);
                    let cr = p.collide_radius();
                    if cr > 0.0 {
                        collision.block_circle(p.x, p.z, cr);
                    }
                }
                if site.x >= origin_x as f32
                    && site.x < x_max as f32
                    && site.z >= origin_z as f32
                    && site.z < z_max as f32
                {
                    if site.safe > 0.0 {
                        areas.push(ZoneArea {
                            kind: if site.town {
                                ZoneAreaKind::SafeTown
                            } else {
                                ZoneAreaKind::SafeSite
                            },
                            x: site.x,
                            z: site.z,
                            radius: site.safe,
                        });
                    }
                    if site.waystone {
                        areas.push(ZoneArea {
                            kind: ZoneAreaKind::Waystone,
                            x: site.x,
                            z: site.z,
                            radius: 6.0,
                        });
                    }
                    if site.kind == SiteKind::Dungeon {
                        areas.push(ZoneArea {
                            kind: ZoneAreaKind::DungeonDoor,
                            x: site.door[0],
                            z: site.door[1],
                            radius: 4.0,
                        });
                    }
                    if site.den {
                        areas.push(ZoneArea {
                            kind: ZoneAreaKind::Den,
                            x: site.x,
                            z: site.z,
                            radius: site.clear,
                        });
                    }
                    sites.push(site);
                }
            }
        }

        // Collect finds and stamp their structure colliders.
        let fi0 = ((origin_x as f32 - 16.0) / FIND_CELL).floor() as i32;
        let fi1 = ((x_max as f32 + 16.0) / FIND_CELL).ceil() as i32;
        let fj0 = ((origin_z as f32 - 16.0) / FIND_CELL).floor() as i32;
        let fj1 = ((z_max as f32 + 16.0) / FIND_CELL).ceil() as i32;
        let mut finds = Vec::new();
        for fi in fi0..=fi1 {
            for fj in fj0..=fj1 {
                let Some(find) = wgen.find_at(fi, fj) else {
                    continue;
                };
                for (idx, spec) in find.structures().iter().enumerate() {
                    let p = wgen.structure_prop(spec, idx, find.i, find.j, false);
                    let cr = p.collide_radius();
                    if cr > 0.0 {
                        collision.block_circle(p.x, p.z, cr);
                    }
                }
                if find.x >= origin_x as f32
                    && find.x < x_max as f32
                    && find.z >= origin_z as f32
                    && find.z < z_max as f32
                {
                    finds.push(find);
                }
            }
        }

        // Stamp 4-unit cell prop colliders across the region (+1 cell border for overlapping reach).
        let ccx0 = origin_x.div_euclid(CELL_SIZE as i32) - 1;
        let ccx1 = x_max.div_euclid(CELL_SIZE as i32);
        let ccz0 = origin_z.div_euclid(CELL_SIZE as i32) - 1;
        let ccz1 = z_max.div_euclid(CELL_SIZE as i32);
        for ccz in ccz0..=ccz1 {
            for ccx in ccx0..=ccx1 {
                if let Some(p) = wgen.cell_prop(ccx, ccz) {
                    let cr = p.collide_radius();
                    if cr > 0.0 {
                        collision.block_circle(p.x, p.z, cr);
                    }
                }
            }
        }

        // Detect road gates along the 4 borders where the `ROAD_L` road grid crosses walkable
        // ground (`mmo.md` §5.1).
        let gates = detect_gates(&wgen, &collision, zx, zz);
        for g in &gates {
            areas.push(ZoneArea {
                kind: ZoneAreaKind::Gate,
                x: g.x,
                z: g.z,
                radius: g.radius,
            });
        }

        Self {
            seed,
            zx,
            zz,
            collision,
            heights,
            sites,
            finds,
            gates,
            areas,
            dungeon_rooms: Vec::new(),
            theme: None,
        }
    }

    /// Generates the server-side terrain of a dungeon instance (`120 × 120` units).
    pub fn generate_dungeon(seed: i32, theme: DungeonTheme) -> Self {
        let dgen = DungeonGen::new(seed, theme);
        let size = DUNGEON_SIZE;
        let mut collision = CollisionGrid::new(0, 0, size, size, false);
        for lz in 0..(size as i32) {
            let wz = (lz as f32) + 0.5;
            for lx in 0..(size as i32) {
                let wx = (lx as f32) + 0.5;
                if dgen.is_open(wx, wz) {
                    collision.set_cell_walkable(lx, lz, true);
                }
            }
        }

        let tiles = (size / CELL_SIZE) as i32;
        for tz in 0..tiles {
            for tx in 0..tiles {
                if let Some(p) = dgen.tile_prop(tx, tz) {
                    let cr = p.collide_radius();
                    if cr > 0.0 {
                        collision.block_circle(p.x, p.z, cr);
                    }
                }
            }
        }

        let mut heights = HeightGrid::new(0, 0, size, size);
        for r in 0..heights.rows {
            let wz = (r * LOS_CELL) as f32;
            for c in 0..heights.cols {
                let wx = (c * LOS_CELL) as f32;
                heights.samples[(r * heights.cols + c) as usize] = dgen.height(wx, wz);
            }
        }

        let mut areas = Vec::new();
        let mut dungeon_rooms = Vec::with_capacity(dgen.rooms().len());
        for room in dgen.rooms() {
            dungeon_rooms.push(*room);
            let rx = (room.x1 - room.x0) * 0.5;
            let rz = (room.z1 - room.z0) * 0.5;
            areas.push(ZoneArea {
                kind: ZoneAreaKind::DungeonRoom,
                x: room.x,
                z: room.z,
                radius: rx.max(rz),
            });
        }

        Self {
            seed,
            zx: 0,
            zz: 0,
            collision,
            heights,
            sites: Vec::new(),
            finds: Vec::new(),
            gates: Vec::new(),
            areas,
            dungeon_rooms,
            theme: Some(theme),
        }
    }

    #[inline]
    pub const fn seed(&self) -> i32 {
        self.seed
    }

    #[inline]
    pub const fn zone_coords(&self) -> (i32, i32) {
        (self.zx, self.zz)
    }

    /// The dungeon theme, or `None` for an overworld zone.
    #[inline]
    pub const fn theme(&self) -> Option<DungeonTheme> {
        self.theme
    }

    /// The zone minimum corner (the wire's zone-local origin, `docs/specs/mmo.md` §9.2).
    #[inline]
    pub const fn origin(&self) -> (i32, i32) {
        self.collision.origin()
    }

    #[inline]
    pub fn collision(&self) -> &CollisionGrid {
        &self.collision
    }

    #[inline]
    pub fn heights(&self) -> &HeightGrid {
        &self.heights
    }

    #[inline]
    pub fn sites(&self) -> &[Site] {
        &self.sites
    }

    #[inline]
    pub fn finds(&self) -> &[Find] {
        &self.finds
    }

    #[inline]
    pub fn gates(&self) -> &[ZoneGate] {
        &self.gates
    }

    #[inline]
    pub fn areas(&self) -> &[ZoneArea] {
        &self.areas
    }

    #[inline]
    pub fn dungeon_rooms(&self) -> &[DungeonRoom] {
        &self.dungeon_rooms
    }

    #[inline]
    pub fn is_walkable(&self, x: f32, z: f32) -> bool {
        self.collision.is_walkable(x, z)
    }

    #[inline]
    pub fn is_circle_walkable(&self, x: f32, z: f32, radius: f32) -> bool {
        self.collision.is_circle_walkable(x, z, radius)
    }

    #[inline]
    pub fn move_circle(&self, x: f32, z: f32, dx: f32, dz: f32, radius: f32) -> (f32, f32) {
        self.collision.move_circle(x, z, dx, dz, radius)
    }

    #[inline]
    pub fn is_line_walkable(&self, x0: f32, z0: f32, x1: f32, z1: f32) -> bool {
        self.collision.is_line_walkable(x0, z0, x1, z1)
    }

    #[inline]
    pub fn height_at(&self, x: f32, z: f32) -> f32 {
        self.heights.height_at(x, z)
    }

    #[inline]
    pub fn surface_at(&self, x: f32, z: f32) -> f32 {
        self.height_at(x, z).max(SEA_LEVEL)
    }

    /// 3D line-of-sight check over the 4-unit height grid (`mmo.md` §5.3, §16.3).
    pub fn has_line_of_sight(&self, x0: f32, y0: f32, z0: f32, x1: f32, y1: f32, z1: f32) -> bool {
        let dist = hypot2(x1 - x0, z1 - z0);
        if dist <= 1.0 {
            return true;
        }
        let steps = ((dist / 2.0).ceil() as u32).clamp(1, 512);
        let inv = 1.0 / (steps as f32);
        for s in 1..steps {
            let t = (s as f32) * inv;
            let x = lerp(x0, x1, t);
            let y = lerp(y0, y1, t);
            let z = lerp(z0, z1, t);
            if y < self.surface_at(x, z) {
                return false;
            }
        }
        true
    }
}

fn detect_gates(wgen: &WorldGen, collision: &CollisionGrid, zx: i32, zz: i32) -> Vec<ZoneGate> {
    let (origin_x, origin_z) = collision.origin();
    let (width, depth) = collision.dimensions();
    let mut gates = Vec::new();
    let step_l = ROAD_L as i32;
    if width < ROAD_L as u32 || depth < ROAD_L as u32 {
        return gates;
    }

    // North (`z = origin_z + 1.5`) and South (`z = origin_z + depth - 1.5`): roads near `x = k * 256`
    for (side, bz, tzz) in [
        (GateSide::North, origin_z as f32 + 1.5, zz - 1),
        (
            GateSide::South,
            (origin_z + depth as i32) as f32 - 1.5,
            zz + 1,
        ),
    ] {
        let mut base = origin_x + step_l;
        while base < origin_x + width as i32 {
            if let Some(gx) = best_road_crossing(wgen, collision, base as f32, bz, true) {
                gates.push(ZoneGate {
                    side,
                    x: gx,
                    z: bz,
                    radius: 8.0,
                    target_zx: zx,
                    target_zz: tzz,
                });
            }
            base += step_l;
        }
    }

    // West (`x = origin_x + 1.5`) and East (`x = origin_x + width - 1.5`): roads near `z = k * 256`
    for (side, bx, tzx) in [
        (GateSide::West, origin_x as f32 + 1.5, zx - 1),
        (
            GateSide::East,
            (origin_x + width as i32) as f32 - 1.5,
            zx + 1,
        ),
    ] {
        let mut base = origin_z + step_l;
        while base < origin_z + depth as i32 {
            if let Some(gz) = best_road_crossing(wgen, collision, bx, base as f32, false) {
                gates.push(ZoneGate {
                    side,
                    x: bx,
                    z: gz,
                    radius: 8.0,
                    target_zx: tzx,
                    target_zz: zz,
                });
            }
            base += step_l;
        }
    }
    gates
}

fn best_road_crossing(
    wgen: &WorldGen,
    collision: &CollisionGrid,
    base_x: f32,
    base_z: f32,
    along_x: bool,
) -> Option<f32> {
    let mut best_coord = None;
    let mut best_dist = 6.0_f32;
    for off in -32..=32 {
        let (x, z, c) = if along_x {
            let x = base_x + (off as f32);
            (x, base_z, x)
        } else {
            let z = base_z + (off as f32);
            (base_x, z, z)
        };
        if !collision.is_walkable(x, z) {
            continue;
        }
        let d = wgen.road_dist(x, z);
        if d < best_dist {
            best_dist = d;
            best_coord = Some(c);
        }
    }
    best_coord
}
