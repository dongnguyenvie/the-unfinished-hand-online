// The Ink-Horned Warden, the boss `overdrawn_colossus` (its archetype keeps the content's name, `colossus`): drawn only
// as meshes (`def.meshOnly`, issue 338). Its model and clips are made from Cethiel's Dragon 3D (CC0 1.0,
// THIRD_PARTY_NOTICES.md) by apps/web/tools/monsters; its moves are ../horned-warden-moves.ts.
import { registerArchetype } from '../vendor/gfx/passes/entities.js';
import { glsl } from '../vendor/gfx/shaderlib.js';

/** The bit of `PencilEntity.extra` that sets the wire horn burning (1, 2 and 4 are other monsters' states). */
export const HORN_BURNS = 8;

// Materials: 0 body, 1 wings, 2 accent, 3 ink, 4 the mustard nick, 5 bare paper, 6 the graphite of the wire horn, 7 horn.
registerArchetype({
  id: 'colossus',
  meshOnly: true,
  model: 'ink_horned_warden',
  // The sphere round every clip, and the standing body's for the level.
  boundY: 0.75,
  boundR: 1.99,
  lodR: 1.15,
  standIn: { height: 1.6, radius: 0.6 },
  // Lilac graphite, wing paper and sanguine: the surface's own and not the row's, which would change the content's hash.
  pencils: [
    [0.371, 0.314, 0.468],
    [0.807, 0.731, 0.617],
    [0.617, 0.098, 0.076],
  ],
  glsl: glsl`
vec3 eLocal;
int ePart;
void entPose() {}
// Strokes 1 / freq m apart in the plane they lie on, so they ride on the part; far away they settle into an even tone.
float lay(vec2 u, float freq, float ang) {
  float x = u.x * cos(ang) + u.y * sin(ang);
  float p = penLine((fract(x * freq + vnoise(u * 2.2) * 0.45) - 0.5) / freq / 1.1);
  return mix(p * smoothstep(0.16, 0.30, vnoise(vec2(x * freq * 0.5, (u.y * cos(ang) - u.x * sin(ang)) * 3.0))), 0.28, smoothstep(0.22, 0.42, gPen * freq));
}
void entSurf(vec3 p, float mat, inout Surf s) {
  if (mat > 2.5 && mat < 3.5) { s.albedo = INK_BLACK; s.cover = 1.0; s.solid = 1.0; return; }
  if (mat > 3.5 && mat < 4.5) { s.albedo = P_MUSTARD; s.cover = 1.0; s.wrap = 0.5; s.glow = 0.5; s.solid = 0.5; return; }
  if (mat > 4.5 && mat < 5.5) { s.albedo = P_CREAM; s.cover = 0.12; s.wrap = 0.5; s.occ = 0.25; return; }
  if (mat > 5.5 && mat < 6.5) {
    s.albedo = vec3(0.30, 0.31, 0.36); s.cover = 0.95; s.solid = 0.55;
    if (ePart == P_WIRE && mod(eExtra, ${HORN_BURNS * 2}.0) > ${HORN_BURNS - 1}.5) { s.albedo = eColC; s.cover = 1.0; s.solid = 0.8; s.glow = 0.8; }
    return;
  }
  vec3 n = normalize(cross(dFdx(eLocal), dFdy(eLocal)) + 1e-9);
  vec3 x = normalize(cross(abs(n.y) > 0.9 ? vec3(0.0, 0.0, 1.0) : vec3(0.0, 1.0, 0.0), n));
  vec2 u = vec2(dot(eLocal, x), dot(eLocal, cross(n, x)));
  float turn = fract(dot(n, vec3(3.1, 5.7, 2.3))) * 0.6 - 0.3;
  s.wrap = 0.4; s.occ = 0.5; s.soft = 0.6;
  if (mat > 6.5) { s.albedo = mix(P_CREAM, P_STONE, lay(u, 16.0, turn + 0.2) * 0.6); s.cover = 0.9; return; }
  if (mat > 1.5) { s.albedo = eColC; s.cover = 1.0; s.solid = 0.6; s.glow = 0.5; return; }
  if (mat > 0.5) { s.albedo = mix(eColB, eColB * 0.6, lay(u, 15.0, 0.9) * 0.7); s.cover = 0.6; return; }
  s.albedo = mix(eColA, eColA * 0.3, max(lay(u, 12.0, turn + 0.65), lay(u, 9.0, turn - 0.65) * step(0.45, vnoise(u * 2.6 + 5.0))) * 0.9);
  s.cover = 0.95;
}
`,
});
