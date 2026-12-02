// Vendored from procedural-rpg src/gfx/passes/world.js (MIT, Copyright (c) 2026 kevintngo, THIRD_PARTY_NOTICES.md).
import { Program, Target, drawFullscreen } from '../gl.js';
import { FULLSCREEN_VS } from '../glsl/common.js';
import '../glsl/lighting.js';
import '../glsl/terrain.js';
import '../../world/props.js';
import { glsl } from '../shaderlib.js';

// brushwild-online: WORLD_STAGE splits the pass in two on ANGLE D3D11 (WorldPass.split below, issue 119); 0 (the
// default) is the reference's one pass. 1 traces (traceScene) and writes what it found into one RGBA32UI texel (oTrace,
// main() packs it); 2 reads it (uTrace) and draws the pixel from it as 0 does. ANGLE builds a D3D pixel shader for the draw
// buffers a program is drawn with, and the one it builds at link has a single output: a program with four outputs is
// compiled again, whole, on the GPU process' main thread at its first draw (a frozen page, and the GPU watchdog on a
// slow one). Stage 1 has one output and so links in the background, with the prop SDFs; stage 2's compile on the first
// draw has neither them nor the march. Stage 2 draws the same picture as 0 up to the packing: the prop normal to 16 bits
// a component (octahedral), open to 10 bits and the sun's shadow to 16.
const WORLD_FS = glsl`
#ifndef WORLD_STAGE
#define WORLD_STAGE 0
#endif
// brushwild-online (issue 338, P4b): 1 when the props are meshes (mesh-props/pass.ts): the march leaves them out and the
// pass writes the depth the meshes are tested against. 0 is the raymarched props.
#ifndef PROP_MESH
#define PROP_MESH 0
#endif
in vec2 vUv;
#if WORLD_STAGE == 1
layout(location = 0) out uvec4 oTrace;
#else
// brushwild-online: oSheet first and oLay last (the reference had them the other way round, renderer.js orders the
// world target to match): the pixel shader ANGLE D3D11 builds at link writes the first output only, and oSheet needs
// little but the trace, so that build is quick (the program is built again for all four on its first draw).
layout(location = 0) out vec4 oSheet;
layout(location = 1) out vec4 oGbuf;
layout(location = 2) out vec4 oMark;
layout(location = 3) out vec4 oLay;
#endif
#if WORLD_STAGE == 2
uniform highp usampler2D uTrace;
#endif

uniform vec3 uRockCol;
uniform vec3 uLeafPal[12];
uniform vec4 uCasters[MAX_CASTERS];
uniform int uCasterCount;
uniform vec4 uReveal;
uniform float uPen;
#if PROP_MESH
uniform float uFar;
#endif
float gSnow = 0.0;

#include <common>
#include <frame>
#include <pencil>
#include <lighting>
#include <props>
#include <terrain>
#include <ground>
#include <sky>

float casterShadow(vec3 p) {
  float s = 1.0;
  for (int i = 0; i < MAX_CASTERS; i++) {
    if (i >= uCasterCount) break;
    s = min(s, sphereShadow(p, uSunDir, uCasters[i], 4.0));
  }
  return s;
}
float casterContact(vec3 p) {
  float o = 0.0;
  for (int i = 0; i < MAX_CASTERS; i++) {
    if (i >= uCasterCount) break;
    vec4 c = uCasters[i];
    float flat_ = 1.0 - smoothstep(0.35 * c.w, 1.15 * c.w, length(p.xz - c.xz));
    o = max(o, flat_ * (1.0 - smoothstep(0.0, 1.3 * c.w, abs(p.y - (c.y - c.w)))));
  }
  return o;
}

// brushwild-online: traceScene is the reference's marchScene, then (on a prop) propNormal's four taps and the 0.4
// "open" tap main() took, then shadowMarch towards the sun from the point main() gave it, run in turn as the phases of
// one loop with one call of propSdf (issue 119). FXC (Chrome and Edge on Windows: ANGLE D3D11) inlines every call, and
// propSdf holds every prop's SDF: its eight calls made the world shader take 65-87 s to link, and the compile time
// grows with about the square of the inlined code. Each phase takes the same steps, in the same order, with the same
// limits and results as its function did. The loop starts at uZero, which is never set (a uniform starts at 0) and so
// unknown to the compiler, which cannot unroll it.
//   n: the prop's normal in its own space (propNormal), open: as main() had it, sh: shadowMarch's result, 1 when main()
//   did not march (no hit, past the fade edge, the ground under water).
#if WORLD_STAGE == 0
vec3 propNormal(vec3 q, Prop pr) {
  const vec2 e = vec2(1.0, -1.0) * 0.012;
  float m;
  return normalize(e.xyy * propSdf(q + e.xyy, pr, m) + e.yyx * propSdf(q + e.yyx, pr, m) +
                   e.yxy * propSdf(q + e.yxy, pr, m) + e.xxx * propSdf(q + e.xxx, pr, m));
}
#else
uniform int uZero;
const int PHASE_MARCH = 0, PHASE_TAPS = 1, PHASE_SUN = 2, PHASE_DONE = 3;
void traceScene(vec3 ro, vec3 rd, float tMin, float tMax, out Hit hit, out vec3 n, out float open, out float sh) {
  hit.kind = 0; hit.t = tMax; hit.mat = 0.0; hit.cell = ivec2(0);
  n = vec3(0.0); open = 0.0; sh = 1.0;
  int phase = tMin < tMax ? PHASE_MARCH : PHASE_DONE, k = 0;
  // marchScene's and shadowMarch's state (the cell's prop is shared: the march is over when the shadow starts).
  float t = tMin, tPrev = tMin;
  ivec2 last = ivec2(-99999);
  bool has = false;
  Prop pr; mat2 pm;
  // After the march: the point hit, the prop's point (taps) and the shadow ray (shadowMarch's p, t and res).
  vec3 hp = vec3(0.0), q = vec3(0.0), from = vec3(0.0);
  bool faded = false;
  float ts = 0.1, res = 1.0;
  for (int it = uZero; it < MARCH_STEPS + 5 + SHADOW_STEPS; it++) {
    if (phase == PHASE_DONE) break;
    bool ask = false, ended = false;
    vec3 x = vec3(0.0), e = vec3(0.0);
    float above = 0.0, eps = 0.0, d = 0.0;
    ivec2 cell = ivec2(0);
    if (phase == PHASE_MARCH) {
      x = ro + rd * t;
      above = x.y - hAt(x.xz);
      eps = 0.0016 * t + 0.003;
      if (above < eps) {
        float a = tPrev, b = t;
        for (int j = 0; j < 5; j++) {
          float m = 0.5 * (a + b);
          vec3 r = ro + rd * m;
          if (r.y - hAt(r.xz) < eps) b = m; else a = m;
        }
        hit.t = b; hit.kind = 1;
        ended = true;
      } else if (PROP_MESH == 0 && above < PROP_HMAX) {
        d = above * 0.5;
        cell = ivec2(floor(x.xz / CELL));
        if (cell != last) { last = cell; has = cellProp(cell, pr); if (has) pm = propRot(pr); }
        ask = has;
      } else {
        d = (PROP_MESH == 1 && above < PROP_HMAX) ? above * 0.5 : (above - PROP_HMAX) * 0.5 + 0.35;
      }
    } else if (phase == PHASE_TAPS) {
      // propNormal's taps e.xyy, e.yyx, e.yxy, e.xxx of e = (1, -1) * 0.012, then the open tap.
      e = (vec3(float(((k + 3) >> 1) & 1), float((k >> 1) & 1), float(k & 1)) * 2.0 - 1.0) * 0.012;
      x = k < 4 ? q + e : q + normalize(n) * 0.4;
      ask = true;
    } else {
      x = from + uSunDir * ts;
      above = x.y - hAt(x.xz);
      if (above < -0.03) { sh = 0.0; phase = PHASE_DONE; continue; }
      d = above * 0.6 + 0.06;
      if (ts > 1.5) res = min(res, 16.0 * above / ts);
      if (above < PROP_HMAX) {
        cell = ivec2(floor(x.xz / CELL));
        if (cell != last) { last = cell; has = cellProp(cell, pr); if (has) pm = propRot(pr); }
        ask = has;
      }
    }
    float dp = 0.0, m = 0.0;
    if (ask) dp = propSdf(phase == PHASE_TAPS ? x : toProp(x, pr, pm), pr, m) * (phase == PHASE_TAPS ? 1.0 : pr.scale);
    if (phase == PHASE_MARCH) {
      if (!ended) {
        if (PROP_MESH == 0 && above < PROP_HMAX) {
          if (ask) {
            if (dp < eps) {
              if (!(gReveal && t < gRevealT && propSeeThrough(pr.type, m))) {
                hit.t = t; hit.kind = 2; hit.mat = m; hit.pr = pr; hit.cell = cell;
                ended = true;
              }
              dp = 0.3;
            }
            d = min(d, dp);
          }
          d = min(d, cellExit(x.xz, rd.xz));
        }
        tPrev = t;
        t += max(d, 0.02);
        if (t > tMax) ended = true;
      }
      if (++k >= MARCH_STEPS) ended = true;
      if (ended) {
        // main()'s next steps: the point hit, then the taps (a prop) or the shadow ray (the ground, not under water).
        k = 0;
        phase = PHASE_DONE;
        if (hit.kind != 0) {
          hp = ro + rd * hit.t;
          faded = length(hp.xz - uFocus.xz) >= VIEW_DIST * 0.97;
          float tw = (rd.y < -1e-4 && ro.y > SEA) ? (SEA - ro.y) / rd.y : 1e9;
          if (hit.kind == 2) {
            q = toProp(hp, pr, pm);
            phase = PHASE_TAPS;
          } else if (!faded && !(tw < hit.t)) {
            from = hp + terrainNormal(hp.xz) * 0.05;
            phase = PHASE_SUN; last = ivec2(-99999); has = false;
          }
        }
      }
    } else if (phase == PHASE_TAPS) {
      if (k < 4) n += e * dp;
      else {
        open = saturate(dp / 0.4);
        vec3 ng = normalize(n);
        from = hp + vec3(transpose(pm) * ng.xz, ng.y).xzy * 0.08;
        phase = faded ? PHASE_DONE : PHASE_SUN; last = ivec2(-99999); has = false;
      }
      k = phase == PHASE_TAPS ? k + 1 : 0;
    } else {
      if (ask) {
        if (dp < 0.01) { sh = 0.0; phase = PHASE_DONE; continue; }
        res = min(res, 11.0 * dp / ts);
        d = min(d, dp);
      }
      if (above < PROP_HMAX) d = min(d, cellExit(x.xz, uSunDir.xz));
      ts += clamp(d, 0.07, 5.0);
      if (res < 0.02 || x.y > uMaxY || ts > 46.0 || ++k >= SHADOW_STEPS) { sh = saturate(res); phase = PHASE_DONE; }
    }
  }
  n = normalize(n);
}
#endif

void lightSurf(inout Surf s, vec3 p, vec3 N, float shadow, float ao, out float shade) {
  shade = shadeAmount(s, N, shadow, ao * s.occ);
  float facing = smoothstep(0.55, 0.95, dot(N, uSunDir)) * (1.0 - shade);
  s.cover *= 1.0 - 0.28 * facing;
  float pool = lightPool(p, N);
  s.cover *= (1.0 - 0.88 * max(pool, s.glow));
  shade *= (1.0 - max(pool, s.glow));
  s.albedo = mix(s.albedo, nightPencil(s.albedo), uNight * (1.0 - pool));
  s.cover = mix(s.cover, min(1.0, s.cover * 1.22 + 0.08 * step(0.02, s.cover)), uNight * (1.0 - pool) * (1.0 - s.glow));
}

void main() {
  vec2 ndc = vUv * 2.0 - 1.0;
  vec3 ro = uCamPos;
  vec3 rd = normalize(uCamFwd + uCamRight * (ndc.x * uTanFov.x) + uCamUp * (ndc.y * uTanFov.y));

  vec2 oc = ro.xz - uFocus.xz;
  float qa = dot(rd.xz, rd.xz), qb = dot(oc, rd.xz), qc = dot(oc, oc) - VIEW_DIST * VIEW_DIST;
  float disc = qb * qb - qa * qc;
  float tMax = (qa > 1e-6 && disc > 0.0) ? min((-qb + sqrt(disc)) / qa, 420.0) : 420.0;
  float tMin = 0.05;
  if (ro.y > uMaxY) tMin = rd.y < 0.0 ? (uMaxY - ro.y) / rd.y : tMax;
  // brushwild-online: a rising ray leaves everything once it is above uMaxY (the tallest terrain or prop loaded), so
  // the march ends there instead of walking to the view circle: the same hits, fewer steps on the sky.
  else if (rd.y > 1e-5) tMax = min(tMax, (uMaxY - ro.y) / rd.y);

  vec2 fromHero = (ndc - uReveal.xy) * vec2(uTanFov.x / uTanFov.y, 1.0);
  gReveal = length(fromHero) < uReveal.z * (0.86 + 0.28 * vnoise(vUv * 26.0));
  gRevealT = uReveal.w - 0.7;

  Hit hit;
  vec3 pn;
  float open, sun;
#if WORLD_STAGE == 0
  // The reference's march; the normal, open and the sun's shadow below, as it took them.
  hit.kind = 0; hit.t = tMax; hit.mat = 0.0; hit.cell = ivec2(0);
  if (tMin < tMax) marchScene(ro, rd, tMin, tMax, hit);
  sun = 1.0;
#elif WORLD_STAGE == 2
  uvec4 tr = texelFetch(uTrace, ivec2(gl_FragCoord.xy), 0);
  hit.t = uintBitsToFloat(tr.x);
  hit.kind = int(tr.w & 3u);
  hit.mat = float((tr.w >> 2) & 15u);
  open = float((tr.w >> 6) & 1023u) / 1023.0;
  sun = float(tr.w >> 16) / 65535.0;
  hit.cell = ivec2(int(tr.z << 16) >> 16, int(tr.z) >> 16);
  pn = hit.kind == 2 ? octDecode(unpackSnorm2x16(tr.y)) : vec3(0.0);
  if (hit.kind == 2) cellProp(hit.cell, hit.pr);
#else
  traceScene(ro, rd, tMin, tMax, hit, pn, open, sun);
#endif
#if WORLD_STAGE == 1
  oTrace = uvec4(floatBitsToUint(hit.t), hit.kind == 2 ? packSnorm2x16(octEncode(pn)) : 0u,
                 (uint(hit.cell.x) & 0xffffu) | (uint(hit.cell.y) << 16),
                 uint(hit.kind) | (uint(hit.mat + 0.5) << 2) | (uint(open * 1023.0 + 0.5) << 6) |
                   (uint(sun * 65535.0 + 0.5) << 16));
#else
  float tw = (rd.y < -1e-4 && ro.y > SEA) ? (SEA - ro.y) / rd.y : 1e9;
  bool wet = tw < hit.t;

  Surf s = newSurf();
  vec3 N = vec3(0.0, 1.0, 0.0);
  float depth = hit.t, id = 0.0, shade = 0.0, grass = 0.0, kind = 0.0;
  vec2 sheet = vec2(8.0);

  if (hit.kind == 0 && !wet) {
    float skyInk;
    s.albedo = skyLay(rd, s.cover, skyInk);
    s.ink = skyInk;
    kind = 1.0;
    depth = 9000.0;
    id = -1.0;
  } else {
    vec3 p = ro + rd * hit.t;
    gPen = max(hit.t * uPen, 0.004);
    // brushwild-online: past the fade edge (below) shade, cover and ink are multiplied by 0, so the shadow rays and
    // caster loops there would be thrown away: skip them (the output is the same).
    bool faded = length(p.xz - uFocus.xz) >= VIEW_DIST * 0.97;
    // brushwild-online: the ground and the props are lit by one call of shadowMarch (stage 0; traceScene marched the
    // ray in the others) and of lightSurf after both branches (they were called in each, and FXC inlines each call),
    // with the normal, origin and ao each branch gave them. The same values in the same order.
    vec3 Nl = N;
    float ao = 1.0;
#if WORLD_STAGE == 0
    vec3 from = p;
    bool marchSun = false;
#endif
    if (hit.kind == 1) {
      N = terrainNormal(p.xz);
      vec3 Nd = N;
      float canopy;
      groundSurf(p, hit.t, Nd, s, canopy);
      ao = 1.0 - 0.3 * canopy;
      Nl = Nd;
#if WORLD_STAGE == 0
      from = p + N * 0.05; marchSun = !wet;
#endif
      grass = gGrass;
      kind = s.soft;
      id = 0.02;
      sheet = vec2(dot(rd, uPaperFwd), dot(rd, uPaperFwdB)) * hit.t;
    } else if (hit.kind == 2) {
      mat2 pm = propRot(hit.pr);
      vec3 q = toProp(p, hit.pr, pm);
#if WORLD_STAGE == 0
      vec3 n = propNormal(q, hit.pr);
      vec3 ng = n;
#else
      vec3 n = pn;
#endif
      vec2 buv = (hit.pr.base.xz + 0.5) * INV_T;
      vec4 bm = textureLod(uMatTex, buv, 0.0);
      gSnow = bm.b;
      propMat(q, hit.mat, hit.pr, s);
      if (s.leafy > 0.5) {
        vec3 j = vec3(vnoise3(q * 2.6 + 1.7), vnoise3(q * 2.6 + 5.3), vnoise3(q * 2.6 + 9.1)) - 0.5;
        n = normalize(n + j * 1.1 + vec3(0.0, 0.22, 0.0));
      }
      if (s.moss > 0.0) {
        float mossy = smoothstep(0.55, 0.8, n.y) * s.moss * max(bm.r, bm.b);
        s.albedo = mix(s.albedo, mix(textureLod(uColorTex, buv, 0.0).rgb, P_SAGE, 0.3), mossy);
      }
      mat2 back = transpose(pm);
      N = vec3(back * n.xz, n.y).xzy;
#if WORLD_STAGE == 0
      from = p + vec3(back * ng.xz, ng.y).xzy * 0.08; marchSun = true;
      open = saturate(propSdf(q + ng * 0.4, hit.pr, hit.mat) / 0.4);
#endif
      ao = (0.6 + 0.4 * saturate(q.y * 0.5)) * mix(0.5, 1.0, open);
      Nl = N;
      kind = s.soft;
      id = 0.1 + 0.9 * hash12(floor(hit.pr.base.xz * 2.0 + 0.5));
      vec3 stand = hit.pr.base + vec3(0.0, 1.5 * hit.pr.scale, 0.0) - ro;
      sheet = max(vec2(dot(stand, uPaperFwd), dot(stand, uPaperFwdB)), vec2(1.0));
    } else {
      s.albedo = P_SLATE; s.cover = 0.7;
    }
    if (hit.kind == 1 || hit.kind == 2) {
      float sh = 1.0;
      if (!faded) {
#if WORLD_STAGE == 0
        if (marchSun) sh = shadowMarch(from, uSunDir);
#else
        sh = sun;
#endif
        gSun = cloudShadow(p.xz);
        if (hit.kind == 1) {
          sh = min(sh, casterShadow(p + N * 0.03));
          ao *= 1.0 - 0.55 * casterContact(p);
        }
      }
      lightSurf(s, p, Nl, sh, ao, shade);
    }
    if (wet) {
      vec3 wp = ro + rd * tw;
      float depthV = max(SEA - hAt(wp.xz), 0.0);
      float k = saturate(depthV / 3.0);
      float wob = vnoise(wp.xz * 1.3 + uTime * 0.2);
      float lip = 1.0 - smoothstep(0.04, 0.14 + 0.1 * wob, depthV);
      float band = smoothstep(0.72, 0.9, sin(depthV * 11.0 - uTime * 1.6 + wob * 4.0));
      band *= (1.0 - smoothstep(0.3, 1.0, depthV)) * step(0.35, wob + 0.15);
      float foam = saturate(lip + band * 0.7);
      vec3 water = mix(P_SKY, mix(P_TEAL, P_SLATE, 0.45), k);
      s.albedo = mix(mix(s.albedo, water, saturate(0.45 + depthV * 0.9)), nightPencil(water), uNight);
      s.cover = mix(0.32, 0.72, k) * (1.0 - foam) * mix(1.0, 1.15, uNight);
      s.ink = 0.0;
      shade = (1.0 - cloudShadow(wp.xz)) * 0.6 * (1.0 - foam);
      N = vec3(0.0, 1.0, 0.0);
      depth = tw; p = wp; id = 0.05; grass = 0.0;
      sheet = vec2(dot(rd, uPaperFwd), dot(rd, uPaperFwdB)) * tw;
      kind = 2.0 - foam;
    }
    float thin = 1.0 - 0.42 * smoothstep(26.0, 100.0, depth);
    float edge = 1.0 - smoothstep(VIEW_DIST * 0.66, VIEW_DIST * 0.97, length(p.xz - uFocus.xz));
    s.cover *= thin * edge;
    shade *= thin * edge;
    s.ink *= mix(1.0, 0.55, smoothstep(26.0, 100.0, depth)) * edge;
    grass *= edge;
    id = edge < 0.03 ? -1.0 : id;
  }
  oLay = vec4(s.albedo, s.cover);
  oGbuf = vec4(octEncode(N), depth, id);
  oMark = vec4(shade, s.ink, grass, kind);
  oSheet = vec4(sheet, 0.0, 1.0);
#if PROP_MESH
  gl_FragDepth = clamp(depth / uFar, 0.0, 0.9999);
#endif
#endif
}
`;

export const QUALITY = {
  high: { MARCH_STEPS: 120, SHADOW_STEPS: 28 },
  // brushwild-online: the Graphics setting's Medium.
  medium: { MARCH_STEPS: 100, SHADOW_STEPS: 20 },
  low: { MARCH_STEPS: 84, SHADOW_STEPS: 12 },
};

export class WorldPass {
  constructor(gl) {
    this.gl = gl;
    this.programs = {};
    /** brushwild-online: the pass in two stages (WORLD_STAGE above), set by the renderer on ANGLE D3D11. */
    this.split = false;
    this.traceTarget = null;
    this.pen = new Float32Array(1);
    /** brushwild-online (issue 338, P4b): the props are meshes (PROP_MESH above), set by the renderer. */
    this.meshProps = false;
    this.far = new Float32Array(1);
  }
  /** brushwild-online: a quality's programs, made on first ask: { trace, shade }, trace null when not split. */
  program(quality) {
    const key = this.meshProps ? quality + ':mesh' : quality;
    let pr = this.programs[key];
    if (!pr) {
      const gl = this.gl, d = { ...QUALITY[quality], PROP_MESH: this.meshProps ? 1 : 0 }, name = 'world:' + key;
      pr = this.programs[key] = this.split
        ? { trace: new Program(gl, name + ':trace', FULLSCREEN_VS, WORLD_FS, { ...d, WORLD_STAGE: 1 }),
            shade: new Program(gl, name + ':shade', FULLSCREEN_VS, WORLD_FS, { ...d, WORLD_STAGE: 2 }) }
        : { trace: null, shade: new Program(gl, name, FULLSCREEN_VS, WORLD_FS, d) };
    }
    return pr;
  }
  /** brushwild-online: true once the quality's programs are linked (never waits with KHR_parallel_shader_compile). */
  ready(pr) {
    const traced = !pr.trace || pr.trace.poll();
    return pr.shade.poll() && traced;
  }
  /** brushwild-online: `cuts` (held-frame.js), when given, draws only the held frame's dirty tiles. */
  render(target, frame, worldTex, applyFrame, quality, cuts = null) {
    // brushwild-online: a quality whose program is still compiling (the Graphics setting changed) is drawn with the
    // last program that was ready, until it is (gl.js Program.poll, issue 119).
    let want = this.program(quality);
    if (this.ready(want)) this.drawn = want;
    else if (this.drawn) want = this.drawn;
    const gl = this.gl;
    gl.disable(gl.BLEND);
    // brushwild-online (issue 338, P4b): with mesh props the pass writes the depth of what it draws (gl_FragDepth) for
    // the meshes' depth test, over the whole target.
    if (this.meshProps) { gl.enable(gl.DEPTH_TEST); gl.depthFunc(gl.ALWAYS); gl.depthMask(true); this.far[0] = frame.far; }
    else gl.disable(gl.DEPTH_TEST);
    // brushwild-online: through a preallocated array (a number passed to Program.set is boxed).
    this.pen[0] = 2 * frame.camera.tan[1] / target.height * 1.3;
    let trace = null;
    if (want.trace) {
      // The trace's texels, one per pixel of the world target, kept as the world target is (held frames).
      const tt = this.traceTarget ??= new Target(gl, [{ uint: true }]);
      tt.resize(target.width, target.height);
      tt.bind();
      this.draw(want.trace.use(), target, frame, worldTex, applyFrame, cuts);
      trace = tt.textures[0];
    }
    const p = want.shade.use();
    target.bind();
    this.draw(p, target, frame, worldTex, applyFrame, cuts, trace);
  }
  /** brushwild-online: sets a world program's inputs and draws it (the reference's render, split out). */
  draw(p, target, frame, worldTex, applyFrame, cuts, trace = null) {
    const gl = this.gl;
    applyFrame(p);
    worldTex.bind(p);
    if (trace) p.tex('uTrace', trace);
    p.set('uCasters', frame.casters).set('uCasterCount', frame.casterCount);
    p.set('uPen', this.pen);
    if (this.meshProps) p.set('uFar', this.far);
    if (cuts) cuts.draw(gl, target.width, target.height, 0);
    else drawFullscreen(gl);
  }
}
