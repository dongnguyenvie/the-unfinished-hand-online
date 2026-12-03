// The pencil of Graphics Low on the mesh world (issue 338; docs/decisions.md "Graphics Low on the mesh world"): the same
// strokes, hatching and paper grain as everywhere, with their noise read from one small texture instead of worked out from
// hashes at each pixel, the two shade layers sharing it, half the shadow map's taps, and smaller render targets. The programs drawn
// with it are compiled with LOW_PENCIL; they are switched to together (Renderer.useLow), as they share the targets. Every other program, and High and
// Medium, are as they were.
import { createTexture } from './vendor/gfx/gl.js';

/** Cells a side: the noise repeats after this many of its own cells, which is never seen as a pattern. */
const N = 256;

/** glsl/common.js hash12, in the 32-bit floats the shader has. */
function hash12(x, y) {
  const f = Math.fround;
  const fract = (v) => f(v - Math.floor(v));
  let a = fract(f(x * f(0.1031))),
    b = fract(f(y * f(0.1031))),
    c = a;
  const d = f(f(a * f(b + f(33.33))) + f(f(b * f(c + f(33.33))) + f(c * f(a + f(33.33)))));
  a = f(a + d);
  b = f(b + d);
  c = f(c + d);
  return fract(f(f(a + b) * c));
}

/**
 * The value noise's grid, a byte a cell, in two channels: the value at the cell (x, y), and the one at
 * (x + 37, y + 17), which vnoise3 takes for the next layer up. Cells -128 to 127 have the shader's own hash, so a pattern
 * of large patches lies where it does in the other qualities.
 */
export function noiseTexture(gl) {
  const at = new Uint8Array(N * N);
  for (let y = 0; y < N; y++)
    for (let x = 0; x < N; x++)
      at[y * N + x] = Math.min(255, Math.floor(hash12(x < N / 2 ? x : x - N, y < N / 2 ? y : y - N) * 256));
  const data = new Uint8Array(N * N * 2);
  for (let y = 0; y < N; y++)
    for (let x = 0; x < N; x++) {
      const o = (y * N + x) * 2;
      data[o] = at[y * N + x];
      data[o + 1] = at[((y + 17) % N) * N + ((x + 37) % N)];
    }
  return createTexture(gl, {
    width: N,
    height: N,
    internal: gl.RG8,
    format: gl.RG,
    type: gl.UNSIGNED_BYTE,
    filter: gl.LINEAR,
    wrap: gl.REPEAT,
    data,
  });
}

/** A program in two forms, with LOW_PENCIL and without, each made when it is first asked for. */
export class PencilPair {
  /** `make(low)`: a new Program. */
  constructor(make) {
    this.make = make;
    this.normal = null;
    this.low = null;
  }
  /** The form asked for, compiling from its first ask. */
  form(low) {
    return low ? (this.low ??= this.make(true)) : (this.normal ??= this.make(false));
  }
}

/**
 * The world target's outputs (sheet, gbuf, mark, lay) and the ink pass' with the low pencil: 24 bytes a pixel and 4, where
 * the others take 48 and 8. The sheet stays in 32 bits: a stroke's place on the paper is worked out from it, and half
 * floats draw dotted bands across sand and sea. The mark's `kind` (0 to 2) is halved to fit a byte (glsl/common.js KIND_OUT, KIND_IN).
 */
export const LOW_SCENE = [
  { filter: 'nearest', rg: true, precise: true },
  { filter: 'nearest' },
  { byte: true },
  { byte: true },
];
export const LOW_EDGE = [{ byte: true }];
