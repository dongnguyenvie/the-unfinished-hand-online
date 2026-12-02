// The humanoid's rig for the mesh figure pass (issue 338, P2): where each baked part of `humanoid-<set>.glb`
// (apps/web/src/dev/bake/humanoid-parts.ts) goes in the pose drawn, and which parts a look wears (humanoid-looks.ts).
//
// The pose is SKELETON's `basePose()`, the very joints the raymarched figure and the worn gear follow. Each part was
// baked in its joint frame at rest (basePose with no walk, no action, no move and time 0, the same for every kit); a
// vertex arrives here at rest in figure space, and goes to the pose the way the SDF's term for it moves:
// - a limb (sleeve, leg) turns about its shoulder or knee and stretches along its length, as the SDF's taper between
//   two joints does; a hand turns with its arm (a sphere, so the SDF's look) and closes the sleeve's end;
// - a boot's shaft follows the shin (sdBoot's up), its toe and sole stay level;
// - the head, the hair and the head gear move with the head; the body and what is worn on it (scarf, apron, mantle,
//   cowl, strap, satchel, ink pot) shear between hip and chest as the torso taper does;
// - what the right hand holds along `hBlade` (blades, dagger, quill, lash) turns with it; the staff, the shield and
//   the bow keep their rest turn and move with their hand; the bowstring runs from the bow's tips to the pulling hand;
// - a cloak hangs from the shoulders to its hem (`cloakHem`): each height of it moves between the two.
// The motion the bake did not see is added where the SDF adds it: the ponytail and the long hair stream back, the
// scarf's tail sways, the skirt waves, the cloak's hem sways and lifts.
//
// Not covered (left as the bake drew them at rest): the bow's bend as it is drawn (8 cm of 55 at full draw) and the
// arrow line between the hands while drawing, the lash's crack (an attack swing) and its droop turning with the
// handle. Faces, hair streaks, belts, hems, the townsfolk's dress and the pencil colours are the shading's
// (`entSurf`, from the material and the position), so every look has them.
import { HUMANOID_POSE, HUMANOID_SURF, SKELETON } from '../vendor/gfx/archetypes/humanoid.js';
import type { FigureRig } from './figure-pass';
import { humanoidLookParts } from './humanoid-looks';

/** The baked parts, every look's first (body, then the kits' shared ones), so a crowd's common parts share a draw. */
const PARTS = [
  'head',
  'chest',
  'armL',
  'armR',
  'handL',
  'handR',
  'legL',
  'legR',
  'footL',
  'footR',
  'hip',
  'hipRobe',
  'legTallL',
  'legTallR',
  'footTallL',
  'footTallR',
  'hair0',
  'hair0Tail',
  'hair0Bare',
  'hair1',
  'hair2',
  'hair3',
  'hair3Helm',
  'hair4',
  'hair5',
  'hair6',
  'hair7',
  'cloak1',
  'cloak2',
  'cloak3',
  'cloak4',
  'cloak2Robe',
  'cloak3Robe',
  'cloak4Robe',
  'k0Scarf',
  'k0Blade',
  'k0Blade2',
  'k0Shield',
  'k1Hat',
  'k1Cap',
  'k1Apron',
  'k2Hood',
  'k2Mantle',
  'k2Staff',
  'k3Hood',
  'k3Cowl',
  'k3Bow',
  'k3String',
  'k3Dagger',
  'k5Cap',
  'k5Strap',
  'k5HipBag',
  'k5Quill',
  'k5Pot',
  'k6Hat',
  'k6Strap',
  'k6HipBag',
  'k6Lash',
] as const;

type Part = (typeof PARTS)[number];
const id = (name: Part): number => PARTS.indexOf(name);
/** A GLSL test for a part among `names`. */
const any = (...names: Part[]): string => names.map((n) => `part == P_${n}`).join(' || ');

const VERTEX = `
${SKELETON}
${HUMANOID_POSE}

void rigPose() { basePose(); }

mat3 aimFrame(vec3 dir) {
  vec3 y = normalize(dir);
  vec3 x = cross(y, vec3(0.0, 0.0, 1.0));
  x = length(x) < 1e-4 ? vec3(1.0, 0.0, 0.0) : normalize(x);
  return mat3(x, y, normalize(cross(x, y)));
}
vec3 shoulderOf(float side) { return hChest + vec3(0.17 * side, 0.05, 0.0); }

// A limb's local point stretched along y from rest length L0 to L, as the SDF's taper between two joints is; its end
// past L0 (the round end at the far joint) moves with that joint. k: the y scale (1 at the ends), for the normal.
vec3 stretch(vec3 q, float L0, float L, out float k) {
  k = 1.0;
  if (q.y <= 0.0) return q;
  if (q.y >= L0) return q + vec3(0.0, L - L0, 0.0);
  k = L / L0;
  return vec3(q.x, q.y * k, q.z);
}

// The skirt's wave (humanoid.js entMap), for a point sp from the skirt's centre.
float skirtWave(vec3 sp, float hh, float seed, float walk) {
  return 0.011 * sin(atan(sp.x, sp.z) * 5.0 + seed * 6.28 + 2.0 * walk) * smoothstep(hh, -hh, sp.y)
    * smoothstep(0.02, 0.1, length(sp.xz));
}

// How far along the segment a to a + d the point p lies, 0 to 1.
float along(vec3 p, vec3 a, vec3 d) { return clamp(dot(p - a, d) / dot(d, d), 0.0, 1.0); }

vec3 placePart(int part, vec3 P0, inout vec3 n, inout vec3 o, float cord) {
  vec3 O0 = restO(part);
  mat3 B0 = restB(part);
  vec3 hip0 = restO(P_hip), chest0 = restO(P_chest), head0 = restO(P_head);
  if (part >= P_armL && part <= P_armR || part >= P_legL && part <= P_legR || part >= P_legTallL && part <= P_legTallR) {
    bool arm = part <= P_armR;
    float side = ${any('armL', 'legL', 'legTallL')} ? -1.0 : 1.0;
    vec3 from = arm ? shoulderOf(side) : kneeOf(side);
    vec3 end = arm ? (side < 0.0 ? hHandL : hHandR) : (side < 0.0 ? hFootL : hFootR) + vec3(0.0, 0.06, 0.0);
    vec3 end0 = arm ? restO(side < 0.0 ? P_handL : P_handR) : restO(side < 0.0 ? P_footL : P_footR) + vec3(0.0, 0.06, 0.0);
    mat3 B = aimFrame(end - from);
    mat3 Bt0 = transpose(B0);
    float k;
    vec3 q = stretch(Bt0 * (P0 - O0), length(end0 - O0), length(end - from), k);
    vec3 nl = Bt0 * n, ol = Bt0 * o;
    nl.y /= k;
    ol.y /= k;
    n = B * nl;
    o = B * ol;
    return from + B * q;
  }
  if (part == P_handL || part == P_handR) {
    float side = part == P_handL ? -1.0 : 1.0;
    vec3 hand = side < 0.0 ? hHandL : hHandR;
    mat3 R = aimFrame(hand - shoulderOf(side)) * transpose(restB(side < 0.0 ? P_armL : P_armR));
    n = R * n;
    o = R * o;
    return hand + R * (P0 - O0);
  }
  if (part >= P_footL && part <= P_footR || part >= P_footTallL && part <= P_footTallR) {
    float side = ${any('footL', 'footTallL')} ? -1.0 : 1.0;
    vec3 foot = side < 0.0 ? hFootL : hFootR;
    mat3 turn = aimFrame(kneeOf(side) - foot) * transpose(B0);
    float up = smoothstep(0.03, 0.09, P0.y - O0.y);
    n = mix(n, turn * n, up);
    o = mix(o, turn * o, up);
    return foot + mix(P0 - O0, turn * (P0 - O0), up);
  }
  if (part == P_head || part >= P_hair0 && part <= P_hair7 || ${any('k1Hat', 'k1Cap', 'k2Hood', 'k3Hood', 'k5Cap', 'k6Hat')}) {
    vec3 p = P0 + hHead - head0;
    // The ponytail and the long hair stream back as the figure moves (entMap's capsule and sdHair's taper).
    if (part == P_hair0Tail) p.z -= 0.05 * ePose.w * along(P0, head0 + vec3(0.0, 0.05, -0.3), vec3(0.0, -0.25, -0.12));
    if (part == P_hair2) p.z -= 0.07 * ePose.w * along(P0, head0 + vec3(0.0, 0.0, -0.21), vec3(0.0, -0.44, -0.03));
    return p;
  }
  if (part >= P_cloak1 && part <= P_cloak4Robe) {
    // A cloak: each height of the sheet between the shoulders and the hem moves between their moves.
    float cut = part == P_cloak1 ? 1.0 : part == P_cloak2 || part == P_cloak2Robe ? 2.0
      : part == P_cloak3 || part == P_cloak3Robe ? 3.0 : 4.0;
    vec3 top0 = chest0 + vec3(0.0, 0.14, -0.15);
    vec3 bot0 = cut < 1.5 ? chest0 + vec3(0.0, -0.18, -0.22)
      : vec3(hip0.x, hip0.y - (cut > 2.5 && cut < 3.5 ? 0.2 : 0.3), hip0.z - (part >= P_cloak2Robe ? 0.29 : 0.23));
    vec3 top = hChest + vec3(0.0, 0.14, -0.15), bot = cloakHem(cut);
    float h = clamp((top0.y - P0.y) / max(top0.y - bot0.y, 0.05), 0.0, 1.0);
    mat3 R = aimFrame(top - bot) * transpose(aimFrame(top0 - bot0));
    n = R * n;
    o = R * o;
    return mix(top, bot, h) + R * (P0 - mix(top0, bot0, h));
  }
  if (${any('k0Blade', 'k0Blade2', 'k3Dagger', 'k5Quill', 'k6Lash')}) {
    mat3 R = aimFrame(hBlade) * transpose(B0);
    n = R * n;
    o = R * o;
    return hHandR + R * (P0 - O0);
  }
  if (part == P_k2Staff) return P0 + hHandR - O0;
  if (part == P_k0Shield || part == P_k3Bow) return P0 + hHandL - O0;
  if (part == P_k3String) {
    // The string from the bow's tips, through the pulling hand while drawing (entMap's two capsules).
    vec3 top0 = O0 + vec3(0.0, 0.49, -0.3), low0 = O0 + vec3(0.0, -0.49, -0.3);
    float t = clamp((top0.y - P0.y) / (top0.y - low0.y), 0.0, 1.0);
    vec3 top = hHandL + vec3(0.0, 0.49, -0.3), low = hHandL + vec3(0.0, -0.49, -0.3);
    vec3 pull = mix((top + low) * 0.5, hHandR, hDraw);
    return P0 - mix(top0, low0, t) + (t < 0.5 ? mix(top, pull, 2.0 * t) : mix(pull, low, 2.0 * t - 1.0));
  }
  // The body and what is worn on it: the torso is a taper from the hip to the chest, so it shears between their moves.
  float a = clamp((P0.y - hip0.y - 0.1) / (chest0.y - hip0.y - 0.06), 0.0, 1.0);
  vec3 p = P0 + mix(hHip - hip0, hChest - chest0, a);
  if (part == P_k0Scarf) {
    // The scarf's tail (entMap's taper ta to tb) sways and streams back as the figure moves.
    float t = along(P0, chest0 + vec3(0.06, 0.15, -0.13), vec3(0.05, -0.14, -0.26));
    float sway = sin(uTime * 3.0 + eLook.x * 9.0);
    p += vec3(0.05 * sway, 0.1 * ePose.w, -0.14 * ePose.w) * (t * t * (3.0 - 2.0 * t));
  } else if (part == P_hip || part == P_hipRobe) {
    float hemBot = hip0.y - (part == P_hipRobe ? 0.3 : 0.11), hh = (hip0.y + 0.06 - hemBot) * 0.5;
    vec3 sp = P0 - vec3(hip0.x, hemBot + hh, hip0.z);
    float wave = skirtWave(sp, hh, eLook.x, ePose.x) - skirtWave(sp, hh, 0.0, 0.0);
    p.xz += normalize(sp.xz + 1e-5) * wave;
  }
  return p;
}
`;

const FRAGMENT = `
${SKELETON}
${HUMANOID_POSE}
${HUMANOID_SURF}
`;

/** Each look's part ids, by kit and `eSpare` without the face (which is the shading's). */
const looks = new Map<number, readonly number[]>();

/** The humanoid: every kit, face, hair style, cloak, helm and gear flag, and the rank's ink and rim. */
export const HUMANOID_RIG: FigureRig = {
  archetype: 'humanoid',
  parts: PARTS,
  vertexGlsl: VERTEX,
  fragmentGlsl: FRAGMENT,
  partsOf(extra: number, spare: number): readonly number[] | null {
    const kit = Math.round(extra);
    if (kit < 0 || kit > 6) return null;
    const bits = Math.round(spare) & ~56;
    const key = kit * 1048576 + bits;
    let parts = looks.get(key);
    if (!parts) {
      const names = humanoidLookParts({
        kit,
        gear: bits & 7,
        geared: (bits & 64) !== 0,
        helm: (bits & 128) !== 0,
        hairStyle: Math.floor(bits / 16384) % 8,
        cloak: Math.floor(bits / 131072),
      });
      // In part id order, so the runs of adjacent parts are found.
      parts = Object.freeze(names.map((n) => id(n as Part)).sort((a, b) => a - b));
      if (parts.some((p) => p < 0)) throw new Error(`a humanoid look wears a part the rig lacks: ${names.join(' ')}`);
      looks.set(key, parts);
    }
    return parts;
  },
};
