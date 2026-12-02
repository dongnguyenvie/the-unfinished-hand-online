// The humanoid's parts for the look bake (issue 338, phase P2 part 1). Data and GLSL text only, no DOM: the page
// (apps/web/src/dev/bake-humanoid.ts) compiles it into the bake shader, the tool (tools/bake-humanoid.mjs) reads it.
//
// A part is a rigid mesh hung on one SKELETON joint. Look variants (kit, hair style, cloak, helm, gear flags) are
// separate parts, never one mesh per combination; `packages/renderer-three/src/pencil/baked/humanoid-looks.ts` says
// which parts a look wears. Parts are cut out of the figure's own `entMap` (vendor/gfx/archetypes/humanoid.js, not a
// copy) by three means, so a part does not depend on the variants of the others:
//   - `cfg`: the entMap configuration it is evaluated in: kit (`eExtra`), `eSpare` and a mask of the materials the
//     evaluation keeps (the bake shader switches the others off). Hair is baked with the mask {hair}, a cloak with
//     {cloak}, a kit's props with {accent, metal, wood, ...}: each is then the part's own solid, which may overlap
//     the body (the union draws what the SDF's min draws).
//   - `sub`: a second configuration whose solid is cut away (`max(a, -b)`), to take one prop out of a material shared
//     with others (the Glossator's quill from the strap and satchel, both wood).
//   - `own`: where the part is, a GLSL condition over the rest-pose point `p` and its material `mat`. The body's parts
//     partition the figure exclusively (a point belongs to its nearest term, as in P0b); a prop that spans two joints
//     is cut in two with an overlap, so each half hangs on its own joint.
// Where a part's solid is cut by `own` (or by what another body part owns) the field is a small positive sentinel and
// the surface closes with a cap inside the figure.

/** The materials of `entMap` (humanoid.js): the bits of a configuration's mask. */
export const MAT = {
  skin: 0, // the head sphere and the hands
  hair: 1,
  tunic: 2,
  legs: 3,
  boots: 4,
  accent: 5,
  metal: 6,
  wood: 7,
  glow: 8,
  shield: 9,
  cloak: 10,
  ink: 11,
} as const;

const mask = (...ids: number[]): number => ids.reduce((a, i) => a | (1 << i), 0);

/** `eSpare` units (humanoid.js header): gear flags 1, 2, 4; 64 geared; 128 helm; 16384 hair style; 131072 cloak. */
export const SPARE = { geared: 64, helm: 128, hair: 16384, cloak: 131072 } as const;

export type SetName = 'body' | 'hair' | 'kits' | 'cloaks';
export const SETS: readonly SetName[] = ['body', 'hair', 'kits', 'cloaks'];

export interface Config {
  /** `eExtra`: the humanoid kit. */
  kit: number;
  /** `eSpare`. */
  spare: number;
  /** Materials kept (bits of `MAT`). */
  mask: number;
}

export interface PartDef {
  /** Node name of the part, and the key of the look table. */
  name: string;
  set: SetName;
  /** The SKELETON joint the part hangs from, and the one its y axis points to ('' for the figure's axes). */
  joint: string;
  aim: string;
  /** The materials a vertex may take (the first is a cap's). */
  mats: number[];
  /** -1 left, 1 right, 0 middle. */
  limb: number;
  /** Grid step in figure units. */
  voxel: number;
  cfg: Config;
  sub?: Config;
  /** GLSL condition over `p` and `mat` (default: everywhere). */
  own?: string;
  /** Tap distance of the gradient (default 6 mm): thin parts want less. */
  eps?: number;
  /** Vertex `cord` 1: a bowstring (the vertex shader stretches it to the drawing hand, gear/mesh.ts). */
  cord?: boolean;
  /**
   * A part baked whole: its own SDF term (GLSL over `p`), not cut where another part covers it at rest. The legs:
   * entMap joins them to the boots and the skirt by a plain min, so whole legs drawn through the depth test are that
   * union in any pose (a stride lifts the leg's axis, which ends 6 cm above the foot, out of the boot's shaft). P1
   * found the gap (bake-models.ts `wholeOf`).
   */
  whole?: string;
}

// ---- body: the figure without its variants ----

// The body's exclusive owners (GLSL `bodyOwner`).
const B = {
  head: 0,
  chest: 1,
  hip: 2,
  armL: 3,
  armR: 4,
  handL: 5,
  handR: 6,
  legL: 7,
  legR: 8,
  footL: 9,
  footR: 10,
} as const;
type BodyPart = keyof typeof B;

const BODY_MASK = mask(MAT.skin, MAT.tunic, MAT.legs, MAT.boots);
// Three body configurations: kit 0 (a short skirt, short boots), kit 2 (a robe) and kit 3 (tall boots). Parts the
// kits do not change (head, chest, arms, hands) are baked once; a robe has its own hip and the tall boots their own
// legs and feet. The short legs and feet serve the robe too: what shows of them under a robe also shows without it.
const SHORT = { kit: 0, spare: 0, mask: BODY_MASK };
const ROBED = { kit: 2, spare: 0, mask: BODY_MASK };
const TALL = { kit: 3, spare: 0, mask: BODY_MASK };

const body = (
  name: string,
  logical: BodyPart,
  joint: string,
  aim: string,
  mats: number[],
  limb: number,
  voxel: number,
  cfg: Config = SHORT,
): PartDef => ({
  name,
  set: 'body',
  joint,
  aim,
  mats,
  limb,
  voxel,
  cfg,
  own: `bodyOwner(p, mat) == ${B[logical]}`,
});

const wholeLeg = (side: number): string =>
  `sdTaper(p, kneeOf(${side}.0), ${side < 0 ? 'hFootL' : 'hFootR'} + vec3(0.0, 0.06, 0.0), 0.07, 0.056)`;
const leg = (name: string, logical: BodyPart, side: number, cfg?: Config): PartDef => ({
  ...body(
    name,
    logical,
    side < 0 ? 'kneeL' : 'kneeR',
    side < 0 ? 'hFootL+0.06y' : 'hFootR+0.06y',
    [3],
    side,
    0.006,
    cfg,
  ),
  whole: wholeLeg(side),
});

const BODY: PartDef[] = [
  body('head', 'head', 'hHead', '', [0], 0, 0.01),
  body('chest', 'chest', 'hChest', '', [2, 5], 0, 0.008),
  body('hip', 'hip', 'hHip', '', [2], 0, 0.008),
  body('hipRobe', 'hip', 'hHip', '', [2], 0, 0.008, ROBED),
  body('armL', 'armL', 'shoulderL', 'hHandL', [2], -1, 0.006),
  body('armR', 'armR', 'shoulderR', 'hHandR', [2], 1, 0.006),
  body('handL', 'handL', 'hHandL', '', [0], -1, 0.006),
  body('handR', 'handR', 'hHandR', '', [0], 1, 0.006),
  leg('legL', 'legL', -1),
  leg('legR', 'legR', 1),
  body('footL', 'footL', 'hFootL', 'kneeL', [4], -1, 0.006),
  body('footR', 'footR', 'hFootR', 'kneeR', [4], 1, 0.006),
  leg('legTallL', 'legL', -1, TALL),
  leg('legTallR', 'legR', 1, TALL),
  body('footTallL', 'footL', 'hFootL', 'kneeL', [4], -1, 0.006, TALL),
  body('footTallR', 'footR', 'hFootR', 'kneeR', [4], 1, 0.006, TALL),
];

// ---- hair: the eight styles, each a solid of its own over the head ----

const hairPart = (name: string, kit: number, style: number, helm = false): PartDef => ({
  name,
  set: 'hair',
  joint: 'hHead',
  aim: '',
  mats: [1],
  limb: 0,
  voxel: 0.01,
  cfg: { kit, spare: style * SPARE.hair + (helm ? SPARE.helm : 0), mask: mask(MAT.hair) },
});

// Style 0's tuft is left off for the Glossator's flat cap (kit 5 without a helm) and its ponytail is kit 0's own;
// style 3's knot is tucked away under a helm. Kit 1 stands for every kit that adds nothing to the hair.
const HAIR: PartDef[] = [
  hairPart('hair0', 1, 0),
  hairPart('hair0Tail', 0, 0),
  hairPart('hair0Bare', 5, 0),
  hairPart('hair1', 1, 1),
  hairPart('hair2', 1, 2),
  hairPart('hair3', 1, 3),
  hairPart('hair3Helm', 1, 3, true),
  hairPart('hair4', 1, 4),
  hairPart('hair5', 1, 5),
  hairPart('hair6', 1, 6),
  hairPart('hair7', 1, 7),
];

// ---- cloaks: a thin sheet from the shoulders, sheared to the pose by the vertex shader ----

const cloakPart = (name: string, cut: number, robed: boolean): PartDef => ({
  name,
  set: 'cloaks',
  joint: 'hChest',
  aim: '',
  mats: [10],
  limb: 0,
  voxel: 0.005,
  // The back offset of the long cuts depends on the robe (humanoid.js `cloakHem`).
  cfg: { kit: robed ? 2 : 0, spare: cut * SPARE.cloak, mask: mask(MAT.cloak) },
});

const CLOAKS: PartDef[] = [
  cloakPart('cloak1', 1, false),
  cloakPart('cloak2', 2, false),
  cloakPart('cloak3', 3, false),
  cloakPart('cloak4', 4, false),
  cloakPart('cloak2Robe', 2, true),
  cloakPart('cloak3Robe', 3, true),
  cloakPart('cloak4Robe', 4, true),
];

// ---- kits: the props and head gear of each kit ----

const prop = (
  name: string,
  joint: string,
  aim: string,
  mats: number[],
  limb: number,
  voxel: number,
  cfg: Config,
  extra: Partial<PartDef> = {},
): PartDef => ({ name, set: 'kits', joint, aim, mats, limb, voxel, cfg, ...extra });

const cfg = (kit: number, spare: number, ...mats: number[]): Config => ({ kit, spare, mask: mask(...mats) });
const { accent, metal, wood, glow, shield, ink } = MAT;

// A strap runs from the chest to the hip: its upper half hangs on the chest, the lower half with the bag on the hip,
// the halves overlapping where both are the same strap.
const STRAP_UP = 'p.y > hHip.y + 0.16';
const STRAP_LOW = 'p.y < hHip.y + 0.24';
// Head gear that blends into a mantle (smin): the hood is the blend above this plane, the mantle is its own part.
// The blend with the mantle reaches down to the chest, so the plane is there.
const HOOD = 'p.y > hChest.y - 0.02';

const KITS: PartDef[] = [
  // Kit 0, the Warden: a scarf (neck ring and trailing tail), the sword (one hand and two hands) and the shield.
  prop('k0Scarf', 'hChest', '', [5], 0, 0.006, cfg(0, SPARE.geared, accent)),
  prop('k0Blade', 'hHandR', 'hBlade', [6, 7], 1, 0.004, cfg(0, 0, metal, wood)),
  prop('k0Blade2', 'hHandR', 'hBlade', [6, 7], 1, 0.004, cfg(0, 2, metal, wood)),
  prop('k0Shield', 'hHandL', '', [9], -1, 0.008, cfg(0, 1, shield)),
  // Kit 1, townsfolk: a brimmed hat or a small cap (head), an apron (chest). Flags 1 bare head, 2 cap, 4 no apron.
  prop('k1Hat', 'hHead', '', [5], 0, 0.008, cfg(1, 4, accent)),
  prop('k1Cap', 'hHead', '', [5], 0, 0.008, cfg(1, 4 + 2, accent)),
  prop('k1Apron', 'hChest', '', [5], 0, 0.008, cfg(1, 1, accent)),
  // Kit 2, the Emberwright: hood (head) and mantle (chest), a staff with its glow (flag 1: none).
  prop('k2Hood', 'hHead', '', [5], 0, 0.008, cfg(2, 0, accent), { own: HOOD }),
  prop('k2Mantle', 'hChest', '', [5], 0, 0.008, cfg(2, SPARE.helm, accent)),
  prop('k2Staff', 'hHandR', '', [7, 8], 1, 0.005, cfg(2, 0, wood, glow)),
  // Kits 3 and 4, the Strider: a hood and cowl, a bow with its string, or a dagger (flag 4).
  prop('k3Hood', 'hHead', '', [5], 0, 0.008, cfg(3, 0, accent), { own: HOOD }),
  prop('k3Cowl', 'hChest', '', [5], 0, 0.008, cfg(3, SPARE.helm, accent)),
  prop('k3Bow', 'hHandL', '', [7], -1, 0.005, cfg(3, 0, wood)),
  prop('k3String', 'hHandL', '', [6], -1, 0.0025, cfg(3, 0, metal), { eps: 0.002, cord: true }),
  prop('k3Dagger', 'hHandR', 'hBlade', [6, 7], 1, 0.004, cfg(3, 4, metal, wood)),
  // Kit 5, the Glossator: a scribe's cap with its feather, a strap and a satchel, a quill, an ink pot.
  prop('k5Cap', 'hHead', '', [5, 6], 0, 0.006, cfg(5, SPARE.geared, accent, metal)),
  prop('k5Strap', 'hChest', '', [7], 0, 0.005, cfg(5, SPARE.geared, wood), { own: STRAP_UP }),
  prop('k5HipBag', 'hHip', '', [7], 0, 0.005, cfg(5, SPARE.geared, wood), { own: STRAP_LOW }),
  prop('k5Quill', 'hHandR', 'hBlade', [7, 5, 6, 11], 1, 0.004, cfg(5, 0, accent, metal, wood, ink), {
    sub: cfg(5, SPARE.geared, accent, metal, wood),
    own: 'p.x > hHip.x + 0.08',
  }),
  prop('k5Pot', 'hHip', '', [11, 7], 0, 0.004, cfg(5, 0, accent, metal, wood, ink), {
    sub: cfg(5, SPARE.geared, accent, metal, wood),
    own: 'p.x < hHip.x - 0.1',
  }),
  // Kit 6, the Tamer: a brimmed hat with a quill, the same strap and a satchel, a handle with its lash.
  prop('k6Hat', 'hHead', '', [5, 6], 0, 0.006, cfg(6, SPARE.geared, accent, metal)),
  prop('k6Strap', 'hChest', '', [7], 0, 0.005, cfg(6, SPARE.geared, wood), { own: STRAP_UP }),
  prop('k6HipBag', 'hHip', '', [7], 0, 0.005, cfg(6, SPARE.geared, wood), { own: STRAP_LOW }),
  prop('k6Lash', 'hHandR', 'hBlade', [7], 1, 0.004, cfg(6, 0, wood), { sub: cfg(6, SPARE.geared, wood) }),
];

export const PARTS: PartDef[] = [...BODY, ...HAIR, ...CLOAKS, ...KITS];

/** The SDF's global point-of-view on each joint, in GLSL (the bake shader's `partFrame`). */
const JOINT: Record<string, string> = {
  hHead: 'hHead',
  hChest: 'hChest',
  hHip: 'hHip',
  hHandL: 'hHandL',
  hHandR: 'hHandR',
  hFootL: 'hFootL',
  hFootR: 'hFootR',
  kneeL: 'kneeOf(-1.0)',
  kneeR: 'kneeOf(1.0)',
  shoulderL: 'shoulderOf(-1.0)',
  shoulderR: 'shoulderOf(1.0)',
};

function aimGlsl(aim: string): string {
  if (aim === 'hBlade') return 'hBlade';
  const m = /^(\w+)\+([\d.]+)y$/.exec(aim);
  const joint = m ? m[1]! : aim;
  const at = JOINT[joint];
  if (!at) throw new Error(`unknown aim joint ${aim}`);
  return m ? `${at} + vec3(0.0, ${m[2]}, 0.0)` : at;
}

/** The GLSL half of the part table: `partFrame`, `owns` and the body's exclusive `bodyOwner`. */
export function partsGlsl(): string {
  const frames = PARTS.map((p, i) => {
    const at = JOINT[p.joint];
    if (!at) throw new Error(`unknown joint ${p.joint}`);
    return p.aim
      ? `  ${i ? 'else ' : ''}if (part == ${i}) { o = ${at}; b = aimFrame(${aimGlsl(p.aim)} ${p.aim === 'hBlade' ? '' : `- o`}); }`
      : `  ${i ? 'else ' : ''}if (part == ${i}) { o = ${at}; }`;
  }).join('\n');
  const owns = PARTS.map((p, i) => `  if (part == ${i}) return ${p.own ?? 'true'};`).join('\n');
  const wholes = PARTS.map((p, i) => (p.whole ? `  if (part == ${i}) return ${p.whole};` : ''))
    .filter(Boolean)
    .join('\n');
  return `
// The bake's split of the humanoid into parts (apps/web/src/dev/bake/humanoid-parts.ts).
mat3 aimFrame(vec3 dir) {
  vec3 y = normalize(dir);
  vec3 x = cross(y, vec3(0.0, 0.0, 1.0));
  x = length(x) < 1e-4 ? vec3(1.0, 0.0, 0.0) : normalize(x);
  return mat3(x, y, normalize(cross(x, y)));
}
vec3 shoulderOf(float side) { return hChest + vec3(0.17 * side, 0.05, 0.0); }
void partFrame(int part, out vec3 o, out mat3 b) {
  b = mat3(1.0);
  o = vec3(0.0);
${frames}
}
// The body's owners (B): a point of the figure belongs to its nearest term (humanoid.js entMap), the tunic split into
// chest, hip and the two sleeves, the skin into head and hands, the legs and boots by side.
int bodyOwner(vec3 p, float mat) {
  int m = int(mat + 0.5);
  if (m == 0) return length(p - hHead) < 0.5 ? ${B.head} : p.x < 0.0 ? ${B.handL} : ${B.handR};
  if (m == 2) {
    // The tunic: entMap's min of the body (torso and skirt) and the two sleeves, the body cut at the belt.
    float torso = sdTaper(p, hHip + vec3(0.0, 0.1, 0.0), hChest + vec3(0.0, 0.04, 0.0), 0.162, 0.15);
    float hemTop = hHip.y + 0.06, hemBot = hemY(), hh = (hemTop - hemBot) * 0.5;
    vec3 sp = p - vec3(hHip.x, hemBot + hh, hHip.z);
    float skirt = smin(torso, sdFrustum(sp, hh, robed() ? 0.24 : 0.19, 0.152) - 0.012, 0.04);
    float sl = sdTaper(p, shoulderOf(-1.0), hHandL, 0.068, 0.055);
    float sr = sdTaper(p, shoulderOf(1.0), hHandR, 0.068, 0.055);
    if (sl < skirt && sl <= sr) return ${B.armL};
    if (sr < skirt) return ${B.armR};
    return p.y > hHip.y + 0.1 ? ${B.chest} : ${B.hip};
  }
  if (m == 3) return p.x < 0.0 ? ${B.legL} : ${B.legR};
  if (m == 4) return p.x < 0.0 ? ${B.footL} : ${B.footR};
  return ${B.chest};
}
bool owns(int part, vec3 p, float mat) {
${owns}
  return true;
}
// A part baked whole (PartDef.whole): its own term; 1e9 for a part that is cut.
float wholeOf(int part, vec3 p) {
${wholes}
  return 1e9;
}
`;
}
