// The switch between the raymarched figures and the figures as meshes (issue 338; docs/decisions.md "The figures as
// meshes are one production switch"), apart from the world's (mesh-world.ts): either, both or neither may be on. Off
// until the owner turns it on: then `MESH_FIGURES` is the one line to change. Whatever it says, a figure drawn only as
// meshes loads its model where it is shown (packages/renderer-three/src/pencil/mesh-figures.ts).
//
// The baked models are files of the build (`pnpm bake:humanoid`, `pnpm bake:creatures`), fetched only when a figure asks
// for its own: 2.7 MB brotli for every one (4.3 MB raw), 0.75 to 1.06 MB for a zone, the hero alone 0.42 MB of it
// (docs/performance.md "Figures as meshes: cost").

/** Whether a page draws the figures as meshes when the device has no choice of its own. */
const MESH_FIGURES = false;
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
