// Rigs of the tamer's companions (pet-archetypes.js). See ../rig.ts and critters.ts for how a frame follows the SDF.
import type { Rig } from '../rig';

const BLOTMASTIFF: Rig = {
  name: 'blotmastiff',
  archetype: 'blotmastiff',
  family: 'pets',
  extra: 0,
  parts: [
    { name: 'body', mats: [0] },
    { name: 'head', mats: [0, 1] },
    { name: 'legFL', mats: [0] },
    { name: 'legFR', mats: [0] },
    { name: 'legBL', mats: [0] },
    { name: 'legBR', mats: [0] },
    { name: 'tail', mats: [0] },
  ],
  moves: 'body (bob, lunge), head with snout, ears and collar (rise and lunge), legs (hip to foot), tail (sway)',
  still:
    'the two drips under the belly fall with the clock (baked at rest in the body); the snout opens by 6 cm at most',
  glsl: `
float mbS() { return sin(ePose.x) * ePose.w; }
vec3 mbHead() { return vec3(0.0, 0.62 + mBob + mHead * 0.2, 0.42 + mLunge); }
// Leg i of the SDF's loop: 0 front left, 1 front right, 2 back left, 3 back right (-x is left).
void mbLeg(int part, out vec3 top, out vec3 foot, out vec3 top0, out vec3 foot0) {
  int i = part - P_LEGFL;
  float fx = (i % 2 == 0) ? -0.17 : 0.17;
  float fz = (i < 2) ? 0.26 : -0.26;
  float ph = (i == 0 || i == 3) ? mbS() : -mbS();
  float z = mLunge * 0.5;
  top0 = vec3(fx, 0.42, fz); foot0 = vec3(fx, 0.06, fz);
  top = vec3(fx, 0.42 + mBob, fz + z); foot = vec3(fx, 0.06, fz + ph * 0.16 + z);
}
void partFrame(int part, out vec3 o, out mat3 b) {
  b = mat3(1.0);
  float z = mLunge * 0.5;
  if (part == P_BODY) o = vec3(0.0, 0.5 + mBob, z);
  else if (part == P_HEAD) o = mbHead() + vec3(0.0, 0.0, z);
  else if (part == P_TAIL) {
    vec3 a0 = vec3(0.0, 0.6, -0.42), b0 = vec3(0.0, 0.78, -0.62);
    limbFrame(a0, b0, vec3(0.0, 0.6 + mBob, -0.42 + z), vec3(mTail * 0.18, 0.78 + mBob, -0.62 + z), o, b);
  } else {
    vec3 t, f, t0, f0;
    mbLeg(part, t, f, t0, f0);
    limbFrame(t0, f0, t, f, o, b);
  }
}
int ownerOf(vec3 p, float mat, float d) {
  if (mat > 0.5) return P_HEAD;
  vec3 q = p; q.z -= mLunge * 0.5;
  float s = mbS();
  float body = sdEllipsoid(q - vec3(0.0, 0.5 + mBob, 0.0), vec3(0.3, 0.24, 0.46));
  vec3 h = mbHead();
  float head = min(length(q - h) - 0.2, sdCapsule(q, h + vec3(0.0, -0.04, 0.08), h + vec3(0.0, -0.07, 0.27 + mHead * 0.06), 0.1));
  vec3 ep = q - h; ep.x = abs(ep.x);
  head = min(head, sdEllipsoid(ep - vec3(0.15, 0.06, -0.06), vec3(0.05, 0.13, 0.08)));
  float legs = 1e3; int leg = 0;
  for (int i = 0; i < 4; i++) {
    float fx = (i % 2 == 0) ? -0.17 : 0.17;
    float fz = (i < 2) ? 0.26 : -0.26;
    float ph = (i == 0 || i == 3) ? s : -s;
    float l = sdTaper(q, vec3(fx, 0.42 + mBob, fz), vec3(fx, 0.06, fz + ph * 0.16), 0.085, 0.06);
    if (l < legs) { legs = l; leg = i; }
  }
  float tail = sdTaper(q, vec3(0.0, 0.6 + mBob, -0.42), vec3(mTail * 0.18, 0.78 + mBob, -0.62), 0.06, 0.03);
  float m = min(min(body, head), min(legs, tail));
  if (m == head) return P_HEAD;
  if (m == legs) return P_LEGFL + leg;
  if (m == tail) return P_TAIL;
  return P_BODY;
}
`,
};

const QUILLFINCH: Rig = {
  name: 'quillfinch',
  archetype: 'quillfinch',
  family: 'pets',
  extra: 0,
  parts: [
    { name: 'body', mats: [0, 2, 3] },
    { name: 'wingL', mats: [1], voxel: 0.004 },
    { name: 'wingR', mats: [1], voxel: 0.004 },
  ],
  moves: 'body with head, beak and quill tail (hover bob, dart pitch), wings (flap about the shoulder)',
  still: '',
  glsl: `
mat3 qfBody() { return transpose(mzy(-fDart * 0.6)); }
void partFrame(int part, out vec3 o, out mat3 b) {
  mat3 bb = qfBody();
  if (part == P_BODY) { o = fC; b = bb; return; }
  float side = part == P_WINGL ? -1.0 : 1.0;
  mat3 w = transpose(mxy(0.25 + fFlap * 0.75));
  if (part == P_WINGL) w = mscale(vec3(-1.0, 1.0, 1.0)) * w * mscale(vec3(-1.0, 1.0, 1.0));
  o = fC + bb * vec3(0.08 * side, 0.04, 0.0);
  b = bb * w;
}
int ownerOf(vec3 p, float mat, float d) {
  if (mat > 0.5 && mat < 1.5) return p.x < fC.x ? P_WINGL : P_WINGR;
  return P_BODY;
}
`,
};

const HATCHBEETLE: Rig = {
  name: 'hatchbeetle',
  archetype: 'hatchbeetle',
  family: 'pets',
  extra: 0,
  parts: [
    { name: 'shell', mats: [0, 1] },
    { name: 'head', mats: [1] },
    { name: 'jawL', mats: [2] },
    { name: 'jawR', mats: [2] },
    { name: 'legL0', mats: [1] },
    { name: 'legL1', mats: [1] },
    { name: 'legL2', mats: [1] },
    { name: 'legR0', mats: [1] },
    { name: 'legR1', mats: [1] },
    { name: 'legR2', mats: [1] },
  ],
  moves:
    'shell and underside (bob), head (bob, snap), mandibles (open about their root), legs (hip to foot, one piece each)',
  still: 'a leg bends at the knee (one stretched piece)',
  glsl: `
float hbS() { return sin(ePose.x * 1.5) * ePose.w; }
void hbLeg(int part, out vec3 a, out vec3 foot, out vec3 a0, out vec3 foot0) {
  float side = part >= P_LEGR0 ? 1.0 : -1.0;
  int i = part - (part >= P_LEGR0 ? P_LEGR0 : P_LEGL0);
  float z = 0.22 - float(i) * 0.22;
  float ph = (i == 1 ? -hbS() : hbS()) * side;
  a0 = vec3(0.24 * side, 0.22, z); foot0 = vec3(0.46 * side, 0.02, z);
  a = vec3(0.24 * side, 0.22 + bBob, z); foot = vec3(0.46 * side, 0.02, z + ph * 0.12);
}
void partFrame(int part, out vec3 o, out mat3 b) {
  b = mat3(1.0);
  if (part == P_SHELL) o = vec3(0.0, 0.3 + bBob, -0.02);
  else if (part == P_HEAD) o = vec3(0.0, 0.26 + bBob, 0.42 + bSnap * 0.05);
  else if (part == P_JAWL || part == P_JAWR) {
    float side = part == P_JAWL ? -1.0 : 1.0;
    float a = -0.35 + bSnap * 0.55;
    // m.xz = rot2(a) * m.xz: x' = c x + s z, z' = -s x + c z; the basis is its transpose.
    float c = cos(a), s = sin(a);
    b = transpose(mat3(vec3(c, 0.0, -s), vec3(0.0, 1.0, 0.0), vec3(s, 0.0, c)));
    if (part == P_JAWL) b = mscale(vec3(-1.0, 1.0, 1.0)) * b * mscale(vec3(-1.0, 1.0, 1.0));
    o = vec3(0.0, 0.26 + bBob, 0.42 + bSnap * 0.05) + vec3(0.07 * side, 0.0, 0.08);
  } else {
    vec3 a, f, a0, f0;
    hbLeg(part, a, f, a0, f0);
    limbFrame(a0, f0, a, f, o, b);
  }
}
int ownerOf(vec3 p, float mat, float d) {
  if (mat > 1.5) return p.x < 0.0 ? P_JAWL : P_JAWR;
  if (mat < 0.5) return P_SHELL;
  vec3 q = p - vec3(0.0, 0.3 + bBob, -0.02);
  float under = sdEllipsoid(q - vec3(0.0, -0.06, 0.0), vec3(0.3, 0.1, 0.38));
  vec3 hp = p - vec3(0.0, 0.26 + bBob, 0.42 + bSnap * 0.05);
  float head = sdEllipsoid(hp, vec3(0.16, 0.12, 0.12));
  float s = hbS();
  vec3 l = p; float side = l.x < 0.0 ? -1.0 : 1.0; l.x = abs(l.x);
  float legs = 1e3; int at = 0;
  for (int i = 0; i < 3; i++) {
    float z = 0.22 - float(i) * 0.22;
    float ph = (i == 1 ? -s : s) * side;
    vec3 a = vec3(0.24, 0.22 + bBob, z);
    vec3 knee = vec3(0.42, 0.22 + bBob, z + ph * 0.06);
    vec3 foot = vec3(0.46, 0.02, z + ph * 0.12);
    float lg = min(sdCapsule(l, a, knee, 0.03), sdCapsule(l, knee, foot, 0.025));
    if (lg < legs) { legs = lg; at = i; }
  }
  float m = min(min(under, head), legs);
  if (m == head) return P_HEAD;
  if (m == legs) return (side < 0.0 ? P_LEGL0 : P_LEGR0) + at;
  return P_SHELL;
}
`,
};

const SMUDGEMOTH: Rig = {
  name: 'smudgemoth',
  archetype: 'smudgemoth',
  family: 'pets',
  extra: 0,
  parts: [
    { name: 'body', mats: [0, 2] },
    { name: 'wingL', mats: [1], voxel: 0.004 },
    { name: 'wingR', mats: [1], voxel: 0.004 },
  ],
  moves: 'body with head and antennae (drift, hover bob), wings (flap about the shoulder, wider on a cast)',
  still: '',
  glsl: `
void partFrame(int part, out vec3 o, out mat3 b) {
  if (part == P_BODY) { o = oC; b = mat3(1.0); return; }
  float side = part == P_WINGL ? -1.0 : 1.0;
  b = transpose(mxy(0.15 + oFlap * (0.55 + oCast * 0.3)));
  if (part == P_WINGL) b = mscale(vec3(-1.0, 1.0, 1.0)) * b * mscale(vec3(-1.0, 1.0, 1.0));
  o = oC + vec3(0.05 * side, 0.02, 0.0);
}
int ownerOf(vec3 p, float mat, float d) {
  if (mat > 0.5 && mat < 1.5) return p.x < oC.x ? P_WINGL : P_WINGR;
  return P_BODY;
}
`,
};

export const PET_RIGS: readonly Rig[] = [BLOTMASTIFF, QUILLFINCH, HATCHBEETLE, SMUDGEMOTH];
