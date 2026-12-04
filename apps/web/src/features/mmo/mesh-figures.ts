// The switch between the raymarched figures and the figures as meshes (issue 338; docs/decisions.md "The figures as
// meshes are on for everybody"). On since 2026-12-03, but not on iPhones and iPads for now ("iPhones and iPads draw the
// figures raymarched for now"). `?meshfigs=0` or `1` sets one device, `MESH_FIGURES` and `MESH_FIGURES_IOS` the rest.
// Off, no model is fetched: a figure drawn only as meshes is drawn by its stand-in
// (packages/renderer-three/src/pencil/stand-ins.js).
//
// The baked models are files of the build (`pnpm bake:humanoid`, `pnpm bake:creatures`), fetched only when a figure asks
// for its own: 2.7 MB brotli for every one (4.5 MB raw), 0.80 to 1.11 MB for a zone, the humanoid alone 0.42 MB of it
// (docs/performance.md "Figures as meshes: cost"). The players' hero has a file of its own, `hero.bin` (`pnpm bake:hero`,
// docs/decisions.md "The heroes are modelled").

import { osOf } from './perf-report';

/** Whether a page draws the figures as meshes when the device has no choice of its own. */
const MESH_FIGURES = true;
/** The same on iOS and iPadOS, temporary, until the meshes are drawn right there (`?meshfigs=1` there). */
const MESH_FIGURES_IOS = false;
/** The device's choice, kept from the last `?meshfigs=1` or `?meshfigs=0`. */
const KEY = 'mmo.mesh_figures';

/** Whether this page draws the figures as meshes: the URL's `meshfigs`, kept for the next visits, else the default. */
export function meshFiguresOn(query: URLSearchParams): boolean {
  const asked = query.get('meshfigs');
  const byDefault =
    osOf(navigator.userAgent, navigator.maxTouchPoints || 0) === 'ios' ? MESH_FIGURES_IOS : MESH_FIGURES;
  try {
    if (asked === '1' || asked === '0') localStorage.setItem(KEY, asked);
    const kept = localStorage.getItem(KEY);
    return kept === null ? byDefault : kept === '1';
  } catch {
    // Private mode
    return asked === null ? byDefault : asked === '1';
  }
}

// Every figure model and clip file, by name (the props' file is the world's; the humanoid's sword is P1's first model,
// drawn by nothing).
const URLS = import.meta.glob<string>(
  [
    '../../assets/models/*.glb',
    '../../assets/models/*.clips.bin',
    '../../assets/models/hero.bin',
    '!../../assets/models/humanoid-sword.glb',
  ],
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
