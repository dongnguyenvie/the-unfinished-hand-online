// Vendored from procedural-rpg src/gfx/passes/minimap.js (MIT, Copyright (c) 2026 kevintngo, THIRD_PARTY_NOTICES.md).
import { glsl, registerChunk } from '../shaderlib.js';
import { RENDER } from '../../config.js';
import { Program, Target, drawFullscreen } from '../gl.js';
import { FULLSCREEN_VS } from '../glsl/common.js';

registerChunk('minimap', glsl`
uniform sampler2D uHeightTex, uColorTex, uPropTexA;
uniform vec4 uMapRect;
uniform vec3 uMapPlayer;
uniform vec4 uBlips[MAX_BLIPS];
uniform int uBlipCount;
// brushwild-online: 1 keeps north up, as the zone map (client.md §9.7); 0 turns the disc with the camera.
uniform float uMapNorth;

vec3 blipColor(float kind) {
  if (kind < 0.5) return P_MUSTARD;
  if (kind < 1.5) return P_SLATE;
  if (kind < 2.5) return P_TEAL;
  if (kind < 3.5) return PAPER;
  if (kind < 4.5) return P_VERMILION;
  if (kind < 6.5) return P_SUN;
  // brushwild-online: a great drop (drop-beams.ts): 7 legendary orange, 8 unique gold.
  if (kind < 7.5) return vec3(0.910, 0.439, 0.196);
  if (kind < 8.5) return vec3(0.965, 0.769, 0.251);
  // brushwild-online: the owner's nemesis (mmo.md §14.10): 9 crimson, ringed like a great drop.
  if (kind < 9.5) return vec3(0.690, 0.075, 0.120);
  // brushwild-online: an ink chest of an ink flood (mmo.md §14.11): 10 ink violet, ringed too.
  return vec3(0.230, 0.200, 0.560);
}

// brushwild-online: the disc's colour at a screen pixel, split from drawMinimap so that the cache below draws it.
vec3 minimapDisc(vec2 px, vec3 page) {
  vec2 d = px - uMapRect.xy;
  float dpr = uPencil.w;
  vec2 mapR = normalize(uCamRight.xz), mapF = normalize(uCamFwd.xz + 1e-5);
  // brushwild-online: north up: east to the right, north (-z) at the top, whatever way the camera looks.
  if (uMapNorth > 0.5) { mapR = vec2(1.0, 0.0); mapF = vec2(0.0, -1.0); }
  vec2 off = (mapR * d.x + mapF * d.y) * uMapRect.w;
  vec2 w = uMapPlayer.xy + off;
  vec2 uv = (w + 0.5) / WORLD_TEX;
  float h = textureLod(uHeightTex, uv, 0.0).r;
  vec4 ct = textureLod(uColorTex, uv, 0.0);
  float stroke = dot(px, vec2(-0.883, 0.469)) / (3.6 * dpr);
  float hatch = mix(0.72, 1.0, smoothstep(0.25, 0.6, 0.5 + 0.5 * sin(stroke * 6.2832))) * (0.75 + 0.25 * hash12(floor(px / (1.5 * dpr))));
  vec3 m = page;
  if (h < SEA) m = mix(m, mix(P_SKY, P_SLATE, saturate(-h / 4.0)), 0.75 * hatch + 0.12);
  else m = mix(m, ct.rgb, (0.6 * hatch + 0.08) * (1.0 - ct.a * 0.9));
  ivec2 cell = ivec2(floor(w / CELL));
  vec4 pa = texelFetch(uPropTexA, cell & (CELLS - 1), 0);
  if (pa.w > 0.5) {
    vec2 c = (vec2(cell) + 0.5) * CELL + pa.xy;
    m = mix(m, INK_SEPIA, smoothstep(1.7, 1.2, length(w - c)) * 0.55);
  }
  for (int i = 0; i < MAX_BLIPS; i++) {
    if (i >= uBlipCount) break;
    float bd = length((uBlips[i].xy - w) / uMapRect.w);
    float s = uBlips[i].w;
    if (uBlips[i].z > 5.5 && uBlips[i].z < 6.5) {
      // brushwild-online: a quest's area, its radius in world metres: a light vermilion wash and rim under the pins.
      float ar = max(s / uMapRect.w, 5.0 * dpr);
      m = mix(m, P_VERMILION, 0.18 * smoothstep(ar + dpr, ar - dpr, bd) + 0.55 * smoothstep(1.6 * dpr, 0.5 * dpr, abs(bd - ar)));
      continue;
    }
    m = mix(m, INK_DARK, smoothstep(s + 2.0 * dpr, s + 1.0 * dpr, bd));
    m = mix(m, blipColor(uBlips[i].z), smoothstep(s + 0.6 * dpr, s - 0.2 * dpr, bd));
    // brushwild-online: a great drop (and a nemesis) also gets a pencil ring in its colour, so it reads apart from a monster.
    if (uBlips[i].z > 6.5) m = mix(m, blipColor(uBlips[i].z), 0.9 * smoothstep(1.3 * dpr, 0.4 * dpr, abs(bd - s - 3.2 * dpr)));
  }
  vec2 north = vec2(dot(vec2(0.0, -1.0), mapR), dot(vec2(0.0, -1.0), mapF)) * (uMapRect.z - 9.0 * dpr);
  float nd = length(d - north);
  m = mix(m, PAPER, smoothstep(8.5 * dpr, 7.5 * dpr, nd));
  m = mix(m, INK_SEPIA, smoothstep(8.5 * dpr, 7.5 * dpr, nd) * smoothstep(6.0 * dpr, 7.0 * dpr, nd));
  vec2 nq = (d - north) / (3.4 * dpr);
  float nGlyph = (abs(nq.y) < 1.0 && abs(nq.x) < 1.0) ? min(abs(abs(nq.x) - 0.8), abs(nq.x + nq.y * 0.8)) : 1.0;
  m = mix(m, INK_SEPIA, smoothstep(0.34, 0.2, nGlyph));
  vec2 face = vec2(-sin(uMapPlayer.z), cos(uMapPlayer.z));
  vec2 a = vec2(dot(off, vec2(face.y, -face.x)), dot(off, face)) / (uMapRect.w * uMapRect.z * 0.085);
  float arrow = max(abs(a.x) * 1.5 + a.y * 0.8 - 0.75, -a.y - 0.75 + abs(a.x) * 0.9);
  m = mix(m, INK_DARK, smoothstep(0.42, 0.18, arrow));
  m = mix(m, P_VERMILION, smoothstep(0.08, -0.1, arrow));
  return m;
}

vec3 drawMinimap(vec3 col, vec2 px, vec3 page) {
  if (uMapRect.z < 1.0) return col;
  float r = length(px - uMapRect.xy);
  if (r > uMapRect.z + 1.0) return col;
  return mix(col, minimapDisc(px, page), smoothstep(uMapRect.z, uMapRect.z - 1.5, r));
}
`);

// brushwild-online: the minimap cache (docs/performance.md "Minimap cache"). The disc is drawn into a small texture
// whose pixel (i, j) is the screen pixel uMapOrigin + (i, j), with the same paper and hatching, and the final pass reads
// it (FINAL_FS in post.js) instead of evaluating the map, its props and up to MAX_BLIPS blips per pixel each frame.
const DISC_FS = glsl`
out vec4 oColor;
uniform vec2 uMapOrigin;
#include <common>
#include <frame>
#include <pencil>
#include <minimap>
void main() {
  vec2 px = uMapOrigin + gl_FragCoord.xy;
  oColor = vec4(minimapDisc(px, paperSheet(px)), 1.0);
}
`;

/** Seconds between two redraws of a minimap whose player and camera hold still (blips and sites still move). */
const MAP_REFRESH = 0.25;


export class Minimap {
  constructor(worldTex) {
    this.worldTex = worldTex;
    this.blips = new Float32Array(RENDER.MAX_BLIPS * 4);
    this.scaled = new Float32Array(RENDER.MAX_BLIPS * 4);
    this.count = 0;
    this.rect = [0, 0, 0, 0.6];
    this.player = new Float32Array(3);
    this.mapRect = new Float32Array(4);
    // brushwild-online: 1 north up (uMapNorth), 0 turning with the camera.
    this.north = 0;
    // brushwild-online: the cache (DISC_FS above). `origin` is the screen pixel of the texture's (0, 0); `drawn` the
    // inputs it was drawn with (map rect, player, camera heading, blip count, north up) and `at` when.
    this.gl = worldTex.gl;
    this.disc = null;
    this.cache = this.gl ? new Target(this.gl, [{ filter: 'nearest' }]) : null;
    this.origin = new Float32Array(2);
    this.drawn = new Float64Array(12);
    this.at = -1;
    this.redraws = 0;
  }
  /** brushwild-online: the disc's program, made on the renderer's start (it compiles in the background, issue 119). */
  program() {
    if (!this.disc) this.disc = new Program(this.gl, 'minimap', FULLSCREEN_VS, DISC_FS);
    return this.disc;
  }
  clear() { this.count = 0; }
  // brushwild-online: takes the thing with its x and z (a site, a figure, a mark) and reads them here, since doubles
  // passed as arguments are boxed; written in place, no array per blip.
  add(at, kind, size = 2.4) {
    if (this.count >= RENDER.MAX_BLIPS) return;
    const b = this.blips, o = this.count++ * 4;
    b[o] = at.x; b[o + 1] = at.z; b[o + 2] = kind; b[o + 3] = size;
  }
  /** brushwild-online: the map rect in device pixels, y up (as gl_FragCoord), into mapRect. */
  place(frame, height) {
    const dpr = frame.dpr, rc = this.rect, mr = this.mapRect;
    mr[0] = rc[0] * dpr; mr[1] = height - rc[1] * dpr; mr[2] = rc[2] * dpr; mr[3] = rc[3] / dpr;
  }

  /**
   * brushwild-online: draws the disc into the cache when the player moved, turned or the camera turned, the map rect
   * changed, a blip came or went, or MAP_REFRESH passed. `applyFrame` sets the frame uniforms (camera, uPencil).
   */
  refresh(frame, height, applyFrame) {
    this.place(frame, height);
    const mr = this.mapRect;
    if (mr[2] < 1 || !this.cache) return false;
    const gl = this.gl, pl = this.player, cam = frame.camera, d = this.drawn;
    const side = Math.ceil(2 * mr[2] + 6);
    const ox = Math.floor(mr[0] - mr[2] - 3), oy = Math.floor(mr[1] - mr[2] - 3);
    const resized = this.cache.resize(side, side);
    const moved =
      Math.abs(pl[0] - d[0]) > 1e-3 || Math.abs(pl[1] - d[1]) > 1e-3 || Math.abs(pl[2] - d[2]) > 1e-4 ||
      Math.abs(cam.right[0] - d[3]) > 1e-5 || Math.abs(cam.right[2] - d[4]) > 1e-5 ||
      Math.abs(cam.fwd[0] - d[5]) > 1e-5 || Math.abs(cam.fwd[2] - d[6]) > 1e-5 ||
      ox !== d[7] || oy !== d[8] || mr[3] !== d[9] || this.count !== d[10] || this.north !== d[11];
    if (!resized && !moved && this.at >= 0 && frame.time - this.at < MAP_REFRESH && frame.time >= this.at) return false;
    d[0] = pl[0]; d[1] = pl[1]; d[2] = pl[2];
    d[3] = cam.right[0]; d[4] = cam.right[2]; d[5] = cam.fwd[0]; d[6] = cam.fwd[2];
    d[7] = ox; d[8] = oy; d[9] = mr[3]; d[10] = this.count; d[11] = this.north;
    this.at = frame.time;
    this.redraws++;
    this.origin[0] = ox; this.origin[1] = oy;
    const p = this.program().use();
    this.cache.bind();
    gl.disable(gl.BLEND); gl.disable(gl.DEPTH_TEST);
    applyFrame(p);
    this.bindDisc(p, frame);
    p.set('uMapOrigin', this.origin);
    drawFullscreen(gl);
    return true;
  }

  /** brushwild-online: what FINAL_FS needs to read the cache. */
  bindCache(p) {
    p.set('uMapRect', this.mapRect).set('uMapOrigin', this.origin);
    if (this.cache && this.cache.textures.length) p.tex('uMapTex', this.cache.textures[0]);
  }

  bindDisc(p, frame) {
    const dpr = frame.dpr;
    p.tex('uHeightTex', this.worldTex.height).tex('uColorTex', this.worldTex.color).tex('uPropTexA', this.worldTex.propsA);
    p.set('uMapRect', this.mapRect).set('uMapPlayer', this.player).set('uMapNorth', this.north);
    const scaled = this.scaled;
    scaled.set(this.blips);
    for (let i = 0; i < this.count; i++) scaled[i * 4 + 3] *= dpr;
    p.set('uBlips', scaled).set('uBlipCount', this.count);
  }

}
