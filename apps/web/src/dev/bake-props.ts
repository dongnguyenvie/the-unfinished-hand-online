// The GPU half of the prop bake (issue 338, phase P4b). Not part of the game's build: `pnpm bake:props`
// (apps/web/tools/bake-props.mjs) serves bake-props.html and drives it in headless Chrome.
//
// The page compiles the props' SDFs (vendor/world/prop-shapes.js, the only user of it: `propSdf`, not a copy) at rest
// and offers the Node side two calls on `window.__bake`:
//   - voxelize(kind, seed, pal, ...): the prop's distance on a grid in its own space (scale 1, no turn), read back once;
//   - probe(kind, seed, pal, points): the distance, material, the gradient's length and the normal at points.
// At rest: every `sin` and `floor` that holds the clock is a constant 0 (the sway of a crown, a flame's flicker, the
// windmill's sails), so a prop is its still shape. The runtime sway is a vertex shader's job (mesh-props/pass.ts).

/* eslint-disable @typescript-eslint/no-explicit-any */
import '../../../../packages/renderer-three/src/pencil/vendor/gfx/glsl/common.js';
import '../../../../packages/renderer-three/src/pencil/vendor/gfx/glsl/lighting.js';
import { PROPS } from '../../../../packages/renderer-three/src/pencil/vendor/world/props.js';
import { SHAPES } from '../../../../packages/renderer-three/src/pencil/vendor/world/prop-shapes.js';
import { assemble } from '../../../../packages/renderer-three/src/pencil/vendor/gfx/shaderlib.js';
import { createBakeGl } from './bake-gl';

export {};

declare global {
  interface Window {
    __bake?: unknown;
    __bakeReady?: boolean;
    __bakeError?: string;
  }
}

/** `source` with every call of `fn` whose arguments mention the clock replaced by 0.0 (balanced parentheses). */
function stillCalls(source: string, fn: string): string {
  let out = '';
  let at = 0;
  const open = new RegExp(`\\b${fn}\\(`, 'g');
  for (let m = open.exec(source); m; m = open.exec(source)) {
    if (m.index < at) continue;
    let depth = 1;
    let i = m.index + m[0].length;
    for (; i < source.length && depth > 0; i++) {
      if (source[i] === '(') depth++;
      else if (source[i] === ')') depth--;
    }
    if (!source.slice(m.index, i).includes('uTime')) continue;
    out += source.slice(at, m.index) + '0.0';
    at = i;
    open.lastIndex = i;
  }
  return out + source.slice(at);
}

const REST = (glsl: string): string => stillCalls(stillCalls(glsl, 'sin'), 'floor').replace(/\buTime\b/g, '0.0');

/** The prop kinds, as the page bakes them: the registry's own numbers, the SDF source at rest. */
const KINDS = (PROPS as any[]).map((p) => ({
  id: p.id as string,
  type: p.type as number,
  reach: p.reach as number,
  height: p.height as number,
}));
for (const p of PROPS as any[]) p.glsl = REST(p.glsl);
for (const id of Object.keys(SHAPES)) (SHAPES as Record<string, string>)[id] = REST((SHAPES as any)[id]);

const PRELUDE = (): string => `
#include <common>
#include <frame>
#include <pencil>
#include <lighting>
uniform vec3 uRockCol;
uniform vec3 uLeafPal[12];
float gSnow = 0.0;
#include <props>
uniform int uType;
uniform float uSeed, uPal;
Prop restProp() {
  Prop pr;
  pr.type = uType; pr.base = vec3(0.0); pr.rot = 0.0; pr.scale = 1.0; pr.seed = uSeed; pr.pal = uPal;
  return pr;
}
`;

const FIELD_FS = (): string => `
${PRELUDE()}
uniform vec3 uMin;
uniform float uStep;
uniform ivec3 uDim;
uniform int uSlice;
uniform ivec2 uTile;
layout(location = 0) out vec4 oOut;

void main() {
  Prop pr = restProp();
  ivec2 px = ivec2(gl_FragCoord.xy) - uTile;
  vec4 r = vec4(0.0);
  for (int k = 0; k < 4; k++) {
    ivec3 v = ivec3(px.x * 4 + k, px.y, uSlice);
    vec3 p = uMin + vec3(v) * uStep;
    float mat;
    float d = propSdf(p, pr, mat);
    r[k] = v.x < uDim.x ? d : 1.0;
  }
  oOut = r;
}
`;

// A point per texel of uPoints: oHit = (distance, material, the gradient's length, 0), oNormal = its direction (the
// four taps of the world pass's propNormal). Most SDFs are scaled down, so their gradient is shorter than 1.
const PROBE_FS = (): string => `
${PRELUDE()}
uniform sampler2D uPoints;
layout(location = 0) out vec4 oHit;
layout(location = 1) out vec4 oNormal;

void main() {
  Prop pr = restProp();
  vec3 p = texelFetch(uPoints, ivec2(gl_FragCoord.xy), 0).xyz;
  float mat, m;
  float d = propSdf(p, pr, mat);
  const vec2 e = vec2(1.0, -1.0) * 0.012;
  vec3 g = e.xyy * propSdf(p + e.xyy, pr, m) + e.yyx * propSdf(p + e.yyx, pr, m) +
           e.yxy * propSdf(p + e.yxy, pr, m) + e.xxx * propSdf(p + e.xxx, pr, m);
  float len = length(g);
  vec3 n = len > 0.0 ? g / len : vec3(0.0, 1.0, 0.0);
  oHit = vec4(d, mat, len / (4.0 * 0.012 * 0.012), 0.0);
  oNormal = vec4(n, 0.0);
}
`;

const bake = createBakeGl(assemble);
const t0 = performance.now();
const field = bake.program(FIELD_FS(), 'prop field');
const probeProgram = bake.program(PROBE_FS(), 'prop probe');
const linkMs = performance.now() - t0;

const look = (p: WebGLProgram, type: number, seed: number, pal: number) => () => {
  bake.gl.uniform1i(bake.loc(p, 'uType'), type);
  bake.gl.uniform1f(bake.loc(p, 'uSeed'), seed);
  bake.gl.uniform1f(bake.loc(p, 'uPal'), pal);
};

window.__bake = {
  kinds: KINDS,
  linkMs,
  renderer: bake.renderer,
  maxTexture: bake.maxSize,
  // The whole bake shader, includes expanded and at rest: what the shapes depend on (the models' shapeHash).
  source: assemble(FIELD_FS()) + assemble(PROBE_FS()),
  voxelize: (type: number, seed: number, pal: number, min: number[], step: number, dim: number[]) =>
    bake.voxelize(field, look(field, type, seed, pal), min, step, dim),
  probe: (type: number, seed: number, pal: number, points: string) =>
    bake.probe(probeProgram, look(probeProgram, type, seed, pal), points),
} satisfies Record<string, any>;
window.__bakeReady = true;
