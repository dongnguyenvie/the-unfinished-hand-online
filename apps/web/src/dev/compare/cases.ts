// The case list of the mesh compare harness (issue #338, P0a). Data only: the page (`runner.ts`) turns a case into
// entities and a camera, the tool (`tools/compare-mesh.mjs`) walks the list. Add a row or an axis value to grow it.

export type Pose = 'idle' | 'walk' | 'attack' | 'cast' | 'draw';

/** A pose's action and its time: `draw` is the bow's shot (action 5) near full pull, for the bow kit (3). */
export function poseAction(pose: Pose): { action: number; actionT: number } {
  if (pose === 'draw') return { action: 5, actionT: 0.45 };
  return {
    action: pose === 'attack' ? 1 : pose === 'cast' ? 2 : 0,
    actionT: pose === 'attack' || pose === 'cast' ? 0.5 : 0,
  };
}
export type ViewName = 'town' | 'field' | 'boss' | 'crowd' | 'dungeon' | 'prop';

/** One prop of the world (`PROPS[i].id`) alone on open ground, drawn by the P4b props path against the marched SDF. */
export interface PropSpec {
  id: string;
  /** The prop's seed (0..1) and palette (an index): they pick the baked variant. */
  seed: number;
  pal: number;
}

/** What the one figure of a figure case wears and does. */
export interface FigureSpec {
  /** Humanoid kit (`eExtra`): 0 warden, 1 townsfolk, 2 emberwright, 3 and 4 strider, 5 glossator, 6 tamer. */
  kit: number;
  face: number;
  hairStyle: number;
  cloak: number;
  /** Gear flags of the entity (1 shield, 2 two-handed blade, 4 daggers) and the helm bit (128, with 64 geared). */
  gear: number;
  helm: boolean;
  pose: Pose;
}

/** The one creature, pet, missile or ground item of a creature case (issue #338, P3). */
export interface CreatureSpec {
  /** The archetype in the entity pass's table. */
  archetype: string;
  /** What the entity is: a monster (also a pet), a ground drop or a missile. */
  entity: 'monster' | 'drop' | 'missile';
  /** `eExtra`: a drop's kind (0 coin ... 8 shield); 0 elsewhere. */
  extra: number;
  /** Monster rank: 0 common, 1 elite, 2 boss. */
  rank: number;
  pose: Pose;
  /** An archetype's own move instead of the pose's: `ePose.y` and its time (the bristlehog's 7 to 11, issue 375). */
  act?: readonly [number, number];
}

export interface CaseSpec {
  id: string;
  /** The report's grouping: a figure axis or a view. */
  group: string;
  /** A figure case crops to the figure and masks it; a view case compares the whole frame. */
  kind: 'figure' | 'view';
  figure?: FigureSpec;
  creature?: CreatureSpec;
  view?: ViewName;
  prop?: PropSpec;
  /** Camera: yaw in radians, pitch, and distance in metres. */
  yaw: number;
  pitch: number;
  distance: number;
  /** A walk's phase and the scene's clock, for successive frames (the default: 1.3 and 10 s). */
  walk?: number;
  time?: number;
}

export const KITS = [0, 2, 3, 5, 6] as const;
/** The kits no class wears (1 townsfolk, 4 the strider's other kit): a short turntable each, in both subsets. */
export const OTHER_KITS = [1, 4] as const;
export const ANGLES = 8;
export const DISTANCES = [8, 14, 24] as const;
/** The play range's distances: the default camera, the far turntable's and the zoom's far end. */
export const RANGE = [15.5, 24, 42] as const;
export const POSES: readonly Pose[] = ['idle', 'walk', 'attack', 'cast'];
export const HAIR_STYLES = 8;
export const CLOAKS = 5;
export const FACES = 3;
/** `dungeon`: a crypt's entrance room (its own ground, `PencilView.setGround`), for the terrain path (P4a). */
export const VIEWS: readonly ViewName[] = ['town', 'field', 'boss', 'crowd', 'dungeon'];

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
/** The critters of critters.js, the tamer's pets (pet-archetypes.js), the drop kinds and the arrow (P3). */
export const CRITTERS = ['sproutling', 'puffcap', 'bristlehog', 'wisp', 'cragling', 'shellsnap'] as const;
export const PETS = ['blotmastiff', 'quillfinch', 'hatchbeetle', 'smudgemoth'] as const;
export const DROP_KINDS = ['coin', 'sack', 'flask', 'gem', 'blade', 'mace', 'armor', 'ring', 'shield'] as const;
/** The monster and boss figures of variety-archetypes.js (`VARIETY_ARCHETYPES`). */
export const VARIETY = [
  'scrawlhorn',
  'wickmoth',
  'needlewife',
  'rubworm',
  'midge',
  'mantlet',
  'old_hog',
  'amber_matron',
  'hush_poser',
  'lantern_mother',
  'gall',
  'undermarker',
  'thread_widow',
  'last_frame',
  'inkwell',
  'cellar_heart',
  'varnam_shroud',
  'pourer',
  'gilt_kite',
  'blot_grandmother',
  'colossus',
  'rasp_mother',
  'pumice_gutter',
  'study_flood',
  'study_fire',
  'study_grief',
  'study_road',
  'study_pumice',
  'blot_thief',
  'draftsword',
  'draftbow',
] as const;
/** Bosses among them (drawn at rank 2, the rest common). */
const BOSSES: ReadonlySet<string> = new Set(['colossus', 'last_frame', 'old_hog', 'undermarker']);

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
  for (const kit of OTHER_KITS)
    for (const d of [DISTANCES[0], DISTANCES[1]])
      for (const i of [0, 4]) figure(`turn-k${kit}-a${i}-d${d}`, 'turntable', baseFigure({ kit }), i, d);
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
  // The bow drawn (its bend and the arrow), near and at the play range.
  for (const d of full ? [DISTANCES[0], ...RANGE] : [DISTANCES[0]])
    for (const i of [1, 5]) figure(`pose-draw-k3-a${i}-d${d}`, 'pose', baseFigure({ kit: 3, pose: 'draw' }), i, d);
  // The look axes again at every distance in the full list.
  if (full)
    for (const d of [DISTANCES[0], DISTANCES[2]]) {
      for (let h = 0; h < HAIR_STYLES; h++) figure(`hair-${pad(h)}-d${d}`, 'hair', baseFigure({ hairStyle: h }), 0, d);
      for (let c = 0; c < CLOAKS; c++) figure(`cloak-${c}-d${d}`, 'cloak', baseFigure({ cloak: c }), 4, d);
    }
  // Creatures, pets, drops and the arrow (P3): a turntable each, and walk and attack poses.
  const creature = (
    id: string,
    group: string,
    c: Partial<CreatureSpec> & Pick<CreatureSpec, 'archetype'>,
    i: number,
    d: number,
  ): void => {
    out.push({
      id,
      group,
      kind: 'figure',
      creature: { entity: 'monster', extra: 0, rank: 0, pose: 'idle', ...c },
      yaw: angle(i),
      pitch: DEFAULT_PITCH,
      distance: d,
    });
  };
  const turn = (
    group: string,
    archetype: string,
    c: Partial<CreatureSpec>,
    angles: readonly number[],
    dists: readonly number[],
  ): void => {
    for (const d of dists)
      for (const i of angles)
        creature(`${group}-${archetype}${c.extra ? `-${c.extra}` : ''}-a${i}-d${d}`, group, { archetype, ...c }, i, d);
  };
  const all = [...Array(ANGLES).keys()];
  const sparse = [0, 4];
  const wide = full ? [DISTANCES[0], DISTANCES[1], DISTANCES[2]] : [DISTANCES[0]];
  for (const a of CRITTERS) turn('creature', a, {}, full ? all : sparse, full ? wide : [DISTANCES[0]]);
  for (const a of PETS) turn('pet', a, {}, full ? all : sparse, full ? wide : [DISTANCES[0]]);
  turn('missile', 'arrow', { entity: 'missile' }, full ? all : [0, 2], [DISTANCES[0]]);
  DROP_KINDS.forEach((_, k) => {
    if (full || k === 0 || k === 4)
      turn('drop', 'drop', { entity: 'drop', extra: k }, full ? all : [0], [DISTANCES[0]]);
  });
  for (const a of full ? VARIETY : (['mantlet', 'colossus', 'gall', 'wickmoth'] as const))
    turn('creature', a, { rank: BOSSES.has(a) ? 2 : 0 }, full ? all : sparse, [DISTANCES[1]]);
  for (const pose of ['walk', 'attack'] as const)
    for (const a of full
      ? [...CRITTERS, ...PETS, ...VARIETY]
      : (['sproutling', 'bristlehog', 'shellsnap', 'blotmastiff', 'colossus'] as const))
      creature(`pose-${pose}-${a}`, 'pose', { archetype: a, pose, rank: BOSSES.has(a) ? 2 : 0 }, 1, DISTANCES[0]);
  // The play range (full): the default camera (15.5 m), 24 m and the zoom's far end (42 m), standing, walking and
  // attacking, kits 0, 1, 4 and 6 and two creatures.
  if (full)
    for (const d of RANGE)
      for (const pose of ['idle', 'walk', 'attack'] as const) {
        for (const kit of [0, 1, 4, 6]) figure(`range-${pose}-k${kit}-d${d}`, 'range', baseFigure({ kit, pose }), 1, d);
        for (const a of ['sproutling', 'blotmastiff'] as const)
          creature(`range-${pose}-${a}-d${d}`, 'range', { archetype: a, pose }, 1, d);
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
