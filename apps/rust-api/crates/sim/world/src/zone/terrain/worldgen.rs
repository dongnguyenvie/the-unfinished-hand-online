// Ported from Brushwild (MIT) src/world/worldgen.js — see THIRD_PARTY_NOTICES.md

use std::collections::BTreeSet;

use rb_sim_math::{clampf, exp};
use rb_sim_rng::hash01;

use super::biomes::{BIOME_COUNT, BIOMES, Climate, biome_weights};
use super::finds::{FIND_CELL, Find, build_find_at};
use super::noise::{fbm2, hypot2, js_round, lerp, noise2, ridged2, smoothstep, to_u8};
use super::props::PropId;
use super::sites::{Site, SiteGround, StructureSpec, build_site_at};
use super::{
    CELL_SIZE, CELL_SIZE_F, CELLS_PER_CHUNK, CHUNK_SIZE, CHUNK_SIZE_F, ChunkData, ChunkProp, ROAD_L,
};

const SITE_CACHE_SLOTS: usize = 64;
const FIND_CACHE_SLOTS: usize = 64;

#[derive(Clone, Copy, Default)]
struct SiteCacheSlot {
    valid: bool,
    i: i32,
    j: i32,
    site: Option<Site>,
}

#[derive(Clone, Copy, Default)]
struct FindCacheSlot {
    valid: bool,
    i: i32,
    j: i32,
    find: Option<Find>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum OpenedKey {
    Site(i32, i32),
    Find(i32, i32),
}

/// Deterministic overworld terrain generator (`procedural-rpg` `createWorldGen`).
///
/// Uses small fixed direct-mapped caches for `site_at` and `find_at` so `generate_chunk` runs in
/// sub-millisecond time with zero heap allocations.
#[derive(Clone)]
pub struct WorldGen {
    seed: i32,
    site_cache: [SiteCacheSlot; SITE_CACHE_SLOTS],
    find_cache: [FindCacheSlot; FIND_CACHE_SLOTS],
    opened: BTreeSet<OpenedKey>,
}

impl WorldGen {
    pub fn new(seed: i32) -> Self {
        Self {
            seed,
            site_cache: [SiteCacheSlot::default(); SITE_CACHE_SLOTS],
            find_cache: [FindCacheSlot::default(); FIND_CACHE_SLOTS],
            opened: BTreeSet::new(),
        }
    }

    #[inline]
    pub const fn seed(&self) -> i32 {
        self.seed
    }

    pub fn open_site(&mut self, i: i32, j: i32) {
        self.opened.insert(OpenedKey::Site(i, j));
    }

    pub fn open_find(&mut self, i: i32, j: i32) {
        self.opened.insert(OpenedKey::Find(i, j));
    }

    pub fn land(&self, x: f32, z: f32) -> f32 {
        let s = self.seed;
        let wx = x + 60.0 * noise2(x * 0.003, z * 0.003, s.wrapping_add(1));
        let wz = z + 60.0 * noise2(x * 0.003 + 31.7, z * 0.003 - 12.3, s.wrapping_add(2));
        fbm2(wx * 0.0019, wz * 0.0019, 4, s.wrapping_add(3)) * 1.6
            + 0.2
            + 0.75 * exp(-(x * x + z * z) / 90_000.0)
    }

    #[inline]
    pub fn moisture(&self, x: f32, z: f32) -> f32 {
        clampf(
            0.5 + 0.95
                * fbm2(
                    x * 0.0014 - 500.0,
                    z * 0.0014 + 150.0,
                    2,
                    self.seed.wrapping_add(12),
                ),
            0.0,
            1.0,
        )
    }

    pub fn natural_height(&self, x: f32, z: f32) -> f32 {
        let s = self.seed;
        let e = self.land(x, z);
        let r0 = hypot2(x, z);
        let mut h = if e < 0.0 {
            (e * 14.0).max(-7.0)
        } else {
            7.0 * (1.0 - exp(-e * 3.0))
        };
        let on_land = smoothstep(0.0, 0.12, e);
        let hill_amp = 1.0
            + 2.6
                * smoothstep(
                    -0.2,
                    0.5,
                    noise2(x * 0.0031 + 5.1, z * 0.0031 + 9.2, s.wrapping_add(4)),
                );
        h += fbm2(x * 0.011, z * 0.011, 4, s.wrapping_add(5)) * hill_amp * on_land;

        let mut mm = smoothstep(
            0.08,
            0.5,
            fbm2(x * 0.0016 + 90.1, z * 0.0016 - 40.7, 3, s.wrapping_add(6)) + 0.12,
        );
        mm *= smoothstep(0.1, 0.4, e) * smoothstep(150.0, 330.0, r0);
        if mm > 0.0 {
            h += mm * mm * (ridged2(x * 0.0058, z * 0.0058, 4, s.wrapping_add(7)) * 38.0 + 4.0);
        }

        let rv = fbm2(x * 0.0027 + 200.3, z * 0.0027 + 77.7, 2, s.wrapping_add(8)).abs();
        let chan = (1.0 - smoothstep(0.008, 0.04, rv))
            * (1.0 - smoothstep(5.0, 10.0, h))
            * smoothstep(70.0, 150.0, r0);
        if chan > 0.0 {
            h = lerp(h, h.min(-0.55), chan);
        }

        let basin = smoothstep(
            0.66,
            0.82,
            0.5 + 0.5 * fbm2(x * 0.006 + 70.0, z * 0.006 - 30.0, 2, s.wrapping_add(17)),
        ) * on_land
            * smoothstep(170.0, 300.0, r0)
            * (1.0 - mm);
        if basin > 0.0 {
            h = lerp(h, h.min(-2.4), basin * 0.92);
        }

        let wet = smoothstep(0.68, 0.84, self.moisture(x, z))
            * (1.0 - smoothstep(3.0, 7.5, h))
            * on_land
            * smoothstep(130.0, 250.0, r0);
        if wet > 0.0 {
            h = lerp(
                h,
                0.32 + 1.15 * fbm2(x * 0.05, z * 0.05, 2, s.wrapping_add(16)),
                wet,
            );
        }
        h
    }

    pub fn sample_climate(&self, x: f32, z: f32, elev: f32) -> Climate {
        let s = self.seed;
        let r0 = hypot2(x, z);
        let home = 1.0 - smoothstep(110.0, 250.0, r0);
        Climate {
            elev,
            temp: lerp(
                clampf(
                    0.5 + 1.05
                        * fbm2(
                            x * 0.0013 + 300.0,
                            z * 0.0013 + 300.0,
                            2,
                            s.wrapping_add(11),
                        ),
                    0.0,
                    1.0,
                ),
                0.5,
                home,
            ),
            moist: lerp(self.moisture(x, z), 0.5, home),
            magic: lerp(
                clampf(
                    0.5 + 1.0
                        * fbm2(
                            x * 0.0024 + 900.0,
                            z * 0.0024 - 900.0,
                            2,
                            s.wrapping_add(13),
                        ),
                    0.0,
                    1.0,
                ),
                0.45,
                home,
            ),
            wild: lerp(
                clampf(
                    0.5 + 1.05
                        * fbm2(
                            x * 0.0019 + 1300.0,
                            z * 0.0019 + 700.0,
                            2,
                            s.wrapping_add(15),
                        ),
                    0.0,
                    1.0,
                ),
                0.45,
                home,
            ),
            far: smoothstep(150.0, 330.0, r0),
        }
    }

    #[inline]
    pub fn forest(&self, x: f32, z: f32) -> f32 {
        smoothstep(
            -0.12,
            0.3,
            fbm2(x * 0.009, z * 0.009, 3, self.seed.wrapping_add(14)),
        )
    }

    pub fn road_dist(&self, x: f32, z: f32) -> f32 {
        let s = self.seed;
        let dx0 = x - js_round(x / ROAD_L) * ROAD_L;
        let dz0 = z - js_round(z / ROAD_L) * ROAD_L;
        let f = smoothstep(24.0, 96.0, hypot2(dx0, dz0));
        let ax = x + 26.0 * f * noise2(x * 0.007, z * 0.007, s.wrapping_add(9));
        let az = z + 26.0 * f * noise2(x * 0.007 + 50.0, z * 0.007 + 50.0, s.wrapping_add(10));
        let rx = (ax - js_round(ax / ROAD_L) * ROAD_L).abs();
        let rz = (az - js_round(az / ROAD_L) * ROAD_L).abs();
        rx.min(rz)
    }

    pub fn site_at(&mut self, i: i32, j: i32) -> Option<Site> {
        let slot_idx = (((i as u32).wrapping_mul(73_856_093) ^ (j as u32).wrapping_mul(19_349_663))
            as usize)
            & (SITE_CACHE_SLOTS - 1);
        let slot = &self.site_cache[slot_idx];
        if slot.valid && slot.i == i && slot.j == j {
            return slot.site;
        }
        let x = (i as f32) * ROAD_L;
        let z = (j as f32) * ROAD_L;
        let natural = self.natural_height(x, z);
        let clim = self.sample_climate(x, z, natural);
        let mut weights = [0.0_f32; BIOME_COUNT];
        let biome = biome_weights(&clim, &mut weights);
        let site = build_site_at(i, j, self.seed, natural, biome);
        self.site_cache[slot_idx] = SiteCacheSlot {
            valid: true,
            i,
            j,
            site,
        };
        site
    }

    #[inline]
    pub fn near_site(&mut self, x: f32, z: f32) -> Option<Site> {
        self.site_at(js_round(x / ROAD_L) as i32, js_round(z / ROAD_L) as i32)
    }

    pub fn sites_in_range(&mut self, x: f32, z: f32, range: f32, out: &mut Vec<Site>) {
        let i0 = ((x - range) / ROAD_L).floor() as i32;
        let i1 = ((x + range) / ROAD_L).ceil() as i32;
        let j0 = ((z - range) / ROAD_L).floor() as i32;
        let j1 = ((z + range) / ROAD_L).ceil() as i32;
        for i in i0..=i1 {
            for j in j0..=j1 {
                if let Some(s) = self.site_at(i, j)
                    && hypot2(s.x - x, s.z - z) <= range
                {
                    out.push(s);
                }
            }
        }
    }

    pub fn height(&mut self, x: f32, z: f32) -> f32 {
        let mut h = self.natural_height(x, z);
        if let Some(s) = self.near_site(x, z) {
            let k = 1.0 - smoothstep(s.r, s.r + s.fade, hypot2(x - s.x, z - s.z));
            if k > 0.0 {
                h = lerp(h, s.h, k);
            }
        }
        h
    }

    pub fn find_at(&mut self, i: i32, j: i32) -> Option<Find> {
        let slot_idx = (((i as u32).wrapping_mul(83_492_791) ^ (j as u32).wrapping_mul(29_712_150))
            as usize)
            & (FIND_CACHE_SLOTS - 1);
        let slot = &self.find_cache[slot_idx];
        if slot.valid && slot.i == i && slot.j == j {
            return slot.find;
        }
        let seed = self.seed;
        // Compute candidate site before borrowing `self` inside height closure.
        let c = CELL_SIZE_F;
        let cand_x = (((i as f32 + 0.2 + 0.6 * hash01(i, j, seed.wrapping_add(702))) * FIND_CELL
            / c)
            .floor()
            + 0.5)
            * c;
        let cand_z = (((j as f32 + 0.2 + 0.6 * hash01(i, j, seed.wrapping_add(703))) * FIND_CELL
            / c)
            .floor()
            + 0.5)
            * c;
        let near = self.near_site(cand_x, cand_z);
        let find = build_find_at(i, j, seed, |qx, qz| self.height(qx, qz), near.as_ref());
        self.find_cache[slot_idx] = FindCacheSlot {
            valid: true,
            i,
            j,
            find,
        };
        find
    }

    #[inline]
    pub fn near_find(&mut self, x: f32, z: f32) -> Option<Find> {
        self.find_at(
            (x / FIND_CELL).floor() as i32,
            (z / FIND_CELL).floor() as i32,
        )
    }

    pub fn cell_prop(&mut self, ccx: i32, ccz: i32) -> Option<ChunkProp> {
        let s = self.seed;
        let cxw = (ccx as f32 + 0.5) * CELL_SIZE_F;
        let czw = (ccz as f32 + 0.5) * CELL_SIZE_F;
        if let Some(site) = self.near_site(cxw, czw)
            && hypot2(cxw - site.x, czw - site.z) < site.clear
        {
            return None;
        }
        if let Some(find) = self.near_find(cxw, czw)
            && hypot2(cxw - find.x, czw - find.z) < find.clear
        {
            return None;
        }
        let h0 = self.height(cxw, czw);
        if h0 < 0.3 {
            return None;
        }
        if self.road_dist(cxw, czw) < 4.2 {
            return None;
        }
        let c = self.sample_climate(cxw, czw, h0);
        let mut weights = [0.0_f32; BIOME_COUNT];
        biome_weights(&c, &mut weights);

        let mut roll = hash01(ccx, ccz, s.wrapping_add(21));
        let mut bi = 0_usize;
        while bi < BIOME_COUNT - 1 {
            roll -= weights[bi];
            if roll <= 0.0 {
                break;
            }
            bi += 1;
        }

        let table = BIOMES[bi].props;
        let f = self.forest(cxw, czw);
        let mut pick = hash01(ccx, ccz, s.wrapping_add(22));
        let mut chosen = None;
        for rule in table {
            pick -= lerp(rule.lo, rule.hi, f);
            if pick <= 0.0 {
                chosen = Some(*rule);
                break;
            }
        }
        let row = chosen?;
        let def = row.prop.def();
        let scale = lerp(
            def.scale[0],
            def.scale[1],
            hash01(ccx, ccz, s.wrapping_add(23)),
        );
        let room = (CELL_SIZE_F * 0.5 - def.reach * scale - 0.04).max(0.0);
        let x = cxw + (hash01(ccx, ccz, s.wrapping_add(24)) * 2.0 - 1.0) * room;
        let z = czw + (hash01(ccx, ccz, s.wrapping_add(25)) * 2.0 - 1.0) * room;
        let y = self.height(x, z);
        let min_y = if row.prop == PropId::Reeds { 0.05 } else { 0.5 };
        if y < min_y {
            return None;
        }
        let slope = hypot2(self.height(x + 1.0, z) - y, self.height(x, z + 1.0) - y);
        let max_slope = if row.prop == PropId::Rock { 1.1 } else { 0.62 };
        if slope > max_slope {
            return None;
        }
        if row.prop != PropId::Rock
            && row.prop != PropId::Crystal
            && row.prop != PropId::Cairn
            && y > 23.0 + 3.0 * hash01(ccx, ccz, s.wrapping_add(27))
        {
            return None;
        }
        let pal = match row.pal {
            Some(p) => p,
            None => {
                let set = BIOMES[bi].leaf;
                let district =
                    0.5 + 0.5 * fbm2(x * 0.004 + 40.0, z * 0.004 - 80.0, 2, s.wrapping_add(29));
                let stray = hash01(ccx, ccz, s.wrapping_add(30));
                let u = if stray < 0.22 {
                    hash01(ccx, ccz, s.wrapping_add(31))
                } else {
                    clampf(district * 1.6 - 0.3, 0.0, 0.999)
                };
                let idx = ((u * set.len() as f32) as usize).min(set.len() - 1);
                set[idx]
            }
        };
        Some(ChunkProp {
            prop: row.prop,
            x,
            y: y - 0.06,
            z,
            scale,
            rot: hash01(ccx, ccz, s.wrapping_add(26)) * 6.2832,
            seed: hash01(ccx, ccz, s.wrapping_add(28)),
            pal,
        })
    }

    pub(crate) fn structure_prop(
        &mut self,
        spec: &StructureSpec,
        idx: usize,
        owner_i: i32,
        owner_j: i32,
        chest_opened: bool,
    ) -> ChunkProp {
        let seed = spec.seed.unwrap_or_else(|| {
            hash01(
                idx as i32,
                owner_i.wrapping_mul(31).wrapping_add(owner_j),
                self.seed.wrapping_add(40),
            )
        });
        let pal = if spec.prop == PropId::Chest && chest_opened {
            1
        } else {
            spec.pal
        };
        ChunkProp {
            prop: spec.prop,
            x: spec.x,
            y: self.height(spec.x, spec.z) - 0.04,
            z: spec.z,
            scale: if spec.scale == 0.0 { 1.0 } else { spec.scale },
            rot: spec.rot,
            seed,
            pal,
        }
    }

    /// Generates one 32×32 world chunk into `out` without allocating on the heap.
    pub fn generate_chunk(&mut self, cx: i32, cz: i32, out: &mut ChunkData) {
        const M: usize = CHUNK_SIZE + 2;
        const Q: usize = 4;
        const QN: usize = CHUNK_SIZE / Q + 1;

        out.reset(cx, cz);
        let s = self.seed;
        let x0 = (cx as f32) * CHUNK_SIZE_F;
        let z0 = (cz as f32) * CHUNK_SIZE_F;

        let mut hgrid = [0.0_f32; M * M];
        let mut min_h = 1.0e9_f32;
        let mut max_h = -1.0e9_f32;
        for j in 0..M {
            for i in 0..M {
                let h = self.height(x0 + (i as f32) - 1.0, z0 + (j as f32) - 1.0);
                hgrid[j * M + i] = h;
                if h < min_h {
                    min_h = h;
                }
                if h > max_h {
                    max_h = h;
                }
            }
        }
        out.min_h = min_h;
        out.max_h = max_h;

        let mut clim = [0.0_f32; QN * QN * 4];
        for j in 0..QN {
            for i in 0..QN {
                let c = self.sample_climate(x0 + (i * Q) as f32, z0 + (j * Q) as f32, 0.0);
                let o = (j * QN + i) * 4;
                clim[o] = c.temp;
                clim[o + 1] = c.moist;
                clim[o + 2] = c.magic;
                clim[o + 3] = c.wild;
            }
        }
        let clim_at = |i: usize, j: usize, k: usize| -> f32 {
            let fx = (i as f32) / (Q as f32);
            let fz = (j as f32) / (Q as f32);
            let ix = (fx as usize).min(QN - 2);
            let iz = (fz as usize).min(QN - 2);
            let tx = fx - (ix as f32);
            let tz = fz - (iz as f32);
            let o = (iz * QN + ix) * 4 + k;
            let a = lerp(clim[o], clim[o + 4], tx);
            let b = lerp(clim[o + QN * 4], clim[o + QN * 4 + 4], tx);
            lerp(a, b, tz)
        };

        let mid_x = x0 + CHUNK_SIZE_F * 0.5;
        let mid_z = z0 + CHUNK_SIZE_F * 0.5;
        let site = self.near_site(mid_x, mid_z);
        let far = smoothstep(150.0, 330.0, hypot2(mid_x, mid_z));

        let mut weights = [0.0_f32; BIOME_COUNT];
        for j in 0..CHUNK_SIZE {
            for i in 0..CHUNK_SIZE {
                let x = x0 + (i as f32);
                let z = z0 + (j as f32);
                let o = (j * CHUNK_SIZE + i) * 4;
                let h = hgrid[(j + 1) * M + i + 1];
                let slope = hypot2(
                    (hgrid[(j + 1) * M + i + 2] - hgrid[(j + 1) * M + i]) * 0.5,
                    (hgrid[(j + 2) * M + i + 1] - hgrid[j * M + i + 1]) * 0.5,
                );
                let climate = Climate {
                    elev: h,
                    temp: clim_at(i, j, 0),
                    moist: clim_at(i, j, 1),
                    magic: clim_at(i, j, 2),
                    wild: clim_at(i, j, 3),
                    far,
                };
                let dom = biome_weights(&climate, &mut weights);
                out.biome[j * CHUNK_SIZE + i] = dom as u8;

                let vary = 0.5 + 0.5 * fbm2(x * 0.045, z * 0.045, 2, s.wrapping_add(30));
                let mut r = 0.0_f32;
                let mut g = 0.0_f32;
                let mut b = 0.0_f32;
                let mut grass = 0.0_f32;
                let mut sand = 0.0_f32;
                let mut flowers = 0.0_f32;
                let mut rr = 0.0_f32;
                let mut rg = 0.0_f32;
                let mut rb = 0.0_f32;
                let mut cold = 0.0_f32;

                for k in 0..BIOME_COUNT {
                    let w = weights[k];
                    if w < 0.004 {
                        continue;
                    }
                    let bm = &BIOMES[k];
                    r += w * lerp(bm.ground[0], bm.ground2[0], vary);
                    g += w * lerp(bm.ground[1], bm.ground2[1], vary);
                    b += w * lerp(bm.ground[2], bm.ground2[2], vary);
                    rr += w * bm.rock[0];
                    rg += w * bm.rock[1];
                    rb += w * bm.rock[2];
                    grass += w * bm.grass;
                    sand += w * bm.sand;
                    flowers += w * bm.flowers;
                    cold += w * bm.snow;
                }

                let beach = 1.0 - smoothstep(0.35, 1.3, h);
                if beach > 0.0 {
                    r = lerp(r, 0.886, beach);
                    g = lerp(g, 0.76, beach);
                    b = lerp(b, 0.55, beach);
                }
                sand = sand.max(beach);
                grass *= 1.0 - beach;

                let rock = smoothstep(0.62, 1.0, slope) * smoothstep(0.2, 1.5, h);
                r = lerp(r, rr, rock);
                g = lerp(g, rg, rock);
                b = lerp(b, rb, rock);

                let drift = noise2(x * 0.05, z * 0.05, s.wrapping_add(31));
                let cold_bias = if h > 0.3 { 0.4 } else { -1.0 };
                let snow = smoothstep(21.0, 26.0, h + 3.0 * drift)
                    .max(cold * smoothstep(-0.75, 0.1, drift + cold_bias))
                    * (1.0 - rock * 0.75);
                r = lerp(r, 0.93, snow);
                g = lerp(g, 0.95, snow);
                b = lerp(b, 1.0, snow);

                let mut path = (1.0 - smoothstep(1.3, 2.6, self.road_dist(x, z)))
                    * smoothstep(0.1, 0.5, h)
                    * (1.0 - smoothstep(0.55, 0.8, slope));
                let mut paved = 0.0_f32;
                if let Some(st) = &site {
                    let d = hypot2(x - st.x, z - st.z);
                    let yard = 1.0
                        - smoothstep(
                            st.plaza - 1.2,
                            st.plaza + 0.6,
                            d + 1.2 * noise2(x * 0.3, z * 0.3, s.wrapping_add(32)),
                        );
                    if st.ground == SiteGround::Dirt {
                        path = path.max(yard);
                    } else {
                        paved = yard;
                    }
                }
                if path > 0.0 {
                    r = lerp(r, 0.886, path * 0.9);
                    g = lerp(g, 0.737, path * 0.9);
                    b = lerp(b, 0.51, path * 0.9);
                }
                if paved > 0.0 {
                    r = lerp(r, 0.925, paved);
                    g = lerp(g, 0.78, paved);
                    b = lerp(b, 0.69, paved);
                }
                path = (path * 0.5).max(paved);
                let bare = rock.max(snow).max((path * 2.0).max(paved));
                grass *= 1.0 - bare.min(1.0);

                out.height[o] = h;
                out.height[o + 2] = flowers * grass;
                out.height[o + 3] = smoothstep(0.9, 0.0, h);
                out.color[o] = to_u8(r * 255.0);
                out.color[o + 1] = to_u8(g * 255.0);
                out.color[o + 2] = to_u8(b * 255.0);
                out.color[o + 3] = to_u8(path * 255.0);
                out.mat[o] = to_u8(grass * 255.0);
                out.mat[o + 1] = to_u8(sand * (1.0 - rock) * 255.0);
                out.mat[o + 2] = to_u8(snow * 255.0);
                out.mat[o + 3] = to_u8(rock * 255.0);
            }
        }

        if let Some(st) = &site
            && hypot2(st.x - mid_x, st.z - mid_z) < st.clear + CHUNK_SIZE_F
        {
            let chest_opened = self.opened.contains(&OpenedKey::Site(st.i, st.j));
            for (idx, spec) in st.structures().iter().enumerate() {
                let p = self.structure_prop(spec, idx, st.i, st.j, chest_opened);
                place_structure_prop(&p, x0, z0, out);
            }
        }

        let fi0 = ((mid_x - CHUNK_SIZE_F) / FIND_CELL).floor() as i32;
        let fi1 = ((mid_x + CHUNK_SIZE_F) / FIND_CELL).floor() as i32;
        let fj0 = ((mid_z - CHUNK_SIZE_F) / FIND_CELL).floor() as i32;
        let fj1 = ((mid_z + CHUNK_SIZE_F) / FIND_CELL).floor() as i32;
        for fi in fi0..=fi1 {
            for fj in fj0..=fj1 {
                let Some(f) = self.find_at(fi, fj) else {
                    continue;
                };
                if hypot2(f.x - mid_x, f.z - mid_z) > CHUNK_SIZE_F {
                    continue;
                }
                let chest_opened = self.opened.contains(&OpenedKey::Find(f.i, f.j));
                for (idx, spec) in f.structures().iter().enumerate() {
                    let p = self.structure_prop(spec, idx, f.i, f.j, chest_opened);
                    place_structure_prop(&p, x0, z0, out);
                }
            }
        }

        let gcx = cx.wrapping_mul(CELLS_PER_CHUNK as i32);
        let gcz = cz.wrapping_mul(CELLS_PER_CHUNK as i32);
        for cj in -1..=(CELLS_PER_CHUNK as i32) {
            for ci in -1..=(CELLS_PER_CHUNK as i32) {
                let Some(p) = self.cell_prop(gcx.wrapping_add(ci), gcz.wrapping_add(cj)) else {
                    continue;
                };
                shade_prop(&p, x0, z0, out);
                if ci < 0 || cj < 0 || ci >= CELLS_PER_CHUNK as i32 || cj >= CELLS_PER_CHUNK as i32
                {
                    continue;
                }
                if stamp_prop(&p, ci as usize, cj as usize, x0, z0, out) {
                    out.push_prop(p);
                }
            }
        }

        let mut max_h = out.max_h;
        for p in out.props() {
            let top = p.y + p.prop.def().height * p.scale;
            if top > max_h {
                max_h = top;
            }
        }
        out.max_h = max_h;
        let _ = CELL_SIZE;
    }
}

fn shade_prop(p: &ChunkProp, x0: f32, z0: f32, out: &mut ChunkData) {
    let def = p.prop.def();
    let r = def.reach * p.scale * 1.35;
    let strength = (0.3 + def.height * 0.12).min(0.85);
    let i0 = ((p.x - r - x0).floor() as i32).max(0);
    let i1 = ((p.x + r - x0).ceil() as i32).min(CHUNK_SIZE as i32 - 1);
    let j0 = ((p.z - r - z0).floor() as i32).max(0);
    let j1 = ((p.z + r - z0).ceil() as i32).min(CHUNK_SIZE as i32 - 1);
    for j in j0..=j1 {
        for i in i0..=i1 {
            let d = hypot2(x0 + (i as f32) - p.x, z0 + (j as f32) - p.z);
            let v = strength * (1.0 - smoothstep(0.35 * r, r, d));
            let o = ((j as usize) * CHUNK_SIZE + (i as usize)) * 4 + 1;
            if v > out.height[o] {
                out.height[o] = v;
            }
        }
    }
}

pub(crate) fn stamp_prop(
    p: &ChunkProp,
    ci: usize,
    cj: usize,
    x0: f32,
    z0: f32,
    out: &mut ChunkData,
) -> bool {
    let o = (cj * CELLS_PER_CHUNK + ci) * 4;
    if out.props_a[o + 3] != 0.0 {
        return false;
    }
    out.props_a[o] = p.x - (x0 + (ci as f32 + 0.5) * CELL_SIZE_F);
    out.props_a[o + 1] = p.z - (z0 + (cj as f32 + 0.5) * CELL_SIZE_F);
    out.props_a[o + 2] = p.y;
    out.props_a[o + 3] = f32::from(p.prop.type_num());
    out.props_b[o] = to_u8((p.rot / 6.2832).rem_euclid(1.0) * 255.0);
    out.props_b[o + 1] = to_u8(clampf(p.scale * 0.5, 0.0, 1.0) * 255.0);
    out.props_b[o + 2] = to_u8(p.seed * 255.0);
    out.props_b[o + 3] = p.pal;
    true
}

fn place_structure_prop(p: &ChunkProp, x0: f32, z0: f32, out: &mut ChunkData) {
    let r = p.prop.def().reach * p.scale;
    if p.x + r < x0 - 2.0
        || p.x - r > x0 + CHUNK_SIZE_F + 2.0
        || p.z + r < z0 - 2.0
        || p.z - r > z0 + CHUNK_SIZE_F + 2.0
    {
        return;
    }
    shade_prop(p, x0, z0, out);
    if p.x >= x0 && p.x < x0 + CHUNK_SIZE_F && p.z >= z0 && p.z < z0 + CHUNK_SIZE_F {
        out.push_prop(*p);
    }
    for cj in 0..CELLS_PER_CHUNK {
        for ci in 0..CELLS_PER_CHUNK {
            let cx0 = x0 + (ci as f32) * CELL_SIZE_F;
            let cz0 = z0 + (cj as f32) * CELL_SIZE_F;
            let nx = clampf(p.x, cx0, cx0 + CELL_SIZE_F);
            let nz = clampf(p.z, cz0, cz0 + CELL_SIZE_F);
            if hypot2(nx - p.x, nz - p.z) < r {
                let _ = stamp_prop(p, ci, cj, x0, z0, out);
            }
        }
    }
}
