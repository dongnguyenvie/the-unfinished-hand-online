// The switch between the raymarched figures and the figures as meshes (issue 338; docs/decisions.md "The figures as
// meshes are on for everybody"). On since 2026-12-03; `?meshfigs=0` goes back on one device, and `MESH_FIGURES` is the one
// line that goes back for all. Whatever it says, a figure drawn only as meshes loads its model where it is shown
// (packages/renderer-three/src/pencil/mesh-figures.ts).
//
// The baked models are files of the build (`pnpm bake:humanoid`, `pnpm bake:creatures`), fetched only when a figure asks
// for its own: 2.7 MB brotli for every one (4.5 MB raw), 0.80 to 1.11 MB for a zone, the hero alone 0.42 MB of it
// (docs/performance.md "Figures as meshes: cost").

/** Whether a page draws the figures as meshes when the device has no choice of its own. */
const MESH_FIGURES = true;
/** The device's choice, kept from the last `?meshfigs=1` or `?meshfigs=0`. */
const KEY = 'mmo.mesh_figures';

/** Whether this page draws the figures as meshes: the URL's `meshfigs`, kept for the next visits, else `MESH_FIGURES`. */
export function meshFiguresOn(query: URLSearchParams): boolean {
  const asked = query.get('meshfigs');
  try {
    if (asked === '1' || asked === '0') localStorage.setItem(KEY, asked);
    const kept = localStorage.getItem(KEY);
    return kept === null ? MESH_FIGURES : kept === '1';
  } catch {
    // Private mode
    return asked === null ? MESH_FIGURES : asked === '1';
  }
}

// Every figure model and clip file, by name (the props' file is the world's; the humanoid's sword is P1's first model,
// drawn by nothing).
const URLS = import.meta.glob<string>(
  ['../../assets/models/*.glb', '../../assets/models/*.clips.bin', '!../../assets/models/humanoid-sword.glb'],
  { query: '?url', import: 'default', eager: true },
);

/** The figures' files by name, each fetched when first asked for (PencilViewOptions.meshFigures). */
export function figureFiles(): Record<string, () => Promise<ArrayBuffer>> {
  const out: Record<string, () => Promise<ArrayBuffer>> = {};
  for (const [path, url] of Object.entries(URLS))
    out[path.slice(path.lastIndexOf('/') + 1)] = async () => {
      const r = await fetch(url);
      if (!r.ok) throw new Error(`${url}: ${r.status}`);
      return r.arrayBuffer();
    };
  return out;
}
