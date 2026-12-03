// The Overdrawn Colossus as meshes (issue 338): the `colossus` archetype keeps its raymarched figure for a page without
// the switch, and this is what the switch puts in its place. The model is made from the Golem Knight of Q2DENJINDREW
// (OpenGameArt, CC0 1.0, THIRD_PARTY_NOTICES.md) by apps/web/tools/monsters and plays its own clips (clips.ts).
import { ARCHETYPES } from '../vendor/gfx/passes/entities.js';
import { glsl } from '../vendor/gfx/shaderlib.js';
import '../variety-archetypes.js';
import type { MeshDef } from './mesh-def';

// Materials: 0 slate slab, 1 sanguine plate, 2 the cut where the page ended, 3 ink, 4 the mustard nick, 5 pale paper.
const SURFACE = glsl`
vec3 eLocal;
int ePart;
void entPose() {}
// Strokes 1 / freq m apart in the plane of the slab they lie on, so they ride on it; far away they settle into a tone.
float lay(vec2 u, float freq, float ang) {
  float x = u.x * cos(ang) + u.y * sin(ang);
  float pen = penLine((fract(x * freq + vnoise(u * 2.2) * 0.4) - 0.5) / freq / 1.1);
  return mix(pen * smoothstep(0.16, 0.30, vnoise(vec2(x * freq * 0.5, (u.y * cos(ang) - u.x * sin(ang)) * 3.0))), 0.28, smoothstep(0.22, 0.42, gPen * freq));
}
void entSurf(vec3 p, float mat, inout Surf s) {
  if (mat > 4.5) { s.albedo = P_CREAM; s.cover = 0.1; s.wrap = 0.5; s.occ = 0.1; s.glow = 0.4; return; }
  if (mat > 3.5) { s.albedo = eColC; s.cover = 1.0; s.wrap = 0.5; s.glow = 0.35; return; }
  if (mat > 2.5) { s.albedo = INK_BLACK; s.cover = 1.0; s.solid = 1.0; return; }
  vec3 q = eLocal;
  vec3 n = normalize(cross(dFdx(q), dFdy(q)) + 1e-9);
  vec3 x = normalize(cross(abs(n.y) > 0.9 ? vec3(0.0, 0.0, 1.0) : vec3(0.0, 1.0, 0.0), n));
  vec2 u = vec2(dot(q, x), dot(q, cross(n, x)));
  s.wrap = 0.4;
  if (mat > 1.5) {
    // Where the page ended: bare paper, and the strokes that ran on over its edge.
    s.albedo = eColA; s.cover = 0.06; s.occ = 0.3;
    s.ink = lay(u, 7.0, 0.75) * 0.8;
    return;
  }
  float turn = fract(dot(n, vec3(3.1, 5.7, 2.3))) * 0.6 - 0.3;
  if (mat > 0.5) {
    s.albedo = mix(eColA, eColB, lay(u, 9.0, 0.7 + turn) * 0.75); s.cover = 0.85; s.occ = 0.5;
    return;
  }
  s.albedo = mix(mix(eColB, P_CREAM, 0.28), eColB * 0.45, max(lay(u, 10.0, turn - 0.6), lay(u, 8.0, turn + 0.7) * step(0.5, vnoise(u * 2.6 + 5.0))) * 0.75);
  s.cover = 0.85; s.occ = 0.5;
}
`;

const def = ARCHETYPES.get('colossus') as { mesh?: MeshDef };
def.mesh = {
  model: 'overdrawn_colossus',
  glsl: SURFACE,
  // The sphere round every clip (the arms overhead, the body folded flat), and the standing body's for the level.
  boundY: 1.25,
  boundR: 2.12,
  lodR: 1.45,
};
