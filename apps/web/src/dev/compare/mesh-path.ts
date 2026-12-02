// The mesh paths' hook (issue #338). Each mesh renderer registers itself here by name (P1 the figures, P4a the terrain:
// terrain-path.ts) and the tool compares the one named by `--path=` (default: the first registered); with none the
// harness reports the mesh column as pending. A path either turns itself on in the view before the case is drawn
// (`enable`, the same frames then draw through it) or draws one prepared scene into the shared canvas (`draw`). The
// runner reads the canvas, so both paths are compared through the same read-back.
import type { CaseSpec } from './cases';

export interface MeshPath {
  /** The `--path=` name: 'figures', 'terrain'. */
  name?: string;
  /** Turns the path on in `view` before a case is drawn, and off after it; resolves once it draws. */
  enable?(view: unknown, on: boolean, spec?: CaseSpec): Promise<void>;
  /** Draws the case's scene into `canvas` (same size, camera and frozen time as the raymarched path). */
  draw?(canvas: HTMLCanvasElement, spec: CaseSpec, scene: unknown, view: unknown): void;
}

const registered = new Map<string, MeshPath>();

/** A mesh renderer's entry, behind the debug flag; null removes the path of that name. */
export function registerMeshPath(path: MeshPath | null, name = path?.name ?? 'figures'): void {
  if (path) registered.set(name, path);
  else registered.delete(name);
}

/** The mesh path of that name (default: the first registered), or null. */
export function meshPath(name?: string): MeshPath | null {
  if (name) return registered.get(name) ?? null;
  return registered.values().next().value ?? null;
}
