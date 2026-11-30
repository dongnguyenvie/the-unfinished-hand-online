//! MMO zone chunk generation for the client worker (`docs/specs/mmo.md` §5.3, §9.4).
//!
//! `ZoneChunks` owns a reusable [`ChunkData`] and packed prop buffer in wasm linear memory; each
//! `zone_chunk(cx, cz)` call overwrites them in place with zero allocations. JS reads the slices
//! directly from `wasm_memory().buffer` via the `*_ptr` byte addresses and uploads them to
//! `WorldTextures`.

use rb_sim_world::zone::terrain::{
    ChunkData, DungeonGen, DungeonTheme, MAX_CHUNK_PROPS, PACKED_PROP_FLOATS, WorldGen,
};
use wasm_bindgen::prelude::*;

use crate::ptr;

#[wasm_bindgen]
pub struct ZoneChunks {
    overworld: WorldGen,
    dungeon: Option<DungeonGen>,
    chunk: Box<ChunkData>,
    packed_props: Vec<f32>,
    hash: u64,
}

impl ZoneChunks {
    pub fn chunk(&self) -> &ChunkData {
        &self.chunk
    }

    pub const fn chunk_hash(&self) -> u64 {
        self.hash
    }

    fn finish_chunk(&mut self) -> u32 {
        let count = self.chunk.prop_count as usize;
        for (i, p) in self.chunk.props().iter().enumerate() {
            let at = i * PACKED_PROP_FLOATS;
            self.packed_props[at..at + PACKED_PROP_FLOATS].copy_from_slice(&p.pack());
        }
        self.hash = self.chunk.content_hash();
        count as u32
    }
}

#[wasm_bindgen]
impl ZoneChunks {
    /// Overworld chunk generator seeded with `seed` (reference default `20261123`).
    #[wasm_bindgen(constructor)]
    pub fn new(seed: i32) -> ZoneChunks {
        ZoneChunks {
            overworld: WorldGen::new(seed),
            dungeon: None,
            chunk: ChunkData::new(),
            packed_props: vec![0.0; MAX_CHUNK_PROPS * PACKED_PROP_FLOATS],
            hash: 0,
        }
    }

    /// Dungeon chunk generator (`theme`: `0` = crypt, `1` = cave).
    pub fn new_dungeon(seed: i32, theme: u8) -> ZoneChunks {
        ZoneChunks {
            overworld: WorldGen::new(seed),
            dungeon: Some(DungeonGen::new(seed, DungeonTheme::from_u8(theme))),
            chunk: ChunkData::new(),
            packed_props: vec![0.0; MAX_CHUNK_PROPS * PACKED_PROP_FLOATS],
            hash: 0,
        }
    }

    /// Generates chunk `(cx, cz)` into the reusable buffers and returns `prop_count`.
    pub fn zone_chunk(&mut self, cx: i32, cz: i32) -> u32 {
        if let Some(dgen) = &self.dungeon {
            dgen.generate_chunk(cx, cz, &mut self.chunk);
        } else {
            self.overworld.generate_chunk(cx, cz, &mut self.chunk);
        }
        self.finish_chunk()
    }

    pub fn zone_open_site(&mut self, i: i32, j: i32) {
        self.overworld.open_site(i, j);
    }

    pub fn zone_open_find(&mut self, i: i32, j: i32) {
        self.overworld.open_find(i, j);
    }

    pub fn zone_open_hoard(&mut self) {
        if let Some(dgen) = &mut self.dungeon {
            dgen.open_hoard();
        }
    }

    /// The x of a dungeon's way out (the entrance room's centre, `zones.rs` `trigger_at`), `NaN` on the overworld.
    pub fn zone_exit_x(&self) -> f32 {
        self.dungeon
            .as_ref()
            .and_then(DungeonGen::entrance)
            .map_or(f32::NAN, |r| r.x)
    }

    /// The z of a dungeon's way out, `NaN` on the overworld.
    pub fn zone_exit_z(&self) -> f32 {
        self.dungeon
            .as_ref()
            .and_then(DungeonGen::entrance)
            .map_or(f32::NAN, |r| r.z)
    }

    /// Terrain height at `(x, z)` before clamping to sea level.
    pub fn height_at(&mut self, x: f32, z: f32) -> f32 {
        if let Some(dgen) = &self.dungeon {
            dgen.height(x, z)
        } else {
            self.overworld.height(x, z)
        }
    }

    /// `Float32Array` of `32 * 32 * 4` (`WorldTextures.height`).
    pub fn height_ptr(&self) -> u32 {
        ptr(&self.chunk.height)
    }

    /// `Uint8Array` of `32 * 32 * 4` (`WorldTextures.color`).
    pub fn color_ptr(&self) -> u32 {
        ptr(&self.chunk.color)
    }

    /// `Uint8Array` of `32 * 32 * 4` (`WorldTextures.mat`).
    pub fn mat_ptr(&self) -> u32 {
        ptr(&self.chunk.mat)
    }

    /// `Float32Array` of `8 * 8 * 4` (`WorldTextures.propsA`).
    pub fn props_a_ptr(&self) -> u32 {
        ptr(&self.chunk.props_a)
    }

    /// `Uint8Array` of `8 * 8 * 4` (`WorldTextures.propsB`).
    pub fn props_b_ptr(&self) -> u32 {
        ptr(&self.chunk.props_b)
    }

    /// `Uint8Array` of `32 * 32` (`chunk.biome`).
    pub fn biome_ptr(&self) -> u32 {
        ptr(&self.chunk.biome)
    }

    /// `Float32Array` of `prop_count * 8` (`[type, x, y, z, scale, rot, seed, collide_radius]`).
    pub fn props_ptr(&self) -> u32 {
        ptr(&self.packed_props)
    }

    pub fn prop_count(&self) -> u32 {
        u32::from(self.chunk.prop_count)
    }

    pub fn min_h(&self) -> f32 {
        self.chunk.min_h
    }

    pub fn max_h(&self) -> f32 {
        self.chunk.max_h
    }

    pub fn chunk_hash_lo(&self) -> u32 {
        self.hash as u32
    }

    pub fn chunk_hash_hi(&self) -> u32 {
        (self.hash >> 32) as u32
    }
}
