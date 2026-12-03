// The switch between the raymarched world and the world as meshes (issue 338 P4; docs/decisions.md "The mesh world is
// one production switch"). On for everybody since 2026-12-03; `MESH_WORLD` is the one line to change it back.
import propsUrl from '../../assets/models/props.bin?url';

/** Whether a page draws the world as meshes when the device has no choice of its own. */
const MESH_WORLD = true;
/** The device's choice, kept from the last `?meshworld=1` or `?meshworld=0`. */
const KEY = 'mmo.mesh_world';

/** Whether this page draws the world as meshes: the URL's `meshworld`, kept for the next visits, else `MESH_WORLD`. */
export function meshWorldOn(query: URLSearchParams): boolean {
  const asked = query.get('meshworld');
  try {
    if (asked === '1' || asked === '0') localStorage.setItem(KEY, asked);
    const kept = localStorage.getItem(KEY);
    return kept === null ? MESH_WORLD : kept === '1';
  } catch {
    // Private mode
    return asked === null ? MESH_WORLD : asked === '1';
  }
}

/** The baked props (`pnpm bake:props`), about 0.37 MB. */
export async function loadProps(): Promise<ArrayBuffer> {
  const r = await fetch(propsUrl);
  if (!r.ok) throw new Error(`props.bin: ${r.status}`);
  return r.arrayBuffer();
}
