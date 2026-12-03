// The GPU half of the creature bake (issue 338, phase P3). Not part of the game's build: `pnpm bake:creatures`
// (apps/web/tools/bake-creatures.mjs) serves bake-creatures.html and drives it in headless Chrome. It is bake-models.ts
// (the humanoid's, phase P0b) made to take any archetype with a rig (packages/renderer-three/src/pencil/baked/rig.ts):
// the page compiles the archetype's own GLSL (`entMap`, `entPose`, not a copy) with the rig's `partFrame` and `ownerOf`
// into a field shader and a probe shader, and offers the Node side, on `window.__bake`:
//   - names(): the rigs, in order;
//   - load(name): compiles a rig's two programs and returns its part table and its shader source (the shape hash);
//   - frames(): each part's frame at rest (origin and basis), from the rig's `partFrame`;
//   - voxelize(part, ...): the part's field on a grid in its joint-local space (one draw per slice, one read back);
//   - probe(part, points): distance, material, owner and normal at joint-local points at rest;
//   - probePosed(part, points, pose): the figure's distance at the points *as the part's frame places them under a
//     pose* (the rig's `posesOf`): how far the rigid mesh strays from the posed SDF.
// A part owns the points of the figure the rig's `ownerOf` gives it; its field is the figure's distance outside the
// figure, the distance inside what it owns, and a small positive sentinel inside what another part owns, so a part's
// surface is closed, with a cap where it meets its neighbour inside the figure.

/* eslint-disable @typescript-eslint/no-explicit-any */
import '../../../../packages/renderer-three/src/pencil/vendor/gfx/glsl/common.js';
import '../../../../packages/renderer-three/src/pencil/vendor/gfx/glsl/lighting.js';
import { ARCHETYPES } from '../../../../packages/renderer-three/src/pencil/vendor/gfx/passes/entities.js';
import '../../../../packages/renderer-three/src/pencil/vendor/gfx/archetypes/critters.js';
import '../../../../packages/renderer-three/src/pencil/vendor/gfx/archetypes/missiles.js';
import '../../../../packages/renderer-three/src/pencil/variety-archetypes.js';
import '../../../../packages/renderer-three/src/pencil/pet-archetypes.js';
import { assemble } from '../../../../packages/renderer-three/src/pencil/vendor/gfx/shaderlib.js';
import { posesOf, rigSource, type Rig, type RigPose } from '../../../../packages/renderer-three/src/pencil/baked/rig';
import { RIGS } from '../../../../packages/renderer-three/src/pencil/baked/rigs/index';

export {};

declare global {
  interface Window {
    __bake?: unknown;
    __bakeReady?: boolean;
    __bakeError?: string;
  }
}

interface Def {
  glsl: string;
  boundY: number;
  boundR: number;
}

const PRELUDE = (rig: Rig): string => {
  const def = ARCHETYPES.get(rig.archetype) as Def | undefined;
  if (!def) throw new Error(`${rig.name}: no archetype ${rig.archetype}`);
  return `
#include <common>
#include <frame>
#include <pencil>
#include <lighting>
uniform vec2 uBound;
uniform float uExtra;
uniform vec4 uPose;
vec4 ePose, eLook;
vec3 eColA, eColB, eColC;
float eMove, eExtra, eSpare;
${def.glsl}
${rigSource(rig)}
// The rest pose: standing, no action, time 0 (no idle bob, no sway), seed 0 (uTime is 0 at rest). A part the rest pose
// does not show (\`rest\` in the rig's table) is baked as the rig's \`partRest(part)\` sets it up (part -1: none).
void restPose(int part) {
  ePose = vec4(0.0); eLook = vec4(0.0, 0.0, 1.0, 0.0);
  eColA = eColB = eColC = vec3(0.5);
  eMove = 0.0; eExtra = uExtra; eSpare = 0.0;
  entPose();
  ${/void\s+partRest\s*\(/.test(rig.glsl) ? 'if (part >= 0) partRest(part);' : ''}
}
// A posed figure: ePose and uTime as the entity pass would give them.
void posedPose() {
  ePose = uPose; eLook = vec4(0.0, 0.0, 1.0, 0.0);
  eColA = eColB = eColC = vec3(0.5);
  eMove = uPose.w; eExtra = uExtra; eSpare = 0.0;
  entPose();
}
`;
};

const VS = `#version 300 es
void main() {
  int id = int(gl_VertexID);
  vec2 c = vec2(float((id & 1) << 2), float((id & 2) << 1)) - 1.0;
  gl_Position = vec4(c, 0.0, 1.0);
}
`;

// uMode 0: whole figure, the owner of each voxel near or in the figure (-1 elsewhere), for the parts' bounds.
// uMode 1: part uPart's field in its joint-local space. uMode 2: the frames, a texel per (part, row).
const FIELD_FS = (rig: Rig): string => `
${PRELUDE(rig)}
uniform int uMode, uPart, uRestPart;
uniform vec3 uMin;
uniform float uStep, uSentinel;
uniform ivec3 uDim;
uniform int uSlice;
uniform ivec2 uTile;
layout(location = 0) out vec4 oOut;

void main() {
  ivec2 px = ivec2(gl_FragCoord.xy) - uTile;
  restPose(uMode == 2 ? px.x : uMode == 1 ? uPart : uRestPart);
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
    if (uMode == 0) f = d < uStep * 0.6 ? float(ownerOf(p, mat, d)) : -1.0;
    else f = d >= 0.0 ? d : ownerOf(p, mat, d) == uPart ? d : uSentinel;
    r[k] = v.x < uDim.x ? f : 0.0;
  }
  oOut = r;
}
`;

// A point per texel of uPoints (joint-local to part uPart): at rest its distance, material and owner, and the normal
// (the figure's gradient, the same four taps as entities.js entNormal) in the part's space; posed (uPosed 1) the
// distance at the point where the part's frame under uPose and uTime puts it.
const PROBE_FS = (rig: Rig): string => `
${PRELUDE(rig)}
uniform int uPart, uPosed;
uniform sampler2D uPoints;
layout(location = 0) out vec4 oHit;
layout(location = 1) out vec4 oNormal;

void main() {
  if (uPosed == 1) posedPose(); else restPose(uPart);
  vec3 o; mat3 b;
  partFrame(uPart, o, b);
  vec3 p = o + b * texelFetch(uPoints, ivec2(gl_FragCoord.xy), 0).xyz;
  float mat;
  float d = entMap(p, mat);
  const vec2 e = vec2(1.0, -1.0) * 0.006;
  float m;
  vec3 g = e.xyy * entMap(p + e.xyy, m) + e.yyx * entMap(p + e.yyx, m) +
           e.yxy * entMap(p + e.yxy, m) + e.xxx * entMap(p + e.xxx, m);
  vec3 n = normalize(g);
  oHit = vec4(d, mat, uPosed == 1 ? 0.0 : float(ownerOf(p, mat, d)), 0.0);
  // The tetrahedron's sum is 4 * 0.006^2 * the gradient: its length is the field's slope (1 for a true distance).
  oNormal = vec4(transpose(b) * n, length(g) / (4.0 * 0.006 * 0.006));
}
`;

const canvas = document.createElement('canvas');
canvas.width = canvas.height = 4;
const gl = canvas.getContext('webgl2', { antialias: false, depth: false, stencil: false }) as WebGL2RenderingContext;
const MAX_SIZE = gl.getParameter(gl.MAX_TEXTURE_SIZE) as number;
if (!gl.getExtension('EXT_color_buffer_float')) throw new Error('no float render targets');

function program(fs: string, label: string): WebGLProgram {
  const p = gl.createProgram()!;
  const shaders: WebGLShader[] = [];
  for (const [type, src] of [
    [gl.VERTEX_SHADER, VS],
    [gl.FRAGMENT_SHADER, assemble(fs)],
  ] as const) {
    const s = gl.createShader(type)!;
    gl.shaderSource(s, src);
    gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(`${label}: ${gl.getShaderInfoLog(s)}`);
    gl.attachShader(p, s);
    shaders.push(s);
  }
  gl.linkProgram(p);
  if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(`${label}: ${gl.getProgramInfoLog(p)}`);
  for (const s of shaders) gl.deleteShader(s);
  return p;
}

const vao = gl.createVertexArray();
const loc = (p: WebGLProgram, n: string): WebGLUniformLocation | null => gl.getUniformLocation(p, n);

interface Loaded {
  rig: Rig;
  field: WebGLProgram;
  probe: WebGLProgram;
}
let current: Loaded | null = null;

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

/** The uniforms every draw sets: the archetype's bound, the look's `eExtra` and (posed) the pose and the clock. */
function setLook(p: WebGLProgram, pose: RigPose | null = null): void {
  const def = ARCHETYPES.get(current!.rig.archetype) as Def;
  gl.uniform2f(loc(p, 'uBound'), def.boundY, def.boundR);
  gl.uniform1f(loc(p, 'uExtra'), current!.rig.extra);
  const ep = pose ? pose.pose : ([0, 0, 0, 0] as const);
  gl.uniform4f(loc(p, 'uPose'), ep[0], ep[1], ep[2], ep[3]);
  gl.uniform1f(loc(p, 'uTime'), pose ? pose.time : 0);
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

/** Compiles a rig's programs (the previous rig's are freed) and returns what the Node side needs to bake it. */
function load(name: string): object {
  const rig = RIGS.find((r) => r.name === name);
  if (!rig) throw new Error(`no rig ${name}`);
  if (current) {
    gl.deleteProgram(current.field);
    gl.deleteProgram(current.probe);
  }
  const t0 = performance.now();
  const fs = FIELD_FS(rig);
  const ps = PROBE_FS(rig);
  current = { rig, field: program(fs, `${name} field`), probe: program(ps, `${name} probe`) };
  const def = ARCHETYPES.get(rig.archetype) as Def;
  return {
    linkMs: performance.now() - t0,
    parts: rig.parts,
    bound: [def.boundY, def.boundR],
    // The whole bake shader, includes expanded: what the shapes depend on (the model's shapeHash).
    source: assemble(fs) + assemble(ps),
  };
}

/** Each part's rest frame: origin then the basis columns, 12 floats a part. */
function frames(): number[] {
  const { rig, field } = current!;
  const n = rig.parts.length;
  const t = target(n, 4, 1);
  gl.useProgram(field);
  gl.bindVertexArray(vao);
  setLook(field);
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

/**
 * Evaluates the field of `part` (-1: the whole figure's owners, posed as `restPart`'s bake asks) on a grid of `dim` voxels from `min` by `step`, one
 * draw per z slice into a tile of one RGBA32F texture (four x voxels a texel), read back once. Returns the voxels
 * x-fastest, and the GPU time (draws and the read back) in ms.
 */
function voxelize(part: number, min: number[], step: number, dim: number[], sentinel: number, restPart = -1): object {
  const { field } = current!;
  const [nx, ny, nz] = dim as [number, number, number];
  const tw = Math.ceil(nx / 4);
  const across = Math.max(1, Math.floor(MAX_SIZE / tw));
  const rows = Math.ceil(nz / across);
  const w = tw * Math.min(across, nz);
  const h = ny * rows;
  if (h > MAX_SIZE || w > MAX_SIZE) throw new Error(`grid too large: ${nx}x${ny}x${nz}`);
  const start = performance.now();
  const t = target(w, h, 1);
  gl.useProgram(field);
  gl.bindVertexArray(vao);
  setLook(field);
  gl.uniform1i(loc(field, 'uMode'), part < 0 ? 0 : 1);
  gl.uniform1i(loc(field, 'uPart'), part);
  gl.uniform1i(loc(field, 'uRestPart'), restPart);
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

/**
 * `points` (base64 Float32, xyz each) in part space: [d, mat, owner, nx, ny, nz, slope] each, and the GPU time. With `pose`
 * (an index of the rig's `posesOf`) the points are placed by the part's frame under that pose; only d is meaningful then.
 */
function probe(part: number, points: string, pose = -1): object {
  const { probe: prog } = current!;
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
  gl.useProgram(prog);
  gl.bindVertexArray(vao);
  setLook(prog, pose >= 0 ? posesOf(current!.rig)[pose]! : null);
  gl.activeTexture(gl.TEXTURE0);
  gl.bindTexture(gl.TEXTURE_2D, src);
  gl.uniform1i(loc(prog, 'uPoints'), 0);
  gl.uniform1i(loc(prog, 'uPart'), part);
  gl.uniform1i(loc(prog, 'uPosed'), pose >= 0 ? 1 : 0);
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
  const out = new Float32Array(n * 7);
  for (let i = 0; i < n; i++) {
    out.set(hit.subarray(i * 4, i * 4 + 3), i * 7);
    out.set(normal.subarray(i * 4, i * 4 + 4), i * 7 + 3);
  }
  return { gpuMs, data: toBase64(out) };
}

const dbg = gl.getExtension('WEBGL_debug_renderer_info');
window.__bake = {
  names: RIGS.map((r) => r.name),
  rigs: RIGS.map((r) => ({
    name: r.name,
    archetype: r.archetype,
    family: r.family,
    extra: r.extra,
    parts: r.parts,
    moves: r.moves,
    still: r.still,
    poses: posesOf(r),
  })),
  poses: posesOf(null),
  renderer: dbg ? gl.getParameter(dbg.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER),
  maxTexture: MAX_SIZE,
  load,
  frames,
  voxelize,
  probe,
} satisfies Record<string, any>;
window.__bakeReady = true;
