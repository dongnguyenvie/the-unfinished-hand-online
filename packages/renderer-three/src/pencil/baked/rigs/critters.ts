// Rigs of the critters (vendor/gfx/archetypes/critters.js) and the drops. Each part's frame is written with the
// archetype's own pose globals (`sHop`, `bBob`, ...); see ../rig.ts for the contract. The frames follow the SDF's own
// transforms: `p.y -= hop` becomes an origin moved up by the hop, a squash a scale of the basis, `l.xy = rot2(a) * l.xy`
// a basis that is the transpose of that rotation, a leg `hip -> foot` a `limbFrame` that swings and stretches.
import type { Rig, RigPart } from '../rig';

const SPROUTLING: Rig = {
  name: 'sproutling',
  archetype: 'sproutling',
  family: 'critters',
  extra: 0,
  parts: [
    { name: 'body', mats: [0] },
    { name: 'footL', mats: [2] },
    { name: 'footR', mats: [2] },
    { name: 'stem', mats: [1] },
    { name: 'leafL', mats: [1] },
    { name: 'leafR', mats: [1] },
  ],
  moves:
    'hop, lunge, squash (a scale of the body), feet, stem on the squashed top, leaves (swing with the hop and the clock)',
  still: '',
  glsl: `
vec3 spShift() { return vec3(0.0, sHop, sLunge); }
float spR() { return 0.33 * (1.0 + (1.0 - sSq) * 0.55); }
vec3 spTop() { return vec3(0.0, 0.6 * sSq + 0.02, 0.0); }
float spLeaf() { return 0.55 - sAir * 0.5 + 0.08 * sin(uTime * 3.0 + eLook.x * 5.0); }
void partFrame(int part, out vec3 o, out mat3 b) {
  vec3 s = spShift();
  b = mat3(1.0);
  if (part == P_BODY) { o = s + vec3(0.0, 0.3 * sSq + 0.03, 0.0); b = mscale(vec3(spR() / 0.33, sSq, spR() / 0.33)); }
  else if (part == P_FOOTL) o = s + vec3(-0.14, 0.05 - sAir * 0.03, 0.06);
  else if (part == P_FOOTR) o = s + vec3(0.14, 0.05 - sAir * 0.03, 0.06);
  else if (part == P_STEM) o = s + spTop();
  else {
    o = s + spTop() + vec3(0.0, 0.15, 0.0);
    b = transpose(mxy(spLeaf()));
    if (part == P_LEAFL) b = mscale(vec3(-1.0, 1.0, 1.0)) * b * mscale(vec3(-1.0, 1.0, 1.0));
  }
}
int ownerOf(vec3 p, float mat, float d) {
  if (mat > 1.5) return p.x < 0.0 ? P_FOOTL : P_FOOTR;
  if (mat > 0.5) {
    vec3 q = p - spShift();
    vec3 top = spTop();
    float stem = sdCapsule(q, top, top + vec3(0.0, 0.15, 0.0), 0.028);
    vec3 l = q - top - vec3(0.0, 0.15, 0.0);
    l.x = abs(l.x);
    l.xy = rot2(spLeaf()) * l.xy;
    float leaf = sdEllipsoid(l - vec3(0.15, 0.0, 0.0), vec3(0.17, 0.035, 0.095));
    if (stem <= leaf) return P_STEM;
    return p.x < 0.0 ? P_LEAFL : P_LEAFR;
  }
  return P_BODY;
}
`,
};

const PUFFCAP: Rig = {
  name: 'puffcap',
  archetype: 'puffcap',
  family: 'critters',
  extra: 0,
  parts: [
    { name: 'body', mats: [0, 1] },
    { name: 'armL', mats: [0] },
    { name: 'armR', mats: [0] },
    { name: 'footL', mats: [2] },
    { name: 'footR', mats: [2] },
  ],
  moves: 'body and cap (bob, tilt, lean), arms (swing with the step), feet (step and lift)',
  still: '',
  glsl: `
mat3 pcBody() { return transpose(mzy(pLean) * mxy(pTilt)); }
float pcS() { return sin(ePose.x) * ePose.w; }
float pcUp() { return cos(ePose.x) * ePose.w; }
vec3 pcHand(float side, float s) { return vec3(0.3 * side, 0.24 - 0.05 * side * s, 0.08); }
void partFrame(int part, out vec3 o, out mat3 b) {
  float s = pcS(), up = pcUp();
  b = mat3(1.0);
  vec3 ob = vec3(0.0, pBob, 0.0);
  mat3 bb = pcBody();
  if (part == P_BODY) { o = ob; b = bb; }
  else if (part == P_FOOTL) o = vec3(-0.12, 0.06 + max(up, 0.0) * 0.09, 0.04 + s * 0.12);
  else if (part == P_FOOTR) o = vec3(0.12, 0.06 + max(-up, 0.0) * 0.09, 0.04 - s * 0.12);
  else {
    float side = part == P_ARML ? -1.0 : 1.0;
    vec3 sh = vec3(0.19 * side, 0.33, 0.02);
    vec3 a0 = normalize(pcHand(side, 0.0) - sh), a1 = normalize(pcHand(side, s) - sh);
    o = ob + bb * sh;
    b = bb * swing(a0, a1, length(pcHand(side, s) - sh) / length(pcHand(side, 0.0) - sh));
  }
}
int ownerOf(vec3 p, float mat, float d) {
  if (mat > 1.5) return p.x < 0.0 ? P_FOOTL : P_FOOTR;
  if (mat > 0.5) return P_BODY;
  vec3 q = p;
  q.y -= pBob; q.xy = rot2(pTilt) * q.xy; q.zy = rot2(pLean) * q.zy;
  float body = sdTaper(q, vec3(0.0, 0.14, 0.0), vec3(0.0, 0.42, 0.0), 0.2, 0.165);
  float side = q.x < 0.0 ? -1.0 : 1.0;
  float arm = sdCapsule(q, vec3(0.19 * side, 0.33, 0.02), pcHand(side, pcS()), 0.04);
  if (arm < body) return side < 0.0 ? P_ARML : P_ARMR;
  return P_BODY;
}
`,
};

/** A row of the bristlehog's crest: n quills from the tail, each a part (it turns and grows about its own root). */
const quills = (row: string, rest: boolean, n = 7): RigPart[] =>
  Array.from({ length: n }, (_, j) => ({ name: `${row}${j}`, mats: [1], voxel: 0.0025, rest }));

/**
 * Bristlehog (#375's moves). Its legs hang from four hips of the body and are told apart by the quadrant of `lp` (the
 * SDF's own split). Its crest is a part a quill, so each turns up and grows about its own root: the crest at rest
 * (`crest0` to `crest5`, as the SDF cuts each quill at its neighbour's cell; the seventh is inside the head), and the three rows of a raised crest baked
 * raised and whole (`upC`, `upL`, `upR`), shown in turn as `bRaise` leaves 0 as the SDF switches. The rolled-up ball
 * is a part of its own baked rolled up; what the pose does not show shrinks to a speck inside what it does. A pose on
 * its back (`bSide`) turns every part as `hogLocal`.
 */
const BRISTLEHOG: Rig = {
  name: 'bristlehog',
  archetype: 'bristlehog',
  family: 'critters',
  extra: 0,
  parts: [
    { name: 'body', mats: [0, 1] },
    { name: 'head', mats: [0, 2] },
    { name: 'legFL', mats: [0] },
    { name: 'legFR', mats: [0] },
    { name: 'legBL', mats: [0] },
    { name: 'legBR', mats: [0] },
    { name: 'ball', mats: [0, 1], voxel: 0.004, rest: true },
    ...quills('crest', false, 6),
    ...quills('upC', true),
    ...quills('upL', true),
    ...quills('upR', true),
  ],
  moves:
    'body (bob, charge, on its back) with its tail, head (nod about the neck, charge), legs (hip to foot swing, stretch and kick), each quill (raised, fanned out in three rows, grown, shot), the rolled-up ball (its turn)',
  still: 'the tail tip sways with the clock',
  poses: [
    { name: 'stamp', pose: [0.6, 7, 0.3, 0], time: 0.5 },
    { name: 'tuck', pose: [0.6, 7, 0.85, 0], time: 0.5 },
    { name: 'ball', pose: [0.6, 8, 0.3, 0], time: 0.9 },
    { name: 'dizzy', pose: [0.6, 9, 0.5, 0], time: 1.3 },
    { name: 'quills-up', pose: [0.6, 10, 0.6, 0], time: 0.37 },
    { name: 'burst', pose: [0.6, 11, 0.15, 0], time: 0.4 },
    { name: 'regrow', pose: [0.6, 11, 0.6, 0], time: 0.4 },
  ],
  glsl: `
float bhS() { return sin(ePose.x) * ePose.w + bKick; }
void partRest(int part) {
  if (part == P_BALL) bBall = 1.0;
  else if (part >= P_UPC0) bRaise = 1.0;
}
void bhLeg(int part, out vec3 hip, out vec3 foot, out vec3 hip0, out vec3 foot0) {
  float sx = (part == P_LEGFL || part == P_LEGBL) ? -1.0 : 1.0;
  float sz = (part == P_LEGFL || part == P_LEGFR) ? 1.0 : -1.0;
  float ph = bhS() * sx * sz;
  float lifted = max(cos(ePose.x) * sx * sz, 0.0) * ePose.w;
  float zs = bCharge * 0.4;
  hip0 = vec3(0.15 * sx, 0.26, 0.2 * sz);
  foot0 = vec3(0.16 * sx, 0.05, 0.21 * sz);
  hip = vec3(0.15 * sx, 0.26 + bBob, 0.2 * sz + zs);
  foot = vec3(0.16 * sx, 0.05 + lifted * 0.13, 0.21 * sz + ph * 0.2 + zs);
}
vec3 bhAxis(float th) { return transpose(mzy(th)) * vec3(0.0, 1.0, 0.0); }
// Quill j (-3 to 3) of a row (-1, 0, 1), baked at the angle and length given: its root, turned up and grown about it.
void bhQuill(float row, float j, float th0, float len0, out vec3 o, out mat3 b) {
  float z = j * 0.11;
  o = vec3(0.0, 0.54 + 0.03 * (1.0 - abs(z) / 0.34) - z * z * 0.5, z - 0.03);
  b = swing(bhAxis(th0), bhAxis(-0.5 + 0.4 * bRaise), 0.17 * bQuill * (1.0 + 0.75 * bRaise) / len0);
  if (row != 0.0) {
    mat3 r = transpose(mxy(-row * 0.55 * min(bRaise, 1.0)));
    o = r * (o - vec3(0.0, 0.38, 0.0)) + vec3(0.0, 0.38, 0.0);
    b = r * b;
  }
  o += vec3(0.0, bBob, bCharge);
}
void bhFrame(int part, out vec3 o, out mat3 b) {
  b = mat3(1.0);
  // Not in this pose: a speck in the middle of the body.
  vec3 mid = vec3(0.0, 0.38 + bBob, bCharge - 0.03);
  if (part == P_BODY) o = vec3(0.0, bBob, bCharge);
  else if (part == P_HEAD) { o = vec3(0.0, 0.36 + bBob, 0.34 + bCharge); b = transpose(mzy(bNod)); }
  else if (part <= P_LEGBR) {
    vec3 h, f, h0, f0;
    bhLeg(part, h, f, h0, f0);
    limbFrame(h0, f0, h, f, o, b);
  } else if (part == P_BALL) { o = mid; b = mat3(1e-3); }
  else if (part < P_UPC0) {
    if (bRaise > 0.0) { o = mid; b = mat3(1e-3); }
    else bhQuill(0.0, float(part - P_CREST3), -0.5, 0.17, o, b);
  } else {
    int k = part - P_UPC0;
    if (bRaise == 0.0) { o = mid; b = mat3(1e-3); }
    else bhQuill(k < 7 ? 0.0 : k < 14 ? -1.0 : 1.0, float(k - k / 7 * 7 - 3), -0.1, 0.2975, o, b);
  }
}
void partFrame(int part, out vec3 o, out mat3 b) {
  if (bBall > 0.5) {
    o = vec3(0.0, 0.43, 0.0);
    b = part == P_BALL ? transpose(mzy(bTurn)) : mat3(1e-3);
    return;
  }
  bhFrame(part, o, b);
  if (bSide != 0.0) {
    // hogLocal, undone.
    mat3 t = transpose(mxy(bSide));
    o = t * (o - vec3(0.0, 0.38, 0.0)) + vec3(0.0, mix(0.38, 0.3, min(abs(bSide), 1.0)), 0.0);
    b = t * b;
  }
}
int ownerOf(vec3 p, float mat, float d) {
  if (bBall > 0.5) return P_BALL;
  if (mat > 1.5) return P_HEAD;
  if (mat > 0.5) {
    vec3 q = p; q.z -= bCharge; q.y -= bBob;
    float tail = sdCapsule(q, vec3(0.0, 0.42, -0.38), vec3(0.0, 0.52 + 0.03 * sin(uTime * 6.0), -0.47), 0.025);
    if (tail * 0.9 <= d + 1e-4) return P_BODY;
    if (bRaise == 0.0) return P_CREST3 + int(clamp(floor((q.z + 0.03) / 0.11 + 0.5), -3.0, 2.0));
    // The row whose quill is nearest, then the quill in the row's own space (hogQuills).
    float row = 0.0, best = hogQuills(q, 0.0);
    for (int i = -1; i <= 1; i += 2) {
      float e = hogQuills(q, float(i));
      if (e < best) { best = e; row = float(i); }
    }
    vec3 r = q;
    if (row != 0.0) { r.y -= 0.38; r.xy = rot2(-row * 0.55 * min(bRaise, 1.0)) * r.xy; r.y += 0.38; }
    int j = int(clamp(floor((r.z + 0.03) / 0.11 + 0.5), -3.0, 3.0));
    return (row == 0.0 ? P_UPC3 : row < 0.0 ? P_UPL3 : P_UPR3) + j;
  }
  vec3 lp = p;
  lp.z -= bCharge * 0.4;
  float sx = sign(lp.x), sz = sign(lp.z);
  float ph = bhS() * sx * sz;
  float lifted = max(cos(ePose.x) * sx * sz, 0.0) * ePose.w;
  float legs = sdTaper(lp, vec3(0.15 * sx, 0.26 + bBob, 0.2 * sz), vec3(0.16 * sx, 0.05 + lifted * 0.13, 0.21 * sz + ph * 0.2), 0.07, 0.055);
  vec3 q = p; q.z -= bCharge; q.y -= bBob;
  float body = sdEllipsoid(q - vec3(0.0, 0.38, -0.03), vec3(0.25, 0.225, 0.37));
  vec3 h = q - vec3(0.0, 0.36, 0.34);
  h.zy = rot2(bNod) * h.zy;
  float head = length(h) - 0.2;
  head = smin(head, sdTaper(h, vec3(0.0, -0.03, 0.1), vec3(0.0, -0.06, 0.3), 0.12, 0.085), 0.08);
  float ears = length(vec3(abs(h.x) - 0.14, h.y - 0.17, h.z + 0.02)) - 0.06;
  head = min(head, ears);
  if (legs < min(body, head)) {
    if (sx < 0.0) return sz > 0.0 ? P_LEGFL : P_LEGBL;
    return sz > 0.0 ? P_LEGFR : P_LEGBR;
  }
  return head < body ? P_HEAD : P_BODY;
}
`,
};

const WISP: Rig = {
  name: 'wisp',
  archetype: 'wisp',
  family: 'critters',
  extra: 0,
  parts: [
    { name: 'body', mats: [0] },
    { name: 'puff1', mats: [0] },
    { name: 'puff2', mats: [0] },
    { name: 'puff3', mats: [0] },
    { name: 'puff4', mats: [0] },
    { name: 'finL', mats: [1], voxel: 0.005 },
    { name: 'finR', mats: [1], voxel: 0.005 },
    { name: 'halo', mats: [2] },
  ],
  moves:
    'the core (drift, puff as a scale), the four tail puffs (each sways and trails on its own), fins (flap about the shoulder), halo (bob)',
  still:
    'the smooth blend between core and puffs (the SDF merges them with a 0.12 smooth minimum; the meshes meet as plain spheres)',
  glsl: `
float wiT() { return uTime * 3.0 + eLook.x * 6.28; }
vec3 wiPuff(float fi) { return vec3(0.07 * sin(wiT() - fi * 0.9), -0.15 * fi, -0.06 * fi - 0.08 * ePose.w * fi); }
void partFrame(int part, out vec3 o, out mat3 b) {
  b = mat3(1.0);
  if (part == P_BODY) { o = wCore; b = mscale(vec3(wPuff)); }
  else if (part >= P_PUFF1 && part <= P_PUFF4) { o = wCore + wiPuff(float(part - P_PUFF1 + 1)); b = mscale(vec3(wPuff)); }
  else if (part == P_HALO) o = wCore + vec3(0.0, 0.34 + 0.02 * sin(wiT()), 0.0);
  else {
    float side = part == P_FINL ? -1.0 : 1.0;
    o = wCore + vec3(0.18 * side, 0.0, 0.0);
    b = transpose(mxy(-0.3 + wFlap));
    if (part == P_FINL) b = mscale(vec3(-1.0, 1.0, 1.0)) * b * mscale(vec3(-1.0, 1.0, 1.0));
  }
}
int ownerOf(vec3 p, float mat, float d) {
  if (mat > 1.5) return P_HALO;
  if (mat > 0.5) return p.x < wCore.x ? P_FINL : P_FINR;
  vec3 c = p - wCore;
  float best = length(c) - 0.22 * wPuff;
  int at = P_BODY;
  for (int i = 1; i <= 4; i++) {
    float fi = float(i);
    float s = length(c - wiPuff(fi)) - (0.17 - 0.036 * fi) * wPuff;
    if (s < best) { best = s; at = P_PUFF1 + i - 1; }
  }
  return at;
}
`,
};

const CRAGLING: Rig = {
  name: 'cragling',
  archetype: 'cragling',
  family: 'critters',
  extra: 0,
  parts: [
    { name: 'body', mats: [0] },
    { name: 'fistL', mats: [0] },
    { name: 'fistR', mats: [0] },
    { name: 'legL', mats: [0] },
    { name: 'legR', mats: [0] },
  ],
  moves: 'body and head lumps (bob), fists (arc to the strike), legs (stomp)',
  still: 'the lumps are baked with seed 0: their facet planes vary with the entity seed (eLook.x)',
  glsl: `
vec3 crLeg(float side) { return vec3(0.17 * side, 0.12 + max(cStomp * side, 0.0) * 0.08, cStomp * side * 0.1); }
void partFrame(int part, out vec3 o, out mat3 b) {
  b = mat3(1.0);
  if (part == P_BODY) o = vec3(0.0, cBob, 0.0);
  else if (part == P_FISTL) o = cFistL;
  else if (part == P_FISTR) o = cFistR;
  else o = crLeg(part == P_LEGL ? -1.0 : 1.0);
}
int ownerOf(vec3 p, float mat, float d) {
  float body = min(lump(p - vec3(0.0, 0.55 + cBob, 0.0), 0.44, eLook.x), lump(p - vec3(0.0, 1.02 + cBob, 0.06), 0.25, eLook.x + 0.31));
  vec3 fl = p - cFistL; fl.xz = fl.zx;
  float fistL = lump(fl, 0.21, eLook.x + 0.53);
  float fistR = lump(p - cFistR, 0.21, eLook.x + 0.71);
  vec3 lg = vec3(abs(p.x) - 0.17, p.y - 0.12 - max(cStomp * sign(p.x), 0.0) * 0.08, p.z - cStomp * sign(p.x) * 0.1);
  float legs = sdRoundBox(lg, vec3(0.11, 0.12, 0.13), 0.04);
  float m = min(min(body, legs), min(fistL, fistR));
  if (m == fistL) return P_FISTL;
  if (m == fistR) return P_FISTR;
  if (m == legs) return p.x < 0.0 ? P_LEGL : P_LEGR;
  return P_BODY;
}
`,
};

const SHELLSNAP: Rig = {
  name: 'shellsnap',
  // Its figure draws a raised guard no differently (critters.js reads no state).
  ignores: 1,
  archetype: 'shellsnap',
  family: 'critters',
  extra: 0,
  parts: [
    { name: 'body', mats: [0, 2, 3] },
    { name: 'legL0', mats: [2] },
    { name: 'legL1', mats: [2] },
    { name: 'legL2', mats: [2] },
    { name: 'legR0', mats: [2] },
    { name: 'legR1', mats: [2] },
    { name: 'legR2', mats: [2] },
    { name: 'armL', mats: [1] },
    { name: 'armR', mats: [1] },
    { name: 'clawL', mats: [1] },
    { name: 'clawR', mats: [1] },
  ],
  moves:
    'shell, underside, eye stalks (sway, bob), legs (step: hip to tip, one piece), arms (swing to the snap), claws (move with the snap)',
  still: 'a leg bends at the knee (it is one stretched piece), the claw jaw opens (the notch is baked closed at rest)',
  glsl: `
float ssPh(float i, float sgn) { return sin(ePose.x * 2.0 + i * 2.1 + sgn * 1.2) * ePose.w; }
vec3 ssCl(float cs) { return vec3(0.38 - 0.1 * cs, 0.24 + 0.14 * cs, 0.3 + 0.22 * cs); }
void partFrame(int part, out vec3 o, out mat3 b) {
  b = mat3(1.0);
  vec3 s = vec3(cSway, cBob, 0.0);
  if (part == P_BODY) o = s;
  else if (part >= P_LEGL0 && part <= P_LEGR2) {
    float sgn = part >= P_LEGR0 ? 1.0 : -1.0;
    float i = float(part - (part >= P_LEGR0 ? P_LEGR0 : P_LEGL0));
    float z = -0.16 + 0.14 * i;
    float ph = ssPh(i, sgn);
    vec3 h0 = vec3(0.28 * sgn, 0.2, z), t0 = vec3(0.56 * sgn, 0.0, z * 1.6);
    vec3 h = s + h0, t = s + vec3(0.56 * sgn, max(ph, 0.0) * 0.07 - cBob, z * 1.6 + ph * 0.05);
    limbFrame(h0, t0, h, t, o, b);
  } else {
    float sgn = (part == P_ARML || part == P_CLAWL) ? -1.0 : 1.0;
    vec3 c0 = ssCl(0.0) * vec3(sgn, 1.0, 1.0), c = s + ssCl(cSnap) * vec3(sgn, 1.0, 1.0);
    if (part == P_CLAWL || part == P_CLAWR) o = c;
    else {
      vec3 sh0 = vec3(0.26 * sgn, 0.2, 0.18);
      limbFrame(sh0, c0, s + sh0, c, o, b);
    }
  }
}
int ownerOf(vec3 p, float mat, float d) {
  vec3 q = p - vec3(cSway, cBob, 0.0);
  vec3 a = vec3(abs(q.x), q.y, q.z);
  float sgn = q.x < 0.0 ? -1.0 : 1.0;
  if (mat > 2.5) return P_BODY;
  if (mat > 0.5 && mat < 1.5) {
    vec3 cl = ssCl(cSnap);
    float arm = sdCapsule(a, vec3(0.26, 0.2, 0.18), cl, 0.045);
    vec3 cq = a - cl;
    float claw = length(cq * vec3(1.0, 1.15, 0.85)) - 0.13;
    claw = max(claw, -sdBox(cq - vec3(0.0, 0.0, 0.12), vec3(0.2, 0.02 + 0.03 * (1.0 - cSnap), 0.1)));
    if (arm < claw) return sgn < 0.0 ? P_ARML : P_ARMR;
    return sgn < 0.0 ? P_CLAWL : P_CLAWR;
  }
  if (mat > 1.5) {
    // Under side, eye stalk or a leg: the nearest leg piece if it is the nearest term.
    float legs = 1e3;
    int at = 0;
    for (int i = 0; i < 3; i++) {
      float z = -0.16 + 0.14 * float(i);
      float ph = ssPh(float(i), sgn);
      vec3 knee = vec3(0.44, 0.24 + max(ph, 0.0) * 0.06, z * 1.3);
      vec3 tip = vec3(0.56, max(ph, 0.0) * 0.07 - cBob, z * 1.6 + ph * 0.05);
      float l = min(sdCapsule(a, vec3(0.28, 0.2, z), knee, 0.035), sdTaper(a, knee, tip, 0.032, 0.015));
      if (l < legs) { legs = l; at = i; }
    }
    if (legs * 0.85 <= d + 1e-5) return (sgn < 0.0 ? P_LEGL0 : P_LEGR0) + at;
  }
  return P_BODY;
}
`,
};

/** Drop kinds (`eExtra` of the entity): what the ground item is. */
const DROP_KINDS = ['coin', 'sack', 'flask', 'gem', 'blade', 'mace', 'armor', 'ring', 'shield'] as const;

const dropRig = (kind: (typeof DROP_KINDS)[number], extra: number): Rig => ({
  name: `drop-${kind}`,
  archetype: 'drop',
  family: 'critters',
  extra,
  parts: [{ name: 'item', mats: [], voxel: 0.004 }],
  moves: 'the whole item (bob, spin about y)',
  still: '',
  glsl: `
void partFrame(int part, out vec3 o, out mat3 b) {
  o = vec3(0.0, dBob, 0.0);
  float a = uTime * 1.8 + eLook.x * 6.28;
  // q.xz = rot2(a) * q.xz: x' = c x + s z, z' = -s x + c z; the basis is its transpose.
  float c = cos(a), s = sin(a);
  b = transpose(mat3(vec3(c, 0.0, -s), vec3(0.0, 1.0, 0.0), vec3(s, 0.0, c)));
}
int ownerOf(vec3 p, float mat, float d) { return P_ITEM; }
`,
});

export const CRITTER_RIGS: readonly Rig[] = [
  SPROUTLING,
  PUFFCAP,
  BRISTLEHOG,
  WISP,
  CRAGLING,
  SHELLSNAP,
  ...DROP_KINDS.map((k, i) => dropRig(k, i)),
];
