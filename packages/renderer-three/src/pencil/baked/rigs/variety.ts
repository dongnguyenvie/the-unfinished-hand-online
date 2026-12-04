// Rigs of the monster and boss figures (variety-archetypes.js). Thirty-three figures share one prelude: every figure
// is `body(xf(p))`, with `xf` a translation by the pose (`qBob`, `qLunge`, `qHurt`, `qUnder`), and its legs come from
// `legs2` / `legs4` (a capsule from a hip to a foot that swings with the walk phase). So a figure's rig is
//   body: everything that is not a leg, translated by `xf`;
//   legs: one part a leg, hip to foot as in `leg()`, swinging and stretching (`limbFrame`);
// and the figures with wings (wickmoth, midge) have a wing part each side, flapping about the shoulder.
// and the figures whose attack swings an arm (a capsule from a fixed shoulder to a hand that `qLunge` or `qCast`
// moves) have an arm part, which swings and stretches, and a hand part when the arm ends in one (a translation). Two
// bosses' heads dip with the lunge, and the lantern mother's three lights orbit her: parts too.
// The other moving bits (a pouring spout, flames, an undulating worm, the legs a few figures write out by hand instead
// of with `legs2`) are not rigid parts yet: they stay at their rest shape in the body, and the bake's posed error says
// by how much.
import type { Rig, RigPart } from '../rig';

type Legs =
  | { kind: 'legs2'; hip: readonly [number, number, number]; len: number; r: number }
  | { kind: 'legs4'; hx: number; hy: number; zf: number; zb: number; len: number; r: number };

const legs2 = (x: number, y: number, z: number, len: number, r: number): Legs => ({
  kind: 'legs2',
  hip: [x, y, z],
  len,
  r,
});

/** The legs of each figure, read from its `legs2` / `legs4` call in variety-archetypes.js (a rig the SDF disagrees with shows as a large posed error). */
const FIGURES: readonly { id: string; legs?: Legs }[] = [
  { id: 'scrawlhorn', legs: { kind: 'legs4', hx: 0.2, hy: 0.42, zf: 0.28, zb: -0.3, len: 0.42, r: 0.05 } },
  { id: 'wickmoth' },
  { id: 'needlewife' },
  { id: 'rubworm' },
  { id: 'midge' },
  { id: 'mantlet', legs: legs2(0.1, 0.45, 0.0, 0.42, 0.06) },
  { id: 'old_hog', legs: { kind: 'legs4', hx: 0.3, hy: 0.55, zf: 0.42, zb: -0.45, len: 0.5, r: 0.1 } },
  { id: 'amber_matron' },
  { id: 'hush_poser' },
  { id: 'lantern_mother' },
  { id: 'gall', legs: legs2(0.3, 0.38, 0.0, 0.38, 0.17) },
  { id: 'undermarker' },
  { id: 'thread_widow' },
  { id: 'last_frame', legs: legs2(0.26, 0.74, 0.0, 0.72, 0.12) },
  { id: 'inkwell', legs: legs2(0.35, 0.28, 0.1, 0.28, 0.12) },
  { id: 'cellar_heart', legs: legs2(0.15, 0.3, 0.0, 0.28, 0.035) },
  { id: 'varnam_shroud' },
  { id: 'pourer', legs: legs2(0.22, 0.28, 0.0, 0.28, 0.09) },
  { id: 'gilt_kite' },
  { id: 'blot_grandmother' },
  { id: 'rasp_mother' },
  { id: 'pumice_gutter', legs: legs2(0.3, 0.3, 0.0, 0.3, 0.14) },
  { id: 'study_flood' },
  { id: 'study_fire' },
  { id: 'study_grief' },
  { id: 'study_road', legs: legs2(0.14, 0.58, 0.0, 0.56, 0.065) },
  { id: 'study_pumice', legs: legs2(0.25, 0.4, 0.0, 0.38, 0.12) },
  { id: 'blot_thief', legs: legs2(0.12, 0.24, 0.0, 0.24, 0.05) },
  { id: 'draftsword', legs: legs2(0.11, 0.5, 0.0, 0.48, 0.042) },
  { id: 'draftbow', legs: legs2(0.11, 0.5, 0.0, 0.48, 0.042) },
];

/** Wings: the shoulder (in `xf` space, y before the figure's own hover shift), the flap's rest angle and rate, the material. */
const WINGS: Record<
  string,
  {
    shoulder: readonly [number, number, number];
    hover: number;
    base: number;
    amp: number;
    rate: number;
    seed: number;
    mat: number;
  }
> = {
  wickmoth: { shoulder: [0.1, 0.7, -0.02], hover: 0.3, base: 0.2, amp: 0.45, rate: 16, seed: 9, mat: 1 },
  midge: { shoulder: [0.05, 0.8, -0.02], hover: 0.12, base: 0.3, amp: 0.5, rate: 22, seed: 11, mat: 2 },
};

/**
 * An arm: a limb from a fixed shoulder `a` to a hand `hand(LUNGE, CAST)` (GLSL; the x of the right side) that the attack
 * moves, drawn by `arm` (GLSL of `M` the point, mirrored to the right side unless `sides` is 'right', `A` the shoulder and `B` the
 * hand), and optionally a `piece` that rides on the hand (`B` is where the hand is). The SDF's own terms, copied.
 */
interface Arm {
  sides: 'both' | 'right';
  a: readonly [number, number, number];
  hand: string;
  arm: string;
  piece?: string;
}

const ARMS: Record<string, Arm> = {
  last_frame: {
    sides: 'both',
    a: [0.78, 1.8, 0],
    hand: 'vec3(0.98, 1.05 + LUNGE * 1.3, 0.3 + LUNGE * 1.3 * 0.4)',
    arm: 'sdCapsule(M, A, B, 0.09)',
    piece: 'length(M - B - vec3(0.0, -0.13, 0.04)) - 0.15',
  },
  inkwell: {
    sides: 'both',
    a: [0.6, 0.9, 0.05],
    hand: 'vec3(0.98, 0.5 + 0.2 * LUNGE * 4.0, 0.5)',
    arm: 'sdCapsule(M, A, B, 0.1)',
  },
  gall: {
    sides: 'right',
    a: [0.68, 0.7, 0.1],
    hand: 'vec3(0.8, 1.45 - LUNGE * 1.6, 0.6 + LUNGE * 1.6 * 0.5)',
    arm: 'sdCapsule(M, A, B, 0.05)',
    piece: 'sdRoundBox(M - B - vec3(0.0, 0.1, 0.0), vec3(0.23, 0.17, 0.17), 0.03)',
  },
  pumice_gutter: {
    sides: 'both',
    a: [0.65, 0.75, 0.1],
    hand: 'vec3(0.9, 0.2, 0.4 + LUNGE * 1.4)',
    arm: 'sdCapsule(M, A, B, 0.16)',
  },
  study_pumice: {
    sides: 'both',
    a: [0.34, 1.0, 0.1],
    hand: 'vec3(0.5, 0.45, 0.3 + LUNGE * 1.6)',
    arm: 'sdCapsule(M, A, B, 0.09)',
  },
  varnam_shroud: {
    sides: 'both',
    a: [0.26, 1.28, 0.1],
    hand: 'vec3(0.44, 0.86, 0.44 + LUNGE)',
    arm: 'sdCapsule(M, A, B, 0.09)',
  },
  blot_grandmother: {
    sides: 'both',
    a: [0.5, 0.85, 0],
    hand: 'vec3(0.85, 0.12, 0.3 + LUNGE)',
    arm: 'sdCapsule(M, A, B, 0.1)',
  },
  study_fire: {
    sides: 'both',
    a: [0.3, 0.8, 0],
    hand: 'vec3(0.58, 1.2 + LUNGE, 0.15)',
    arm: 'sdTaper(M, A, B, 0.1, 0.0)',
  },
};

/** A head that dips with the lunge: it moves down by `dip` (GLSL of `qLunge`) with all that hangs on it; `sdf` is its terms (rest pose; `M` the mirrored point). */
interface Head {
  dip: string;
  sdf: string;
}

const HEADS: Record<string, Head> = {
  scrawlhorn: {
    dip: '0.4 * qLunge',
    sdf: `min(min(sdEllipsoid(M - vec3(0.0, 0.68, 0.58), vec3(0.17, 0.17, 0.23)),
      min(sdTaper(M, vec3(0.1, 0.78, 0.54), vec3(0.34, 0.88, 0.66), 0.06, 0.035), sdCapsule(M, vec3(0.34, 0.88, 0.66), vec3(0.3, 1.1, 0.84), 0.03))),
      eyes(vec3(q.x, M.yz), vec3(0.0, 0.72, 0.75), 0.09, 0.028))`,
  },
  old_hog: {
    dip: '0.3 * qLunge',
    sdf: `min(min(sdEllipsoid(M - vec3(0.0, 0.78, 0.74), vec3(0.3, 0.28, 0.36)), sdEllipsoid(M - vec3(0.0, 0.7, 1.06), vec3(0.15, 0.12, 0.14))),
      min(min(sdCapsule(M, vec3(0.14, 0.64, 1.02), vec3(0.26, 0.54, 1.26), 0.045), sdCapsule(M, vec3(0.26, 0.54, 1.26), vec3(0.3, 0.78, 1.32), 0.032)),
      min(sdConeUp(M - vec3(0.2, 0.98, 0.64), 0.1, 0.22), eyes(vec3(q.x, M.yz), vec3(0.0, 0.86, 1.02), 0.12, 0.035))))`,
  },
};

/** Lights that orbit (lantern_mother): radius, height and bob, rate, count; each a sphere of `r`. */
const ORBS: Record<string, { n: number; r: number }> = { lantern_mother: { n: 3, r: 0.07 } };

const f = (n: number): string => (Number.isInteger(n) ? `${n}.0` : String(n));

const legPartNames = (legs: Legs): string[] =>
  legs.kind === 'legs2' ? ['legL', 'legR'] : ['legFL', 'legFR', 'legBL', 'legBR'];

function legGlsl(legs: Legs): string {
  const n = legs.kind === 'legs2' ? 2 : 4;
  const hip =
    legs.kind === 'legs2'
      ? `return vec3((k == 0 ? -1.0 : 1.0) * ${f(legs.hip[0])}, ${f(legs.hip[1])}, ${f(legs.hip[2])});`
      : `return vec3((k % 2 == 0 ? -1.0 : 1.0) * ${f(legs.hx)}, ${f(legs.hy)}, k < 2 ? ${f(legs.zf)} : ${f(legs.zb)});`;
  const phase =
    legs.kind === 'legs2' ? 'return k == 0 ? PI : 0.0;' : 'return (k % 2 == 0 ? PI : 0.0) + (k < 2 ? 0.0 : PI);';
  return `
#define VX_LEGS ${n}
vec3 vxHip(int k) { ${hip} }
float vxPhase(int k) { ${phase} }
// leg() of the prelude, for the pose \`ep\` (ePose).
vec3 vxFoot(int k, vec4 ep) {
  float a = ep.x + vxPhase(k);
  vec3 foot = vxHip(k) + vec3(0.0, -${f(legs.len)} + max(cos(a), 0.0) * ep.w * 0.1, sin(a) * ep.w * 0.16);
  foot.y = max(foot.y, ${f(legs.r)} * 0.8);
  return foot;
}
`;
}

/** What one rig is made of: its parts and the GLSL of each section, joined into the rig's source. */
function build(id: string, legs: Legs | undefined): Rig {
  const wing = WINGS[id];
  const arm = ARMS[id];
  const head = HEADS[id];
  const orbs = ORBS[id];
  const parts: RigPart[] = [{ name: 'body' }];
  let decl = '';
  let frame = '';
  let owner = '';
  const moves = ['the body (bob, lunge, hurt recoil)'];
  if (legs) {
    const names = legPartNames(legs);
    const first = parts.length;
    for (const name of names) parts.push({ name });
    decl += legGlsl(legs);
    frame += `  if (part >= ${first} && part < ${first + names.length}) {
    int k = part - ${first};
    limbFrame(vxHip(k), vxFoot(k, vec4(0.0)), vxHip(k) + off, vxFoot(k, ePose) + off, o, b);
    return;
  }
`;
    owner += `  for (int k = 0; k < VX_LEGS; k++) {
    float l = sdCapsule(q, vxHip(k), vxFoot(k, ePose), ${f(legs.r)});
    if (l < best) { best = l; at = ${first} + k; }
  }
`;
    moves.push('legs (hip to foot swing and stretch)');
  }
  if (arm) {
    const both = arm.sides === 'both';
    const names = both ? ['armL', 'armR'] : ['arm'];
    const armAt = parts.length;
    for (const name of names) parts.push({ name });
    let handAt = -1;
    if (arm.piece) {
      handAt = parts.length;
      for (const name of both ? ['handL', 'handR'] : ['hand']) parts.push({ name });
    }
    const hand = arm.hand.replace(/LUNGE/g, 'lng').replace(/CAST/g, 'cst');
    decl += `
vec3 vxArmA(float s) { return vec3(s * ${f(arm.a[0])}, ${f(arm.a[1])}, ${f(arm.a[2])}); }
vec3 vxArmB(float s, float lng, float cst) { vec3 h = ${hand}; return vec3(s * h.x, h.y, h.z); }
`;
    frame += `  if (part >= ${armAt} && part < ${armAt + names.length}) {
    float s = ${both ? `part == ${armAt} ? -1.0 : 1.0` : '1.0'};
    limbFrame(vxArmA(s), vxArmB(s, 0.0, 0.0), vxArmA(s) + off, vxArmB(s, qLunge, qCast) + off, o, b);
    return;
  }
`;
    if (arm.piece)
      frame += `  if (part >= ${handAt} && part < ${handAt + names.length}) {
    float s = ${both ? `part == ${handAt} ? -1.0 : 1.0` : '1.0'};
    o = vxArmB(s, qLunge, qCast) + off;
    return;
  }
`;
    const armSide = both
      ? `float s = q.x < 0.0 ? -1.0 : 1.0; vec3 M = vec3(abs(q.x), q.yz);`
      : 'float s = 1.0; vec3 M = q;';
    const expand = (sdf: string): string => sdf.replace(/\bA\b/g, 'A').replace(/\bB\b/g, 'B');
    owner += `  {
    ${armSide}
    vec3 A = vxArmA(1.0), B = vxArmB(1.0, qLunge, qCast);
    float t = ${expand(arm.arm)};
    if (t < best) { best = t; at = ${armAt}${both ? ' + (s < 0.0 ? 0 : 1)' : ''}; }
${
  arm.piece
    ? `    t = ${expand(arm.piece)};
    if (t < best) { best = t; at = ${handAt}${both ? ' + (s < 0.0 ? 0 : 1)' : ''}; }
`
    : ''
}  }
`;
    moves.push(arm.piece ? 'arms (swing to the attack) and hands (carried by the arm)' : 'arms (swing to the attack)');
  }
  if (head) {
    const at = parts.length;
    parts.push({ name: 'head' });
    frame += `  if (part == ${at}) { o = off + vec3(0.0, -(${head.dip}), 0.0); return; }
`;
    owner += `  {
    vec3 M = vec3(abs(q.x), q.yz);
    float t = ${head.sdf};
    if (t < best) { best = t; at = ${at}; }
  }
`;
    moves.push('head (dips with the lunge)');
  }
  if (orbs) {
    const at = parts.length;
    for (let k = 0; k < orbs.n; k++) parts.push({ name: `orb${k}` });
    decl += `
vec3 vxOrb(int k) { float a = uTime * 0.9 + float(k) * 2.094; return vec3(0.58 * cos(a), 1.15 + 0.1 * sin(a * 2.0), 0.58 * sin(a)); }
`;
    frame += `  if (part >= ${at} && part < ${at + orbs.n}) { o = off + vxOrb(part - ${at}); return; }
`;
    owner += `  for (int k = 0; k < ${orbs.n}; k++) {
    float t = length(q - vxOrb(k)) - ${f(orbs.r)};
    if (t < best) { best = t; at = ${at} + k; }
  }
`;
    moves.push('the orbiting lights');
  }
  if (wing) {
    const at = parts.length;
    parts.push({ name: 'wingL', voxel: 0.004 }, { name: 'wingR', voxel: 0.004 });
    decl += `
float vxFlap() { return ${f(wing.base)} + ${f(wing.amp)} * sin(uTime * ${f(wing.rate)} + eLook.x * ${f(wing.seed)}); }
vec3 vxShoulder(float side) { return vec3(${f(wing.shoulder[0])} * side, ${f(wing.shoulder[1])} + ${f(wing.hover)} * (1.0 - qUnder), ${f(wing.shoulder[2])}); }
`;
    frame += `  if (part == ${at} || part == ${at + 1}) {
    float side = part == ${at} ? -1.0 : 1.0;
    o = off + vxShoulder(side);
    b = transpose(mxy(vxFlap()));
    if (part == ${at}) b = mscale(vec3(-1.0, 1.0, 1.0)) * b * mscale(vec3(-1.0, 1.0, 1.0));
    return;
  }
`;
    owner = `  if (abs(mat - ${f(wing.mat)}) < 0.5) return p.x < 0.0 ? ${at} : ${at + 1};
${owner}`;
    moves.push('wings (flap about the shoulder)');
  }
  const glsl = `
vec3 vxOffset() { return vec3(0.0, qBob - qUnder * uBound.x * 1.15, qLunge - qHurt * 0.07); }
${decl}
void partFrame(int part, out vec3 o, out mat3 b) {
  b = mat3(1.0);
  vec3 off = vxOffset();
  if (part == P_BODY) { o = off; return; }
${frame}  o = off;
}
int ownerOf(vec3 p, float mat, float d) {
  vec3 q = p - vxOffset();
  float best = 1e3;
  int at = P_BODY;
${owner}  return best * 0.9 <= d + 1e-5 ? at : P_BODY;
}
`;
  // Wings own their material before anything else (they are flat and overlap nothing); the rest: the nearest term.
  return {
    name: id,
    archetype: id,
    family: 'variety',
    extra: 0,
    parts,
    moves: moves.join(', '),
    still:
      'arms, tails, flames, drips, the pouring spout and the other bits an action or the clock moves, that have no part, stay at their rest shape in the body; a raised guard (eExtra bit 1) is in a second model only for the figures of GUARDS below, the burrow mound (bit 2) in none',
    glsl,
  };
}

/**
 * The figures that raise a guard and are drawn as meshes (creatures.ts RAYMARCHED_ONLY has the others, and the two that
 * burrow): each has a second model, baked with the guard up (`eExtra` 1), which differs from the first in its shape
 * only. `pnpm bake:creatures --only=mantlet-guard,hush_poser-guard,gall-guard`.
 */
const GUARDS = ['mantlet', 'hush_poser', 'gall'] as const;

export const VARIETY_RIGS: readonly Rig[] = [
  ...FIGURES.map((fig) => build(fig.id, fig.legs)),
  ...GUARDS.map((id): Rig => {
    const base = build(id, FIGURES.find((fig) => fig.id === id)?.legs);
    return { ...base, name: `${id}-guard`, extra: 1 };
  }),
];
