// Vendored from procedural-rpg src/gfx/passes/entities.js (MIT, Copyright (c) 2026 kevintngo, THIRD_PARTY_NOTICES.md).
import { Program } from '../gl.js';
import '../glsl/lighting.js';
import '../../../strokes.js';
import { glsl } from '../shaderlib.js';
import { STAND_IN, standInOf } from '../../../stand-ins.js';

export const ARCHETYPES = new Map();
export const INSTANCE_FLOATS = 24;

// brushwild-online: the pencil of each monster rank, linear 0..1 (issue 246): the figure's ink and rim here, its ground
// ring in ../../../rank-rings.ts (the target frame's CSS follows by hand, game.css). A madder crimson for a boss and a
// gold ochre for an elite, apart from the PK name colours (orange, red, dark red) and the vermilion hover.
/** @type {[number, number, number]} */
export const BOSS_PENCIL = [0.62, 0.07, 0.36];
/** @type {[number, number, number]} */
export const ELITE_PENCIL = [0.68, 0.47, 0.04];
/** What a figure's instance flags (iLook.w: 1 ghost, 2 hover) add per rank: 4 elite, 8 boss. */
export const RANK_FLAG = 4;
const vec3Of = (c) => `vec3(${c.map((v) => v.toFixed(3)).join(', ')})`;

export function registerArchetype(def) {
  // brushwild-online: a figure drawn only as meshes (issue 338: `def.meshOnly`, its model and clips loaded by
  // ../../../mesh-figures.ts) has no SDF of its own: without its meshes it is marched as a common body
  // (../../../stand-ins.js), of its own size, in its own pencils, by the one program they all share.
  if (def.meshOnly) def.stand = standInOf(def);
  ARCHETYPES.set(def.id, def);
  return def;
}

// brushwild-online: the billboard is an octagon round the cone from the camera to the bounding sphere the fragment
// shader marches (radius 1.1 boundR), in the plane square to that cone, instead of a camera-aligned square of half
// size 1.22 boundR + 0.12. Every pixel the sphere covers is still covered, so the picture is the same, with about half
// the fragments (most of a square's fragments were thrown away by the sphere test). With the camera at or in the
// sphere it falls back to the square.
// brushwild-online: sprite mode (uSprite.x = 1) marches a figure into its cell of the sprite cache
// (../../../sprite-cache.ts): the same picture, moved by whole pixels (iTile.xy) onto the atlas (uSprite.yz px) from the
// entity target (uScreen px). iTile.w is the level of detail (1: full), passed to the fragment shader.
const ENTITY_VS = glsl`
layout(location = 0) in vec4 iPosScale;
layout(location = 1) in vec4 iPose;
layout(location = 2) in vec4 iLook;
layout(location = 3) in vec4 iColA;
layout(location = 4) in vec4 iColB;
layout(location = 5) in vec4 iColC;
layout(location = 6) in vec4 iTile;
uniform vec4 uSprite;
uniform vec2 uScreen;
flat out float vLod;
uniform mat4 uViewProj;
uniform vec3 uCamPos, uCamRight, uCamUp;
uniform vec2 uBound;
out vec3 vWorld;
flat out vec4 vPosScale, vPose, vLook, vColA, vColB, vColC;
#ifdef FORM_STROKES
#include <common>
#include <slices>
flat out vec3 vSliceA, vSliceB;
#endif
// Triangle-strip order of the octagon's corners (corner k at angle (k + 0.5) * 45 degrees).
// brushwild-online: gl_VertexID is read as int(gl_VertexID): ANGLE Metal gives it as a uint, and min(gl_VertexID, 3)
// became metal::min(uint, int), "ambiguous" to the Metal compiler of older iOS, so no figure linked there
// (scripts/check-shaders.mjs).
const int OCT[8] = int[8](0, 1, 7, 2, 6, 3, 5, 4);
void main() {
  float s = iPosScale.w;
  vec3 c = iPosScale.xyz + vec3(0.0, uBound.x * s, 0.0);
  float r = uBound.y * s * 1.1;
  vec3 v = c - uCamPos;
  float D = length(v);
  vec3 wp;
  if (D > r * 1.05) {
    vec3 f = v / D;
    vec3 a = normalize(uCamRight - f * dot(uCamRight, f));
    vec3 b = cross(f, a);
    float rho = r * D * inversesqrt(D * D - r * r) * 1.0824 * 1.03 + 0.02;
    float ang = (float(OCT[int(gl_VertexID)]) + 0.5) * 0.7853982;
    wp = c + (a * cos(ang) + b * sin(ang)) * rho;
  } else {
    int id = min(int(gl_VertexID), 3);
    vec2 corner = vec2(float(id & 1), float(id >> 1)) * 2.0 - 1.0;
    wp = c + (uCamRight * corner.x + uCamUp * corner.y) * (uBound.y * s * 1.22 + 0.12);
  }
  vWorld = wp;
  vPosScale = iPosScale; vPose = iPose; vLook = iLook; vColA = iColA; vColB = iColB; vColC = iColC;
#ifdef FORM_STROKES
  vec3 toEye = uCamPos - c;
  toEye.xz = rot2(iPose.x) * toEye.xz;
  sliceAxes(toEye, vSliceA, vSliceB);
#endif
  gl_Position = uViewProj * vec4(wp, 1.0);
  if (uSprite.x > 0.5) {
    gl_Position.xy = gl_Position.xy * (uScreen / uSprite.yz) + ((uScreen + 2.0 * iTile.xy) / uSprite.yz - 1.0) * gl_Position.w;
  }
  vLod = iTile.w;
}
`;

const entityFS = (def) => glsl`
in vec3 vWorld;
flat in vec4 vPosScale, vPose, vLook, vColA, vColB, vColC;
flat in float vLod;
layout(location = 0) out vec4 oColor;
layout(location = 1) out vec4 oAux;
uniform vec4 uSprite;
uniform vec2 uBound;
uniform float uFar, uPixel;

#include <common>
#include <frame>
#include <pencil>
#include <lighting>
// brushwild-online: the strokes that lie on the figure (../../../strokes.js), in place of those on the sheet.
#ifdef FORM_STROKES
#define STROKES_HASHED
#include <strokes>
flat in vec3 vSliceA, vSliceB;
#endif

vec4 ePose, eLook;
vec3 eColA, eColB, eColC;
float eMove, eExtra, eSpare;
${def.glsl}

// brushwild-online: ENT_ONE_LOOP is 1 on ANGLE D3D11 only, and there only for a large figure (EntityPass.oneLoop, set
// by renderer.js; issues 119 and 170). FXC, its compiler, inlines every call: the figure's SDF five times made a large
// figure take up to 10 s to link. There the march
// and then, on a hit, entNormal's four taps (the same steps, taps and order) run as the two phases of one loop in main()
// with one call of entMap; the loop starts at uZero, never set (a uniform starts at 0) and so unknown to the compiler,
// which cannot unroll it. 0 (every other platform) is the reference's march loop and entNormal: on ANGLE Metal the one
// loop moved pixels of the ink lines and made most creature figures dearer on the GPU (docs/performance.md). The
// preprocessor drops the other form, so a machine compiles one.
#if ENT_ONE_LOOP == 0
vec3 entNormal(vec3 p) {
  const vec2 e = vec2(1.0, -1.0) * 0.006;
  float m;
  return normalize(e.xyy * entMap(p + e.xyy, m) + e.yyx * entMap(p + e.yyx, m) +
                   e.yxy * entMap(p + e.yxy, m) + e.xxx * entMap(p + e.xxx, m));
}
#else
uniform int uZero;
#endif

void main() {
  ePose = vec4(vPose.yzw, vColA.w); eLook = vLook;
  eColA = vColA.rgb; eColB = vColB.rgb; eColC = vColC.rgb;
  eMove = vColA.w; eExtra = vColB.w; eSpare = vColC.w;
  float scale = vPosScale.w;
  mat2 R = rot2(vPose.x);
  vec3 rdW = normalize(vWorld - uCamPos);
  vec3 lo = (uCamPos - vPosScale.xyz) / scale;
  lo.xz = R * lo.xz;
  vec3 ld = rdW;
  ld.xz = R * ld.xz;

  vec3 oc = lo - vec3(0.0, uBound.x, 0.0);
  float b = dot(oc, ld), h = b * b - (dot(oc, oc) - uBound.y * uBound.y * 1.21);
  if (h < 0.0) discard;
  h = sqrt(h);
  float t = max(-b - h, 0.0), tEnd = -b + h;
  // brushwild-online: def.span narrows the part of the ray worth marching (flat marks: their slab).
  ${def.span || ''}

  entPose();
  // brushwild-online: the monster's rank (0 common, 1 elite, 2 boss) rides in the flags beside ghost and hover (issue
  // 246): a uniform branch of the one program of the archetype, so ranks add nothing to compile or warm.
  float flags = eLook.w;
  float rank = floor(flags / ${RANK_FLAG.toFixed(1)});
  bool boss = rank > 1.5;
  vec3 rankPencil = boss ? ${vec3Of(BOSS_PENCIL)} : ${vec3Of(ELITE_PENCIL)};
  float pix = uPixel / scale;
  float mat = 0.0, minD = 1e3, tEdge = t, inner = 0.0;
  bool hit = false;
  // brushwild-online: a boss is outlined with a heavier line.
  float w = max(OUTLINE_PX * pix * t, 0.03) * (boss ? 1.35 : 1.0);
  // brushwild-online: a small figure (vLod < 1) is marched with fewer steps; it covers few pixels, so a ray that runs
  // out of steps before its hit falls on a line or a lay the eye does not resolve.
  int steps = int(float(${def.steps || 56}) * mix(0.65, 1.0, vLod));
#if ENT_ONE_LOOP == 0
  for (int i = 0; i < ${def.steps || 56}; i++) {
    if (i >= steps) break;
    float d = entMap(lo + ld * t, mat);
    if (d < 0.5 * pix * t) { hit = true; break; }
    if (d < minD) { minD = d; tEdge = t; }
    else if (minD < w * 0.6 && d > minD + w * 0.5) inner = max(inner, smoothstep(w * 0.6, w * 0.25, minD));
    t += d * 0.92;
    if (t > tEnd) break;
  }
#else
  int tap = -1;
  vec3 n = vec3(0.0), e = vec3(0.0);
  for (int i = uZero; i < ${def.steps || 56} + 4; i++) {
    vec3 at;
    if (tap < 0) {
      if (i >= steps) break;
      at = lo + ld * t;
    } else {
      e = (vec3(float(((tap + 3) >> 1) & 1), float((tap >> 1) & 1), float(tap & 1)) * 2.0 - 1.0) * 0.006;
      at = lo + ld * t + e;
    }
    float m;
    float d = entMap(at, m);
    if (tap >= 0) {
      n += e * d;
      if (++tap == 4) break;
      continue;
    }
    mat = m;
    if (d < 0.5 * pix * t) { hit = true; tap = 0; continue; }
    if (d < minD) { minD = d; tEdge = t; }
    else if (minD < w * 0.6 && d > minD + w * 0.5) inner = max(inner, smoothstep(w * 0.6, w * 0.25, minD));
    t += d * 0.92;
    if (t > tEnd) break;
  }
#endif
  vec3 pe = lo + ld * tEdge;
  float press = mix(0.72, 1.0, vnoise(pe.xy * 5.0 + eLook.x * 31.0));
  // brushwild-online: def.outline thins the ink lines (the flat marks of ../../../story-props.js); 1 is the reference.
  const float EDGE = ${(def.outline ?? 1).toFixed(2)};
  inner *= EDGE;
  float contour = hit ? 0.0 : smoothstep(w, w * 0.5, minD) * EDGE;
  float again = hit ? 0.0 : smoothstep(1.85 * w, 1.65 * w, minD) * smoothstep(1.2 * w, 1.35 * w, minD)
    * step(0.76, vnoise(pe.xy * 1.6 + eLook.x * 9.0)) * ${(def.again ?? 0.3).toFixed(2)};
  float edge = max(max(contour, inner) * press, again);
  if (!hit && edge < 0.02) discard;

  bool hover = mod(flags, 4.0) >= 2.0;
  vec3 ink = hover ? P_VERMILION * 0.85 : INK_DARK;
  // brushwild-online: a ranked monster keeps its own ink, hovered or targeted too (half way to the hover's): in a fight
  // the boss is the target, and the ground mark already shows that.
  if (rank > 0.5) ink = mix(boss ? rankPencil * 0.8 : rankPencil * 0.62, ink, hover ? 0.5 : 0.0);
  vec3 col = ink;
  float alpha = edge, tOut = tEdge, lineOut = edge;
  if (hit) {
    vec3 p = lo + ld * t;
#if ENT_ONE_LOOP == 0
    vec3 n = entNormal(p);
#else
    n = normalize(n);
#endif
    Surf s = newSurf();
    gPen = max(pix * t * 1.5 * uPencil.w, 0.006);
    entSurf(p, mat, s);
    mat2 back = transpose(R);
    vec3 N = vec3(back * n.xz, n.y).xzy;
    vec3 wp = uCamPos + rdW * (t * scale);

    float shade = max(smoothstep(0.2, -0.45, N.y) * 0.85, (1.0 - eLook.z) * 0.75) * s.occ;
    float pool = lightPool(wp, N);
    float lift = max(s.glow, eLook.y);
    vec3 pig = mix(s.albedo, nightPencil(s.albedo), uNight * (1.0 - max(pool, s.glow)) * 0.8);
    float cover = s.cover * (1.0 - 0.9 * lift);
    shade *= (1.0 - lift) * (1.0 - 0.5 * pool);

#ifdef FORM_STROKES
    // Slices of the figure as it stands: a pixel along the surface moves p by what the plane through it gives, exactly.
    vec3 page = uSprite.x > 0.5 ? PAPER : paperSheet(gl_FragCoord.xy);
    float px = pix * t, away = dot(n, ld);
    float g = px * length(vSliceA - n * (dot(vSliceA, ld) / (abs(away) > 0.05 ? away : -0.05)));
    col = formColour(page, pig, cover, shade, s.soft, s.solid, vec2(dot(p, vSliceA), dot(p, vSliceB)), g, px);
#else
    float sheet = max(dot(vPosScale.xyz - uCamPos, uCamFwd), 0.5);
    vec3 rel = uCamPos + rdW * (sheet / dot(rdW, uCamFwd)) - vPosScale.xyz;
    vec2 boil = (hash22(vec2(uPencil.z, eLook.x * 91.0)) - 0.5) * 0.01;
    vec2 uv = vec2(dot(rel, uCamRight), dot(rel, uCamUp)) + vec2(eLook.x * 7.3, eLook.x * 3.1) + boil;
    vec2 lod = pencilLod(sheet);
    // brushwild-online: in sprite mode the cell is marched on plain paper; the composite puts the grain back.
    vec3 page = uSprite.x > 0.5 ? PAPER : paperSheet(gl_FragCoord.xy);
    float m1 = mix(pencilLay(uv, lod, cover, s.soft, SLANT, eLook.x), step(0.02, cover), s.solid);
    col = layOn(page, pig, m1);
    // brushwild-online: a small figure (vLod < 0.25) has only the hard shade lay of the two.
    float m2 = pencilLay(uv, lod, shade * 0.8, 0.0, SLANT - 0.105, eLook.x + 5.0);
    if (vLod >= 0.25) m2 = mix(m2, pencilLay(uv, lod, shade * 0.8, 1.0, SLANT - 0.105, eLook.x + 5.0), 0.5);
    m2 *= 1.0 - s.solid;
    col = shadeOn(col, shadowPencil(pig), m2);
#endif
    // brushwild-online: the rank's rim, a lay of its pencil where the surface turns from the eye (strong on a boss,
    // light on an elite).
    if (rank > 0.5) {
      float rim = 1.0 - smoothstep(0.25, boss ? 0.65 : 0.5, abs(dot(n, ld)));
      col = mix(col, rankPencil, rim * (boss ? 0.7 : 0.5));
    }
    float marks = max(inner * press, smoothstep(0.25, 0.5, s.ink) * 0.85);
    col = inkOn(col, ink, marks);
    alpha = 1.0; tOut = t; lineOut = marks;
  }
  float tw = tOut * scale;
  oColor = vec4(col * alpha, alpha);
  float line = hit ? lineOut * 0.5 : edge;
  if (uSprite.x > 0.5) {
    // brushwild-online: a cell's aux is two channels: the depth from the figure's centre, and line + 2 ghost + 4 hit.
    float D = length(vPosScale.xyz + vec3(0.0, uBound.x * scale, 0.0) - uCamPos);
    oAux = vec4(tw - D, line + 2.0 * mod(flags, 2.0) + (hit ? 4.0 : 0.0), 0.0, 1.0);
  } else {
    oAux = vec4(tw, mod(flags, 2.0), line, 1.0);
  }
  gl_FragDepth = clamp(tw / uFar, 0.0, 0.9999);
}
`;

/**
 * brushwild-online: the length of a figure's GLSL (its SDF and surface) above which ENT_ONE_LOOP pays on ANGLE D3D11
 * (issue 170). The humanoid (23 KB), story_object (15 KB) and story_mark (7 KB) took 9 s each in FXC with the
 * reference's loops and 1.6 to 2.7 s with the one loop; every creature is under 5 KB and takes about a second either
 * way, while the one loop made the creatures 37 to 41 % dearer on the GPU in a boss fight (docs/performance.md).
 */
export const ONE_LOOP_GLSL = 6000;

/** brushwild-online: whether `def` is compiled with ENT_ONE_LOOP under EntityPass.oneLoop's `mode`. */
export function oneLoopFor(mode, def) {
  return mode === true || (mode === 'large' && def.glsl.length > ONE_LOOP_GLSL);
}

export class EntityPass {
  constructor(gl) {
    this.gl = gl;
    this.programs = new Map();
    /** brushwild-online: the program of every archetype drawn only as meshes (registerArchetype). */
    this.standIn = null;
    /**
     * brushwild-online: ENT_ONE_LOOP above, set by the renderer before the first program: false (the reference's loops),
     * true (every figure) or 'large' (ANGLE D3D11: only a figure whose SDF is over ONE_LOOP_GLSL, issue 170).
     */
    this.oneLoop = false;
    this.vao = gl.createVertexArray();
    this.vbo = gl.createBuffer();
    this.capacity = 0;
    // brushwild-online: the batches are drawn by Map.forEach with this bound method (a for-of over the Map made an
    // iterator and an [id, batch] pair per batch each frame).
    this.cur = { target: null, frame: null, applyFrame: null };
    this.drawBatch = this.drawBatch.bind(this);
    // brushwild-online: the scalar uniforms go in through these arrays (Program.set boxed a number each call), and a
    // second vertex array adds the sprite cache's per-instance cell offset (attribute 6) for sprite mode.
    this.uTime = new Float32Array(1);
    this.uFar = new Float32Array(1);
    this.uPixel = new Float32Array(1);
    this.uSprite = new Float32Array(4);
    this.uScreen = new Float32Array(2);
    this.liveSprite = new Float32Array(4);
    this.tileVbo = gl.createBuffer();
    this.tileCapacity = 0;
    this.spriteVao = gl.createVertexArray();
    for (const vao of [this.vao, this.spriteVao]) {
      gl.bindVertexArray(vao);
      gl.bindBuffer(gl.ARRAY_BUFFER, this.vbo);
      for (let i = 0; i < 6; i++) {
        gl.enableVertexAttribArray(i);
        gl.vertexAttribPointer(i, 4, gl.FLOAT, false, INSTANCE_FLOATS * 4, i * 16);
        gl.vertexAttribDivisor(i, 1);
      }
    }
    gl.bindBuffer(gl.ARRAY_BUFFER, this.tileVbo);
    gl.enableVertexAttribArray(6);
    gl.vertexAttribPointer(6, 4, gl.FLOAT, false, 16, 0);
    gl.vertexAttribDivisor(6, 1);
    gl.bindVertexArray(null);
  }

  program(id) {
    let p = this.programs.get(id);
    if (!p) {
      const own = ARCHETYPES.get(id);
      if (!own) throw new Error(`Unknown archetype "${id}"`);
      // brushwild-online: the stand-ins' program is made with the first of them, and listed under each one's id.
      if (own.stand && this.standIn) p = this.standIn;
      else {
        const def = own.stand ? STAND_IN : own;
        p = new Program(this.gl, 'entity:' + (own.stand ? 'stand-in' : id), ENTITY_VS, entityFS(def),
          { OUTLINE_PX: '1.6', ENT_ONE_LOOP: oneLoopFor(this.oneLoop, def) ? 1 : 0 });
        p.def = def;
        if (own.stand) this.standIn = p;
        else p.bound = new Float32Array([def.boundY, def.boundR]);
        def.init?.(this.gl);
      }
      this.programs.set(id, p);
    }
    return p;
  }

  /** brushwild-online: true once the archetype's program is linked (it starts compiling if it had not). */
  ready(id) {
    return this.program(id).poll();
  }

  /**
   * brushwild-online: draws the archetype's program once, one pixel of one empty instance, into `target` as a frame
   * draws it, so that ANGLE D3D11 builds its pixel shader for the target's two outputs now rather than at the figure's
   * first frame (issue 119: up to 2 s on the GPU process' main thread). False until the program is linked, and once it
   * was drawn (a warm-up or a frame: Program.drawn).
   */
  warm(id, target) {
    const p = this.program(id), gl = this.gl;
    if (p.drawn || !p.poll()) return false;
    gl.bindVertexArray(this.vao);
    if (!this.capacity) {
      this.capacity = INSTANCE_FLOATS * 4 * 16;
      gl.bindBuffer(gl.ARRAY_BUFFER, this.vbo);
      gl.bufferData(gl.ARRAY_BUFFER, this.capacity, gl.DYNAMIC_DRAW);
    }
    gl.vertexAttrib4f(6, 0, 0, 0, 1);
    p.use();
    target.bind();
    gl.enable(gl.SCISSOR_TEST);
    gl.scissor(0, 0, 1, 1);
    gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 8, 1);
    gl.disable(gl.SCISSOR_TEST);
    gl.bindVertexArray(null);
    return true;
  }

  drawBatch(batch, id) {
    if (batch.count) this.drawInstances(id, batch.data, batch.count, null, this.cur.target.height);
  }

  // brushwild-online: draws `count` instances of archetype `id`, live (tiles null) or into the sprite cache's cells
  // (tiles: 4 floats per instance). `height` is the entity target's height, which sets the pixel size of the lines.
  drawInstances(id, data, count, tiles, height) {
    const gl = this.gl;
    const { frame, applyFrame } = this.cur;
    const p = this.program(id).use();
    applyFrame(p);
    this.uTime[0] = frame.timeTwos;
    this.uFar[0] = frame.far;
    this.uPixel[0] = (2 * frame.camera.tan[1]) / height;
    p.set('uTime', this.uTime);
    const stand = ARCHETYPES.get(id).stand;
    if (stand) p.set('uStand', stand.shape);
    p.set('uViewProj', frame.camera.viewProj).set('uBound', stand ? stand.bound : p.bound);
    p.set('uFar', this.uFar).set('uPixel', this.uPixel);
    p.set('uSprite', tiles ? this.uSprite : this.liveSprite).set('uScreen', this.uScreen);
    p.def.bind?.(p, gl);
    const bytes = count * INSTANCE_FLOATS * 4;
    if (bytes > this.capacity) {
      this.capacity = bytes * 2;
      gl.bindBuffer(gl.ARRAY_BUFFER, this.vbo);
      gl.bufferData(gl.ARRAY_BUFFER, this.capacity, gl.DYNAMIC_DRAW);
    }
    gl.bindBuffer(gl.ARRAY_BUFFER, this.vbo);
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, data, 0, count * INSTANCE_FLOATS);
    if (tiles) {
      gl.bindVertexArray(this.spriteVao);
      gl.bindBuffer(gl.ARRAY_BUFFER, this.tileVbo);
      if (count * 16 > this.tileCapacity) {
        this.tileCapacity = count * 32;
        gl.bufferData(gl.ARRAY_BUFFER, this.tileCapacity, gl.DYNAMIC_DRAW);
      }
      gl.bufferSubData(gl.ARRAY_BUFFER, 0, tiles, 0, count * 4);
    } else {
      gl.bindVertexArray(this.vao);
    }
    gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 8, count);
  }

  render(target, frame, batches, applyFrame) {
    const gl = this.gl;
    const cur = this.cur;
    cur.target = target;
    cur.frame = frame;
    cur.applyFrame = applyFrame;
    this.uScreen[0] = target.width;
    this.uScreen[1] = target.height;
    // brushwild-online: the sprite cache marches the figures it refreshes this frame into their cells first.
    const sprites = frame.sprites;
    if (sprites) {
      this.uSprite[0] = 1;
      this.uSprite[1] = sprites.atlasW;
      this.uSprite[2] = sprites.atlasH;
      sprites.refresh(this);
    }
    // brushwild-online: the baked mesh figures of the cells just refreshed go into the atlas first, lines and all
    // (../../../baked/direct.ts).
    frame.meshFigures?.prepare?.(gl, frame, applyFrame, target, sprites ?? null);
    target.bind();
    gl.clearColor(0, 0, 0, 0);
    gl.clearDepth(1);
    gl.depthMask(true);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    gl.enable(gl.DEPTH_TEST);
    gl.depthFunc(gl.LESS);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    // The live draws read attribute 6 (not in their vertex array) as this constant: no offset, full detail.
    gl.vertexAttrib4f(6, 0, 0, 0, 1);
    batches.forEach(this.drawBatch);
    // brushwild-online: then the figures cached in the sprite cache, composited from their cells.
    sprites?.draw(frame.far);
    // brushwild-online: figures drawn as baked part meshes (debug only, ../../../baked/figure-pass.ts, issue 338), timed
    // with the figures.
    frame.meshFigures?.draw(gl, frame, applyFrame, target.height);
    cur.target = cur.frame = cur.applyFrame = null;
    // brushwild-online: worn and dropped items, rasterized into the same target (../../../gear/pass.ts).
    frame.passTimer?.end();
    frame.passTimer?.begin(3);
    frame.gear?.draw(gl, frame, applyFrame, target.height);
    gl.bindVertexArray(null);
    gl.disable(gl.DEPTH_TEST);
    gl.disable(gl.BLEND);
  }
}
