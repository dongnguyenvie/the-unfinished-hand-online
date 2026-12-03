// The surface of the beasts drawn only as meshes (beasts.ts, horned-warden.ts): strokes in the space of the part a pixel
// is on (`eLocal`, `ePart`), so the ink rides on the limb. Their bakes (apps/web/tools/monsters/beast.py) share the
// materials: 0 body, 1 second tone, 2 accent, 3 ink, 4 mustard (where it can be hurt), 5 bare paper, 6 graphite line,
// 7 horn or bone.
import { glsl } from '../vendor/gfx/shaderlib.js';

const LIB = glsl`
vec3 eLocal;
int ePart;
void entPose() {}
// Strokes 1 / freq m apart in the plane they lie on, so they ride on the part; far away they settle into an even tone.
float lay(vec2 u, float freq, float ang) {
  float x = u.x * cos(ang) + u.y * sin(ang);
  float p = penLine((fract(x * freq + vnoise(u * 2.2) * 0.45) - 0.5) / freq / 1.1);
  return mix(p * smoothstep(0.16, 0.30, vnoise(vec2(x * freq * 0.5, (u.y * cos(ang) - u.x * sin(ang)) * 3.0))), 0.28, smoothstep(0.22, 0.42, gPen * freq));
}
// The plane of the facet a pixel is on, and a turn of the strokes of its own.
vec2 flatOn(vec3 q, out float turn) {
  vec3 n = normalize(cross(dFdx(q), dFdy(q)) + 1e-9);
  vec3 x = normalize(cross(abs(n.y) > 0.9 ? vec3(0.0, 0.0, 1.0) : vec3(0.0, 1.0, 0.0), n));
  turn = fract(dot(n, vec3(3.1, 5.7, 2.3))) * 0.6 - 0.3;
  return vec2(dot(q, x), dot(q, cross(n, x)));
}
`;

/** What differs from beast to beast: GLSL that sets `s` from `u` (the facet's plane) and `turn`. */
export interface BeastInk {
  body: string;
  second: string;
  accent: string;
  /** The two pencils of its horn. */
  horn?: string;
  /** After the graphite line's own look. */
  line?: string;
}

/** Two lays across each other, the first `a` a metre and the second `b`, as dark as `dark` of the pencil. */
export const crossed = (a: number, b: number, dark: number, share: number): string =>
  `s.albedo = mix(eColA, eColA * ${dark.toFixed(2)}, max(lay(u, ${a.toFixed(1)}, turn + 0.65), lay(u, ${b.toFixed(1)}, turn - 0.65) * step(0.45, vnoise(u * 2.6 + 5.0))) * ${share.toFixed(2)}); s.cover = 0.95;`;
/** The second tone: one lay, `freq` a metre. */
export const laid = (freq: number, share = 0.7, cover = 0.6): string =>
  `s.albedo = mix(eColB, eColB * 0.6, lay(u, ${freq.toFixed(1)}, 0.9) * ${share.toFixed(2)}); s.cover = ${cover.toFixed(2)};`;
/** The accent, pressed flat; `glow` is how little the night dims it. */
export const pressed = (glow: number): string =>
  `s.albedo = eColC; s.cover = 1.0; s.solid = 0.6; s.glow = ${glow.toFixed(2)};`;

export const beastSurface = (i: BeastInk): string =>
  LIB +
  glsl`
void entSurf(vec3 p, float mat, inout Surf s) {
  if (mat > 2.5 && mat < 3.5) { s.albedo = INK_BLACK; s.cover = 1.0; s.solid = 1.0; return; }
  if (mat > 3.5 && mat < 4.5) { s.albedo = P_MUSTARD; s.cover = 1.0; s.wrap = 0.5; s.glow = 0.5; s.solid = 0.5; return; }
  if (mat > 4.5 && mat < 5.5) { s.albedo = P_CREAM; s.cover = 0.12; s.wrap = 0.5; s.occ = 0.25; return; }
  if (mat > 5.5 && mat < 6.5) { s.albedo = vec3(0.30, 0.31, 0.36); s.cover = 0.95; s.solid = 0.55; ${i.line ?? ''} return; }
  float turn;
  vec2 u = flatOn(eLocal, turn);
  s.wrap = 0.4; s.occ = 0.5; s.soft = 0.6;
  if (mat > 6.5) { s.albedo = mix(${i.horn ?? 'P_CREAM, P_STONE'}, lay(u, 16.0, turn + 0.2) * 0.6); s.cover = 0.9; return; }
  if (mat > 1.5) { ${i.accent} return; }
  if (mat > 0.5) { ${i.second} return; }
  ${i.body}
}
`;
