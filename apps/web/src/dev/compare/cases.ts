// The case list of the mesh compare harness (issue #338, P0a). Data only: the page (`runner.ts`) turns a case into
// entities and a camera, the tool (`tools/compare-mesh.mjs`) walks the list. Add a row or an axis value to grow it.

export type Pose = 'idle' | 'walk' | 'attack' | 'cast';
export type ViewName = 'town' | 'field' | 'boss' | 'crowd' | 'prop';

/** One prop of the world (`PROPS[i].id`) alone on open ground, drawn by the P4b props path against the marched SDF. */
export interface PropSpec {
  id: string;
  /** The prop's seed (0..1) and palette (an index): they pick the baked variant. */
  seed: number;
  pal: number;
}

/** What the one figure of a figure case wears and does. */
export interface FigureSpec {
  /** Humanoid kit (`eExtra`): 0 warden, 2 emberwright, 3 strider, 5 glossator, 6 tamer. */
  kit: number;
  face: number;
  hairStyle: number;
  cloak: number;
  /** Gear flags of the entity (1 shield, 2 two-handed blade, 4 daggers) and the helm bit (128, with 64 geared). */
  gear: number;
  helm: boolean;
  pose: Pose;
}

export interface CaseSpec {
  id: string;
  /** The report's grouping: a figure axis or a view. */
  group: string;
  /** A figure case crops to the figure and masks it; a view case compares the whole frame. */
  kind: 'figure' | 'view';
  figure?: FigureSpec;
  view?: ViewName;
  prop?: PropSpec;
  /** Camera: yaw in radians, pitch, and distance in metres. */
  yaw: number;
  pitch: number;
  distance: number;
}

export const KITS = [0, 2, 3, 5, 6] as const;
export const ANGLES = 8;
export const DISTANCES = [8, 14, 24] as const;
export const POSES: readonly Pose[] = ['idle', 'walk', 'attack', 'cast'];
export const HAIR_STYLES = 8;
export const CLOAKS = 5;
export const FACES = 3;
export const VIEWS: readonly ViewName[] = ['town', 'field', 'boss', 'crowd'];

/** The prop kinds with a baked mesh (`pnpm bake:props`, apps/web/tools/bake-props.mjs). */
export const PROP_KINDS = [
  'tree',
  'pine',
  'bush',
  'palm',
  'mushroom',
  'rock',
  'crystal',
  'stone',
  'house',
  'lamp',
  'waystone',
  'stall',
  'well',
  'birch',
  'willow',
  'deadtree',
  'reeds',
  'bigcap',
  'stump',
  'cairn',
  'chest',
  'beacon',
  'haystack',
  'fence',
  'scarecrow',
  'windmill',
  'tent',
  'campfire',
  'pillar',
  'signpost',
  'delve',
  'torch',
  'tier_statue',
  'rift_obelisk',
] as const;
/** Kinds the smoke list turns: a spread of the shapes (leafy, hard, tall, flat, built). */
const SMOKE_PROPS = ['tree', 'pine', 'bush', 'rock', 'house', 'willow', 'cairn', 'campfire', 'well', 'crystal'];

const DEFAULT_PITCH = 0.8;
const DEFAULT_YAW = Math.PI * 0.25;

const baseFigure = (over: Partial<FigureSpec> = {}): FigureSpec => ({
  kit: 0,
  face: 0,
  hairStyle: 0,
  cloak: 0,
  gear: 0,
  helm: false,
  pose: 'idle',
  ...over,
});

const angle = (i: number): number => DEFAULT_YAW + (i * Math.PI * 2) / ANGLES;
const pad = (n: number): string => String(n).padStart(2, '0');

export type Subset = 'smoke' | 'full';

/**
 * `smoke`: a few of each axis (about 55 cases, a minute or two). `full`: the whole turntable (8 angles × 3 distances
 * for every kit) plus every axis value at every distance and pose.
 */
export function buildCases(subset: Subset = 'smoke'): CaseSpec[] {
  const full = subset === 'full';
  const out: CaseSpec[] = [];
  const figure = (id: string, group: string, f: FigureSpec, i: number, distance: number): void => {
    out.push({ id, group, kind: 'figure', figure: f, yaw: angle(i), pitch: DEFAULT_PITCH, distance });
  };
  // Turntable: kit × angle × distance.
  for (const kit of KITS) {
    const angles = full ? [...Array(ANGLES).keys()] : [0, 2, 4, 6];
    const dists = full ? DISTANCES : [DISTANCES[1]];
    for (const d of dists)
      for (const i of angles) figure(`turn-k${kit}-a${i}-d${d}`, 'turntable', baseFigure({ kit }), i, d);
  }
  // Look axes at the middle distance, front and back (full: every angle of the turntable stays with kit 0).
  for (let h = 0; h < HAIR_STYLES; h++) figure(`hair-${pad(h)}`, 'hair', baseFigure({ hairStyle: h }), 0, DISTANCES[1]);
  for (let c = 0; c < CLOAKS; c++) figure(`cloak-${c}`, 'cloak', baseFigure({ cloak: c }), 4, DISTANCES[1]);
  for (let f = 0; f < FACES; f++) figure(`face-${f}`, 'face', baseFigure({ face: f }), 0, DISTANCES[0]);
  figure('helm-on', 'helm', baseFigure({ gear: 64 + 128, helm: true }), 0, DISTANCES[0]);
  figure('helm-off', 'helm', baseFigure(), 0, DISTANCES[0]);
  for (const gear of [1, 2, 4]) figure(`gear-${gear}`, 'gear', baseFigure({ gear }), 1, DISTANCES[0]);
  // Poses, each at two angles (full: every kit).
  for (const pose of POSES)
    for (const kit of full ? KITS : [0, 5])
      for (const i of [1, 5]) figure(`pose-${pose}-k${kit}-a${i}`, 'pose', baseFigure({ kit, pose }), i, DISTANCES[0]);
  // The look axes again at every distance in the full list.
  if (full)
    for (const d of [DISTANCES[0], DISTANCES[2]]) {
      for (let h = 0; h < HAIR_STYLES; h++) figure(`hair-${pad(h)}-d${d}`, 'hair', baseFigure({ hairStyle: h }), 0, d);
      for (let c = 0; c < CLOAKS; c++) figure(`cloak-${c}-d${d}`, 'cloak', baseFigure({ cloak: c }), 4, d);
    }
  // Views: whole frames.
  for (const view of VIEWS)
    out.push({
      id: `view-${view}`,
      group: 'view',
      kind: 'view',
      view,
      yaw: DEFAULT_YAW,
      pitch: DEFAULT_PITCH,
      distance: 15.5,
    });
  // Props alone, one at a time (the P4b props path): kind × seed × angle (full: every kind at four angles, three seeds).
  for (const id of full ? PROP_KINDS : SMOKE_PROPS) {
    const angles = full ? [0, 2, 4, 6] : [1, 5];
    const seeds = full ? [0.15, 0.5, 0.85] : [0.5];
    for (const seed of seeds)
      for (const i of angles)
        out.push({
          id: `prop-${id}-s${Math.round(seed * 100)}-a${i}`,
          group: 'props',
          kind: 'view',
          view: 'prop',
          prop: { id, seed, pal: 0 },
          yaw: angle(i),
          pitch: 0.55,
          distance: 0,
        });
  }
  return out;
}

/** `--only=` filter: a case matches when its id or group contains any of the comma-separated words. */
export function filterCases(cases: CaseSpec[], only: string | undefined): CaseSpec[] {
  if (!only) return cases;
  const words = only.split(',').filter(Boolean);
  return cases.filter((c) => words.some((w) => c.id.includes(w) || c.group === w));
}
