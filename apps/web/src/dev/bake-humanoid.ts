// The GPU half of the humanoid look bake (issue 338, phase P2 part 1). Not part of the game's build:
// `pnpm bake:humanoid` (apps/web/tools/bake-humanoid.mjs) serves bake-humanoid.html and drives it in headless Chrome.
//
// Like bake-models.ts (P0b, one look) it compiles the humanoid's own SDF (vendor/gfx/archetypes/humanoid.js, `entMap`
// and `SKELETON`, not a copy) into a bake shader, and offers the Node side calls on `window.__bake`. What is new is
// the part table (dev/bake/humanoid-parts.ts: variants as parts) and the configuration of a part's field: the kit,
// `eSpare` and a mask of the materials `entMap` keeps, a second configuration to cut away (a prop out of a shared
// material) and a condition for where the part is. To keep a material out, the page rewrites the `entMap` source: each
// term's `if (x < d) { d = x; mat = N; }` also asks for bit N of the mask (`maskTerms`, and it throws if the source no
// longer has the shape it expects, so a changed SDF cannot be baked by accident).
//   - frames(): each part's joint frame at rest (origin and basis);
//   - bounds(part): the part's extent in its own space, from a coarse grid of the figure;
//   - voxelize(part, ...): the part's field on a grid in its joint-local space, read back once;
//   - probe(part, points): the part's distance, material, ownership and normal at joint-local points (vertex normals
//     and materials, and the surface error of the mesh against the field);
//   - figureField / probeFigure: the whole figure of a look (kit, `eSpare`, every material) on a grid or at points,
//     for the check that the parts of a look together are the figure.

/* eslint-disable @typescript-eslint/no-explicit-any */
import '../../../../packages/renderer-three/src/pencil/vendor/gfx/glsl/common.js';
import '../../../../packages/renderer-three/src/pencil/vendor/gfx/glsl/lighting.js';
import { ARCHETYPES } from '../../../../packages/renderer-three/src/pencil/vendor/gfx/passes/entities.js';
import '../../../../packages/renderer-three/src/pencil/vendor/gfx/archetypes/humanoid.js';
import { assemble } from '../../../../packages/renderer-three/src/pencil/vendor/gfx/shaderlib.js';

import { PARTS, partsGlsl, type Config } from './bake/humanoid-parts';

export {};

declare global {
  interface Window {
    __bake?: unknown;
    __bakeReady?: boolean;
    __bakeError?: string;
  }
}

/**
 * entMap's source with every material switchable: `gMask` bit N keeps material N (N 0: the head sphere and the hands).
 * Throws if the source does not hold the 13 terms (the head sphere and 12 `if (x < d)` selections) it was written for.
 */
function maskTerms(src: string): string {
  let n = 0;
  const out = src
    .replace(/float d = length\(hp\) - 0\.33;\s*mat = 0\.0;/, () => {
      n++;
      return 'float d = (gMask & 1) != 0 ? length(hp) - 0.33 : 1e3;\n  mat = 0.0;';
    })
    .replace(/if \((\w+) < d\) \{ d = \1; mat = (\d+)\.0; \}/g, (_all, term: string, m: string) => {
      n++;
      return `if (${term} < d && (gMask & ${1 << Number(m)}) != 0) { d = ${term}; mat = ${m}.0; }`;
    });
  if (n !== 13) throw new Error(`entMap has ${n} material terms, the bake expects 13: update maskTerms`);
  return out;
}

const PRELUDE = (): string => `
#define BAKE_FIELD 1
#include <common>
#include <frame>
#include <pencil>
#include <lighting>
vec4 ePose, eLook;
vec3 eColA, eColB, eColC;
float eMove, eExtra, eSpare;
int gMask = 4095;
${maskTerms((ARCHETYPES.get('humanoid') as { glsl: string }).glsl)}
${partsGlsl()}
// Configurations: kit, eSpare, material mask. A is the part's own, B the one cut away.
uniform vec4 uCfgA, uCfgB;
uniform float uHasSub;
uniform int uPart;
// The rest pose: standing, no action, time 0 (no idle bob, no sway).
void restPose() {
  ePose = vec4(0.0); eLook = vec4(0.0, 0.0, 1.0, 0.0);
  eColA = eColB = eColC = vec3(0.5);
  eMove = 0.0;
}
float cfgMap(vec3 p, vec4 c, out float mat) {
  eExtra = c.x; eSpare = c.y; gMask = int(c.z + 0.5);
  entPose();
  return entMap(p, mat);
}
// The part's field at a figure-space point: its configuration's distance less what is cut away; 'own' says whether
// the point is where the part is.
float partField(int part, vec3 p, out float mat, out float own, out float cut) {
  float d = cfgMap(p, uCfgA, mat);
  float whole = wholeOf(part, p);
  if (whole < 1e8) {
    // A whole part: its own term and material, owned everywhere (humanoid-parts.ts PartDef.whole).
    mat = 3.0;
    own = 1.0;
    cut = 1e3;
    return whole;
  }
  own = owns(part, p, mat) ? 1.0 : 0.0;
  cut = 1e3;
  if (uHasSub > 0.5) {
    float m2;
    cut = cfgMap(p, uCfgB, m2);
    d = max(d, -cut);
  }
  return d;
}
`;

const VS = `#version 300 es
void main() {
  int id = int(gl_VertexID);
  vec2 c = vec2(float((id & 1) << 2), float((id & 2) << 1)) - 1.0;
  gl_Position = vec4(c, 0.0, 1.0);
}
`;

// uMode 0: 1 where the part is (it owns the point and is within a voxel of it), in figure space, for the part's
// bounds. uMode 1: the part's field in its joint-local space. uMode 2: the frames, a texel per (part, row).
// uMode 3: the figure's own distance for the look in uCfgA, in figure space.
const FIELD_FS = (): string => `
${PRELUDE()}
uniform int uMode;
uniform vec3 uMin;
uniform float uStep, uSentinel;
uniform ivec3 uDim;
uniform int uSlice;
uniform ivec2 uTile;
layout(location = 0) out vec4 oOut;

void main() {
  restPose();
  ivec2 px = ivec2(gl_FragCoord.xy) - uTile;
  if (uMode == 2) {
    eExtra = 0.0; eSpare = 0.0;
    entPose();
    vec3 o; mat3 b;
    partFrame(px.x, o, b);
    oOut = vec4(px.y == 0 ? o : b[px.y - 1], 0.0);
    return;
  }
  vec3 o = vec3(0.0);
  mat3 b = mat3(1.0);
  if (uMode == 1) {
    eExtra = 0.0; eSpare = 0.0;
    entPose();
    partFrame(uPart, o, b);
  }
  vec4 r = vec4(0.0);
  for (int k = 0; k < 4; k++) {
    ivec3 v = ivec3(px.x * 4 + k, px.y, uSlice);
    vec3 p = o + b * (uMin + vec3(v) * uStep);
    float mat, own;
    float f;
    if (uMode == 3) {
      f = cfgMap(p, uCfgA, mat);
    } else {
      float cut;
      float d = partField(uPart, p, mat, own, cut);
      // The bounds: near the part's surface, and not on the surface of what is cut away (which has no surface left).
      if (uMode == 0) f = own > 0.5 && d < uStep * 0.6 && cut > uStep * 0.6 ? 1.0 : 0.0;
      else f = d >= 0.0 ? d : own > 0.5 ? d : uSentinel;
    }
    r[k] = v.x < uDim.x ? f : 0.0;
  }
  oOut = r;
}
`;

// A point per texel of uPoints: the field's distance, material and ownership, and its normal (the same four taps as
// entities.js entNormal). A part's points are joint-local to it (uFigure 0), a look's figure-space (uFigure 1).
const PROBE_FS = (): string => `
${PRELUDE()}
uniform float uFigure, uEps;
uniform sampler2D uPoints;
layout(location = 0) out vec4 oHit;
layout(location = 1) out vec4 oNormal;

float fieldAt(vec3 p, out float mat, out float own) {
  if (uFigure > 0.5) {
    own = 1.0;
    return cfgMap(p, uCfgA, mat);
  }
  float cut;
  return partField(uPart, p, mat, own, cut);
}

void main() {
  restPose();
  vec3 o = vec3(0.0);
  mat3 b = mat3(1.0);
  if (uFigure < 0.5) {
    eExtra = 0.0; eSpare = 0.0;
    entPose();
    partFrame(uPart, o, b);
  }
  vec3 p = o + b * texelFetch(uPoints, ivec2(gl_FragCoord.xy), 0).xyz;
  float mat, own;
  float d = fieldAt(p, mat, own);
  vec2 e = vec2(1.0, -1.0) * uEps;
  float m, w;
  vec3 n = normalize(e.xyy * fieldAt(p + e.xyy, m, w) + e.yyx * fieldAt(p + e.yyx, m, w) +
                     e.yxy * fieldAt(p + e.yxy, m, w) + e.xxx * fieldAt(p + e.xxx, m, w));
  oHit = vec4(d, mat, own, 0.0);
  oNormal = vec4(transpose(b) * n, 0.0);
}
`;

const canvas = document.createElement('canvas');
canvas.width = canvas.height = 4;
const gl = canvas.getContext('webgl2', { antialias: false, depth: false, stencil: false }) as WebGL2RenderingContext;
const MAX_SIZE = gl.getParameter(gl.MAX_TEXTURE_SIZE) as number;
if (!gl.getExtension('EXT_color_buffer_float')) throw new Error('no float render targets');

function program(fs: string, label: string): WebGLProgram {
  const p = gl.createProgram()!;
  for (const [type, src] of [
    [gl.VERTEX_SHADER, VS],
    [gl.FRAGMENT_SHADER, assemble(fs)],
  ] as const) {
    const s = gl.createShader(type)!;
    gl.shaderSource(s, src);
    gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(`${label}: ${gl.getShaderInfoLog(s)}`);
    gl.attachShader(p, s);
  }
  gl.linkProgram(p);
  if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(`${label}: ${gl.getProgramInfoLog(p)}`);
  return p;
}

const t0 = performance.now();
const field = program(FIELD_FS(), 'bake field');
const probeProgram = program(PROBE_FS(), 'bake probe');
const linkMs = performance.now() - t0;
const vao = gl.createVertexArray();

const loc = (p: WebGLProgram, n: string): WebGLUniformLocation | null => gl.getUniformLocation(p, n);

function target(w: number, h: number, count: number): { fb: WebGLFramebuffer; tex: WebGLTexture[] } {
  const fb = gl.createFramebuffer()!;
  gl.bindFramebuffer(gl.FRAMEBUFFER, fb);
  const tex: WebGLTexture[] = [];
  for (let i = 0; i < count; i++) {
    const t = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D, t);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA32F, w, h);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + i, gl.TEXTURE_2D, t, 0);
    tex.push(t);
  }
  gl.drawBuffers(tex.map((_, i) => gl.COLOR_ATTACHMENT0 + i));
  if (gl.checkFramebufferStatus(gl.FRAMEBUFFER) !== gl.FRAMEBUFFER_COMPLETE) throw new Error('incomplete target');
  return { fb, tex };
}

function release(t: { fb: WebGLFramebuffer; tex: WebGLTexture[] }): void {
  gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  gl.deleteFramebuffer(t.fb);
  for (const x of t.tex) gl.deleteTexture(x);
}

/** Sets the configurations of `part` (or, for a look's figure, of `own` alone) on `p`. */
function setConfigs(p: WebGLProgram, a: Config, b?: Config): void {
  gl.uniform4f(loc(p, 'uCfgA'), a.kit, a.spare, a.mask, 0);
  const c = b ?? a;
  gl.uniform4f(loc(p, 'uCfgB'), c.kit, c.spare, c.mask, 0);
  gl.uniform1f(loc(p, 'uHasSub'), b ? 1 : 0);
}

function setPart(p: WebGLProgram, part: number): void {
  const def = PARTS[part]!;
  setConfigs(p, def.cfg, def.sub);
  gl.uniform1i(loc(p, 'uPart'), part);
}

function toBase64(a: Float32Array): string {
  const bytes = new Uint8Array(a.buffer, a.byteOffset, a.byteLength);
  let s = '';
  for (let i = 0; i < bytes.length; i += 0x8000) s += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return btoa(s);
}

function fromBase64(s: string): Float32Array {
  const bin = atob(s);
  const bytes = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
  return new Float32Array(bytes.buffer);
}

/** Each part's frame: origin then the basis columns, 12 floats a part. */
function frames(): number[] {
  const n = PARTS.length;
  const t = target(n, 4, 1);
  gl.useProgram(field);
  gl.bindVertexArray(vao);
  setConfigs(field, PARTS[0]!.cfg);
  gl.uniform1i(loc(field, 'uMode'), 2);
  gl.uniform2i(loc(field, 'uTile'), 0, 0);
  gl.viewport(0, 0, n, 4);
  gl.drawArrays(gl.TRIANGLES, 0, 3);
  const out = new Float32Array(n * 16);
  gl.readPixels(0, 0, n, 4, gl.RGBA, gl.FLOAT, out);
  release(t);
  const r: number[] = [];
  for (let part = 0; part < n; part++)
    for (let row = 0; row < 4; row++) for (let c = 0; c < 3; c++) r.push(out[(row * n + part) * 4 + c]!);
  return r;
}

interface Grid {
  data: Float32Array;
  gpuMs: number;
  unpackMs: number;
}

/**
 * Draws `mode` of the field program on a grid of `dim` voxels from `min` by `step`, one draw per z slice into a tile of
 * one RGBA32F texture (four x voxels a texel), read back once. Voxels x-fastest; the GPU time covers the draws and the
 * read back.
 */
function grid(
  mode: number,
  part: number,
  look: Config | null,
  min: number[],
  step: number,
  dim: number[],
  sentinel: number,
): Grid {
  const [nx, ny, nz] = dim as [number, number, number];
  const tw = Math.ceil(nx / 4);
  const across = Math.max(1, Math.floor(MAX_SIZE / tw));
  const rows = Math.ceil(nz / across);
  const w = tw * Math.min(across, nz);
  const h = ny * rows;
  if (h > MAX_SIZE) throw new Error(`grid too large: ${nx}x${ny}x${nz}`);
  const start = performance.now();
  const t = target(w, h, 1);
  gl.useProgram(field);
  gl.bindVertexArray(vao);
  if (look) setConfigs(field, look);
  else setPart(field, part);
  gl.uniform1i(loc(field, 'uMode'), mode);
  gl.uniform3f(loc(field, 'uMin'), min[0]!, min[1]!, min[2]!);
  gl.uniform1f(loc(field, 'uStep'), step);
  gl.uniform1f(loc(field, 'uSentinel'), sentinel);
  gl.uniform3i(loc(field, 'uDim'), nx, ny, nz);
  const uSlice = loc(field, 'uSlice');
  const uTile = loc(field, 'uTile');
  for (let z = 0; z < nz; z++) {
    const x0 = (z % across) * tw;
    const y0 = Math.floor(z / across) * ny;
    gl.viewport(x0, y0, tw, ny);
    gl.uniform1i(uSlice, z);
    gl.uniform2i(uTile, x0, y0);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }
  const raw = new Float32Array(w * h * 4);
  gl.readPixels(0, 0, w, h, gl.RGBA, gl.FLOAT, raw);
  const gpuMs = performance.now() - start;
  release(t);
  const out = new Float32Array(nx * ny * nz);
  for (let z = 0; z < nz; z++) {
    const x0 = (z % across) * tw * 4;
    const y0 = Math.floor(z / across) * ny;
    for (let y = 0; y < ny; y++) {
      const row = (y0 + y) * w * 4 + x0;
      out.set(raw.subarray(row, row + nx), (z * ny + y) * nx);
    }
  }
  return { data: out, gpuMs, unpackMs: performance.now() - start - gpuMs };
}

/** The field of `part` on a grid in its joint-local space (base64 Float32, x fastest) and the GPU time. */
function voxelize(part: number, min: number[], step: number, dim: number[], sentinel: number): object {
  const g = grid(1, part, null, min, step, dim, sentinel);
  return { gpuMs: g.gpuMs, unpackMs: g.unpackMs, data: toBase64(g.data) };
}

// Below the ground too: the Emberwright's staff reaches 12 cm under the hero's feet.
const FIGURE_MIN = [-0.9, -0.3, -0.9];
const FIGURE_MAX = [0.9, 1.9, 1.3];

/**
 * Where each part is, in its own space: the lowest and highest corner of the coarse voxels it owns within a voxel of
 * its surface (`step` of a grid over the whole figure), or null if it owns none. Also counts them on the box's border.
 */
function bounds(step: number): object {
  const fr = frames();
  const dim = [0, 1, 2].map((a) => Math.ceil((FIGURE_MAX[a]! - FIGURE_MIN[a]!) / step) + 1);
  const [nx, ny, nz] = dim as [number, number, number];
  const out: (object | null)[] = [];
  const ms: number[] = [];
  for (let k = 0; k < PARTS.length; k++) {
    const g = grid(0, k, null, FIGURE_MIN, step, dim, 0);
    ms.push(g.gpuMs + g.unpackMs);
    const o = fr.slice(k * 12, k * 12 + 3) as [number, number, number];
    const b = fr.slice(k * 12 + 3, k * 12 + 12);
    const lo = [Infinity, Infinity, Infinity];
    const hi = [-Infinity, -Infinity, -Infinity];
    let border = 0;
    let count = 0;
    for (let z = 0, i = 0; z < nz; z++)
      for (let y = 0; y < ny; y++)
        for (let x = 0; x < nx; x++, i++) {
          if (g.data[i]! < 0.5) continue;
          count++;
          if (!x || !y || !z || x === nx - 1 || y === ny - 1 || z === nz - 1) border++;
          const d = [
            FIGURE_MIN[0]! + x * step - o[0],
            FIGURE_MIN[1]! + y * step - o[1],
            FIGURE_MIN[2]! + z * step - o[2],
          ];
          for (let c = 0; c < 3; c++) {
            const l = d[0]! * b[c * 3]! + d[1]! * b[c * 3 + 1]! + d[2]! * b[c * 3 + 2]!;
            lo[c] = Math.min(lo[c]!, l);
            hi[c] = Math.max(hi[c]!, l);
          }
        }
    out.push(count ? { lo, hi, count, border } : null);
  }
  return { frames: fr, bounds: out, ms };
}

/**
 * Probes `points` (base64 Float32, xyz each) in part space, or in figure space for the look `look` (every material,
 * kit and eSpare of it) when `part` is -1: [d, mat, own, nx, ny, nz] each, and the GPU time.
 */
function probe(part: number, points: string, look: Config | null, eps: number): object {
  const xyz = fromBase64(points);
  const n = xyz.length / 3;
  const w = Math.min(n, 1024);
  const h = Math.ceil(n / w);
  const start = performance.now();
  const input = new Float32Array(w * h * 4);
  for (let i = 0; i < n; i++) input.set(xyz.subarray(i * 3, i * 3 + 3), i * 4);
  const src = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, src);
  gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA32F, w, h);
  // Float textures do not filter: with the default (linear) filters the texture is incomplete and reads 0.
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
  gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, w, h, gl.RGBA, gl.FLOAT, input);
  const t = target(w, h, 2);
  gl.useProgram(probeProgram);
  gl.bindVertexArray(vao);
  if (look) setConfigs(probeProgram, look);
  else setPart(probeProgram, part);
  gl.uniform1f(loc(probeProgram, 'uFigure'), look ? 1 : 0);
  gl.uniform1f(loc(probeProgram, 'uEps'), eps);
  gl.activeTexture(gl.TEXTURE0);
  gl.bindTexture(gl.TEXTURE_2D, src);
  gl.uniform1i(loc(probeProgram, 'uPoints'), 0);
  gl.viewport(0, 0, w, h);
  gl.drawArrays(gl.TRIANGLES, 0, 3);
  const hit = new Float32Array(w * h * 4);
  const normal = new Float32Array(w * h * 4);
  gl.readBuffer(gl.COLOR_ATTACHMENT0);
  gl.readPixels(0, 0, w, h, gl.RGBA, gl.FLOAT, hit);
  gl.readBuffer(gl.COLOR_ATTACHMENT1);
  gl.readPixels(0, 0, w, h, gl.RGBA, gl.FLOAT, normal);
  gl.readBuffer(gl.COLOR_ATTACHMENT0);
  const gpuMs = performance.now() - start;
  release(t);
  gl.deleteTexture(src);
  const out = new Float32Array(n * 6);
  for (let i = 0; i < n; i++) {
    out.set(hit.subarray(i * 4, i * 4 + 3), i * 6);
    out.set(normal.subarray(i * 4, i * 4 + 3), i * 6 + 3);
  }
  return { gpuMs, data: toBase64(out) };
}

/** The distance of a look's whole figure on a grid in figure space (base64 Float32, x fastest). */
function figureField(look: Config, min: number[], step: number, dim: number[]): object {
  const g = grid(3, -1, look, min, step, dim, 0);
  return { gpuMs: g.gpuMs, data: toBase64(g.data) };
}

const BENCH_VS = `#version 300 es
layout(location = 0) in vec3 aPos;
layout(location = 1) in vec3 aNormal;
uniform vec3 uOrigin;
uniform mat3 uBasis;
out vec3 vNormal;
void main() {
  vec3 p = uOrigin + uBasis * aPos;
  vNormal = uBasis * aNormal;
  gl_Position = vec4(p.x * 1.1, (p.y - 0.8) * 1.1, p.z * 0.5, 1.0);
}
`;
const BENCH_FS = `#version 300 es
precision highp float;
in vec3 vNormal;
out vec4 oColor;
void main() { oColor = vec4(normalize(vNormal) * 0.5 + 0.5, 1.0); }
`;

interface Timing {
  fetchMs: number;
  decodeMs: number;
  drawMs: number;
  totalMs: number;
}

/**
 * Fetch, decode and first draw of a baked model, `reps` times: fetched uncached, read into the gear layout, uploaded
 * and drawn (every level 0 part at its rest frame) into a small target, then one pixel read back so the draw is done.
 */
async function bench(urls: Record<string, string>, reps: number): Promise<object> {
  const model = await import('@repo/renderer-three/baked');
  const draw = (() => {
    const p = gl.createProgram()!;
    for (const [type, src] of [
      [gl.VERTEX_SHADER, BENCH_VS],
      [gl.FRAGMENT_SHADER, BENCH_FS],
    ] as const) {
      const s = gl.createShader(type)!;
      gl.shaderSource(s, src);
      gl.compileShader(s);
      gl.attachShader(p, s);
    }
    gl.linkProgram(p);
    return p;
  })();
  const t = target(256, 256, 1);
  const pixel = new Float32Array(4);
  const results: Record<string, { cold: Timing; warm: Timing; bytes: number }> = {};
  for (const [form, url] of Object.entries(urls)) {
    const runs: Timing[] = [];
    let bytes = 0;
    for (let r = 0; r < reps; r++) {
      const start = performance.now();
      const data = await (await fetch(url, { cache: 'no-store' })).arrayBuffer();
      bytes = data.byteLength;
      const fetched = performance.now();
      const baked = await model.readBakedGlb(data);
      const decoded = performance.now();
      gl.bindFramebuffer(gl.FRAMEBUFFER, t.fb);
      gl.viewport(0, 0, 256, 256);
      gl.clearColor(0, 0, 0, 0);
      gl.clear(gl.COLOR_BUFFER_BIT);
      gl.useProgram(draw);
      const made: WebGLBuffer[] = [];
      const vaos: WebGLVertexArrayObject[] = [];
      for (const part of baked.parts) {
        if (part.lod !== 0) continue;
        const va = gl.createVertexArray()!;
        gl.bindVertexArray(va);
        const vb = gl.createBuffer()!;
        gl.bindBuffer(gl.ARRAY_BUFFER, vb);
        gl.bufferData(gl.ARRAY_BUFFER, part.vertices, gl.STATIC_DRAW);
        for (let i = 0; i < 2; i++) {
          gl.enableVertexAttribArray(i);
          gl.vertexAttribPointer(i, 3, gl.FLOAT, false, 48, i * 12);
        }
        const ib = gl.createBuffer()!;
        gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, ib);
        gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, part.indices, gl.STATIC_DRAW);
        gl.uniform3fv(gl.getUniformLocation(draw, 'uOrigin'), part.origin);
        gl.uniformMatrix3fv(gl.getUniformLocation(draw, 'uBasis'), false, part.basis);
        gl.drawElements(gl.TRIANGLES, part.indices.length, gl.UNSIGNED_SHORT, 0);
        made.push(vb, ib);
        vaos.push(va);
      }
      gl.readPixels(128, 128, 1, 1, gl.RGBA, gl.FLOAT, pixel);
      const drawn = performance.now();
      gl.bindVertexArray(null);
      for (const b of made) gl.deleteBuffer(b);
      for (const v of vaos) gl.deleteVertexArray(v);
      runs.push({
        fetchMs: fetched - start,
        decodeMs: decoded - fetched,
        drawMs: drawn - decoded,
        totalMs: drawn - start,
      });
    }
    const median = (k: keyof Timing): number => {
      const v = runs
        .slice(1)
        .map((r) => r[k])
        .sort((a, b) => a - b);
      return v[Math.floor(v.length / 2)] ?? runs[0]![k];
    };
    results[form] = {
      bytes,
      cold: runs[0]!,
      warm: {
        fetchMs: median('fetchMs'),
        decodeMs: median('decodeMs'),
        drawMs: median('drawMs'),
        totalMs: median('totalMs'),
      },
    };
  }
  release(t);
  return results;
}

const dbg = gl.getExtension('WEBGL_debug_renderer_info');
window.__bake = {
  parts: PARTS,
  linkMs,
  renderer: dbg ? gl.getParameter(dbg.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER),
  maxTexture: MAX_SIZE,
  figureBox: { min: FIGURE_MIN, max: FIGURE_MAX },
  // The whole bake shader, includes expanded: what the shapes depend on (the models' shapeHash).
  source: assemble(FIELD_FS()) + assemble(PROBE_FS()),
  frames,
  bounds,
  voxelize,
  probe,
  figureField,
  bench,
} satisfies Record<string, any>;
window.__bakeReady = true;
