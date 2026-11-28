// Ported from Brushwild (MIT) src/world/dungeon.js — see THIRD_PARTY_NOTICES.md

use rb_sim_math::{atan2, clampf};
use rb_sim_rng::{Mulberry32, hash01};

use super::biomes::BiomeId;
use super::noise::{lerp, noise2, to_u8};
use super::props::PropId;
use super::worldgen::stamp_prop;
use super::{CELL_SIZE_F, CELLS_PER_CHUNK, CHUNK_SIZE, CHUNK_SIZE_F, ChunkData, ChunkProp};

pub const DUNGEON_TILE: i32 = 4;
pub const DUNGEON_TILE_F: f32 = 4.0;
pub const DUNGEON_GRID: usize = 30;
pub const DUNGEON_SIZE: u32 = (DUNGEON_GRID as u32) * (DUNGEON_TILE as u32);
pub const MAX_DUNGEON_ROOMS: usize = 9;

const FLOOR_H: f32 = 2.0;
const WALL_H: f32 = 6.2;
const TILE_ROCK: u8 = 0;
const TILE_OPEN: u8 = 1;
const TILE_POOL: u8 = 2;

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DungeonTheme {
    Crypt = 0,
    Cave = 1,
}

impl DungeonTheme {
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Cave,
            _ => Self::Crypt,
        }
    }

    pub const fn biome(self) -> BiomeId {
        match self {
            Self::Crypt => BiomeId::Crypt,
            Self::Cave => BiomeId::Cave,
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DungeonRoomKind {
    Entrance = 0,
    Boss = 1,
    Hoard = 2,
    Hall = 3,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DungeonRoom {
    pub kind: DungeonRoomKind,
    pub index: u8,
    pub tiles: u16,
    pub x: f32,
    pub z: f32,
    pub x0: f32,
    pub z0: f32,
    pub x1: f32,
    pub z1: f32,
}

impl Default for DungeonRoom {
    fn default() -> Self {
        Self {
            kind: DungeonRoomKind::Hall,
            index: 0,
            tiles: 0,
            x: 0.0,
            z: 0.0,
            x0: 0.0,
            z0: 0.0,
            x1: 0.0,
            z1: 0.0,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct RawRoom {
    x: i32,
    z: i32,
    w: i32,
    h: i32,
    links: u8,
}

impl RawRoom {
    #[inline]
    fn centre(&self) -> (i32, i32) {
        (self.x + self.w / 2, self.z + self.h / 2)
    }
}

struct ThemeSpec {
    floor: [f32; 3],
    floor2: [f32; 3],
    path: f32,
    sand: f32,
    moss: f32,
    wobble: f32,
    torch: f32,
    decor: &'static [(PropId, f32)],
    pools: u8,
}

const CRYPT_SPEC: ThemeSpec = ThemeSpec {
    floor: [0.70, 0.65, 0.58],
    floor2: [0.62, 0.59, 0.54],
    path: 1.0,
    sand: 0.0,
    moss: 0.05,
    wobble: 0.0,
    torch: 0.9,
    decor: &[
        (PropId::Pillar, 1.0),
        (PropId::Cairn, 0.35),
        (PropId::Stone, 0.35),
    ],
    pools: 0,
};

const CAVE_SPEC: ThemeSpec = ThemeSpec {
    floor: [0.62, 0.54, 0.44],
    floor2: [0.55, 0.50, 0.43],
    path: 0.5,
    sand: 0.35,
    moss: 0.25,
    wobble: 1.7,
    torch: 0.45,
    decor: &[
        (PropId::Rock, 1.0),
        (PropId::Crystal, 0.3),
        (PropId::Mushroom, 0.35),
        (PropId::Stump, 0.15),
    ],
    pools: 2,
};

fn spec_of(theme: DungeonTheme) -> &'static ThemeSpec {
    match theme {
        DungeonTheme::Crypt => &CRYPT_SPEC,
        DungeonTheme::Cave => &CAVE_SPEC,
    }
}

/// Deterministic crypt and cave generator (`procedural-rpg` `createDungeonGen`).
#[derive(Clone)]
pub struct DungeonGen {
    seed: i32,
    theme: DungeonTheme,
    grid: [u8; DUNGEON_GRID * DUNGEON_GRID],
    room_of: [i8; DUNGEON_GRID * DUNGEON_GRID],
    raw_rooms: [RawRoom; MAX_DUNGEON_ROOMS],
    rooms_out: [DungeonRoom; MAX_DUNGEON_ROOMS],
    room_count: u8,
    entrance_idx: u8,
    boss_idx: Option<u8>,
    hoard_idx: Option<u8>,
    hoard_opened: bool,
}

impl DungeonGen {
    pub fn new(seed: i32, theme: DungeonTheme) -> Self {
        let spec = spec_of(theme);
        let mut rnd = Mulberry32::new(seed);
        let mut grid = [TILE_ROCK; DUNGEON_GRID * DUNGEON_GRID];
        let mut room_of = [-1_i8; DUNGEON_GRID * DUNGEON_GRID];
        let mut raw_rooms = [RawRoom::default(); MAX_DUNGEON_ROOMS];
        let mut room_count = 0_usize;

        for _ in 0..400 {
            if room_count >= MAX_DUNGEON_ROOMS {
                break;
            }
            let w = 3 + (rnd.next_f32() * 4.0) as i32;
            let h = 3 + (rnd.next_f32() * 4.0) as i32;
            let x = 1 + (rnd.next_f32() * (DUNGEON_GRID as i32 - w - 2) as f32) as i32;
            let z = 1 + (rnd.next_f32() * (DUNGEON_GRID as i32 - h - 2) as f32) as i32;
            let overlaps = raw_rooms[..room_count].iter().any(|r| {
                x < r.x + r.w + 1 && x + w + 1 > r.x && z < r.z + r.h + 1 && z + h + 1 > r.z
            });
            if overlaps {
                continue;
            }
            raw_rooms[room_count] = RawRoom {
                x,
                z,
                w,
                h,
                links: 0,
            };
            room_count += 1;
        }

        for (i, r) in raw_rooms[..room_count].iter().enumerate() {
            for j in r.z..(r.z + r.h) {
                for k in r.x..(r.x + r.w) {
                    let idx = (j as usize) * DUNGEON_GRID + (k as usize);
                    grid[idx] = TILE_OPEN;
                    room_of[idx] = i as i8;
                }
            }
        }

        let mut carve = |ai: usize, bi: usize, rnd: &mut Mulberry32, raw_rooms: &mut [RawRoom]| {
            let (ax, az) = raw_rooms[ai].centre();
            let (bx, bz) = raw_rooms[bi].centre();
            let across = rnd.next_f32() < 0.5;
            let mut run = |x0: i32, z0: i32, x1: i32, z1: i32| {
                let dx = (x1 - x0).signum();
                let dz = (z1 - z0).signum();
                let mut x = x0;
                let mut z = z0;
                loop {
                    let idx = (z as usize) * DUNGEON_GRID + (x as usize);
                    if grid[idx] == TILE_ROCK {
                        grid[idx] = TILE_OPEN;
                    }
                    if x == x1 && z == z1 {
                        break;
                    }
                    if x != x1 {
                        x += dx;
                    } else {
                        z += dz;
                    }
                }
            };
            if across {
                run(ax, az, bx, az);
                run(bx, az, bx, bz);
            } else {
                run(ax, az, ax, bz);
                run(ax, bz, bx, bz);
            }
            raw_rooms[ai].links = raw_rooms[ai].links.saturating_add(1);
            raw_rooms[bi].links = raw_rooms[bi].links.saturating_add(1);
        };

        let dist = |a: &RawRoom, b: &RawRoom| -> i32 {
            let (ax, az) = a.centre();
            let (bx, bz) = b.centre();
            (ax - bx).abs() + (az - bz).abs()
        };

        if room_count > 0 {
            let mut in_tree = [0_usize; MAX_DUNGEON_ROOMS];
            let mut in_len = 1_usize;
            let mut in_mask = 1_u16;
            let mut edges = [(0_usize, 0_usize); MAX_DUNGEON_ROOMS];
            let mut edge_len = 0_usize;

            while in_len < room_count {
                let mut best: Option<(usize, usize, i32)> = None;
                for &i in &in_tree[..in_len] {
                    for j in 0..room_count {
                        if (in_mask & (1 << j)) != 0 {
                            continue;
                        }
                        let d = dist(&raw_rooms[i], &raw_rooms[j]);
                        if best.is_none_or(|(_, _, bd)| d < bd) {
                            best = Some((i, j, d));
                        }
                    }
                }
                let Some((bi, bj, _)) = best else {
                    break;
                };
                in_tree[in_len] = bj;
                in_len += 1;
                in_mask |= 1 << bj;
                edges[edge_len] = (bi, bj);
                edge_len += 1;
            }
            for &(i, j) in &edges[..edge_len] {
                carve(i, j, &mut rnd, &mut raw_rooms);
            }
            if room_count > 4 {
                for _ in 0..2 {
                    let i = ((rnd.next_f32() * room_count as f32) as usize).min(room_count - 1);
                    let j = ((rnd.next_f32() * room_count as f32) as usize).min(room_count - 1);
                    if i != j && dist(&raw_rooms[i], &raw_rooms[j]) < 14 {
                        carve(i, j, &mut rnd, &mut raw_rooms);
                    }
                }
            }
        }

        // Entrance: largest `z + h`, stable tie-break on smallest index.
        let mut entrance = 0_usize;
        for i in 1..room_count {
            if raw_rooms[i].z + raw_rooms[i].h > raw_rooms[entrance].z + raw_rooms[entrance].h {
                entrance = i;
            }
        }

        let mut steps = [-1_i32; DUNGEON_GRID * DUNGEON_GRID];
        if room_count > 0 {
            let (sx, sz) = raw_rooms[entrance].centre();
            let start = (sz as usize) * DUNGEON_GRID + (sx as usize);
            let mut q = [0_usize; DUNGEON_GRID * DUNGEON_GRID];
            let mut q_len = 1_usize;
            q[0] = start;
            steps[start] = 0;
            let mut head = 0_usize;
            while head < q_len {
                let c = q[head];
                head += 1;
                let x = (c % DUNGEON_GRID) as i32;
                let z = (c / DUNGEON_GRID) as i32;
                for [dx, dz] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                    let nx = x + dx;
                    let nz = z + dz;
                    if nx < 0 || nz < 0 || nx >= DUNGEON_GRID as i32 || nz >= DUNGEON_GRID as i32 {
                        continue;
                    }
                    let n = (nz as usize) * DUNGEON_GRID + (nx as usize);
                    if grid[n] != TILE_ROCK && steps[n] < 0 {
                        steps[n] = steps[c] + 1;
                        q[q_len] = n;
                        q_len += 1;
                    }
                }
            }
        }

        let walk = |i: usize| -> i32 {
            let (x, z) = raw_rooms[i].centre();
            steps[(z as usize) * DUNGEON_GRID + (x as usize)]
        };

        let mut boss: Option<usize> = None;
        let mut bs = -1.0_f32;
        for (i, r) in raw_rooms[..room_count].iter().enumerate() {
            if i == entrance {
                continue;
            }
            let s = (walk(i) as f32) + (r.w * r.h) as f32 * 0.4;
            if s > bs {
                bs = s;
                boss = Some(i);
            }
        }

        let mut hoard: Option<usize> = None;
        let mut hs = -1_i32;
        for (i, r) in raw_rooms[..room_count].iter().enumerate() {
            if i == entrance || Some(i) == boss {
                continue;
            }
            let s = walk(i) + if r.links <= 1 { 20 } else { 0 };
            if s > hs {
                hs = s;
                hoard = Some(i);
            }
        }

        let mut pools = spec.pools;
        for (i, r) in raw_rooms[..room_count].iter().enumerate() {
            if pools == 0
                || i == entrance
                || Some(i) == boss
                || Some(i) == hoard
                || r.w < 5
                || r.h < 4
            {
                continue;
            }
            pools -= 1;
            let px = r.x + 1 + (rnd.next_f32() * (r.w - 3) as f32) as i32;
            let pz = r.z + 1 + (rnd.next_f32() * (r.h - 3) as f32) as i32;
            for j in pz..(pz + 2) {
                for k in px..(px + 2) {
                    grid[(j as usize) * DUNGEON_GRID + (k as usize)] = TILE_POOL;
                }
            }
        }

        let mut rooms_out = [DungeonRoom::default(); MAX_DUNGEON_ROOMS];
        for (i, r) in raw_rooms[..room_count].iter().enumerate() {
            let kind = if i == entrance {
                DungeonRoomKind::Entrance
            } else if Some(i) == boss {
                DungeonRoomKind::Boss
            } else if Some(i) == hoard {
                DungeonRoomKind::Hoard
            } else {
                DungeonRoomKind::Hall
            };
            let (cx, cz) = r.centre();
            rooms_out[i] = DungeonRoom {
                kind,
                index: i as u8,
                tiles: (r.w * r.h) as u16,
                x: (cx * DUNGEON_TILE) as f32 + DUNGEON_TILE_F * 0.5,
                z: (cz * DUNGEON_TILE) as f32 + DUNGEON_TILE_F * 0.5,
                x0: (r.x * DUNGEON_TILE) as f32,
                z0: (r.z * DUNGEON_TILE) as f32,
                x1: ((r.x + r.w) * DUNGEON_TILE) as f32,
                z1: ((r.z + r.h) * DUNGEON_TILE) as f32,
            };
        }

        Self {
            seed,
            theme,
            grid,
            room_of,
            raw_rooms,
            rooms_out,
            room_count: room_count as u8,
            entrance_idx: entrance as u8,
            boss_idx: boss.map(|i| i as u8),
            hoard_idx: hoard.map(|i| i as u8),
            hoard_opened: false,
        }
    }

    #[inline]
    pub const fn seed(&self) -> i32 {
        self.seed
    }

    #[inline]
    pub const fn theme(&self) -> DungeonTheme {
        self.theme
    }

    #[inline]
    pub const fn size(&self) -> u32 {
        DUNGEON_SIZE
    }

    pub fn open_hoard(&mut self) {
        self.hoard_opened = true;
    }

    #[inline]
    pub fn rooms(&self) -> &[DungeonRoom] {
        &self.rooms_out[..self.room_count as usize]
    }

    pub fn entrance(&self) -> Option<&DungeonRoom> {
        if self.room_count == 0 {
            None
        } else {
            Some(&self.rooms_out[self.entrance_idx as usize])
        }
    }

    pub fn boss(&self) -> Option<&DungeonRoom> {
        self.boss_idx.map(|i| &self.rooms_out[i as usize])
    }

    pub fn hoard(&self) -> Option<&DungeonRoom> {
        self.hoard_idx.map(|i| &self.rooms_out[i as usize])
    }

    #[inline]
    fn at(&self, tx: i32, tz: i32) -> u8 {
        if tx < 0 || tz < 0 || tx >= DUNGEON_GRID as i32 || tz >= DUNGEON_GRID as i32 {
            TILE_ROCK
        } else {
            self.grid[(tz as usize) * DUNGEON_GRID + (tx as usize)]
        }
    }

    fn tile_at_world(&self, x: f32, z: f32) -> u8 {
        let spec = spec_of(self.theme);
        let mut sx = x;
        let mut sz = z;
        if spec.wobble != 0.0 {
            sx += noise2(x * 0.19, z * 0.19, self.seed.wrapping_add(3)) * spec.wobble;
            sz += noise2(x * 0.19 + 40.0, z * 0.19 - 17.0, self.seed.wrapping_add(4)) * spec.wobble;
        }
        self.at(
            (sx / DUNGEON_TILE_F).floor() as i32,
            (sz / DUNGEON_TILE_F).floor() as i32,
        )
    }

    pub fn height(&self, x: f32, z: f32) -> f32 {
        let t = self.tile_at_world(x, z);
        if t == TILE_ROCK {
            WALL_H + noise2(x * 0.3, z * 0.3, self.seed.wrapping_add(5)) * 0.35
        } else if t == TILE_POOL {
            -0.55
        } else {
            FLOOR_H + noise2(x * 0.15, z * 0.15, self.seed.wrapping_add(6)) * 0.1
        }
    }

    #[inline]
    pub fn is_open(&self, x: f32, z: f32) -> bool {
        self.tile_at_world(x, z) == TILE_OPEN && self.height(x, z) > 1.0
    }

    pub fn tile_prop(&self, tx: i32, tz: i32) -> Option<ChunkProp> {
        if self.at(tx, tz) != TILE_OPEN {
            return None;
        }
        let spec = spec_of(self.theme);
        let ri = self.room_of[(tz as usize) * DUNGEON_GRID + (tx as usize)];
        let cx = (tx * DUNGEON_TILE) as f32 + DUNGEON_TILE_F * 0.5;
        let cz = (tz * DUNGEON_TILE) as f32 + DUNGEON_TILE_F * 0.5;
        let h = |k: i32| {
            hash01(
                tx.wrapping_mul(7).wrapping_add(k),
                tz.wrapping_mul(13).wrapping_sub(k),
                self.seed.wrapping_add(900).wrapping_add(k),
            )
        };

        let make =
            |prop: PropId, x: f32, z: f32, rot: f32, scale: f32, seed: f32, pal: u8| ChunkProp {
                prop,
                x,
                y: self.height(x, z) - 0.04,
                z,
                scale,
                rot,
                seed,
                pal,
            };

        if ri >= 0 {
            let r_idx = ri as u8;
            let room = &self.raw_rooms[ri as usize];
            let (rx, rz) = room.centre();
            if tx == rx && tz == rz {
                if r_idx == self.entrance_idx {
                    return Some(make(PropId::Waystone, cx, cz, 0.0, 0.9, 0.3, 0));
                }
                if Some(r_idx) == self.hoard_idx {
                    return Some(make(
                        PropId::Chest,
                        cx,
                        cz,
                        h(1) * 6.28,
                        1.0,
                        0.5,
                        u8::from(self.hoard_opened),
                    ));
                }
                return None;
            }
            if Some(r_idx) == self.boss_idx
                && self.theme == DungeonTheme::Crypt
                && (tx == room.x || tx == room.x + room.w - 1)
                && (tz == room.z || tz == room.z + room.h - 1)
            {
                return Some(make(PropId::Pillar, cx, cz, h(2) * 6.28, 1.0, 0.9, 0));
            }
        }

        let dirs: [[i32; 2]; 4] = [[1, 0], [-1, 0], [0, 1], [0, -1]];
        let mut walls = [[0_i32; 2]; 4];
        let mut wall_len = 0_usize;
        for d in dirs {
            if self.at(tx + d[0], tz + d[1]) == TILE_ROCK {
                walls[wall_len] = d;
                wall_len += 1;
            }
        }

        if wall_len > 0 && h(3) < spec.torch * 0.42 && (tx + tz).rem_euclid(2) == 0 {
            let pick = ((h(4) * wall_len as f32) as usize).min(wall_len - 1);
            let [dx, dz] = walls[pick];
            let x = cx + (dx as f32) * 1.35;
            let z = cz + (dz as f32) * 1.35;
            return Some(make(
                PropId::Torch,
                x,
                z,
                atan2(dx as f32, -(dz as f32)),
                1.0,
                h(5),
                0,
            ));
        }

        if ri >= 0 && wall_len > 0 && h(6) < 0.28 {
            let mut chosen = None;
            for (k, &(prop, w)) in spec.decor.iter().enumerate() {
                if h(7 + k as i32) < w * 0.5 {
                    chosen = Some(prop);
                    break;
                }
            }
            let prop = chosen?;
            let def = prop.def();
            let room_space = (CELL_SIZE_F * 0.5 - def.reach - 0.1).max(0.0);
            let x = cx + (h(12) * 2.0 - 1.0) * room_space;
            let z = cz + (h(13) * 2.0 - 1.0) * room_space;
            return Some(make(
                prop,
                x,
                z,
                h(14) * 6.28,
                lerp(def.scale[0], def.scale[1], h(16)),
                h(15),
                0,
            ));
        }
        None
    }

    /// Generates one 32×32 dungeon chunk into `out` without allocating on the heap.
    pub fn generate_chunk(&self, cx: i32, cz: i32, out: &mut ChunkData) {
        out.reset(cx, cz);
        let spec = spec_of(self.theme);
        let biome_idx = self.theme.biome() as u8;
        out.biome.fill(biome_idx);

        let x0 = (cx as f32) * CHUNK_SIZE_F;
        let z0 = (cz as f32) * CHUNK_SIZE_F;
        let near_offs: [[f32; 2]; 8] = [
            [2.0, 0.0],
            [-2.0, 0.0],
            [0.0, 2.0],
            [0.0, -2.0],
            [3.0, 3.0],
            [-3.0, -3.0],
            [3.0, -3.0],
            [-3.0, 3.0],
        ];

        for j in 0..CHUNK_SIZE {
            for i in 0..CHUNK_SIZE {
                let x = x0 + (i as f32);
                let z = z0 + (j as f32);
                let o = (j * CHUNK_SIZE + i) * 4;
                let h = self.height(x, z);
                let wall = h > FLOOR_H + 1.6;
                let mut near = 0_u32;
                if !wall {
                    for &[dx, dz] in &near_offs {
                        if self.height(x + dx, z + dz) > FLOOR_H + 1.6 {
                            near += 1;
                        }
                    }
                }
                let vary = 0.5 + 0.5 * noise2(x * 0.09, z * 0.09, self.seed.wrapping_add(7));
                out.height[o] = h;
                out.height[o + 1] = if wall {
                    0.0
                } else {
                    ((near as f32) * 0.09).min(0.55)
                };
                out.height[o + 2] = 0.0;
                out.height[o + 3] = if h < 0.6 { 1.0 } else { 0.0 };

                let g = if wall {
                    [0.55, 0.52, 0.5]
                } else {
                    [
                        lerp(spec.floor[0], spec.floor2[0], vary),
                        lerp(spec.floor[1], spec.floor2[1], vary),
                        lerp(spec.floor[2], spec.floor2[2], vary),
                    ]
                };
                out.color[o] = to_u8(g[0] * 255.0);
                out.color[o + 1] = to_u8(g[1] * 255.0);
                out.color[o + 2] = to_u8(g[2] * 255.0);
                out.color[o + 3] = if wall || h < 0.6 {
                    0
                } else {
                    to_u8(spec.path * 255.0)
                };

                let moss = if wall {
                    0.0
                } else {
                    clampf(
                        spec.moss * (0.5 + noise2(x * 0.2, z * 0.2, self.seed.wrapping_add(8))),
                        0.0,
                        1.0,
                    )
                };
                out.mat[o] = to_u8(moss * 255.0);
                out.mat[o + 1] = if wall { 0 } else { to_u8(spec.sand * 255.0) };
                out.mat[o + 2] = 0;
                out.mat[o + 3] = if wall { 255 } else { 0 };

                if h < out.min_h {
                    out.min_h = h;
                }
                if h > out.max_h {
                    out.max_h = h;
                }
            }
        }

        let gcx = cx.wrapping_mul(CELLS_PER_CHUNK as i32);
        let gcz = cz.wrapping_mul(CELLS_PER_CHUNK as i32);
        for cj in 0..CELLS_PER_CHUNK {
            for ci in 0..CELLS_PER_CHUNK {
                let Some(p) =
                    self.tile_prop(gcx.wrapping_add(ci as i32), gcz.wrapping_add(cj as i32))
                else {
                    continue;
                };
                let _ = stamp_prop(&p, ci, cj, x0, z0, out);
                out.push_prop(p);
                let top = p.y + p.prop.def().height * p.scale;
                if top > out.max_h {
                    out.max_h = top;
                }
            }
        }
    }
}
