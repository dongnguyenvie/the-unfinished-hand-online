// The humanoid's rigid parts (issue 338) and where each one sits: one source for the bake (apps/web/src/dev/
// bake-models.ts, which voxelizes each part in its joint frame at rest) and the mesh figure pass (figure-pass.ts, which
// puts each part in its joint frame of the pose drawn). Both run `partFrame` after SKELETON's `basePose`, so the parts
// follow the very joints the raymarched figure and the worn gear do.

/**
 * The parts of the humanoid, in part id order. `joint` is the SKELETON joint the part hangs from, `aim` the joint its
 * y axis points to (none: the figure's axes), `mats` its entMap materials (the first one for a cap), `limb` -1 left,
 * 1 right, 0 middle (gear/mesh.ts), `voxel` the bake's grid step in figure units.
 */
export const PARTS = [
  { name: 'head', joint: 'hHead', aim: '', mats: [0, 1], limb: 0, voxel: 0.01 },
  { name: 'chest', joint: 'hChest', aim: '', mats: [2, 5], limb: 0, voxel: 0.008 },
  { name: 'hip', joint: 'hHip', aim: '', mats: [2], limb: 0, voxel: 0.008 },
  { name: 'armL', joint: 'shoulderL', aim: 'hHandL', mats: [2], limb: -1, voxel: 0.006 },
  { name: 'armR', joint: 'shoulderR', aim: 'hHandR', mats: [2], limb: 1, voxel: 0.006 },
  { name: 'handL', joint: 'hHandL', aim: '', mats: [0], limb: -1, voxel: 0.006 },
  { name: 'handR', joint: 'hHandR', aim: '', mats: [0], limb: 1, voxel: 0.006 },
  { name: 'legL', joint: 'kneeL', aim: 'hFootL+0.06y', mats: [3], limb: -1, voxel: 0.006 },
  { name: 'legR', joint: 'kneeR', aim: 'hFootR+0.06y', mats: [3], limb: 1, voxel: 0.006 },
  { name: 'footL', joint: 'hFootL', aim: 'kneeL', mats: [4], limb: -1, voxel: 0.006 },
  { name: 'footR', joint: 'hFootR', aim: 'kneeR', mats: [4], limb: 1, voxel: 0.006 },
  { name: 'blade', joint: 'hHandR', aim: 'hBlade', mats: [6, 7], limb: 1, voxel: 0.004 },
] as const;

export type PartName = (typeof PARTS)[number]['name'];

/** A part's id (its index in `PARTS`). */
export const partId = (name: PartName): number => PARTS.findIndex((p) => p.name === name);

/**
 * GLSL after SKELETON: `partFrame(part, origin, basis)`, the part's joint frame in figure space for the pose
 * `basePose()` last set, and `shoulderOf(side)` (where entMap's sleeves start).
 */
export const PART_FRAME_GLSL = `
// The joint frames of the humanoid's parts (packages/renderer-three/src/pencil/baked/parts.ts).
mat3 aimFrame(vec3 dir) {
  vec3 y = normalize(dir);
  vec3 x = cross(y, vec3(0.0, 0.0, 1.0));
  x = length(x) < 1e-4 ? vec3(1.0, 0.0, 0.0) : normalize(x);
  return mat3(x, y, normalize(cross(x, y)));
}
vec3 shoulderOf(float side) { return hChest + vec3(0.17 * side, 0.05, 0.0); }
void partFrame(int part, out vec3 o, out mat3 b) {
  b = mat3(1.0);
  if (part == ${partId('head')}) o = hHead;
  else if (part == ${partId('chest')}) o = hChest;
  else if (part == ${partId('hip')}) o = hHip;
  else if (part == ${partId('armL')}) { o = shoulderOf(-1.0); b = aimFrame(hHandL - o); }
  else if (part == ${partId('armR')}) { o = shoulderOf(1.0); b = aimFrame(hHandR - o); }
  else if (part == ${partId('handL')}) o = hHandL;
  else if (part == ${partId('handR')}) o = hHandR;
  else if (part == ${partId('legL')}) { o = kneeOf(-1.0); b = aimFrame(hFootL + vec3(0.0, 0.06, 0.0) - o); }
  else if (part == ${partId('legR')}) { o = kneeOf(1.0); b = aimFrame(hFootR + vec3(0.0, 0.06, 0.0) - o); }
  else if (part == ${partId('footL')}) { o = hFootL; b = aimFrame(kneeOf(-1.0) - o); }
  else if (part == ${partId('footR')}) { o = hFootR; b = aimFrame(kneeOf(1.0) - o); }
  else { o = hHandR; b = aimFrame(hBlade); }
}
`;
