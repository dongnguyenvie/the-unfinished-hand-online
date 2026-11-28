// The two float textures the gear shaders read: one row per item look (its parts) and one per outfit (the seven
// worn pieces of a figure). Rows are written when something is first seen or changes, never per frame.
import { decodePiece, GEAR_PIECES, itemArt, MAX_PARTS, rarityClass, type ItemArt, type ItemRef } from './art';
import { PartKind } from './parts';

/** `[count, centre]`, `[radius, tip, hold]`, `[tint, pair]`, then two texels a part. */
export const LOOK_TEXELS = 3 + MAX_PARTS * 2;
/** Every base and unique at every tier fits. */
export const LOOK_ROWS = 1024;
/** Outfit 0 means "dressed by the class kit"; the rest are the caller's. */
export const OUTFIT_ROWS = 256;

const atlases = new WeakMap<WebGL2RenderingContext, GearAtlas>();

/** The atlas of a context (the shaders' `bind` hook). */
export const atlasOf = (gl: WebGL2RenderingContext): GearAtlas | undefined => atlases.get(gl);

/** The row of a look, as the texture holds it. */
export function packLook(art: ItemArt, out: Float32Array): void {
  out.fill(0);
  const [x0, y0, x1, y1, depth] = art.bounds;
  out[0] = art.parts.length;
  out[1] = (x0 + x1) / 2;
  out[2] = (y0 + y1) / 2;
  out[4] = Math.hypot((x1 - x0) / 2, (y1 - y0) / 2, depth);
  out[11] = art.pair;
  out[5] = art.tip?.[0] ?? 0;
  out[6] = art.tip?.[1] ?? 0;
  out[7] = art.hold;
  out[8] = art.tint[0] / 255;
  out[9] = art.tint[1] / 255;
  out[10] = art.tint[2] / 255;
  art.parts.forEach((p, i) => {
    const o = (3 + i * 2) * 4;
    out[o] = p.ax;
    out[o + 1] = p.ay;
    out[o + 2] = p.bx;
    // A capsule from a point to itself has no axis.
    out[o + 3] = p.k === PartKind.taper && p.ax === p.bx && p.ay === p.by ? p.by + 1e-3 : p.by;
    out[o + 4] = p.r1;
    out[o + 5] = p.r2;
    out[o + 6] = p.z;
    out[o + 7] = p.k + 16 * p.m + (p.mirror ? 256 : 0);
  });
}

function floatTexture(gl: WebGL2RenderingContext, width: number, height: number): WebGLTexture {
  const tex = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, tex);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, width, height, 0, gl.RGBA, gl.FLOAT, null);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  return tex;
}

export class GearAtlas {
  readonly looks: WebGLTexture;
  readonly outfits: WebGLTexture;
  private readonly gl: WebGL2RenderingContext;
  private readonly rows = new Map<number, number>();
  private readonly lookRow = new Float32Array(LOOK_TEXELS * 4);
  private readonly outfitRow = new Float32Array(GEAR_PIECES * 4);

  constructor(gl: WebGL2RenderingContext) {
    this.gl = gl;
    this.looks = floatTexture(gl, LOOK_TEXELS, LOOK_ROWS);
    this.outfits = floatTexture(gl, GEAR_PIECES, OUTFIT_ROWS);
    atlases.set(gl, this);
  }

  /** The look row of an item, written on first use; -1 for an item this content does not have. */
  look(ref: ItemRef): number {
    const key = (ref.unique >= 0 ? 0x10000 + ref.unique : ref.base) * 8 + ref.tier;
    const held = this.rows.get(key);
    if (held !== undefined) return held;
    const art = itemArt(ref);
    if (!art || this.rows.size >= LOOK_ROWS) return -1;
    const row = this.rows.size;
    packLook(art, this.lookRow);
    this.write(this.looks, row, LOOK_TEXELS, this.lookRow);
    this.rows.set(key, row);
    return row;
  }

  /**
   * Writes outfit `row` (1..255) from an appearance: `pieces[i]` is the piece word of the i-th drawn slot.
   * Returns the row, or 0 when nothing is worn (the figure keeps its class kit).
   */
  outfit(row: number, pieces: ArrayLike<number>): number {
    if (row <= 0 || row >= OUTFIT_ROWS) return 0;
    const out = this.outfitRow;
    let worn = false;
    for (let i = 0; i < GEAR_PIECES; i++) {
      const piece = decodePiece(pieces[i] ?? 0xffff);
      const look = piece ? this.look(piece) : -1;
      out[i * 4] = look;
      out[i * 4 + 1] = piece ? rarityClass(piece.rarity, piece.unique) : 0;
      worn ||= look >= 0;
    }
    if (!worn) return 0;
    this.write(this.outfits, row, GEAR_PIECES, out);
    return row;
  }

  private write(tex: WebGLTexture, row: number, width: number, data: Float32Array): void {
    const gl = this.gl;
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, row, width, 1, gl.RGBA, gl.FLOAT, data);
  }
}
