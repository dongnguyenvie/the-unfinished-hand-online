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
// - what the right hand holds along `hBlade` (blades, dagger, quill) turns with it; the lash bends as the SDF's two
//   capsules do (its droop hangs down whatever the handle's turn, and an attack's crack straightens it); the staff, the
//   shield keep their rest turn and move with their hand; the bow moves with its hand and bends as it is drawn (its arc's
//   radius from 0.55 to 0.47 m, cut where the SDF cuts it); the bowstring runs from the bow's tips to the pulling hand,
//   and the arrow between the hands while drawing is the string's mesh again, laid from hand to hand;
// - a cloak hangs from the shoulders to its hem (`cloakHem`): each height of it moves between the two.
// The motion the bake did not see is added where the SDF adds it: the ponytail and the long hair stream back, the
// scarf's tail sways, the skirt waves, the cloak's hem sways and lifts.
//
// Faces, hair streaks, belts, hems, the townsfolk's dress and the pencil colours are the shading's (`entSurf`, from the
// material and the position), so every look has them.
import { WAY_MASK } from '../gait';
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
  'k3Arrow',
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

// The turn taking direction a to b (both unit), the shortest.
mat3 turnTo(vec3 a, vec3 b) {
  vec3 v = cross(a, b);
  float c = dot(a, b);
  if (c < -0.9999) return mat3(-1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -1.0);
  mat3 vx = mat3(0.0, v.z, -v.y, -v.z, 0.0, v.x, v.y, -v.x, 0.0);
  return mat3(1.0) + vx + vx * vx / (1.0 + c);
}

// The Tamer's lash (humanoid.js, kit 6): the handle along hBlade, then two capsules from its end through a sagging
// middle to the tip, which hang down at rest and straighten out on an attack's crack. Each vertex keeps its place
// along the nearest of the three segments at rest and its offset from it, turned as that segment turns.
void lashSegs(vec3 hand, vec3 blade, float crack, out vec3 a, out vec3 m, out vec3 t) {
  vec3 grip = hand + blade * 0.06;
  t = grip + blade * mix(0.5, 1.1, crack) + vec3(0.0, mix(-0.38, -0.05, crack), 0.0);
  a = hand + blade * 0.2;
  // humanoid.js: the middle is between the grip's 0.2 (not the handle's end) and the tip.
  m = mix(grip + blade * 0.2, t, 0.5) + vec3(0.0, mix(-0.12, 0.08, crack), 0.0);
}
vec3 placeLash(vec3 P0, inout vec3 n, inout vec3 o, vec3 hand0, vec3 blade0) {
  float act = ePose.y;
  float crack = (act > 0.5 && act < 1.5) ? sin(clamp(ePose.z, 0.0, 1.0) * PI) : 0.0;
  vec3 a0, m0, t0, a, m, t;
  lashSegs(hand0, blade0, 0.0, a0, m0, t0);
  lashSegs(hHandR, hBlade, crack, a, m, t);
  vec3 s0[3] = vec3[3](hand0 - blade0 * 0.06, a0, m0), e0[3] = vec3[3](a0, m0, t0);
  vec3 s1[3] = vec3[3](hHandR - hBlade * 0.06, a, m), e1[3] = vec3[3](a, m, t);
  int best = 0;
  float bestD = 1e9, bestT = 0.0;
  for (int i = 0; i < 3; i++) {
    float u = along(P0, s0[i], e0[i] - s0[i]);
    float d = length(P0 - mix(s0[i], e0[i], u));
    if (d < bestD) { bestD = d; best = i; bestT = u; }
  }
  vec3 d0 = e0[best] - s0[best], d1 = e1[best] - s1[best];
  mat3 R = turnTo(normalize(d0), normalize(d1));
  n = R * n;
  o = R * o;
  return mix(s1[best], e1[best], bestT) + R * (P0 - mix(s0[best], e0[best], bestT));
}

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
    if (part == P_hair0Tail) p.z -= 0.05 * hStream * along(P0, head0 + vec3(0.0, 0.05, -0.3), vec3(0.0, -0.25, -0.12));
    if (part == P_hair2) p.z -= 0.07 * hStream * along(P0, head0 + vec3(0.0, 0.0, -0.21), vec3(0.0, -0.44, -0.03));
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
  if (part == P_k6Lash) return placeLash(P0, n, o, O0, B0[1]);
  if (${any('k0Blade', 'k0Blade2', 'k3Dagger', 'k5Quill')}) {
    mat3 R = aimFrame(hBlade) * transpose(B0);
    n = R * n;
    o = R * o;
    return hHandR + R * (P0 - O0);
  }
  if (part == P_k2Staff) return P0 + hHandR - O0;
  if (part == P_k0Shield) return P0 + hHandL - O0;
  if (part == P_k3Bow) {
    // humanoid.js's bow: an arc through the hand in its y z plane, radius 0.55 at rest and 0.08 less at full draw,
    // cut at 0.3 m behind the hand. Each vertex keeps its share of the arc's angle up to that cut and its offset from
    // the arc, so the tips come in and the limbs curl as the SDF's do.
    vec3 b = P0 - O0;
    float bend = 0.55 - 0.08 * hDraw;
    vec2 v = vec2(b.y, b.z + 0.55);
    float a0 = atan(v.x, v.y);
    float a1 = a0 * acos((bend - 0.3) / bend) / acos(0.25 / 0.55);
    float c = cos(a1 - a0), s = sin(a1 - a0);
    n.yz = vec2(n.y * c + n.z * s, n.z * c - n.y * s);
    o.yz = vec2(o.y * c + o.z * s, o.z * c - o.y * s);
    return hHandL + vec3(b.x, vec2(0.0, -bend) + (length(v) - 0.55 + bend) * vec2(sin(a1), cos(a1)));
  }
  if (part == P_k3Arrow) {
    // humanoid.js's arrow while drawing (hDraw > 0.05): a capsule of 11 mm from the pulling hand to 18 cm past the bow
    // hand. The string's mesh (7 mm, straight at rest from the bow's top tip to its low one) laid along it, or a point.
    if (hDraw <= 0.05) return hHandR;
    vec3 top0 = O0 + vec3(0.0, 0.49, -0.3);
    float t = clamp((top0.y - P0.y) / 0.98, 0.0, 1.0);
    vec3 tip = hHandL + normalize(hHandL - hHandR) * 0.18;
    mat3 R = turnTo(vec3(0.0, -1.0, 0.0), normalize(tip - hHandR));
    n = R * n;
    o = R * o;
    return mix(hHandR, tip, t) + R * (P0 - top0 + vec3(0.0, 0.98 * t, 0.0)) * (11.0 / 7.0);
  }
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
    p += vec3(0.05 * sway, 0.1 * hStream, -0.14 * hStream) * (t * t * (3.0 - 2.0 * t));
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
  alias: { k3Arrow: 'k3String' },
  keepLevel0: ['k3String'],
  vertexGlsl: VERTEX,
  fragmentGlsl: FRAGMENT,
  partsOf(extra: number, spare: number): readonly number[] | null {
    const kit = Math.round(extra);
    if (kit < 0 || kit > 6) return null;
    // Neither the face nor the way it runs (gait.ts) changes what a look wears.
    const bits = Math.round(spare) & ~(56 | WAY_MASK);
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
      // The arrow goes with the string (the bake's look table has no arrow: it is the string's mesh again).
      const all = names.includes('k3String') ? [...names, 'k3Arrow'] : names;
      parts = Object.freeze(all.map((n) => id(n as Part)).sort((a, b) => a - b));
      if (parts.some((p) => p < 0)) throw new Error(`a humanoid look wears a part the rig lacks: ${names.join(' ')}`);
      looks.set(key, parts);
    }
    return parts;
  },
};
