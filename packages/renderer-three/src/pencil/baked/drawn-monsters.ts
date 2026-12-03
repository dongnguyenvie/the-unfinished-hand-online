// Four monsters drawn only as meshes (issue 338, `def.meshOnly`): the Plumb-Knight, the Charcoal Hound, the Lock-Box and the
// Blot-Ogre. Their models and clips are made from CC0 models (THIRD_PARTY_NOTICES.md) by apps/web/tools/monsters; here are
// their surfaces, in the space of the part a pixel is on (`eLocal`, `ePart`), so the ink rides on the limb.
// `boundY` and `boundR` are the sphere round every clip, `lodR` the standing body's (which level is drawn).
import { registerArchetype } from '../vendor/gfx/passes/entities.js';
import { glsl } from '../vendor/gfx/shaderlib.js';

const LIB = glsl`
vec3 eLocal;
int ePart;
void entPose() {}
float scrib(vec3 q, float freq, float ang) {
  float u = q.x * cos(ang) + q.y * sin(ang) + q.z * 0.4;
  return penLine((fract(u * freq + vnoise(q.xz * 3.0 + q.y) * 0.5) - 0.5) / freq);
}
void weak(inout Surf s) { s.albedo = P_MUSTARD; s.cover = 0.95; s.wrap = 0.5; s.glow = 0.35; }
void blackInk(inout Surf s) { s.albedo = INK_BLACK; s.cover = 1.0; s.solid = 1.0; s.ink = 0.0; }
`;

// Materials: 0 bone, 1 ruler wood, 2 torn paper, 3 ink, 4 the mustard nick.
registerArchetype({
  id: 'plumb_knight',
  meshOnly: true,
  boundY: 0.4,
  boundR: 1.54,
  lodR: 1.22,
  standIn: { body: 'two', height: 1.75, radius: 0.42, stride: 1.4 },
  glsl:
    LIB +
    glsl`
void entSurf(vec3 p, float mat, inout Surf s) {
  vec3 q = eLocal;
  if (mat > 3.5) { weak(s); return; }
  if (mat > 2.5) { blackInk(s); return; }
  if (mat > 1.5) { s.albedo = eColC; s.cover = 0.45; s.wrap = 0.3; s.ink = scrib(q, 22.0, 0.8) * 0.5; return; }
  if (mat > 0.5) {
    s.albedo = eColB; s.cover = 0.85; s.wrap = 0.4;
    // The ruler's marks: a long one every fifth.
    if (ePart == P_LAR && q.z > 0.04) {
      float i = floor(q.z / 0.028);
      float longer = mod(i, 5.0) < 0.5 ? 0.075 : 0.035;
      float up = q.y + 0.047 + 0.052;
      s.ink = penLine((fract(q.z / 0.028) - 0.5) * 0.028) * step(up, longer) * 0.95;
    }
    return;
  }
  // Bare paper with the first lay of graphite, denser low down on each bone; a smear of eraser through the ribs.
  s.albedo = eColA; s.cover = 0.30 + 0.35 * vnoise(q.xy * 9.0 + float(ePart)); s.wrap = 0.35;
  float rub = ePart == P_CHEST ? smoothstep(0.10, 0.02, abs(q.x * 0.8 + q.y - 0.12)) : 0.0;
  s.cover *= 1.0 - rub;
  s.ink = scrib(q, 15.0, 1.1) * 0.35 * (1.0 - rub);
  if (ePart == P_HEAD && q.z > 0.04) {
    // The cross of a head study.
    s.ink = max(s.ink, max(penLine(q.x) * step(0.1, q.y), penLine(q.y - 0.262)) * 0.8);
    float teeth = step(abs(q.y - 0.075), 0.022) * step(abs(q.x), 0.07);
    s.ink = max(s.ink, teeth * penLine((fract(q.x / 0.024) - 0.5) * 0.024));
  }
}
`,
});

// Materials: 0 charcoal, 1 rust ground, 2 dust, 3 ink, 4 the amber eyes.
registerArchetype({
  id: 'charcoal_hound',
  meshOnly: true,
  boundY: 0.75,
  boundR: 1.72,
  lodR: 1.22,
  standIn: { body: 'four', height: 1.2, radius: 0.5, stride: 0.94, horns: 0.2, tail: 0.5 },
  glsl:
    LIB +
    glsl`
void entSurf(vec3 p, float mat, inout Surf s) {
  vec3 q = eLocal;
  if (mat > 3.5) { s.albedo = P_MUSTARD; s.cover = 1.0; s.solid = 0.8; s.glow = 0.7; s.wrap = 0.5; return; }
  if (mat > 2.5) { blackInk(s); return; }
  if (mat > 1.5) { s.albedo = eColC; s.cover = 0.55; s.soft = 0.8; return; }
  // Charcoal dragged along the body over a rust ground: where the stick skipped, the rust and the paper's grain show.
  float grain = vnoise(vec2(q.z * 5.0, (q.y + q.x) * 34.0));
  float skip = smoothstep(0.50, 0.74, grain);
  s.wrap = 0.3; s.soft = 0.5;
  if (mat > 0.5) {
    s.albedo = eColB; s.cover = 0.92 - 0.3 * skip;
    s.ink = scrib(q, 9.0, 1.2) * 0.45;
    return;
  }
  s.albedo = mix(eColA, eColB, 0.75 * skip); s.cover = 0.95;
  s.solid = 0.3 * (1.0 - skip);
  s.ink = max(scrib(q, 12.0, 1.35) * 0.5, scrib(q.zyx, 9.0, 0.5) * 0.35);
}
`,
});

// Materials: 0 wood, 1 brass, 2 parchment, 3 ink, 4 mustard, 5 strap.
registerArchetype({
  id: 'lock_box',
  meshOnly: true,
  boundY: 0.6,
  boundR: 1.37,
  lodR: 1,
  standIn: { body: 'lump', height: 0.85, radius: 0.5, stride: 1.1, bulk: 1 },
  glsl:
    LIB +
    glsl`
void entSurf(vec3 p, float mat, inout Surf s) {
  vec3 q = eLocal;
  if (mat > 4.5) { s.albedo = mix(P_BARK, P_UMBER, 0.6); s.cover = 0.95; s.solid = 0.2; s.wrap = 0.2; s.ink = scrib(q, 10.0, 1.4) * 0.3; return; }
  if (mat > 3.5) { weak(s); return; }
  if (mat > 2.5) { blackInk(s); return; }
  if (mat > 1.5) {
    // Paper: bare, a few lines of a letter on the tongue, a light hatch on the flaps.
    s.albedo = eColC; s.cover = 0.35; s.wrap = 0.5; s.occ = 0.45;
    if (ePart >= P_T0 && ePart <= P_ROLL) {
      float row = ePart == P_ROLL ? atan(q.y, q.z) * 0.088 : q.z;
      float word = step(0.32, vnoise(vec2(q.x * 26.0, floor(row / 0.042) * 7.0 + float(ePart))));
      s.ink = penLine((fract(row / 0.042) - 0.5) * 0.042) * word * step(abs(q.x), 0.115) * 0.6;
    } else s.ink = scrib(q, 16.0, 1.2) * 0.3;
    return;
  }
  if (mat > 0.5) { s.albedo = eColB; s.cover = 0.92; s.wrap = 0.35; s.ink = scrib(q, 8.0, 0.7) * 0.2; return; }
  // Wood in the pencils of the chests in the world: the joints of the planks, and a loose grain along them.
  bool lid = ePart == P_LID;
  s.albedo = mix(eColA, P_BARK, lid ? 0.5 : 0.2); s.cover = 0.84; s.wrap = 0.2;
  float joint = lid ? 1.0 : abs(q.y - 0.185);
  if (lid) { float z = abs(q.z - 0.373); joint = min(abs(z - 0.316), abs(z - 0.172)); }
  float along = lid ? q.z * 1.0 + q.y : q.y;
  float grain = penLine((fract(along * 15.0 + vnoise(vec2(q.x * 5.0 + q.z * 5.0, along * 2.0)) * 0.9) - 0.5) / 15.0) * step(0.45, vnoise(vec2(q.x * 7.0 + q.z * 7.0, floor(along * 15.0) * 3.7)));
  s.ink = max(penLine(joint) * 0.75, grain * 0.4);
}
`,
});

// Materials: 0 ink, 1 pale slab, 2 mid slab, 3 black ink, 4 the mustard blot, 5 bare paper.
registerArchetype({
  id: 'blot_ogre',
  meshOnly: true,
  boundY: 1.25,
  boundR: 2.16,
  lodR: 1,
  standIn: { body: 'two', height: 1.9, radius: 0.8, stride: 1 },
  glsl:
    LIB +
    glsl`
// Cross-hatching in the body's own ink, not in black: two lays of strokes 1 / freq m apart, the second only here and there. Far away, where
// a stroke is nearly as wide as its spacing, it settles into an even tone, so nothing closes up.
// The strokes lie in the plane of each slab (from the part's own space, so they ride on it), leaning either way from its length.
float lay(vec2 u, float freq, float ang) {
  float x = u.x * cos(ang) + u.y * sin(ang);
  return penLine((fract(x * freq + vnoise(u * 2.2) * 0.45) - 0.5) / freq / 1.1) * smoothstep(0.16, 0.30, vnoise(vec2(x * freq * 0.5, (u.y * cos(ang) - u.x * sin(ang)) * 3.0)));
}
float cross2(vec3 q, float freq) {
  vec3 n = normalize(cross(dFdx(q), dFdy(q)) + 1e-9);
  vec3 x = normalize(cross(abs(n.y) > 0.9 ? vec3(0.0, 0.0, 1.0) : vec3(0.0, 1.0, 0.0), n));
  vec2 u = vec2(dot(q, x), dot(q, cross(n, x)));
  float turn = fract(dot(n, vec3(3.1, 5.7, 2.3))) * 0.8 - 0.4;
  float b = lay(u, freq * 0.9, turn - 0.55) * smoothstep(0.42, 0.52, vnoise(u * 2.6 + 5.0));
  return mix(max(lay(u, freq, turn + 0.65), b), 0.30, smoothstep(0.22, 0.42, gPen * freq));
}
void entSurf(vec3 p, float mat, inout Surf s) {
  vec3 q = eLocal;
  if (mat > 4.5) { s.albedo = P_CREAM; s.cover = 0.1; s.wrap = 0.5; s.occ = 0.2; s.glow = 0.3; return; }
  if (mat > 3.5) { weak(s); return; }
  if (mat > 2.5) { blackInk(s); return; }
  s.wrap = 0.5; s.soft = 0.6;
  if (mat > 0.5) {
    bool mid = mat > 1.5;
    s.albedo = mix(mid ? eColC : eColB, eColA, cross2(q, mid ? 12.0 : 10.0) * (mid ? 0.8 : 0.7));
    s.cover = mid ? 0.85 : 0.7; s.occ = mid ? 0.55 : 0.35;
    return;
  }
  s.albedo = eColA; s.cover = 0.95; s.occ = 0.6;
}
`,
});
