// What the removed switch between the raymarched world and the mesh one left behind (docs/decisions.md, 2026-12-03): the
// device's choice, kept from `?meshworld=0` or `1`. Nothing reads it. This file can go after the spring of 2027.

/** Clears it, once at start. */
export function clearMeshSwitch(): void {
  try {
    localStorage.removeItem('mmo.mesh_world');
  } catch {
    // Storage refused: there is no key to clear.
  }
}
