// The story objects of chapter 1 in Hearthmere (drawn by the renderer's story-props.js): where each stands, from the
// content areas the quests use, and when this hero sees it. Quests change the world only for the one who played them
// (docs/story/quests/main-act-1.md), so this is per client. The list is rebuilt when the quest state or the cutscene
// changes, never per frame.
import { content, story } from '@repo/contract';
import {
  CREATURES,
  makeEntity,
  STORY_MARK,
  STORY_OBJECT,
  type PencilEntity,
  type Vec3,
} from '@repo/renderer-three/pencil';

type AreaKey = content.AreaKey;

/** The zone the story's areas of chapter 1 are in. */
export const STORY_ZONE = 'ow:0:0';

/** What of the hero's story decides what stands. */
export interface StorySeen {
  /** The quest is turned in. */
  done(quest: content.QuestKey): boolean;
  /** Turned in or being worked on. */
  started(quest: content.QuestKey): boolean;
  /** Turned in, or worked on past the stage that has an objective in `area`. */
  past(quest: content.QuestKey, area: AreaKey): boolean;
  /** The cue of the cutscene on screen, or ''. */
  cue: string;
  /** The torn line this hero mended: 1 ink, 2 beside, 3 wipe, 0 none yet. */
  mended: number;
}

interface Placed {
  area: AreaKey;
  object?: keyof typeof STORY_OBJECT;
  mark?: keyof typeof STORY_MARK;
  /** A creature that stands in it, instead of a shape. */
  creature?: keyof typeof CREATURES;
  /** Offset from the area's centre. The camera looks north-west, so negative offsets stand behind the use spot. */
  dx?: number;
  dz?: number;
  scale: number;
  /** Turned from facing the camera, where a side view reads better. */
  turn?: number;
  /** The shape's state (default 0). */
  face?: (s: StorySeen) => number;
  tint?: Vec3;
  when?: (s: StorySeen) => boolean;
}

/** Facing the default camera (the entity pass turns a figure to look along `(-sin yaw, cos yaw)`). */
const YAW = -Math.PI / 4;

const SEPIA: Vec3 = [0.55, 0.38, 0.22];
const GRAPHITE: Vec3 = [0.36, 0.4, 0.48];
const CHALK: Vec3 = [0.9, 0.86, 0.72];
const CHEST: Vec3 = [0.62, 0.34, 0.24];
const GLASS: Vec3 = [0.45, 0.72, 0.68];

const started = (q: content.QuestKey) => (s: StorySeen) => s.started(q);
const memory = (s: StorySeen): boolean => s.cue === 'memory_lowmere';
const torn = (area: AreaKey, mended: number): Placed => ({
  area,
  mark: 'tornLine',
  scale: 1.9,
  face: (s) => (s.mended === mended ? mended : 0),
  when: started('m2_09_the_mending'),
});

const PLACED: readonly Placed[] = [
  { area: 'atelier_steps', object: 'atelierDoor', dx: -2.2, dz: -2.2, scale: 1.5 },
  { area: 'swept_step', object: 'sweptDoorway', dx: -1.8, dz: -1.8, scale: 1.3 },
  { area: 'swept_step_tracing', object: 'easel', dx: -1.4, dz: -1.4, scale: 0.9, when: started('m2_06_plumb_tracing') },
  { area: 'stash_counter', object: 'stashCounter', dx: -1.7, dz: -1.7, scale: 1.0, tint: CHEST },
  { area: 'bram_board', object: 'noticeBoard', dx: -1.7, dz: -1.7, scale: 1.1 },
  { area: 'odette_counter', object: 'still', dx: -2.2, dz: -2.2, scale: 1.1, tint: GLASS },
  { area: 'commons_stone', object: 'standingStone', dx: -1.6, dz: -1.6, scale: 1.4 },
  // The town that stood here, for as long as the memory plays.
  { area: 'commons_stone', object: 'chalkHouse', dx: -4.5, dz: 0.5, scale: 2.3, when: memory },
  { area: 'commons_stone', object: 'chalkHouse', dx: 0.5, dz: -4.8, scale: 2.6, when: memory },
  { area: 'commons_stone', object: 'chalkHouse', dx: -4.2, dz: -4.4, scale: 1.9, when: memory },
  { area: 'commons_stone', object: 'ghostWell', dx: 2.6, dz: -1.6, scale: 1.2, face: () => 1, when: memory },
  { area: 'commons_stone', object: 'chalkWashing', dx: -1.8, dz: 2.8, scale: 1.7, when: memory },
  // The ghost lines of m1.09 and after.
  { area: 'ghost_fountain', mark: 'ghostRing', scale: 2.0 },
  {
    area: 'ghost_well',
    object: 'ghostWell',
    dx: -0.4,
    dz: -0.4,
    scale: 1.1,
    when: started('m1_09_lines_in_the_plaza'),
  },
  { area: 'ghost_cross', mark: 'ghostCross', scale: 1.8, when: started('m1_09_lines_in_the_plaza') },
  { area: 'ghost_footprint', mark: 'ghostFootprint', scale: 1.3, when: started('m1_09_lines_in_the_plaza') },
  {
    area: 'ghost_doorframes',
    object: 'ghostDoorframes',
    dx: -2.2,
    dz: -2.2,
    scale: 1.7,
    when: started('m1_09_lines_in_the_plaza'),
  },
  { area: 'masters_door', object: 'keyholeDoor', dx: -2.0, dz: -2.0, scale: 1.35 },
  { area: 'cellar_seal', mark: 'seal', scale: 2.4 },
  {
    area: 'plaza_ink_stain',
    mark: 'inkStain',
    scale: 1.5,
    when: (s) => !s.past('m2_06_whiting_bench', 'plaza_ink_stain'),
  },
  {
    area: 'plaza_new_bench',
    mark: 'benchSketch',
    scale: 1.3,
    when: (s) => s.started('m2_06_whiting_bench') && !s.done('m2_06_whiting_bench'),
  },
  {
    area: 'plaza_new_bench',
    object: 'bench',
    dx: -0.5,
    dz: -0.5,
    scale: 1.1,
    when: (s) => s.done('m2_06_whiting_bench'),
  },
  { area: 'cellar_door', object: 'cellarHatch', dx: -1.8, dz: -1.8, scale: 1.4 },
  { area: 'cellar_door', mark: 'wardInk', scale: 1.7, when: (s) => s.past('m1_10_the_cellar', 'cellar_door') },
  { area: 'cellar_red_stair', object: 'redStair', dx: -2.3, dz: -2.3, scale: 1.6, turn: 0.75 },
  { area: 'cellar_mural', object: 'mural', dx: -1.7, dz: -1.7, scale: 1.45 },
  { area: 'cellar_heart_door', object: 'redDoor', dx: -2.1, dz: -2.1, scale: 1.5 },
  { area: 'cellar_heart', mark: 'inkPool', scale: 3.2, when: (s) => s.done('m2_08_heart_of_the_cellar') },
  torn('torn_line_ink', 1),
  torn('torn_line_beside', 2),
  torn('torn_line_wipe', 3),
  // Act I's world change: the plaza's lines stop fading, for those who have finished it.
  { area: 'torn_lines', mark: 'ghostLines', dx: 2, dz: -4, scale: 3, when: (s) => s.done('m2_10_ask_your_master') },
  { area: 'scriptorium', object: 'banner', dx: -1, dz: -1, scale: 1.3, tint: SEPIA },
  { area: 'tracing_loft', object: 'banner', dx: -1, dz: -1, scale: 1.3, tint: GRAPHITE },
  { area: 'slate_yard', object: 'banner', dx: -1, dz: -1, scale: 1.3, tint: CHALK },
  // The Bristlehog pen of m2.10, beside where Corvin stops.
  { area: 'south_road_pen', object: 'hogPen', dx: -1.9, dz: -1.9, scale: 1.7 },
  { area: 'south_road_pen', creature: 'bristlehog', dx: -1.9, dz: -1.9, scale: 1.25 },
];

/** The nine word scraps of Odette's puzzle lie where its elements are. */
function scraps(): Placed[] {
  const puzzle = story.PUZZLES[(content.PUZZLE_KEYS as readonly string[]).indexOf('odettes_words')];
  return (puzzle?.elements ?? []).map(([, dx, dz]) => ({
    area: 'odette_counter',
    mark: 'wordScrap',
    dx,
    dz,
    scale: 0.45,
    when: started('m2_05_heat_writing'),
  }));
}

const seedOf = (n: number): number => ((n * 2654435761) >>> 0) / 4294967296;

export class StoryProps {
  /** What `PencilScene.props` draws: replaced whole when it changes. */
  list: readonly PencilEntity[] = [];
  /** `area:shape:state` of each, for the debug kit. */
  ids: readonly string[] = [];
  private readonly placed: readonly Placed[] = [...PLACED, ...scraps()];
  private key = '';
  /** The ground under each placement, looked up once: a far one has its piece of the world built for it. */
  private readonly heights = new Map<Placed, number>();

  constructor(private readonly ground: (x: number, z: number) => number) {}

  /** Rebuilds the list when what `seen` shows changed. */
  update(seen: StorySeen): void {
    let key = '';
    for (const p of this.placed) key += p.when && !p.when(seen) ? '-' : String(p.face?.(seen) ?? 0);
    if (key === this.key) return;
    this.key = key;
    const list: PencilEntity[] = [];
    const ids: string[] = [];
    this.placed.forEach((p, i) => {
      const state = key[i] as string;
      if (state === '-') return;
      const area = story.AREAS[(content.AREA_KEYS as readonly string[]).indexOf(p.area)];
      if (!area?.placed) return;
      const look = p.creature ? CREATURES[p.creature] : undefined;
      const e = makeEntity(look ? 'monster' : 'drop', p.creature ?? (p.mark ? 'story_mark' : 'story_object'));
      e.x = area.x + (p.dx ?? 0);
      e.z = area.z + (p.dz ?? 0);
      let y = this.heights.get(p);
      if (y === undefined) this.heights.set(p, (y = this.ground(e.x, e.z)));
      e.y = y;
      e.yaw = YAW + (p.turn ?? 0);
      e.scale = p.scale;
      e.seed = seedOf(i + 1);
      if (look) {
        e.colors = look.pencils;
        e.scale = look.scale * p.scale;
        e.height = look.height;
        e.radius = look.radius;
      } else {
        e.extra = p.mark ? STORY_MARK[p.mark] : STORY_OBJECT[p.object as keyof typeof STORY_OBJECT];
        e.face = Number(state);
        const tint = p.tint ?? CHEST;
        e.colors = [tint, tint, tint];
      }
      list.push(e);
      ids.push(`${p.area}:${p.creature ?? p.mark ?? p.object}:${state}`);
    });
    this.list = list;
    this.ids = ids;
  }
}

/** The hero's torn line, kept per character: after the turn-in the server no longer says which it was. */
export class Mending {
  private readonly key: string;
  line = 0;

  constructor(characterId: string) {
    this.key = `mmo.mended.${characterId}`;
    try {
      this.line = Number(localStorage.getItem(this.key)) || 0;
    } catch {
      // Storage is off: the lines read torn again after a reload.
    }
  }

  set(line: number): void {
    if (line === this.line) return;
    this.line = line;
    try {
      localStorage.setItem(this.key, String(line));
    } catch {
      // As above.
    }
  }
}
