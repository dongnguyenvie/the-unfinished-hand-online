// The part of wasm-bindgen's output the engine uses. Hand-written so `pnpm check` type-checks on a
// fresh clone without a wasm build; `parity.ts` (gates:web, after build:wasm) checks it against pkg/.

export const ZONE_CHUNK_SIZE = 32;
export const ZONE_CHUNK_CELLS = 8;
export const ZONE_CHUNK_HEIGHT_FLOATS = ZONE_CHUNK_SIZE * ZONE_CHUNK_SIZE * 4;
export const ZONE_CHUNK_RGBA_BYTES = ZONE_CHUNK_SIZE * ZONE_CHUNK_SIZE * 4;
export const ZONE_CHUNK_PROPS_FLOATS = ZONE_CHUNK_CELLS * ZONE_CHUNK_CELLS * 4;
export const ZONE_CHUNK_PROPS_BYTES = ZONE_CHUNK_CELLS * ZONE_CHUNK_CELLS * 4;
export const ZONE_CHUNK_BIOME_BYTES = ZONE_CHUNK_SIZE * ZONE_CHUNK_SIZE;
export const ZONE_PROP_STRIDE = 8;
export const ZONE_MAX_CHUNK_PROPS = 128;

export type DungeonThemeName = 'crypt' | 'cave';

/** One `Sim` in wasm memory. Pointers are byte addresses into `memory().buffer`. */
export interface SimHandle {
  input_ptr(): number;
  input_cap(): number;
  push_inputs(n: number): void;
  step(): void;
  write_snapshot(camX: number, camY: number, halfW: number, halfH: number, flags: number): void;
  snapshot_ptr(): number;
  snapshot_len(): number;
  static_ptr(): number;
  static_len(): number;
  static_version(): number;
  events_ptr(): number;
  event_count(): number;
  tick(): number;
  state_hash_lo(): number;
  state_hash_hi(): number;
  free(): void;
}

/** The online sim (`NetSim`, server spec §5.10.5): the `Sim` surface plus the `net_*` calls. */
export interface NetSimHandle extends SimHandle {
  net_inbox_ptr(): number;
  net_inbox_cap(): number;
  net_hello(len: number, fingerprintLo: number, fingerprintHi: number, nowMs: number): void;
  net_on_message(len: number, nowMs: number): number;
  net_advance(nowMs: number): number;
  net_outbox_ptr(): number;
  net_outbox_len(): number;
  net_outbox_clear(): void;
  net_next_wakeup_ms(): number;
  net_stats_ptr(): number;
  net_state(): number;
  net_slot(): number;
}

/** Raw `ZoneChunks` wasm handle (`mmo.md` §5.3, §9.4). */
export interface ZoneChunksHandle {
  zone_chunk(cx: number, cz: number): number;
  zone_open_site(i: number, j: number): void;
  zone_open_find(i: number, j: number): void;
  zone_open_hoard(): void;
  height_at(x: number, z: number): number;
  height_ptr(): number;
  color_ptr(): number;
  mat_ptr(): number;
  props_a_ptr(): number;
  props_b_ptr(): number;
  biome_ptr(): number;
  props_ptr(): number;
  prop_count(): number;
  min_h(): number;
  max_h(): number;
  chunk_hash_lo(): number;
  chunk_hash_hi(): number;
  free(): void;
}

/**
 * Reusable output buffers for `zoneChunk(cx, cz, out)`, laid out identically to `WorldTextures` in
 * `@repo/renderer-three/pencil` so the renderer can upload them without repackaging.
 */
export interface ZoneChunkOut {
  cx: number;
  cz: number;
  minH: number;
  maxH: number;
  propCount: number;
  height: Float32Array;
  color: Uint8Array;
  mat: Uint8Array;
  propsA: Float32Array;
  propsB: Uint8Array;
  biome: Uint8Array;
  props: Float32Array;
}

/** Typed wrapper over `ZoneChunksHandle` that copies wasm buffers into caller-owned `ZoneChunkOut`. */
export interface ZoneChunkGenerator {
  readonly raw: ZoneChunksHandle;
  zoneChunk(cx: number, cz: number, out: ZoneChunkOut): void;
  openSite(i: number, j: number): void;
  openFind(i: number, j: number): void;
  openHoard(): void;
  heightAt(x: number, z: number): number;
  chunkHashLo(): number;
  chunkHashHi(): number;
  free(): void;
}

export interface SimWasmModule {
  /** `seed` is a non-negative integer below 2^53; it is split into u32 halves. */
  createSim(seed: number, tickHz: number, decoCount: number, botMask: number): SimHandle;
  /** `maxPredict` caps the prediction window; 0 = the default (48). */
  createNetSim(maxPredict: number): NetSimHandle;
  /** Overworld chunk generator (`mmo.md` §5.3). `seed` is signed 32-bit (e.g. `20261123`). */
  createZoneChunks(seed: number): ZoneChunkGenerator;
  /** Dungeon chunk generator (`crypt` or `cave`). */
  createDungeonChunks(seed: number, theme: DungeonThemeName): ZoneChunkGenerator;
  netFingerprintLo(): number;
  netFingerprintHi(): number;
  memory(): WebAssembly.Memory;
  contractVersion(): number;
  fingerprintLo(): number;
  fingerprintHi(): number;
}

/** The raw wasm-bindgen module (`pkg/sim.js`) as `index.ts` uses it. */
export interface SimWasmRaw {
  default(input?: {
    module_or_path: string | URL | Request | Response | BufferSource | WebAssembly.Module;
  }): Promise<unknown>;
  Sim: new (seedLo: number, seedHi: number, tickHz: number, decoCount: number, botMask: number) => SimHandle;
  NetSim: {
    new (maxPredict: number): NetSimHandle;
    net_fingerprint_lo(): number;
    net_fingerprint_hi(): number;
  };
  ZoneChunks: {
    new (seed: number): ZoneChunksHandle;
    new_dungeon(seed: number, theme: number): ZoneChunksHandle;
  };
  wasm_memory(): unknown;
  contract_version(): number;
  contract_fingerprint_lo(): number;
  contract_fingerprint_hi(): number;
}
