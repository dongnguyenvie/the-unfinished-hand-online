// The pencil strokes that lie on the figure (docs/decisions.md "The new strokes are on every figure"): made for the modelled
// hero (hero/surface.ts) and, with FORM_STROKES, on everything else that is a figure: the baked meshes (baked/), worn and
// dropped gear (gear/pass.ts) and the raymarched figures (vendor/gfx/passes/entities.js). Without it (Hero style "Classic":
// PencilViewOptions.classicStrokes) those have the old ones, vendor/gfx/glsl/pencil.js pencilLay, and not a character of this.
// - They are slices of the form by slanted planes, so they bend round a limb. On a mesh they are cut from the figure at
//   rest, so they stay on the cloth as it moves.
// - Their spacing follows the size on screen (`strokeLod`), and a line that thins out between two spacings makes room for its
//   neighbours, which widen. pencilLay's hard lay looks only at the nearest line: near the end of each octave its odd
//   lines are gone and the even ones cannot reach over, so half the paper shows as wide stripes.
// - A shadow is a soft tone with clean hatching over it.
// - Three reads of a noise texture do for both layers (pencilLay worked out seven or eight noises from hashes, up to three times).
import { glsl, registerChunk } from './vendor/gfx/shaderlib.js';

// Vertex GLSL, after <common>: the strokes' axes (across a, along b) for a point at rest, in figure space. The planes lean
// to the eye, so the lines slant as the world's do. `eye` is the way to the camera in the figure's own turn. It counts in
// eighths of a turn and steps of 0.4 of its height, so the lines stay on the cloth while it moves and only a real turn
// redraws them.
registerChunk(
  'slices',
  glsl`
void sliceAxes(vec3 eye, out vec3 a, out vec3 b) {
  float q = floor(atan(eye.x, eye.z) / (TAU / 8.0) + 0.5) * (TAU / 8.0);
  float h = floor(atan(eye.y, length(eye.xz)) / 0.4 + 0.5) * 0.4;
  vec3 right = vec3(cos(q), 0.0, -sin(q)), flatEye = vec3(sin(q), 0.0, cos(q));
  vec3 to = flatEye * cos(h) + vec3(0.0, sin(h), 0.0), up = vec3(0.0, cos(h), 0.0) - flatEye * sin(h);
  a = -0.80 * right + 0.50 * up + 0.33 * to;
  b = 0.53 * right + 0.85 * up;
}
vec2 formSlices(vec3 p, vec3 eye) {
  vec3 a, b;
  sliceAxes(eye, a, b);
  return vec2(dot(p, a), dot(p, b));
}
`,
);

// Fragment GLSL, after <common> <pencil>.
registerChunk(
  'strokes',
  glsl`
// The strokes' level of detail: the pitch on screen stays between STROKE_PX and twice that, whichever way the surface
// turns. g: metres of the stroke coordinate a pixel.
const float STROKE_PX = 2.8;
vec2 strokeLod(float g) {
  float l = max(log2(max(g * STROKE_PX * uPencil.w, 1e-6) / (PITCH0 * 0.25)), 0.0);
  return vec2(floor(l), fract(l));
}

// The noise, from the low pencil's texture (low-pencil.js), whose filter does the mix of four hashes.
#if defined(LOW_PENCIL) || defined(STROKES_HASHED)
#define strokeNoise vnoise
#else
uniform mediump sampler2D uNoise;
float strokeNoise(vec2 p) {
  vec2 i = floor(p), f = p - i;
  return textureLod(uNoise, (i + f * f * (3.0 - 2.0 * f) + 0.5) / 256.0, 0.0).r;
}
#endif

// The hand, for both layers at a point: how far it wanders off the line, and how hard it presses there.
vec2 strokeHand(vec2 st) { return vec2(strokeNoise(st * 3.1) - 0.5, strokeNoise(st * vec2(23.0, 13.0))); }
// How hard a line is pressed, by its number and the hand.
float linePress(float id, vec2 hand, float lo, float hi) { return mix(lo, hi, 0.45 * hash11(id * 0.0137 + 3.1) + 0.55 * hand.y); }

// A colour laid with the side of the pencil: how much of the paper it takes. Every line at the fine end of a level of detail,
// every other one at the coarse end; between them the two waves cross-fade, so a gap never opens wider than its neighbours.
float formLay(vec2 st, vec2 lod, vec2 hand, float cover, float soft) {
  if (cover < 0.015) return 0.0;
  float pitch = PITCH0 * 0.25 * exp2(lod.x), w = smoothstep(0.0, 1.0, lod.y);
  float a = (st.x + hand.x * 0.014) / pitch;
  float i = floor(a + 0.5), e = 2.0 * floor(a * 0.5 + 0.5), k = exp2(lod.x);
  float fine = (0.5 + 0.5 * cos(TAU * a)) * linePress(i * k, hand, 0.2, 1.3);
  float wide = (0.5 + 0.5 * cos(0.5 * TAU * a)) * linePress(e * k, hand, 0.3, 1.35);
  // The paper's tooth takes the colour in grains.
  float tooth = strokeNoise(st * vec2(1.0, 0.7) / pitch * 3.4);
  float line = mix(fine, wide, w) + (tooth - 0.5) * 0.95;
  return cover * mix(mix(0.52, 0.84, soft), 1.0, smoothstep(-0.15, 0.6, line));
}

// Clean hatching: lines across x (metres), along y, how much of the paper they take (dark, 0 to 1).
float formHatch(vec2 st, vec2 lod, vec2 hand, float dark, float g) {
  if (dark < 0.02) return 0.0;
  // A little across the lay's own lines, as a hand turns for the second layer.
  st = vec2(st.x * 0.94 + st.y * 0.34, st.y * 0.94 - st.x * 0.34);
  float pitch = PITCH0 * 0.25 * exp2(lod.x);
  float a = (st.x + hand.x * 0.012) / pitch;
  float even = 2.0 * floor(a * 0.5 + 0.5), dE = abs(a - even), w = smoothstep(0.0, 1.0, lod.y), k = exp2(lod.x);
  float h = 0.5 * dark, px = max(g / pitch, 0.1);
  float e = smoothstep(px, -px, dE - h * mix(1.0, 2.0, w) * linePress(even * k, hand, 0.6, 1.2));
  float o = smoothstep(px, -px, 1.0 - dE - h * (1.0 - w) * linePress((2.0 * floor(a * 0.5) + 1.0) * k, hand, 0.6, 1.2)) * (1.0 - w * w);
  return max(e, o);
}

#ifdef FORM_STROKES
// A figure's colour and shade on the page, by entities.js's own light: pig, cover and shade as it works them out, soft and
// solid the surface's. px: metres of the figure a pixel; g: metres of the stroke coordinate a pixel.
vec3 formColour(vec3 page, vec3 pig, float cover, float shade, float soft, float solid, vec2 st, float g, float px) {
  // Where a surface lies flat to the slices (their gradient on it goes to nothing) there is tone only, and a small figure
  // is mostly tone: the strokes are its texture, not a pattern over it.
  float calm = max(max(0.8 * step(0.5, soft), smoothstep(0.55, 0.25, g / px)), 0.92 * smoothstep(0.005, 0.013, px));
  g = clamp(g, 0.45 * px, 6.0 * px);
  vec2 lod = strokeLod(g), hand = strokeHand(st);
  // pencilLay takes more of the paper than a surface's cover says; c (2 - c) is near it, so the colours keep their depth.
  vec3 col = layOn(page, pig, mix(formLay(st, lod, hand, cover * (2.0 - cover), 0.55 * calm), step(0.02, cover), solid));
  vec3 dark = shadowPencil(pig);
  shade *= 1.0 - solid;
  col = shadeOn(col, dark, shade * mix(0.42, 0.6, calm));
  return shadeOn(col, dark, formHatch(st, lod, hand, smoothstep(0.15, 0.9, shade) * 0.7, g) * 0.6 * (1.0 - calm));
}
#endif
`,
);

// The world's strokes (vendor/gfx/passes/post.js), after <strokes>: the same lay on the sheet, for what was laid hard
// (walls, stones, posts, trunks), which is where the stripes were. The ground, the trees' crowns and the sky keep all
// of pencilLay's: their soft lay has no stripes, and its grain is most of the world's look. uv, lod, ang and seed are pencilLay's.
registerChunk(
  'sheetlay',
  glsl`
float sheetLay(vec2 uv, vec2 lod, float cover, float ang, float seed) {
  vec2 st = vec2(dot(uv, vec2(-sin(ang), cos(ang))) + seed, dot(uv, vec2(cos(ang), sin(ang))));
  // pencilLod counts in PITCH0, formLay in quarters of it.
  return formLay(st, lod + vec2(2.0, 0.0), strokeHand(st), cover * (2.0 - cover), 0.0);
}
`,
);
