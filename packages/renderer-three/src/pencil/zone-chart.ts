// The zone map's terrain (docs/specs/mmo.md §18.6 map): a square of the world painted once into a canvas with the
// pencil look of the minimap (`vendor/gfx/passes/minimap.js`): paper, diagonal hatching, ground colours by biome,
// water from sky to slate by depth, pale roads and paved towns, plus contour lines, a shore line and tree stipple that
// a flat map needs. It reads the same generator as the 3D world (`World.gen`), so the map and the ground agree.
//
// Painting a 1024-unit zone at 512 px is ~0.3 M generator samples, so `step(ms)` paints rows within a time budget and
// the map shows the sheet filling in. The generator allocates in places (it is vendored); the paint runs once per zone
// and is cached by the caller, like chunk generation while walking (docs/decisions.md).
import { BIOMES } from './vendor/world/biomes.js';
import { WORLD } from './vendor/config.js';
import { fbm2 } from './vendor/core/rng.js';
import type { World } from './vendor/world/world.js';

interface Climate {
  elev: number;
  temp: number;
  moist: number;
  magic: number;
  wild: number;
  far: number;
}
interface Gen {
  seed: number;
  height(x: number, z: number): number;
  roadDist(x: number, z: number): number;
  sampleClimate(x: number, z: number, elev: number): Climate;
  biomeWeights(c: Climate): number;
  forest(x: number, z: number): number;
  sites: { near(x: number, z: number): ChartSite | null; siteAt(i: number, j: number): ChartSite | null };
}
interface ChartSite {
  x: number;
  z: number;
  plaza?: number;
  ground?: string;
  kind?: string;
  name?: string;
  door?: { x: number; z: number };
  waystone?: boolean;
  structures?: readonly { id: string; x: number; z: number }[];
}

/** A generated site in the chart's square (`vendor/world/sites.js`): a town, a market, a shrine, a dungeon, … */
export interface ChartPlace {
  /** `town`, `market`, `shrine`, `camp`, `ruin`, `farm` or `dungeon`. */
  kind: string;
  /** The generator's English name: translate it with the caller's place-name rules. */
  name: string;
  x: number;
  z: number;
  /** A dungeon's door. */
  door: { x: number; z: number } | null;
  /** A town's rift obelisk. */
  rift: { x: number; z: number } | null;
  /** A waystone stands at (x, z), as in the sim's terrain (`TerrainSite::waystone`). */
  waystone: boolean;
}
interface BiomeDef {
  id: string;
  name: string;
  ground: number[];
  ground2: number[];
  rock: number[];
  grass: number;
  snow?: number;
  hidden?: boolean;
}

/** Colours of `vendor/gfx/glsl/pencil.js`. */
const PAPER = [0.91, 0.886, 0.831] as const;
const INK_SEPIA = [0.384, 0.235, 0.118] as const;
const P_SKY = [0.533, 0.706, 0.847] as const;
const P_SLATE = [0.329, 0.424, 0.612] as const;
const PATH = [0.886, 0.737, 0.51] as const;
const PAVED = [0.925, 0.78, 0.69] as const;
const SAND = [0.886, 0.76, 0.55] as const;
const SNOW = [0.93, 0.95, 1.0] as const;
/** Height between two contour lines. */
const CONTOUR = 4;
/** Climate is sampled every this many pixels and interpolated, as chunks do every 4 texels. */
const CLIMATE_STEP = 8;

const smooth = (a: number, b: number, x: number): number => {
  const t = x <= a ? 0 : x >= b ? 1 : (x - a) / (b - a);
  return t * t * (3 - 2 * t);
};
const sat = (v: number): number => (v < 0 ? 0 : v > 1 ? 1 : v);
/** Bilinear between grid rows `A` (above) and `B` (below) at cells `a0`, `a1`. */
const lerp2 = (A: Float32Array, B: Float32Array, a0: number, a1: number, tx: number, tz: number): number => {
  const top = (A[a0] as number) + ((A[a1] as number) - (A[a0] as number)) * tx;
  const bot = (B[a0] as number) + ((B[a1] as number) - (B[a0] as number)) * tx;
  return top + (bot - top) * tz;
};
/** A cheap integer hash in [0, 1) for paper grain and stipple. */
const grain = (i: number, j: number): number => {
  let h = (Math.imul(i, 0x27d4eb2d) ^ Math.imul(j, 0x165667b1)) >>> 0;
  h = Math.imul(h ^ (h >>> 15), 0x85ebca6b) >>> 0;
  return ((h ^ (h >>> 13)) >>> 0) / 4294967296;
};

export interface ChartBiome {
  id: string;
  name: string;
  /** CSS colour of its ground. */
  color: string;
  /** Share of the zone's land in this biome, 0–1. */
  share: number;
}

export class ZoneChart {
  /** The painted sheet, `px` × `px`; world (x0, z0) is its top left, +x right and +z down. */
  readonly canvas: HTMLCanvasElement;
  readonly x0: number;
  readonly z0: number;
  /** World units across. */
  readonly size: number;
  readonly px: number;
  /** Rows painted so far. */
  row = 0;
  private readonly gen: Gen;
  private readonly ctx: CanvasRenderingContext2D | null;
  private readonly img: ImageData | null;
  private readonly prevH: Float32Array;
  private readonly rowH: Float32Array;
  /** Climate grid rows (temp, moist, magic, wild) above and below the current pixel row. */
  private readonly climA: Float32Array;
  private readonly climB: Float32Array;
  private climRow = -1;
  private readonly biomeCount: Uint32Array;
  private land = 0;

  constructor(world: World, x0: number, z0: number, size: number, px = 512) {
    this.gen = (world as unknown as { gen: Gen }).gen;
    this.x0 = x0;
    this.z0 = z0;
    this.size = size;
    this.px = px;
    this.canvas = document.createElement('canvas');
    this.canvas.width = px;
    this.canvas.height = px;
    this.ctx = this.canvas.getContext('2d');
    this.img = this.ctx ? this.ctx.createImageData(px, px) : null;
    this.prevH = new Float32Array(px);
    this.rowH = new Float32Array(px);
    const cells = Math.ceil(px / CLIMATE_STEP) + 2;
    this.climA = new Float32Array(cells * 4);
    this.climB = new Float32Array(cells * 4);
    this.biomeCount = new Uint32Array((BIOMES as unknown as BiomeDef[]).length);
  }

  get done(): boolean {
    return this.row >= this.px || !this.img;
  }

  /** Paints rows for about `budgetMs` milliseconds; true once the whole sheet is painted. */
  step(budgetMs: number): boolean {
    const img = this.img;
    if (!img || !this.ctx) return true;
    const start = performance.now();
    const first = this.row;
    while (this.row < this.px) {
      this.paintRow(this.row, img.data);
      this.row++;
      if (performance.now() - start > budgetMs) break;
    }
    if (this.row > first) this.ctx.putImageData(img, 0, 0, 0, first, this.px, this.row - first);
    return this.done;
  }

  /** The biomes of the painted land, the largest first (at most `max`, each at least 4 % of it). */
  biomes(max = 4): ChartBiome[] {
    const defs = BIOMES as unknown as BiomeDef[];
    const out: ChartBiome[] = [];
    if (this.land === 0) return out;
    for (let i = 0; i < defs.length; i++) {
      const d = defs[i] as BiomeDef;
      const share = (this.biomeCount[i] ?? 0) / this.land;
      if (share < 0.04 || d.hidden) continue;
      const c = d.ground2;
      const hex = (v: number | undefined): string =>
        Math.round(sat(v ?? 0) * 255)
          .toString(16)
          .padStart(2, '0');
      out.push({ id: d.id, name: d.name, color: `#${hex(c[0])}${hex(c[1])}${hex(c[2])}`, share });
    }
    return out.sort((a, b) => b.share - a.share).slice(0, max);
  }

  /** The generated sites whose centre lies in the square. Once per chart. */
  places(): ChartPlace[] {
    const L = WORLD.ROAD_L;
    const out: ChartPlace[] = [];
    const i0 = Math.ceil(this.x0 / L);
    const i1 = Math.floor((this.x0 + this.size) / L);
    const j0 = Math.ceil(this.z0 / L);
    const j1 = Math.floor((this.z0 + this.size) / L);
    for (let i = i0; i <= i1; i++) {
      for (let j = j0; j <= j1; j++) {
        const s = this.gen.sites.siteAt(i, j);
        if (!s?.kind || s.x < this.x0 || s.z < this.z0 || s.x >= this.x0 + this.size || s.z >= this.z0 + this.size)
          continue;
        const obelisk = s.structures?.find((st) => st.id === 'rift_obelisk');
        out.push({
          kind: s.kind,
          name: s.name ?? '',
          x: s.x,
          z: s.z,
          door: s.door ? { x: s.door.x, z: s.door.z } : null,
          rift: obelisk ? { x: obelisk.x, z: obelisk.z } : null,
          waystone: s.waystone === true,
        });
      }
    }
    return out;
  }

  private climateRow(gridRow: number, out: Float32Array): void {
    const u = this.size / this.px;
    const z = this.z0 + gridRow * CLIMATE_STEP * u;
    const cells = out.length / 4;
    for (let i = 0; i < cells; i++) {
      const c = this.gen.sampleClimate(this.x0 + i * CLIMATE_STEP * u, z, 0);
      out[i * 4] = c.temp;
      out[i * 4 + 1] = c.moist;
      out[i * 4 + 2] = c.magic;
      out[i * 4 + 3] = c.wild;
    }
  }

  private paintRow(j: number, data: Uint8ClampedArray): void {
    const gen = this.gen;
    const defs = BIOMES as unknown as BiomeDef[];
    const px = this.px;
    const u = this.size / px;
    const z = this.z0 + (j + 0.5) * u;
    const gridRow = Math.floor(j / CLIMATE_STEP);
    if (gridRow !== this.climRow) {
      if (gridRow === this.climRow + 1 && this.climRow >= 0) this.climA.set(this.climB);
      else this.climateRow(gridRow, this.climA);
      this.climateRow(gridRow + 1, this.climB);
      this.climRow = gridRow;
    }
    const tz = (j - gridRow * CLIMATE_STEP) / CLIMATE_STEP;
    const A = this.climA;
    const B = this.climB;
    const h0 = this.rowH;
    for (let i = 0; i < px; i++) h0[i] = gen.height(this.x0 + (i + 0.5) * u, z);
    const up = j === 0 ? h0 : this.prevH;
    // The climate object the generator shares; written in place for each pixel as generateChunk does.
    const climate = gen.sampleClimate(this.x0, z, 0);
    for (let i = 0; i < px; i++) {
      const x = this.x0 + (i + 0.5) * u;
      const h = h0[i] as number;
      const hl = i > 0 ? (h0[i - 1] as number) : h;
      const hu = up[i] as number;
      const o = (j * px + i) * 4;
      // Paper with grain, as paperSheet.
      const g = grain(i, j);
      const pg = 1 + (g - 0.5) * 0.07;
      let r = PAPER[0] * pg;
      let gg = PAPER[1] * pg;
      let b = PAPER[2] * pg;
      // The minimap's diagonal hatching, in sheet pixels.
      const stroke = (-0.883 * i + 0.469 * j) / 2.2;
      const hatch = (0.72 + 0.28 * smooth(0.25, 0.6, 0.5 + 0.5 * Math.sin(stroke * 6.2832))) * (0.75 + 0.25 * g);
      if (h < WORLD.SEA) {
        const d = sat(-h / 4);
        const k = 0.75 * hatch + 0.12;
        r += (P_SKY[0] + (P_SLATE[0] - P_SKY[0]) * d - r) * k;
        gg += (P_SKY[1] + (P_SLATE[1] - P_SKY[1]) * d - gg) * k;
        b += (P_SKY[2] + (P_SLATE[2] - P_SKY[2]) * d - b) * k;
        // Ripple lines across deep water.
        if (d > 0.35 && ((i + j * 3) & 15) === 0 && g > 0.4) {
          r *= 0.92;
          gg *= 0.94;
          b *= 0.97;
        }
        if (hl >= WORLD.SEA || hu >= WORLD.SEA) {
          r += (INK_SEPIA[0] - r) * 0.55;
          gg += (INK_SEPIA[1] - gg) * 0.55;
          b += (INK_SEPIA[2] - b) * 0.55;
        }
      } else {
        const ci = i / CLIMATE_STEP;
        const ix = Math.floor(ci);
        const tx = ci - ix;
        const a0 = ix * 4;
        const a1 = a0 + 4;
        climate.elev = h;
        climate.temp = lerp2(A, B, a0, a1, tx, tz);
        climate.moist = lerp2(A, B, a0 + 1, a1 + 1, tx, tz);
        climate.magic = lerp2(A, B, a0 + 2, a1 + 2, tx, tz);
        climate.wild = lerp2(A, B, a0 + 3, a1 + 3, tx, tz);
        const bi = gen.biomeWeights(climate);
        const def = defs[bi] as BiomeDef;
        this.biomeCount[bi] = (this.biomeCount[bi] ?? 0) + 1;
        this.land++;
        const vary = 0.5 + 0.5 * fbm2(x * 0.045, z * 0.045, 2, gen.seed + 30);
        let cr = (def.ground[0] ?? 0) + ((def.ground2[0] ?? 0) - (def.ground[0] ?? 0)) * vary;
        let cg = (def.ground[1] ?? 0) + ((def.ground2[1] ?? 0) - (def.ground[1] ?? 0)) * vary;
        let cb = (def.ground[2] ?? 0) + ((def.ground2[2] ?? 0) - (def.ground[2] ?? 0)) * vary;
        const beach = 1 - smooth(0.35, 1.3, h);
        cr += (SAND[0] - cr) * beach;
        cg += (SAND[1] - cg) * beach;
        cb += (SAND[2] - cb) * beach;
        const slope = Math.sqrt((h - hl) * (h - hl) + (h - hu) * (h - hu)) / u;
        const rock = smooth(0.62, 1.0, slope) * smooth(0.2, 1.5, h);
        cr += ((def.rock[0] ?? 0) - cr) * rock;
        cg += ((def.rock[1] ?? 0) - cg) * rock;
        cb += ((def.rock[2] ?? 0) - cb) * rock;
        const snow = Math.max(smooth(21, 26, h), (def.snow ?? 0) * 0.6) * (1 - rock * 0.75);
        cr += (SNOW[0] - cr) * snow;
        cg += (SNOW[1] - cg) * snow;
        cb += (SNOW[2] - cb) * snow;
        // Roads a little wider than on the ground, so that they read at 2 units a pixel.
        const rd = gen.roadDist(x, z);
        const path = (1 - smooth(1.6, 3.2, rd)) * smooth(0.1, 0.5, h);
        let paved = 0;
        const site = gen.sites.near(x, z);
        if (site && site.plaza) {
          const dx = x - site.x;
          const dz = z - site.z;
          const yard = 1 - smooth(site.plaza - 1.2, site.plaza + 0.6, Math.sqrt(dx * dx + dz * dz));
          if (site.ground === 'dirt') {
            cr += (PATH[0] - cr) * yard * 0.9;
            cg += (PATH[1] - cg) * yard * 0.9;
            cb += (PATH[2] - cb) * yard * 0.9;
          } else paved = yard;
        }
        cr += (PATH[0] - cr) * path * 0.9;
        cg += (PATH[1] - cg) * path * 0.9;
        cb += (PATH[2] - cb) * path * 0.9;
        cr += (PAVED[0] - cr) * paved;
        cg += (PAVED[1] - cg) * paved;
        cb += (PAVED[2] - cb) * paved;
        // As the minimap: the colour laid on the paper by the hatching; roads stay pale.
        const k = (0.6 * hatch + 0.08) * (1 - Math.max(path, paved) * 0.55);
        r += (cr - r) * k;
        gg += (cg - gg) * k;
        b += (cb - b) * k;
        // Relief: light from the north-west.
        const shade = sat(0.5 + ((hl - h + (hu - h)) * 0.6) / u);
        const lit = 0.93 + 0.12 * shade;
        r *= lit;
        gg *= lit;
        b *= lit;
        // Trees as pencil stipple, where the woods are thick and the ground green.
        const woods = gen.forest(x, z) * def.grass * (1 - rock) * (1 - snow) * (1 - path) * (1 - paved) * (1 - beach);
        if (woods > 0.35 && grain(i >> 1, j >> 1) < woods * 0.5 && ((i ^ j) & 1) === 0) {
          r += (INK_SEPIA[0] - r) * 0.35;
          gg += (INK_SEPIA[1] - gg) * 0.35;
          b += (INK_SEPIA[2] - b) * 0.35;
        }
        // Contour lines.
        const c0 = Math.floor(h / CONTOUR);
        if (h > 1.5 && (c0 !== Math.floor(hl / CONTOUR) || c0 !== Math.floor(hu / CONTOUR))) {
          const ink = c0 % 5 === 0 ? 0.42 : 0.24;
          r += (INK_SEPIA[0] - r) * ink;
          gg += (INK_SEPIA[1] - gg) * ink;
          b += (INK_SEPIA[2] - b) * ink;
        }
      }
      data[o] = r * 255;
      data[o + 1] = gg * 255;
      data[o + 2] = b * 255;
      data[o + 3] = 255;
    }
    this.prevH.set(h0);
  }
}
