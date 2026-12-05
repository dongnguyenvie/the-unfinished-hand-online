// Vendored from procedural-rpg src/gfx/passes/post.js (MIT, Copyright (c) 2026 kevintngo, THIRD_PARTY_NOTICES.md).
import { Program, drawFullscreen, bindScreen } from '../gl.js';
import { FULLSCREEN_VS } from '../glsl/common.js';
import '../glsl/lighting.js';
import '../../../strokes.js';
import { glsl } from '../shaderlib.js';
import { PencilPair } from '../../../low-pencil.js';

const INK_FS = glsl`
in vec2 vUv;
out vec4 oEdge;
uniform sampler2D uGbuf;
uniform vec2 uTexel;
#include <common>
#include <frame>

float family(float id) { return id < 0.08 ? step(0.0, id) * 0.02 : id; }

void main() {
  vec4 gc = texture(uGbuf, vUv);
  vec4 n[4];
  n[0] = texture(uGbuf, vUv - vec2(uTexel.x, 0.0)); n[1] = texture(uGbuf, vUv + vec2(uTexel.x, 0.0));
  n[2] = texture(uGbuf, vUv - vec2(0.0, uTexel.y)); n[3] = texture(uGbuf, vUv + vec2(0.0, uTexel.y));
  float fc = family(gc.w);
  vec3 n0 = octDecode(gc.xy);
  float mean = 0.0, sil = 0.0, fold = 0.0, far = 0.0;
  for (int i = 0; i < 4; i++) {
    mean += n[i].z * 0.25;
    far = max(far, n[i].z);
    float fn = family(n[i].w);
    bool differ = abs(fn - fc) > 0.004;
    bool behind = n[i].z < gc.z * 0.985;
    bool level = abs(n[i].z - gc.z) <= gc.z * 0.015;
    if (differ && (behind || (level && fn > fc))) sil = 1.0;
    fold = max(fold, 1.0 - dot(n0, octDecode(n[i].xy)));
  }
  float crease = smoothstep(0.02, 0.06, abs(mean - gc.z) * 4.0 / max(gc.z, 1.0)) * step(mean, gc.z);
  fold = smoothstep(0.35, 0.8, fold) * step(0.08, gc.w);
  float line = max(max(crease, sil), fold * 0.85);
  if (gc.z > 5000.0 && far > 5000.0) line = 0.0;

  vec2 ndc = vUv * 2.0 - 1.0;
  vec3 rd = normalize(uCamFwd + uCamRight * (ndc.x * uTanFov.x) + uCamUp * (ndc.y * uTanFov.y));
  float t = min(gc.z, far);
  vec3 p = uCamPos + rd * t;
  float fade = (1.0 - 0.55 * smoothstep(30.0, 100.0, t)) * (1.0 - smoothstep(VIEW_DIST * 0.7, VIEW_DIST * 0.95, length(p.xz - uFocus.xz)));
  oEdge = vec4(line, fract(gc.w * 37.0), fade, 1.0);
}
`;

const FINAL_FS = glsl`
in vec2 vUv;
out vec4 oColor;
uniform sampler2D uLay, uGbuf, uMark, uSheet, uEdge, uEnt, uEntAux;
// brushwild-online: w 1 for a frame of the figures alone on the flat colour rgb (renderer.js bare).
uniform vec4 uBare;
uniform vec2 uRes;
uniform vec2 uInner;
uniform float uHurt, uFade;
// brushwild-online: the minimap is read from its cache (minimap.js), drawn there only when it changes.
uniform sampler2D uMapTex;
uniform vec4 uMapRect;
uniform vec2 uMapOrigin;
#include <common>
#include <frame>
#include <pencil>
// brushwild-online: what is laid hard has the figures' strokes (../../../strokes.js).
#ifdef FORM_STROKES
#include <strokes>
#include <sheetlay>
#endif

vec2 sheetAt(vec2 uv) {
  vec2 st = uv * uInner - 0.5;
  ivec2 i = ivec2(floor(st)), hi = ivec2(uInner) - 1;
  vec2 f = fract(st);
  vec2 a = texelFetch(uSheet, clamp(i, ivec2(0), hi), 0).rg, b = texelFetch(uSheet, clamp(i + ivec2(1, 0), ivec2(0), hi), 0).rg;
  vec2 c = texelFetch(uSheet, clamp(i + ivec2(0, 1), ivec2(0), hi), 0).rg, d = texelFetch(uSheet, clamp(i + ivec2(1, 1), ivec2(0), hi), 0).rg;
  vec2 near = f.x < 0.5 ? (f.y < 0.5 ? a : c) : (f.y < 0.5 ? b : d);
  float tol = near.x * 0.04;
  a = abs(a.x - near.x) > tol ? near : a; b = abs(b.x - near.x) > tol ? near : b;
  c = abs(c.x - near.x) > tol ? near : c; d = abs(d.x - near.x) > tol ? near : d;
  return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}

float grassTufts(vec2 uv, float amount, float pen) {
  if (amount < 0.05) return 0.0;
  vec2 g = uv / 0.85;
  vec2 cell = floor(g);
  vec2 r = hash22(cell);
  if (r.x > amount * 0.24) return 0.0;
  vec2 q = (g - cell - vec2(0.2 + 0.6 * r.y, 0.12 + 0.3 * fract(r.x * 7.7))) * 0.85;
  float m = 0.0;
  for (int k = -1; k <= 1; k++) {
    float lean = float(k) * 0.55 + (r.y - 0.5) * 0.5;
    float h = 0.15 + 0.13 * fract(r.x * 13.0 + float(k) * 0.37);
    vec2 b = vec2(lean * h, h);
    float tt = clamp(dot(q, b) / dot(b, b), 0.0, 1.0);
    m = max(m, (1.0 - smoothstep(pen * 0.5, pen, length(q - b * tt))) * mix(1.0, 0.5, tt));
  }
  return m;
}

float waveLines(vec2 uv, float amount, float pen) {
  if (amount < 0.05) return 0.0;
  vec2 g = vec2((uv.x + uTime * 0.12) / 1.7, uv.y / 0.55);
  vec2 cell = floor(g);
  vec2 r = hash22(cell);
  if (r.x > 0.34 * amount) return 0.0;
  vec2 q = (g - cell - 0.5) * vec2(1.7, 0.55);
  float y = 0.03 * sin(q.x * 13.0 + r.y * 6.0);
  return (1.0 - smoothstep(pen * 0.5, pen, abs(q.y - y))) * step(abs(q.x), 0.28 + 0.3 * r.y);
}

vec3 drawLays(vec3 page, vec3 rd, float sheet, vec3 right, vec3 up, vec3 fwd, bool sky, float dpr) {
  vec2 uv;
  if (sky) {
    uv = vec2(atan(rd.x, rd.z), asin(clamp(rd.y, -1.0, 1.0))) * 8.0;
    sheet = 8.0;
  } else {
    uv = paperCoords(uCamPos + rd * (sheet / max(dot(rd, fwd), 0.2)), right, up);
  }
  vec2 lod = pencilLod(sheet);
  float pen = uPencil.x * sheet * 1.5 * dpr;

  float kind0 = texture(uMark, vUv).a * KIND_IN;
  float row = floor((dot(uv, vec2(-sin(SLANT), cos(SLANT)))) / (PITCH0 * exp2(lod.x)) + 0.5);
  float ends = (hash11(row * exp2(lod.x) * 0.913 + 4.2) - 0.42) * mix(2.6, 6.5, saturate(kind0)) * dpr;
  vec2 at = vUv + vec2(cos(SLANT), sin(SLANT)) * ends / uRes;
  vec4 lay = texture(uLay, at);
  vec4 mark = texture(uMark, at);
  mark.a *= KIND_IN;
  float soft = step(0.5, mark.a);

  vec3 col = page;
  float chroma = max(lay.r, max(lay.g, lay.b)) - min(lay.r, min(lay.g, lay.b));
  float shadeCover = mark.r * mix(0.56, 0.82, smoothstep(0.12, 0.4, chroma)) * uFade;
  float base, shade;
#ifdef FORM_STROKES
  if (soft < 0.5) {
    base = sheetLay(uv, lod, lay.a * uFade, SLANT, 0.0);
    shade = sheetLay(uv, lod, shadeCover, SLANT - 0.105, 5.0);
  } else
#endif
  {
    base = pencilLay(uv, lod, lay.a * uFade, soft, SLANT, 0.0);
#ifdef LOW_PENCIL
    shade = pencilShade(uv, lod, shadeCover, SLANT - 0.105, 5.0);
#else
    shade = mix(pencilLay(uv, lod, shadeCover, 0.0, SLANT - 0.105, 5.0), pencilLay(uv, lod, shadeCover, 1.0, SLANT - 0.105, 5.0), 0.5);
#endif
  }
  col = layOn(col, lay.rgb, base);
  col = shadeOn(col, shadowPencil(lay.rgb), shade);

  vec3 inkLeaf = mix(INK_LEAF, INK_DARK, uNight * 0.6);
  col = inkOn(col, inkLeaf, grassTufts(uv, mark.b, pen) * 0.66 * uFade);
  col = inkOn(col, mix(INK_WET, INK_DARK, uNight * 0.5), waveLines(uv, saturate(mark.a - 1.0), pen) * 0.7 * uFade);
  return col;
}

void main() {
  vec2 px = vUv * uRes;
  float dpr = uPencil.w;
  vec3 page = paperSheet(px);

  // brushwild-online: the figures are read first. The four extra ground taps of the hidden test are taken only where
  // the centre tap already hides the figure (their max can only raise the ground, so elsewhere the test is the same),
  // and under a figure's opaque, shown pixels the paper, lays and ink lines below it (which it covers entirely) are not
  // drawn. The picture is the same.
  // brushwild-online: PAPER_ONLY (the held frame's paper, renderer.js) is the world's colour alone: no figures, no
  // hurt, no minimap. COMPOSITE_FS lays those over it.
#ifdef PAPER_ONLY
  vec4 e = vec4(0.0);
#else
  vec4 e = texture(uEnt, vUv);
  if (uBare.w > 0.5) {
    oColor = vec4(uBare.rgb * (1.0 - e.a) + e.rgb, 1.0);
    return;
  }
#endif
  vec4 aux = vec4(0.0);
  float hidden = 0.0;
  if (e.a > 0.003) {
    aux = texture(uEntAux, vUv);
    float sd = texture(uGbuf, vUv).z;
    if (aux.r > sd + 0.05 + 0.006 * sd) {
      vec2 gt = 1.0 / uInner;
      sd = max(sd, max(texture(uGbuf, vUv + vec2(gt.x, 0.0)).z, texture(uGbuf, vUv - vec2(gt.x, 0.0)).z));
      sd = max(sd, max(texture(uGbuf, vUv + vec2(0.0, gt.y)).z, texture(uGbuf, vUv - vec2(0.0, gt.y)).z));
      hidden = step(sd + 0.05 + 0.006 * sd, aux.r);
    }
  }
  vec3 col;
  if (e.a > 0.999 && hidden < 0.5 && uFade >= 1.0) col = e.rgb;
  else {
    vec2 ndc = vUv * 2.0 - 1.0;
    vec3 rd = normalize(uCamFwd + uCamRight * (ndc.x * uTanFov.x) + uCamUp * (ndc.y * uTanFov.y));
    vec2 sheet = sheetAt(vUv);
    bool sky = texture(uGbuf, vUv).z > 5000.0;
    col = drawLays(page, rd, sheet.x, uPaperRight, uPaperUp, uPaperFwd, sky, dpr);
    if (uPaperMix > 0.004) col = mix(col, drawLays(page, rd, sheet.y, uPaperRightB, uPaperUpB, uPaperFwdB, sky, dpr), uPaperMix);

    vec2 wob = (vec2(vnoise(px * 0.045 / dpr), vnoise(px * 0.045 / dpr + 9.0)) - 0.5) * 2.4 * dpr / uRes;
    vec2 h = 0.5 / uInner;
    vec4 ed = 0.25 * (texture(uEdge, vUv + wob + vec2(h.x, h.y)) + texture(uEdge, vUv + wob + vec2(-h.x, h.y)) +
                      texture(uEdge, vUv + wob + vec2(h.x, -h.y)) + texture(uEdge, vUv + wob + vec2(-h.x, -h.y)));
    float line = smoothstep(0.3, 0.5, ed.r);
    vec2 off = vec2(1.9, -1.4) * dpr / uRes;
    float again = smoothstep(0.3, 0.5, texture(uEdge, vUv + wob * 1.7 + off).r) * step(0.74, vnoise(px * 0.011 / dpr + 3.0)) * 0.4;
    float pressure = mix(0.55, 0.95, vnoise(px * 0.028 / dpr + ed.g * 40.0));
    float marks = smoothstep(0.28, 0.5, texture(uMark, vUv + wob).g);
    vec3 ink = mix(INK_SEPIA, INK_DARK, uNight * 0.7);
    col = inkOn(col, ink, marks * 0.6 * pressure * uFade);
    col = inkOn(col, ink, max(line, again) * pressure * ed.b * uFade);

    if (e.a > 0.003) {
      vec3 shown = mix(col * (1.0 - e.a) + e.rgb, mix(col, page, e.a), 1.0 - uFade);
      vec3 ghost = inkOn(col, INK_SOFT, aux.b * aux.g * 0.8);
      col = mix(shown, ghost, hidden);
    }
  }

#ifndef PAPER_ONLY
  vec2 q = vUv - 0.5;
  float hurt = uHurt * smoothstep(0.56, 0.86, length(q));
  if (hurt > 0.01) col = layOn(col, P_VERMILION, pencilLay(px / uRes.y * 6.0, vec2(1.0, 0.3), hurt * 0.4, 0.0, SLANT, 9.0));

  if (uMapRect.z >= 1.0) {
    float mr = length(px - uMapRect.xy);
    if (mr <= uMapRect.z + 1.0) col = mix(col, texelFetch(uMapTex, ivec2(floor(px - uMapOrigin)), 0).rgb, smoothstep(uMapRect.z, uMapRect.z - 1.5, mr));
  }
#endif
  oColor = vec4(col, 1.0);
}
`;

// brushwild-online: the held frame's screen (renderer.js, docs/decisions.md "A cooler 60"): the cached world colour
// (FINAL_FS with PAPER_ONLY, in uPaper at the canvas' size) with the figures, the hurt edge and the minimap laid over
// it as FINAL_FS does. Held frames have uFade at 1, so this is FINAL_FS's picture.
const COMPOSITE_FS = glsl`
in vec2 vUv;
out vec4 oColor;
uniform sampler2D uPaper, uGbuf, uEnt, uEntAux;
uniform vec2 uRes;
uniform vec2 uInner;
uniform float uHurt;
uniform sampler2D uMapTex;
uniform vec4 uMapRect;
uniform vec2 uMapOrigin;
#include <common>
#include <frame>
#include <pencil>

void main() {
  vec2 px = vUv * uRes;
  vec3 col = texelFetch(uPaper, ivec2(gl_FragCoord.xy), 0).rgb;
  vec4 e = texture(uEnt, vUv);
  if (e.a > 0.003) {
    vec4 aux = texture(uEntAux, vUv);
    float hidden = 0.0;
    float sd = texture(uGbuf, vUv).z;
    if (aux.r > sd + 0.05 + 0.006 * sd) {
      vec2 gt = 1.0 / uInner;
      sd = max(sd, max(texture(uGbuf, vUv + vec2(gt.x, 0.0)).z, texture(uGbuf, vUv - vec2(gt.x, 0.0)).z));
      sd = max(sd, max(texture(uGbuf, vUv + vec2(0.0, gt.y)).z, texture(uGbuf, vUv - vec2(0.0, gt.y)).z));
      hidden = step(sd + 0.05 + 0.006 * sd, aux.r);
    }
    if (e.a > 0.999 && hidden < 0.5) col = e.rgb;
    else col = mix(col * (1.0 - e.a) + e.rgb, inkOn(col, INK_SOFT, aux.b * aux.g * 0.8), hidden);
  }

  vec2 q = vUv - 0.5;
  float hurt = uHurt * smoothstep(0.56, 0.86, length(q));
  if (hurt > 0.01) col = layOn(col, P_VERMILION, pencilLay(px / uRes.y * 6.0, vec2(1.0, 0.3), hurt * 0.4, 0.0, SLANT, 9.0));

  if (uMapRect.z >= 1.0) {
    float mr = length(px - uMapRect.xy);
    if (mr <= uMapRect.z + 1.0) col = mix(col, texelFetch(uMapTex, ivec2(floor(px - uMapOrigin)), 0).rgb, smoothstep(uMapRect.z, uMapRect.z - 1.5, mr));
  }
  oColor = vec4(col, 1.0);
}
`;

export class PostChain {
  constructor(gl) {
    this.gl = gl;
    this.ink = new Program(gl, 'ink', FULLSCREEN_VS, INK_FS);
    // brushwild-online: each with the low pencil too (issue 338, ../../../low-pencil.js), made when asked for (start).
    // Renderer.worldReady judges them with the world's own programs.
    const pass = (name, defines) =>
      new PencilPair((low) => {
        const p = new Program(gl, low ? name + ':low' : name, FULLSCREEN_VS, FINAL_FS, low ? { ...defines, LOW_PENCIL: 1 } : defines);
        p.optional = true;
        return p;
      });
    this.final = pass('final', {});
    // brushwild-online: the held frame's two programs (renderer.js).
    this.paper = pass('final:paper', { PAPER_ONLY: 1 });
    this.composite = new Program(gl, 'composite', FULLSCREEN_VS, COMPOSITE_FS);
    // brushwild-online: uniform vectors kept, not made each frame.
    this.texel = new Float32Array(2);
    this.res = new Float32Array(2);
    this.inner = new Float32Array(2);
    this.hurt = new Float32Array(1);
    this.fade = new Float32Array(1);
    /** brushwild-online: FINAL_FS uBare (renderer.js `bare`). */
    this.bare = new Float32Array(4);
  }

  /** brushwild-online (issue 338): compiles the programs that draw the strokes, for the low pencil or not; true once linked. */
  start(low) {
    const a = this.final.form(low).poll(), b = this.paper.form(low).poll();
    return a && b;
  }

  /** brushwild-online (issue 338): the compile or link error of one of them, or null. */
  failed(low) {
    return this.final.form(low).failed || this.paper.form(low).failed;
  }

  /** brushwild-online: `cuts` (held-frame.js), when given, draws only the held frame's dirty tiles. */
  runInk(targets, applyFrame, cuts = null) {
    const gl = this.gl, p = this.ink.use();
    targets.edge.bind();
    applyFrame(p);
    p.tex('uGbuf', targets.scene.textures[1]);
    this.texel[0] = 1 / targets.scene.width; this.texel[1] = 1 / targets.scene.height;
    p.set('uTexel', this.texel);
    if (cuts) cuts.draw(gl, targets.edge.width, targets.edge.height, 1);
    else drawFullscreen(gl);
  }

  // brushwild-online: the world target is sheet, gbuf, mark, lay (renderer.js; the reference had lay first, sheet last).
  /** brushwild-online: the world's colour (FINAL_FS's PAPER_ONLY) into `targets.paper`, over `cuts` or all of it. */
  runPaper(targets, frame, cuts, pad, applyFrame, low = false) {
    const gl = this.gl, p = this.paper.form(low).use(), t = targets.paper;
    t.bind();
    applyFrame(p);
    p.tex('uLay', targets.scene.textures[3]).tex('uGbuf', targets.scene.textures[1]).tex('uMark', targets.scene.textures[2])
      .tex('uSheet', targets.scene.textures[0]).tex('uEdge', targets.edge.textures[0]);
    this.res[0] = t.width; this.res[1] = t.height;
    this.fade[0] = 1;
    this.inner[0] = targets.scene.width; this.inner[1] = targets.scene.height;
    p.set('uRes', this.res).set('uInner', this.inner).set('uFade', this.fade);
    if (cuts) cuts.draw(gl, t.width, t.height, pad);
    else drawFullscreen(gl);
  }

  /** brushwild-online: the held frame's screen: `targets.paper` with the figures, hurt and minimap over it. */
  runComposite(targets, frame, width, height, minimap, applyFrame) {
    minimap.refresh(frame, height, applyFrame);
    const gl = this.gl, p = this.composite.use();
    bindScreen(gl, width, height);
    applyFrame(p);
    p.tex('uPaper', targets.paper.textures[0]).tex('uGbuf', targets.scene.textures[1])
      .tex('uEnt', targets.ent.textures[0]).tex('uEntAux', targets.ent.textures[1]);
    this.res[0] = width; this.res[1] = height;
    this.hurt[0] = frame.look.hurt;
    this.inner[0] = targets.scene.width; this.inner[1] = targets.scene.height;
    p.set('uRes', this.res).set('uInner', this.inner).set('uHurt', this.hurt);
    minimap.bindCache(p);
    drawFullscreen(gl);
  }

  runFinal(targets, frame, width, height, minimap, applyFrame, low = false) {
    // brushwild-online: the minimap's cache is brought up to date first (most frames it is not drawn).
    minimap.refresh(frame, height, applyFrame);
    const gl = this.gl, p = this.final.form(low).use();
    bindScreen(gl, width, height);
    applyFrame(p);
    p.tex('uLay', targets.scene.textures[3]).tex('uGbuf', targets.scene.textures[1]).tex('uMark', targets.scene.textures[2])
      .tex('uSheet', targets.scene.textures[0]).tex('uEdge', targets.edge.textures[0]).tex('uEnt', targets.ent.textures[0]).tex('uEntAux', targets.ent.textures[1]);
    this.res[0] = width; this.res[1] = height;
    this.hurt[0] = frame.look.hurt; this.fade[0] = frame.look.fade;
    this.inner[0] = targets.scene.width; this.inner[1] = targets.scene.height;
    p.set('uRes', this.res).set('uInner', this.inner)
      .set('uHurt', this.hurt).set('uFade', this.fade).set('uBare', this.bare);
    minimap.bindCache(p);
    drawFullscreen(gl);
  }
}
