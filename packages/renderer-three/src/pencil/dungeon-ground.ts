// The ground of a dungeon zone (dungeons, lairs, rifts, the jail, arenas): the wasm chunk generator the server runs
// (`rb_sim_world` `DungeonGen`), shaped as the vendored `World`'s generator, so the renderer draws the walls the
// collision has (docs/decisions.md, 2026-11-30). The overworld keeps `createWorldGen`.
import { WORLD } from './vendor/config.js';
import { PROPS } from './vendor/world/props.js';

/** One chunk as `ZoneChunkGenerator.zoneChunk` fills it (`@repo/sim-wasm` `ZoneChunkOut`). */
export interface GroundChunkOut {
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
  /** Packed props, `[type, x, y, z, scale, rot, seed, collide radius]` each. */
  props: Float32Array;
}

/** Fills `out` with chunk (cx, cz); `out` is reused, the ground copies what it keeps. */
export type GroundFill = (cx: number, cz: number, out: GroundChunkOut) => void;

/** `ZONE_PROP_STRIDE`. */
const PROP_STRIDE = 8;
const CPC = WORLD.CHUNK / WORLD.CELL;
/** `vendor/world/biomes.js` indices (hidden biomes, as `BiomeId` in Rust). */
const BIOME_CRYPT = 13;
const BIOME_CAVE = 14;

interface PropDef {
  type: number;
}

const NO_SITES = {
  near: (): null => null,
  siteAt: (): null => null,
  inRangeInto: (): number => 0,
};

/**
 * A generator for `new World(seed, gen)` over `fill`. `cave`: the biome the zone map paints (crypt otherwise). Each
 * chunk is generated once and kept by the `World` (a load, not a frame).
 */
export function dungeonGen(seed: number, cave: boolean, out: GroundChunkOut, fill: GroundFill) {
  const defs = PROPS as unknown as PropDef[];
  const biome = cave ? BIOME_CAVE : BIOME_CRYPT;
  const climate = { elev: 0, temp: 0.5, moist: 0.5, magic: 0.5, wild: 0.5, far: 0 };
  const gen = {
    seed,
    sites: NO_SITES,
    finds: { inRange: (): never[] => [] },
    opened: new Set<string>(),
    /** The zone map's height (`ZoneChart`); `PencilView.setGround` sets it to the `World`'s once made. */
    height: ((): number => 0) as (x: number, z: number) => number,
    roadDist: (): number => 1e9,
    forest: (): number => 0,
    sampleClimate: (_x: number, _z: number, elev: number) => {
      climate.elev = elev;
      return climate;
    },
    biomeWeights: (): number => biome,
    generateChunk(cx: number, cz: number) {
      fill(cx, cz, out);
      const props = [];
      const cellOf = (x: number, z: number): number =>
        Math.min(CPC - 1, Math.max(0, Math.floor((z - cz * WORLD.CHUNK) / WORLD.CELL))) * CPC +
        Math.min(CPC - 1, Math.max(0, Math.floor((x - cx * WORLD.CHUNK) / WORLD.CELL)));
      for (let i = 0; i < out.propCount; i++) {
        const o = i * PROP_STRIDE;
        const def = defs[(out.props[o] as number) - 1];
        if (!def) continue;
        const x = out.props[o + 1] as number;
        const z = out.props[o + 3] as number;
        props.push({
          def,
          type: def.type,
          x,
          y: out.props[o + 2] as number,
          z,
          scale: out.props[o + 4] as number,
          rot: out.props[o + 5] as number,
          seed: out.props[o + 6] as number,
          pal: out.propsB[cellOf(x, z) * 4 + 3] as number,
        });
      }
      return {
        cx,
        cz,
        minH: out.minH,
        maxH: out.maxH,
        height: out.height.slice(),
        color: out.color.slice(),
        mat: out.mat.slice(),
        propsA: out.propsA.slice(),
        propsB: out.propsB.slice(),
        biome: out.biome.slice(),
        props,
      };
    },
  };
  return gen;
}

export type DungeonGen = ReturnType<typeof dungeonGen>;
