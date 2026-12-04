// What the modelled hero looks like: its pencils, its face and its strokes. The palette, the paper, the light and the shadow
// pencils are the figures' own (vendor/gfx/glsl/pencil.js, passes/entities.js); the strokes are the hero's:
// - they lie on the figure, not on the screen: slices of the form by slanted planes (the model's stroke coordinates), so
//   they bend round a limb and stay on the cloth as it moves;
// - their spacing follows the size on screen (`strokeLod`), and a line that thins out between two spacings makes room for
//   its neighbours, which widen. `pencilLay`'s hard lay looks only at the nearest line: near the end of each octave its
//   odd lines are gone and the even ones cannot reach over, so half the paper shows as wide stripes;
// - a shadow is a soft tone with clean hatching over it; the face has the tone only.
import type { HeroModel } from './model';

export const HERO_LINE = {
  /** The outline's width: pixels, and the least in figure units (entities.js: 1.6 and 0.03). */
  px: 1.75,
  least: 0.0155,
  /** The inner lines' share of it. */
  inner: 0.62,
} as const;

/**
 * Vertex GLSL: the strokes' coordinates (across, along) of a point at rest, figure space: slices of the figure by slanted
 * planes that lean to the eye, so the lines slant as the world's do and bend round the form. `eye` is the way to the
 * camera in the figure's own turn. It counts in eighths of a turn and steps of 0.4 of its height, so the lines stay on
 * the cloth while it moves and only a real turn redraws them.
 */
export const HERO_SLICES = `
vec2 heroSlices(vec3 p, vec3 eye) {
  float q = floor(atan(eye.x, eye.z) / (TAU / 8.0) + 0.5) * (TAU / 8.0);
  float h = floor(atan(eye.y, length(eye.xz)) / 0.4 + 0.5) * 0.4;
  vec3 right = vec3(cos(q), 0.0, -sin(q)), flatEye = vec3(sin(q), 0.0, cos(q));
  vec3 to = flatEye * cos(h) + vec3(0.0, sin(h), 0.0), up = vec3(0.0, cos(h), 0.0) - flatEye * sin(h);
  return vec2(dot(p, -0.80 * right + 0.50 * up + 0.33 * to), dot(p, 0.53 * right + 0.85 * up));
}
`;

/** Fragment GLSL after `<common> <pencil>`: the hero's strokes, on its body and on the gear it wears. */
export const HERO_STROKES = `
// The strokes' level of detail: the pitch on screen stays between STROKE_PX and twice that, whichever way the surface
// turns. g: metres of the stroke coordinate a pixel.
const float STROKE_PX = 2.8;
vec2 strokeLod(float g) {
  float l = max(log2(max(g * STROKE_PX * uPencil.w, 1e-6) / (PITCH0 * 0.25)), 0.0);
  return vec2(floor(l), fract(l));
}

// How hard each line is pressed, and where along it.
float linePress(float id, float y, float lo, float hi) {
  return mix(lo, hi, 0.35 * hash11(id * 0.0137 + 3.1) + 0.65 * vnoise(vec2(y * 13.0 + 40.0 * hash11(id * 0.031), id * 0.37)));
}

// A colour laid with the side of the pencil: how much of the paper it takes. Every line at the fine end of a level of detail,
// every other one at the coarse end; between them the two waves cross-fade, so a gap never opens wider than its neighbours.
float heroLay(vec2 st, vec2 lod, float cover, float g, float soft) {
  if (cover < 0.015) return 0.0;
  float pitch = PITCH0 * 0.25 * exp2(lod.x), w = smoothstep(0.0, 1.0, lod.y);
  float a = (st.x + (vnoise(st * 3.1) - 0.5) * 0.014 + (vnoise(st * 11.0) - 0.5) * 0.35 * pitch) / pitch;
  float i = floor(a + 0.5), e = 2.0 * floor(a * 0.5 + 0.5), k = exp2(lod.x);
  float fine = (0.5 + 0.5 * cos(TAU * a)) * linePress(i * k, st.y, 0.2, 1.3);
  float wide = (0.5 + 0.5 * cos(0.5 * TAU * a)) * linePress(e * k, st.y, 0.3, 1.35);
  // The paper's tooth takes the colour in grains.
  float tooth = 0.6 * vnoise(st * vec2(1.0, 0.6) / pitch * 2.6) + 0.4 * vnoise(st / pitch * 5.3 + 7.7);
  float line = mix(fine, wide, w) + (tooth - 0.5) * 1.1;
  return cover * mix(mix(0.52, 0.84, soft), 1.0, smoothstep(-0.15, 0.6, line));
}

// Clean hatching: lines across x (metres), along y, how much of the paper they take (dark, 0 to 1).
float heroHatch(vec2 st, vec2 lod, float dark, float g) {
  if (dark < 0.02) return 0.0;
  // A little across the lay's own lines, as a hand turns for the second layer.
  st = vec2(st.x * 0.94 + st.y * 0.34, st.y * 0.94 - st.x * 0.34);
  float pitch = PITCH0 * 0.25 * exp2(lod.x);
  float a = (st.x + (vnoise(st * 2.6) - 0.5) * 0.012) / pitch;
  float even = 2.0 * floor(a * 0.5 + 0.5), dE = abs(a - even), w = smoothstep(0.0, 1.0, lod.y), k = exp2(lod.x);
  float h = 0.5 * dark, px = max(g / pitch, 0.1);
  float e = smoothstep(px, -px, dE - h * mix(1.0, 2.0, w) * linePress(even * k, st.y, 0.6, 1.2));
  float o = smoothstep(px, -px, 1.0 - dE - h * (1.0 - w) * linePress((2.0 * floor(a * 0.5) + 1.0) * k, st.y, 0.6, 1.2)) * (1.0 - w * w);
  return max(e, o);
}
`;

/** Fragment GLSL: `heroSurf`, `heroHatch`, `strokeLod`. After `<common> <frame> <pencil>` and the skeleton. */
export function heroSurface(m: HeroModel): string {
  const [ex, ey, ew, eh] = m.info.eye.map((v) => v.toFixed(4));
  return `
// The band's middle and half height, at rest.
const vec2 CLOAK_BAND = vec2(0.315, 0.034);
float cloakCut() { return floor((eSpare + 0.5) / 131072.0); }
const vec4 EYE = vec4(${ex}, ${ey}, ${ew}, ${eh});

${HERO_STROKES}
// ---- the face: drawn on the skin, over the shading ----
vec4 gDecal;
float gPx;
void draw(vec3 c, float a) { a = saturate(a); gDecal = vec4(mix(gDecal.rgb, c, a), a + gDecal.a * (1.0 - a)); }
float inside(float d) { return smoothstep(0.75 * gPx, -0.75 * gPx, d); }
// A pen stroke along y = f(x): |x| under half, its half width r swelling in the middle.
float brushLine(float d, float x, float half_, float r) {
  float k = saturate(1.0 - (x * x) / (half_ * half_));
  return inside(abs(d) - max(r * sqrt(k), 0.0)) * step(0.001, k);
}

void heroFace(vec3 f) {
  float face = faceOf();
  float side = f.x < 0.0 ? -1.0 : 1.0;
  float closed = face > 2.5 && face < 3.5 ? 1.0 : 0.0, stern = face > 0.5 && face < 1.5 ? 1.0 : 0.0;
  float squint = face > 1.5 && face < 2.5 ? 1.0 : 0.0, worried = face > 3.5 && face < 4.5 ? 1.0 : 0.0, wonder = face > 4.5 && face < 5.5 ? 1.0 : 0.0;
  float blink = (1.0 - closed) * (1.0 - squint) * step(0.97, fract(uTime * 0.23 + eLook.x));
  // u grows towards the ear.
  vec2 e = vec2(f.x * side - EYE.x, f.y - EYE.y);
  vec2 size = EYE.zw * (1.0 + 0.13 * wonder), q = e / size;
  float pen = max(0.085 * EYE.w, 0.55 * gPx);
  vec3 iris = eLook.x < 0.34 ? P_TEAL * 0.9 : eLook.x < 0.67 ? P_UMBER * 1.15 : P_SLATE;
  // Cheeks.
  vec2 ch = vec2(e.x - 0.35 * EYE.z, e.y + 1.55 * EYE.w) / (EYE.z * vec2(1.35, 0.95));
  draw(mix(P_ROSE, P_APRICOT, 0.35), 0.42 * smoothstep(1.0, 0.15, dot(ch, ch)));
  if (squint > 0.5) {
    // Screwed up: two strokes that meet by the nose.
    float u = q.x + 0.75;
    draw(INK_BLACK, inside(abs(abs(e.y) - 0.62 * EYE.z * u * 0.8) * 0.8 - pen * mix(1.0, 1.35, u * 0.6)) * inside((abs(q.x) - 0.85) * EYE.z));
  }
  else if (closed + blink < 0.5) {
    // A tall eye: white under the lid, a big iris dark above and light below, two lights.
    float lidCut = stern * (0.52 + 0.3 * q.x);
    float r = length(q * vec2(1.0, 1.0 - 0.06 * q.y));
    float eye = inside((r - 1.0) * EYE.z) * inside((q.y - mix(1.1, 0.85 - 0.4 * lidCut + 0.18 * q.x, stern)) * EYE.w);
    draw(vec3(0.97, 0.95, 0.90), eye);
    vec2 i = (q - vec2(-0.1, -0.02)) / vec2(0.8, 0.95);
    float iris_ = 1.0 - 0.16 * wonder;
    i /= iris_;
    float ir = inside((length(i) - 1.0) * EYE.z * 0.8) * eye;
    vec3 tone = mix(INK_BLACK, iris, smoothstep(0.15, -0.85, i.y));
    draw(tone, ir);
    draw(INK_BLACK, inside((length(i * vec2(1.6, 1.35) - vec2(0.0, 0.12)) - 1.0) * EYE.z * 0.5) * ir);
    // The lights are on the same side of both eyes.
    vec2 g = vec2(f.x - side * EYE.x, f.y - EYE.y) / EYE.zw;
    draw(vec3(1.0, 0.99, 0.95), inside((length((g - vec2(-0.34, 0.36)) / vec2(0.34, 0.3)) - 1.0) * EYE.z * 0.3) * eye);
    draw(vec3(1.0, 0.99, 0.95), 0.8 * inside((length((g - vec2(0.3, -0.45)) / vec2(0.18, 0.15)) - 1.0) * EYE.z * 0.17) * eye);
    // The upper lid with a lash, the lower one a touch.
    float lid = mix(sqrt(max(1.0 - q.x * q.x * 0.82, 0.0)), 0.83 - 0.4 * lidCut + 0.18 * q.x, stern);
    float lash = inside(abs(e.y - lid * EYE.w - 0.25 * pen) - pen * mix(0.75, 1.5, smoothstep(-1.0, 1.0, q.x))) * inside((abs(q.x - 0.06) - 1.06) * EYE.z);
    draw(INK_BLACK, lash);
  } else {
    float smile = closed > 0.5 ? 0.45 - 0.75 * q.x * q.x : -0.3 + 0.5 * q.x * q.x;
    draw(INK_BLACK, brushLine(e.y - smile * EYE.w, e.x, EYE.z * 1.1, pen * 1.35));
  }
  // Brows.
  float by = EYE.w * (mix(1.62, 1.36, stern) + 0.28 * wonder - 0.12 * squint) + (mix(-0.12, 0.42, stern) - 0.42 * worried + 0.45 * squint) * e.x - mix(5.0, 2.0, stern) * e.x * e.x * (0.1 / EYE.z * 0.5);
  draw(mix(eColC * 0.55, INK_DARK, 0.45), brushLine(e.y - by, e.x - 0.004, EYE.z * 1.12, pen * mix(1.5, 1.2, smoothstep(-1.0, 1.0, q.x))));
  // Nose and mouth.
  vec2 no = vec2(f.x - 0.004, f.y - EYE.y + 1.12 * EYE.w);
  draw(mix(P_BRICK, INK_DARK, 0.3), 0.75 * brushLine(no.y + 2.2 * no.x * no.x * 4.0, no.x, 0.27 * EYE.z, pen * 0.75));
  vec2 mo = vec2(f.x, f.y - EYE.y + 1.95 * EYE.w);
  if (closed > 0.5) {
    float bowl = max(length(mo / vec2(0.62 * EYE.z, 0.62 * EYE.w)) - 1.0, (mo.y - 0.04 * EYE.w) / EYE.w) * EYE.z * 0.6;
    draw(P_UMBER * 0.6, inside(bowl));
    draw(P_ROSE, inside((length((mo + vec2(0.0, 0.5 * EYE.w)) / vec2(0.4 * EYE.z, 0.3 * EYE.w)) - 1.0) * EYE.z * 0.3) * inside(bowl));
    draw(INK_DARK, brushLine(mo.y - 0.05 * EYE.w, mo.x, 0.7 * EYE.z, pen * 0.8));
  } else if (wonder + squint > 0.5) {
    // A round mouth, or a wide one of effort.
    vec2 r = mix(vec2(0.30, 0.34), vec2(0.52, 0.26), squint) * EYE.zw;
    float o = (length(mo / r) - 1.0) * min(r.x, r.y);
    draw(P_UMBER * 0.6, inside(o));
    draw(INK_DARK, inside(abs(o) - 0.7 * pen));
  } else {
    float curve = mix(mix(0.32, -0.12, stern), -0.34, worried) / EYE.z;
    float tilt = stern * 0.12 * mo.x;
    draw(mix(P_UMBER * 0.7, INK_DARK, 0.4), brushLine(mo.y - curve * mo.x * mo.x - tilt, mo.x, mix(0.72, 0.5, stern) * EYE.z, pen * 1.05));
  }
}

// p at rest (figure space), material, the stroke coordinates.
void heroSurf(vec3 p, int m, vec2 st, inout Surf s, vec3 n, out float calm) {
  calm = 0.0;
  if (m == 0) {
    s.albedo = mix(P_PEACH, P_APRICOT, 0.42); s.cover = 0.54; calm = 1.0;
    vec3 f = p - J_head;
    if (f.y > -0.4 && f.z > 0.02) heroFace(f);
  }
  else if (m == 1) {
    // A band of light round the crown, left in the paper between the strands.
    float band = exp(-pow((n.y - 0.60 - 0.10 * sin(st.x * 90.0)) / 0.10, 2.0)) * step(J_head.y - 0.1, p.y);
    s.albedo = eColC; s.cover = 0.93 - 0.42 * band;
  }
  else if (m == 2) { s.albedo = eColA; s.cover = 0.92; }
  else if (m == 3) { s.albedo = mix(P_STONE, P_UMBER, 0.18); s.cover = 0.82; }
  else if (m == 4) { s.albedo = mix(P_UMBER, P_BARK, 0.15); s.cover = 0.92; }
  else if (m == 5) { s.albedo = eColB; s.cover = 0.93; }
  else if (m == 6) { s.albedo = P_SLATE; s.cover = 0.36; }
  else if (m == 7) { s.albedo = P_BARK; s.cover = 0.88; }
  else if (m == 8) { s.albedo = mix(P_APRICOT, P_BUTTER, smoothstep(-0.3, 0.7, n.y)); s.cover = 0.85; s.glow = 0.85; }
  else if (m == 9) { s.albedo = P_BARK * 0.86; s.cover = 0.92; }
  else if (m == 10) {
    s.albedo = eColB; s.cover = 0.92;
    // A house's cloak has a band of paper round its hem.
    if (cloakCut() > 3.5) {
      float band = abs(p.y - CLOAK_BAND.x) - CLOAK_BAND.y;
      if (band < 0.0) { s.albedo = P_CREAM; s.cover = 0.4; }
      s.ink = 0.8 * smoothstep(0.75 * gPx, -0.75 * gPx, abs(band) - 0.003);
    }
  }
  else if (m == 11) { s.albedo = P_MUSTARD; s.cover = 0.9; }
  else if (m == 12) { s.albedo = P_CREAM; s.cover = 0.5; }
  else { s.albedo = eColA * 0.45; s.cover = 0.95; calm = 0.8; }
}
`;
}
