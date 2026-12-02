// The mesh path's hook (issue #338). P1 registers the mesh renderer here; until then the harness finds nothing and
// reports the mesh column as pending. A path draws one prepared scene into the shared canvas and returns nothing: the
// runner reads the canvas, so both paths are compared through the same read-back.
import type { CaseSpec } from './cases';

export interface MeshPath {
  /** Draws the case's scene into `canvas` (same size, camera and frozen time as the raymarched path). */
  draw(canvas: HTMLCanvasElement, spec: CaseSpec, scene: unknown, view: unknown): void;
}

let registered: MeshPath | null = null;

/** P1's entry: the mesh renderer registers itself behind the debug flag. */
export function registerMeshPath(path: MeshPath | null): void {
  registered = path;
}

/** The mesh path, or null until one is registered. */
export function meshPath(): MeshPath | null {
  return registered;
}
