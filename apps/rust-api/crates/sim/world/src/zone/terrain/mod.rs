// Ported from Brushwild (MIT) src/world/{worldgen,biomes,sites,finds,props,dungeon,world}.js — see THIRD_PARTY_NOTICES.md

//! Procedural world and dungeon terrain (`docs/specs/mmo.md` §5.3):
//! - [`WorldGen`] & [`DungeonGen`]: 32-unit [`ChunkData`] matching `packages/renderer-three/src/pencil`.
//! - [`TerrainWorld`]: chunk-cached client/query helper (`src/world/world.js`).
//! - [`ZoneTerrain`] & [`CollisionGrid`]: server-side 1024×1024 collision bitgrid (128 KiB),
//!   4-unit height grid for LoS, and site / find / gate / area lists.

// Reference `procedural-rpg` uses literal decimal constants (`1.4142`, `6.28`, `6.2832`, `3.14`);
// keeping the exact literals preserves terrain parity with `packages/renderer-three/src/pencil`.
#![allow(clippy::approx_constant)]

pub mod biomes;
pub mod dungeon;
pub mod finds;
pub mod grid;
pub mod noise;
pub mod path;
pub mod props;
pub mod sites;
pub mod worldgen;

use std::collections::BTreeMap;

use crate::StateHasher;

pub use biomes::{
    BIOME_COUNT, BIOMES, BiomeDef, BiomeId, BiomePropRule, Climate, LEAF_PALETTE, biome_weights,
};
pub use dungeon::{
    DUNGEON_GRID, DUNGEON_SIZE, DUNGEON_TILE, DungeonGen, DungeonRoom, DungeonRoomKind,
    DungeonTheme, MAX_DUNGEON_ROOMS,
};
pub use finds::{FIND_CELL, Find, FindKind, MAX_FIND_STRUCTURES};
pub use grid::{
    CollisionGrid, GateSide, HeightGrid, ZoneArea, ZoneAreaKind, ZoneGate, ZoneTerrain,
};
pub use props::{PROP_COUNT, PROPS, PropDef, PropId, PropLight};
pub use sites::{
    DelveKind, ENDS, FIRST_NAMES, HEARTHMERE_NPCS, MAX_SITE_NPCS, MAX_SITE_STRUCTURES, ROOTS, Site,
    SiteGround, SiteKind, SiteNpc, SiteNpcRole, StructureSpec, face_toward, format_place_name,
    place_name_parts,
};
pub use worldgen::WorldGen;

/// Reference world seed (`GAME.SEED` in `packages/renderer-three/src/pencil/vendor/config.js`).
pub const DEFAULT_WORLD_SEED: i32 = 20_261_123;

pub const WORLD_TEX: usize = 256;
pub const CHUNK_SIZE: usize = 32;
pub const CHUNK_SIZE_F: f32 = 32.0;
pub const CELL_SIZE: u32 = 4;
pub const CELL_SIZE_F: f32 = 4.0;
pub const CELLS_PER_CHUNK: usize = CHUNK_SIZE / (CELL_SIZE as usize);
pub const SEA_LEVEL: f32 = 0.0;
pub const PROP_HMAX: f32 = 9.5;
pub const ROAD_L: f32 = 256.0;

pub const ZONE_SIZE: u32 = 1024;
pub const ZONE_HALF: i32 = 512;
pub const ZONE_CHUNKS: i32 = 32;
pub const LOS_CELL: u32 = 4;
pub const LOS_CELL_F: f32 = 4.0;

pub const CHUNK_HEIGHT_LEN: usize = CHUNK_SIZE * CHUNK_SIZE * 4;
pub const CHUNK_RGBA_LEN: usize = CHUNK_SIZE * CHUNK_SIZE * 4;
pub const CHUNK_PROPS_A_LEN: usize = CELLS_PER_CHUNK * CELLS_PER_CHUNK * 4;
pub const CHUNK_PROPS_B_LEN: usize = CELLS_PER_CHUNK * CELLS_PER_CHUNK * 4;
pub const CHUNK_BIOME_LEN: usize = CHUNK_SIZE * CHUNK_SIZE;
pub const MAX_CHUNK_PROPS: usize = 128;
pub const PACKED_PROP_FLOATS: usize = 8;

/// One placed prop inside a [`ChunkData`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChunkProp {
    pub prop: PropId,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub scale: f32,
    pub rot: f32,
    pub seed: f32,
    pub pal: u8,
}

impl Default for ChunkProp {
    fn default() -> Self {
        Self {
            prop: PropId::Tree,
            x: 0.0,
            y: 0.0,
            z: 0.0,
            scale: 1.0,
            rot: 0.0,
            seed: 0.0,
            pal: 0,
        }
    }
}

impl ChunkProp {
    #[inline]
    pub fn collide_radius(&self) -> f32 {
        self.prop.def().collide * self.scale
    }

    #[inline]
    pub fn pack(&self) -> [f32; PACKED_PROP_FLOATS] {
        [
            f32::from(self.prop.type_num()),
            self.x,
            self.y,
            self.z,
            self.scale,
            self.rot,
            self.seed,
            self.collide_radius(),
        ]
    }
}

/// Output of one 32×32 chunk (`WorldTextures` buffers + prop list), reusable across calls without
/// allocation.
#[derive(Clone)]
pub struct ChunkData {
    pub cx: i32,
    pub cz: i32,
    pub min_h: f32,
    pub max_h: f32,
    pub height: [f32; CHUNK_HEIGHT_LEN],
    pub color: [u8; CHUNK_RGBA_LEN],
    pub mat: [u8; CHUNK_RGBA_LEN],
    pub props_a: [f32; CHUNK_PROPS_A_LEN],
    pub props_b: [u8; CHUNK_PROPS_B_LEN],
    pub biome: [u8; CHUNK_BIOME_LEN],
    pub prop_count: u16,
    pub prop_list: [ChunkProp; MAX_CHUNK_PROPS],
}

impl Default for ChunkData {
    fn default() -> Self {
        Self {
            cx: 0,
            cz: 0,
            min_h: 1.0e9,
            max_h: -1.0e9,
            height: [0.0; CHUNK_HEIGHT_LEN],
            color: [0; CHUNK_RGBA_LEN],
            mat: [0; CHUNK_RGBA_LEN],
            props_a: [0.0; CHUNK_PROPS_A_LEN],
            props_b: [0; CHUNK_PROPS_B_LEN],
            biome: [0; CHUNK_BIOME_LEN],
            prop_count: 0,
            prop_list: [ChunkProp::default(); MAX_CHUNK_PROPS],
        }
    }
}

impl ChunkData {
    pub fn new() -> Box<Self> {
        Box::default()
    }

    pub fn reset(&mut self, cx: i32, cz: i32) {
        self.cx = cx;
        self.cz = cz;
        self.min_h = 1.0e9;
        self.max_h = -1.0e9;
        self.height.fill(0.0);
        self.color.fill(0);
        self.mat.fill(0);
        self.props_a.fill(0.0);
        self.props_b.fill(0);
        self.biome.fill(0);
        self.prop_count = 0;
    }

    #[inline]
    pub fn props(&self) -> &[ChunkProp] {
        &self.prop_list[..self.prop_count as usize]
    }

    pub(crate) fn push_prop(&mut self, prop: ChunkProp) {
        let idx = self.prop_count as usize;
        if idx < MAX_CHUNK_PROPS {
            self.prop_list[idx] = prop;
            self.prop_count += 1;
        }
    }

    /// Deterministic word-wise FNV-1a 64 hash of every field of this chunk (`mmo.md` §5.3 parity).
    pub fn content_hash(&self) -> u64 {
        let mut h = StateHasher::new();
        h.u32(self.cx as u32);
        h.u32(self.cz as u32);
        h.f32(self.min_h);
        h.f32(self.max_h);
        for &v in &self.height {
            h.f32(v);
        }
        hash_bytes(&mut h, &self.color);
        hash_bytes(&mut h, &self.mat);
        for &v in &self.props_a {
            h.f32(v);
        }
        hash_bytes(&mut h, &self.props_b);
        hash_bytes(&mut h, &self.biome);
        h.u32(u32::from(self.prop_count));
        for p in self.props() {
            h.u32(u32::from(p.prop.type_num()));
            h.f32(p.x);
            h.f32(p.y);
            h.f32(p.z);
            h.f32(p.scale);
            h.f32(p.rot);
            h.f32(p.seed);
            h.u32(u32::from(p.pal));
        }
        h.finish()
    }
}

fn hash_bytes(h: &mut StateHasher, bytes: &[u8]) {
    let (chunks, rem) = bytes.as_chunks::<4>();
    for &c in chunks {
        h.u32(u32::from_le_bytes(c));
    }
    if !rem.is_empty() {
        let mut tail = [0_u8; 4];
        tail[..rem.len()].copy_from_slice(rem);
        h.u32(u32::from_le_bytes(tail));
    }
}

/// Chunk-caching world helper (`src/world/world.js`), providing exact bilinear height, slope,
/// walkability, `move_circle` and ground raycast over generated chunks.
pub struct TerrainWorld {
    wgen: WorldGen,
    chunks: BTreeMap<(i32, i32), Box<ChunkData>>,
}

impl TerrainWorld {
    pub fn new(seed: i32) -> Self {
        Self {
            wgen: WorldGen::new(seed),
            chunks: BTreeMap::new(),
        }
    }

    #[inline]
    pub fn generator_mut(&mut self) -> &mut WorldGen {
        &mut self.wgen
    }

    pub fn chunk(&mut self, cx: i32, cz: i32) -> &ChunkData {
        if !self.chunks.contains_key(&(cx, cz)) {
            let mut c = ChunkData::new();
            self.wgen.generate_chunk(cx, cz, &mut c);
            self.chunks.insert((cx, cz), c);
        }
        // Key was just inserted if missing; fallback unreachable without panicking.
        match self.chunks.get(&(cx, cz)) {
            Some(c) => c,
            None => unreachable!(),
        }
    }

    pub fn texel(&mut self, ix: i32, iz: i32) -> f32 {
        let n = CHUNK_SIZE as i32;
        let cx = ix.div_euclid(n);
        let cz = iz.div_euclid(n);
        let lx = ix.rem_euclid(n) as usize;
        let lz = iz.rem_euclid(n) as usize;
        self.chunk(cx, cz).height[(lz * CHUNK_SIZE + lx) * 4]
    }

    pub fn height(&mut self, x: f32, z: f32) -> f32 {
        let ix_f = x.floor();
        let iz_f = z.floor();
        let ix = ix_f as i32;
        let iz = iz_f as i32;
        let fx = x - ix_f;
        let fz = z - iz_f;
        let a = self.texel(ix, iz);
        let b = self.texel(ix + 1, iz);
        let c = self.texel(ix, iz + 1);
        let d = self.texel(ix + 1, iz + 1);
        let ab = a + (b - a) * fx;
        let cd = c + (d - c) * fx;
        ab + (cd - ab) * fz
    }

    #[inline]
    pub fn surface(&mut self, x: f32, z: f32) -> f32 {
        self.height(x, z).max(SEA_LEVEL)
    }

    #[inline]
    pub fn water_depth(&mut self, x: f32, z: f32) -> f32 {
        (SEA_LEVEL - self.height(x, z)).max(0.0)
    }

    pub fn slope(&mut self, x: f32, z: f32) -> f32 {
        let dx = self.height(x + 0.6, z) - self.height(x - 0.6, z);
        let dz = self.height(x, z + 0.6) - self.height(x, z - 0.6);
        noise::hypot2(dx, dz) / 1.2
    }

    pub fn biome(&mut self, x: f32, z: f32) -> BiomeId {
        let ix = noise::js_round(x) as i32;
        let iz = noise::js_round(z) as i32;
        let n = CHUNK_SIZE as i32;
        let cx = ix.div_euclid(n);
        let cz = iz.div_euclid(n);
        let lx = ix.rem_euclid(n) as usize;
        let lz = iz.rem_euclid(n) as usize;
        let idx = self.chunk(cx, cz).biome[lz * CHUNK_SIZE + lx];
        BiomeId::from_index(idx).unwrap_or(BiomeId::Meadow)
    }

    pub fn walkable(&mut self, x: f32, z: f32) -> bool {
        self.height(x, z) > SEA_LEVEL - 0.75 && self.slope(x, z) < 0.95
    }

    pub fn move_circle(&mut self, x: f32, z: f32, dx: f32, dz: f32, radius: f32) -> (f32, f32) {
        let mut nx = x + dx;
        let mut nz = z + dz;
        if !self.walkable(nx, nz) {
            if self.walkable(nx, z) {
                nz = z;
            } else if self.walkable(x, nz) {
                nx = x;
            } else {
                nx = x;
                nz = z;
            }
        }
        let m = radius + 4.0;
        let m2 = m * m;
        let cx0 = ((nx - m) / CHUNK_SIZE_F).floor() as i32;
        let cx1 = ((nx + m) / CHUNK_SIZE_F).floor() as i32;
        let cz0 = ((nz - m) / CHUNK_SIZE_F).floor() as i32;
        let cz1 = ((nz + m) / CHUNK_SIZE_F).floor() as i32;
        for cz in cz0..=cz1 {
            for cx in cx0..=cx1 {
                let c = self.chunk(cx, cz);
                let count = c.prop_count as usize;
                for i in 0..count {
                    let p = c.prop_list[i];
                    let pdx = p.x - nx;
                    let pdz = p.z - nz;
                    if pdx * pdx + pdz * pdz > m2 {
                        continue;
                    }
                    let cr = p.collide_radius();
                    if cr <= 0.0 {
                        continue;
                    }
                    let ox = nx - p.x;
                    let oz = nz - p.z;
                    let d = noise::hypot2(ox, oz);
                    let min_d = cr + radius;
                    if d < min_d && d > 1.0e-4 {
                        nx = p.x + ox / d * min_d;
                        nz = p.z + oz / d * min_d;
                    }
                }
            }
        }
        (nx, nz)
    }

    pub fn raycast(&mut self, ro: [f32; 3], rd: [f32; 3], max_dist: f32) -> Option<[f32; 4]> {
        let mut t = 0.0_f32;
        for _ in 0..260 {
            if t >= max_dist {
                break;
            }
            let x = ro[0] + rd[0] * t;
            let y = ro[1] + rd[1] * t;
            let z = ro[2] + rd[2] * t;
            let above = y - self.surface(x, z);
            if above < 0.02 {
                return Some([x, y - above, z, t]);
            }
            t += (above * 0.45).max(0.05);
        }
        None
    }
}
