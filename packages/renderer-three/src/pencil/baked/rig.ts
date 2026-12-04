// How a baked creature, pet or missile moves (issue 338, phase P3). The figure SDFs of critters.js, pet-archetypes.js,
// variety-archetypes.js and missiles.js are built from terms the archetype's `entPose` moves by a few pose globals (a hop,
// a squash, a leg's swing, a wing's flap). A *rig* names the rigid pieces ("parts") of one archetype and says, in GLSL,
// where each one is under the current pose, as an affine frame: the part's mesh holds joint-local points `local`, and
// the point is at `origin + basis * local` in the figure's space. The frames are written with the archetype's own pose
// globals (`sHop`, `bBob`, ...), so the same GLSL places the parts in a vertex shader later (the drawing phase) and
// poses are identical by construction.
//
// A rig's GLSL is appended after the archetype's own GLSL (so it sees `entPose`, `entMap` and the pose globals) and
// defines two functions:
//   void partFrame(int part, out vec3 o, out mat3 b)   the part's frame under the pose entPose() has set.
//   int ownerOf(vec3 p, float mat, float d)             which part owns a point of the figure *at rest* (d = entMap(p)).
// The bake calls entPose() at rest (`ePose` zero, `uTime` 0, seed 0) and bakes each part in the frame partFrame gives
// there; `ownerOf` is only ever used by the bake. A rest frame must be a rotation (the bake checks); a pose frame may
// scale (a squash) or stretch (a limb's length). Frames are written `o`, `b` as in `p = o + b * local`.
//
// What a rig cannot follow stays at its rest shape and is listed in `still`: the bake measures how far the posed SDF is
// from the posed mesh, for a set of poses (`POSES`), so the cost of every such shortcut is a number.

export interface RigPart {
  /** The part's name (a node of the .glb) and the macro `P_<NAME>` its GLSL uses for the part's index. */
  name: string;
  /** Material ids a vertex of the part may take; empty: the SDF's own, capped by the part's dominant one. */
  mats?: readonly number[];
  /** Surface Nets grid step in figure units (default: from the part's size). */
  voxel?: number;
  /** A factor on the simplifier's error (default 1): a part whose materials change along thin triangles keeps more of them. */
  error?: number;
  /**
   * A shape the rest pose does not show (a ball the figure rolls up into, a raised row of quills): baked with the pose
   * globals the rig's `void partRest(int part)` sets after the rest pose's `entPose()`; its rest frame is taken there.
   */
  rest?: boolean;
}

export interface Rig {
  /** File name of the baked model (`apps/web/src/assets/models/<name>.glb`). */
  name: string;
  /** The archetype id in the entity pass's table (`ARCHETYPES`). */
  archetype: string;
  /** The family the bake's `--only` and the report group by. */
  family: 'critters' | 'pets' | 'missiles' | 'variety';
  /** `eExtra` of the baked look: a drop's kind, a monster's state bits (0: no guard, not burrowed). */
  extra: number;
  /** A monster's state bits its figure draws no differently: this model stands for them too. */
  ignores?: number;
  parts: readonly RigPart[];
  glsl: string;
  /** What follows the pose, in a line: reported with the numbers. */
  moves: string;
  /** What stays at its rest shape (not rigid, or not worth a part), '' when nothing. */
  still: string;
  /** Check poses of the archetype's own moves, after `POSES`. */
  poses?: readonly RigPose[];
}

/** The poses the bake checks a rig against (`ePose` = walk phase, action, action progress, move; and `uTime`). */
export interface RigPose {
  name: string;
  pose: readonly [number, number, number, number];
  time: number;
}

export const POSES: readonly RigPose[] = [
  { name: 'idle', pose: [0, 0, 0, 0], time: 1.7 },
  { name: 'walk-a', pose: [1.1, 0, 0, 1], time: 0.9 },
  { name: 'walk-b', pose: [3.9, 0, 0, 1], time: 2.3 },
  { name: 'attack', pose: [0.6, 1, 0.5, 0], time: 0.4 },
  { name: 'cast', pose: [0.6, 2, 0.5, 0], time: 1.1 },
  { name: 'hurt', pose: [0.6, 3, 0.4, 0], time: 0.7 },
  { name: 'lunge', pose: [0.6, 4, 0.5, 0], time: 0.2 },
];

/** The poses the bake checks a rig against: `POSES` and the rig's own. */
export const posesOf = (rig: Rig | null): readonly RigPose[] => (rig?.poses ? [...POSES, ...rig.poses] : POSES);

/**
 * GLSL helpers for rigs. `m*` are the matrices `M` with `M * v` = v with a pair of its components turned by
 * `rot2(a)`, as the SDF code writes it (`p.xy = rot2(a) * p.xy`): world to local when the archetype does that to a
 * point, so a frame's basis is their transpose. `swing` takes a limb from its rest direction `a0` to the direction `a1`
 * (unit vectors) and stretches it by `k` along it: the basis of a limb whose end moves.
 */
export const RIG_LIB = `
mat3 mxy(float a) { mat2 r = rot2(a); return mat3(vec3(r[0], 0.0), vec3(r[1], 0.0), vec3(0.0, 0.0, 1.0)); }
mat3 myz(float a) { mat2 r = rot2(a); return mat3(vec3(1.0, 0.0, 0.0), vec3(0.0, r[0]), vec3(0.0, r[1])); }
mat3 mzy(float a) { float c = cos(a), s = sin(a); return mat3(vec3(1.0, 0.0, 0.0), vec3(0.0, c, s), vec3(0.0, -s, c)); }
mat3 mscale(vec3 s) { return mat3(s.x, 0.0, 0.0, 0.0, s.y, 0.0, 0.0, 0.0, s.z); }
mat3 swing(vec3 a0, vec3 a1, float k) {
  vec3 v = cross(a0, a1);
  float c = dot(a0, a1);
  mat3 vx = mat3(0.0, v.z, -v.y, -v.z, 0.0, v.x, v.y, -v.x, 0.0);
  mat3 r = mat3(1.0) + vx + vx * vx / max(1.0 + c, 1e-3);
  return r * (mat3(1.0) + (k - 1.0) * outerProduct(a0, a0));
}
// A limb from \`a\` to \`b\` at rest (\`ar\`, \`br\`) and under the pose: its frame is at \`a\` and swings and stretches.
void limbFrame(vec3 ar, vec3 br, vec3 a, vec3 b, out vec3 o, out mat3 m) {
  vec3 r = br - ar, d = b - a;
  o = a;
  m = swing(normalize(r), normalize(d), length(d) / length(r));
}
`;

/** The GLSL the bake and the drawing append to the archetype's: the macros of the part indices, the helpers, the rig. */
export function rigSource(rig: Rig): string {
  const defs = rig.parts.map((p, i) => `#define P_${p.name.toUpperCase()} ${i}`).join('\n');
  return `\n${defs}\n${RIG_LIB}\n${rig.glsl}\n`;
}
