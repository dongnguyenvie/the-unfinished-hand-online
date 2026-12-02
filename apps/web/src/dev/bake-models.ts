// The GPU half of the model bake (issue 338, phase P0b). Not part of the game's build: `pnpm bake:models`
// (apps/web/tools/bake-models.mjs) serves bake-models.html and drives it in headless Chrome.
//
// The page compiles the humanoid figure's own SDF (vendor/gfx/archetypes/humanoid.js, `entMap` and `SKELETON`, not a
// copy) into a bake shader and offers the Node side three calls on `window.__bake`:
//   - frames(): each part's joint frame at rest (origin and basis, from the same SKELETON joints the gear pass uses);
//   - voxelize(part, ...): the part's field on a grid in its joint-local space, slice by slice into one float texture,
//     read back once;
//   - probe(part, points): the figure's distance, material, owner and normal at given joint-local points (vertex
//     normals and materials of the mesh, and the surface error of a mesh against the SDF).
// A part owns the points of the figure whose nearest SDF term is its own (entMap's material, split by side and joint
// where one material spans several parts). Its field is the figure's distance outside the figure, the distance inside
// what it owns, and a small positive sentinel inside what another part owns: the surface of a part is closed, with a
// cap where it meets its neighbour inside the figure.

/* eslint-disable @typescript-eslint/no-explicit-any */
import '../../../../packages/renderer-three/src/pencil/vendor/gfx/glsl/common.js';
import '../../../../packages/renderer-three/src/pencil/vendor/gfx/glsl/lighting.js';
import { ARCHETYPES } from '../../../../packages/renderer-three/src/pencil/vendor/gfx/passes/entities.js';
import '../../../../packages/renderer-three/src/pencil/vendor/gfx/archetypes/humanoid.js';
import { assemble } from '../../../../packages/renderer-three/src/pencil/vendor/gfx/shaderlib.js';

export {};

declare global {
  interface Window {
    __bake?: unknown;
    __bakeReady?: boolean;
    __bakeError?: string;
  }
}

/**
 * The parts of the humanoid, in owner id order. `joint` is the SKELETON joint the part hangs from, `aim` the joint its
 * y axis points to (none: the figure's axes), `mats` its entMap materials (the first one for a cap), `limb` -1 left,
 * 1 right, 0 middle (gear/mesh.ts), `voxel` the grid step in figure units.
 */
export const PARTS = [
  { name: 'head', joint: 'hHead', aim: '', mats: [0, 1], limb: 0, voxel: 0.01 },
  { name: 'chest', joint: 'hChest', aim: '', mats: [2, 5], limb: 0, voxel: 0.008 },
  { name: 'hip', joint: 'hHip', aim: '', mats: [2], limb: 0, voxel: 0.008 },
  { name: 'armL', joint: 'shoulderL', aim: 'hHandL', mats: [2], limb: -1, voxel: 0.006 },
  { name: 'armR', joint: 'shoulderR', aim: 'hHandR', mats: [2], limb: 1, voxel: 0.006 },
  { name: 'handL', joint: 'hHandL', aim: '', mats: [0], limb: -1, voxel: 0.006 },
  { name: 'handR', joint: 'hHandR', aim: '', mats: [0], limb: 1, voxel: 0.006 },
  { name: 'legL', joint: 'kneeL', aim: 'hFootL+0.06y', mats: [3], limb: -1, voxel: 0.006 },
  { name: 'legR', joint: 'kneeR', aim: 'hFootR+0.06y', mats: [3], limb: 1, voxel: 0.006 },
  { name: 'footL', joint: 'hFootL', aim: 'kneeL', mats: [4], limb: -1, voxel: 0.006 },
  { name: 'footR', joint: 'hFootR', aim: 'kneeR', mats: [4], limb: 1, voxel: 0.006 },
  { name: 'blade', joint: 'hHandR', aim: 'hBlade', mats: [6, 7], limb: 1, voxel: 0.004 },
] as const;

/** The look baked: kit 0 (the sword), face 0, hair style 0, no cloak, no worn gear (pencil-view.ts `eSpare`). */
export const LOOK = { kit: 0, spare: 0 };

const OWNER = glslOwner();

function glslOwner(): string {
  const id = (n: string): number => PARTS.findIndex((p) => p.name === n);
  return `
// The bake's split of the figure into parts (apps/web/src/dev/bake-models.ts PARTS).
mat3 aimFrame(vec3 dir) {
  vec3 y = normalize(dir);
  vec3 x = cross(y, vec3(0.0, 0.0, 1.0));
  x = length(x) < 1e-4 ? vec3(1.0, 0.0, 0.0) : normalize(x);
  return mat3(x, y, normalize(cross(x, y)));
}
vec3 shoulderOf(float side) { return hChest + vec3(0.17 * side, 0.05, 0.0); }
void partFrame(int part, out vec3 o, out mat3 b) {
  b = mat3(1.0);
  if (part == ${id('head')}) o = hHead;
  else if (part == ${id('chest')}) o = hChest;
  else if (part == ${id('hip')}) o = hHip;
  else if (part == ${id('armL')}) { o = shoulderOf(-1.0); b = aimFrame(hHandL - o); }
  else if (part == ${id('armR')}) { o = shoulderOf(1.0); b = aimFrame(hHandR - o); }
  else if (part == ${id('handL')}) o = hHandL;
  else if (part == ${id('handR')}) o = hHandR;
  else if (part == ${id('legL')}) { o = kneeOf(-1.0); b = aimFrame(hFootL + vec3(0.0, 0.06, 0.0) - o); }
  else if (part == ${id('legR')}) { o = kneeOf(1.0); b = aimFrame(hFootR + vec3(0.0, 0.06, 0.0) - o); }
  else if (part == ${id('footL')}) { o = hFootL; b = aimFrame(kneeOf(-1.0) - o); }
  else if (part == ${id('footR')}) { o = hFootR; b = aimFrame(kneeOf(1.0) - o); }
  else { o = hHandR; b = aimFrame(hBlade); }
}
int ownerOf(vec3 p, float mat) {
  int m = int(mat + 0.5);
  if (m == 1) return ${id('head')};
  if (m == 0) return length(p - hHead) < 0.5 ? ${id('head')} : p.x < 0.0 ? ${id('handL')} : ${id('handR')};
  if (m == 2) {
    // The tunic: entMap's min of the body (torso and skirt) and the two sleeves, the body cut at the belt.
    float torso = sdTaper(p, hHip + vec3(0.0, 0.1, 0.0), hChest + vec3(0.0, 0.04, 0.0), 0.162, 0.15);
    float hemTop = hHip.y + 0.06, hemBot = hemY(), hh = (hemTop - hemBot) * 0.5;
    vec3 sp = p - vec3(hHip.x, hemBot + hh, hHip.z);
    float body = smin(torso, sdFrustum(sp, hh, robed() ? 0.24 : 0.19, 0.152) - 0.012, 0.04);
    float sl = sdTaper(p, shoulderOf(-1.0), hHandL, 0.068, 0.055);
    float sr = sdTaper(p, shoulderOf(1.0), hHandR, 0.068, 0.055);
    if (sl < body && sl <= sr) return ${id('armL')};
    if (sr < body) return ${id('armR')};
    return p.y > hHip.y + 0.1 ? ${id('chest')} : ${id('hip')};
  }
  if (m == 3) return p.x < 0.0 ? ${id('legL')} : ${id('legR')};
  if (m == 4) return p.x < 0.0 ? ${id('footL')} : ${id('footR')};
  if (m >= 6 && m <= 9) return ${id('blade')};
  return ${id('chest')};
}
`;
}

const PRELUDE = (): string => `
#include <common>
#include <frame>
#include <pencil>
#include <lighting>
vec4 ePose, eLook;
vec3 eColA, eColB, eColC;
float eMove, eExtra, eSpare;
${(ARCHETYPES.get('humanoid') as { glsl: string }).glsl}
${OWNER}
uniform float uKit, uSpare;
// The rest pose: standing, no action, time 0 (no idle bob, no sway).
void restPose() {
  ePose = vec4(0.0); eLook = vec4(0.0, 0.0, 1.0, 0.0);
  eColA = eColB = eColC = vec3(0.5);
  eMove = 0.0; eExtra = uKit; eSpare = uSpare;
  entPose();
}
`;

const VS = `#version 300 es
void main() {
  int id = int(gl_VertexID);
  vec2 c = vec2(float((id & 1) << 2), float((id & 2) << 1)) - 1.0;
  gl_Position = vec4(c, 0.0, 1.0);
}
`;

// uMode 0: whole figure, the owner of each voxel near or in the figure (-1 elsewhere), for the parts' bounds.
// uMode 1: part uPart's field in its joint-local space. uMode 2: the frames, a texel per (part, row).
const FIELD_FS = (): string => `
${PRELUDE()}
uniform int uMode, uPart;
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
    vec3 o; mat3 b;
    partFrame(px.x, o, b);
    oOut = vec4(px.y == 0 ? o : b[px.y - 1], 0.0);
    return;
  }
  vec3 o = vec3(0.0);
  mat3 b = mat3(1.0);
  if (uMode == 1) partFrame(uPart, o, b);
  vec4 r = vec4(0.0);
  for (int k = 0; k < 4; k++) {
    ivec3 v = ivec3(px.x * 4 + k, px.y, uSlice);
    vec3 p = o + b * (uMin + vec3(v) * uStep);
    float mat;
    float d = entMap(p, mat);
    float f;
    if (uMode == 0) f = d < uStep * 0.6 ? float(ownerOf(p, mat)) : -1.0;
    else f = d >= 0.0 ? d : ownerOf(p, mat) == uPart ? d : uSentinel;
    r[k] = v.x < uDim.x ? f : 0.0;
  }
  oOut = r;
}
`;

// A point per texel of uPoints (joint-local to part uPart): its distance, material and owner, and the normal (the
// figure's gradient, the same four taps as entities.js entNormal) in the part's space.
const PROBE_FS = (): string => `
${PRELUDE()}
uniform int uPart;
uniform sampler2D uPoints;
layout(location = 0) out vec4 oHit;
layout(location = 1) out vec4 oNormal;

void main() {
  restPose();
  vec3 o; mat3 b;
  partFrame(uPart, o, b);
  vec3 p = o + b * texelFetch(uPoints, ivec2(gl_FragCoord.xy), 0).xyz;
  float mat;
  float d = entMap(p, mat);
  const vec2 e = vec2(1.0, -1.0) * 0.006;
  float m;
  vec3 n = normalize(e.xyy * entMap(p + e.xyy, m) + e.yyx * entMap(p + e.yyx, m) +
                     e.yxy * entMap(p + e.yxy, m) + e.xxx * entMap(p + e.xxx, m));
  oHit = vec4(d, mat, float(ownerOf(p, mat)), 0.0);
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

function setLook(p: WebGLProgram): void {
  gl.uniform1f(loc(p, 'uKit'), LOOK.kit);
  gl.uniform1f(loc(p, 'uSpare'), LOOK.spare);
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
  const t = target(PARTS.length, 4, 1);
  gl.useProgram(field);
  gl.bindVertexArray(vao);
  setLook(field);
  gl.uniform1i(loc(field, 'uMode'), 2);
  gl.uniform2i(loc(field, 'uTile'), 0, 0);
  gl.viewport(0, 0, PARTS.length, 4);
  gl.drawArrays(gl.TRIANGLES, 0, 3);
  const out = new Float32Array(PARTS.length * 16);
  gl.readPixels(0, 0, PARTS.length, 4, gl.RGBA, gl.FLOAT, out);
  release(t);
  const r: number[] = [];
  for (let part = 0; part < PARTS.length; part++)
    for (let row = 0; row < 4; row++) for (let c = 0; c < 3; c++) r.push(out[(row * PARTS.length + part) * 4 + c]!);
  return r;
}

/**
 * Evaluates the field of `part` (-1: the whole figure's owners) on a grid of `dim` voxels from `min` by `step`, one
 * draw per z slice into a tile of one RGBA32F texture (four x voxels a texel), read back once. Returns the voxels
 * x-fastest, and the GPU time (draws and the read back) in ms.
 */
function voxelize(part: number, min: number[], step: number, dim: number[], sentinel: number): object {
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
  setLook(field);
  gl.uniform1i(loc(field, 'uMode'), part < 0 ? 0 : 1);
  gl.uniform1i(loc(field, 'uPart'), part);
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
  return { gpuMs, unpackMs: performance.now() - start - gpuMs, data: toBase64(out) };
}

/** `points` (base64 Float32, xyz each) in part space: [d, mat, owner, nx, ny, nz] each, and the GPU time. */
function probe(part: number, points: string): object {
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
  setLook(probeProgram);
  gl.activeTexture(gl.TEXTURE0);
  gl.bindTexture(gl.TEXTURE_2D, src);
  gl.uniform1i(loc(probeProgram, 'uPoints'), 0);
  gl.uniform1i(loc(probeProgram, 'uPart'), part);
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
 * Fetch, decode and first draw of a baked model, `reps` times, in each form: fetched uncached, read into the gear
 * layout, uploaded and drawn (every level 0 part at its rest frame) into a small target, then one pixel read back so the
 * draw is done.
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
      const baked = form.startsWith('raw') ? model.readBakedRaw(data) : await model.readBakedGlb(data);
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
  look: LOOK,
  linkMs,
  renderer: dbg ? gl.getParameter(dbg.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER),
  maxTexture: MAX_SIZE,
  // The whole bake shader, includes expanded: what the shapes depend on (the model's shapeHash).
  source: assemble(FIELD_FS()) + assemble(PROBE_FS()),
  frames,
  voxelize,
  probe,
  bench,
} satisfies Record<string, any>;
window.__bakeReady = true;
