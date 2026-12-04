// The data the pencil renderer draws. A scene is plain data: the local demo writes it today, a server snapshot
// can write the same fields later (docs/specs/look-port.md §4).

export type Vec3 = [number, number, number];
/** Three pencil colours of a figure (0..1): body, trim, hair or detail. What each means is up to the archetype. */
export type Pencils = [Vec3, Vec3, Vec3];

export type PencilKind = 'player' | 'monster' | 'npc' | 'drop' | 'missile';

/**
 * One drawn figure. The renderer only reads it, except for `shade`, `pose`, `sprite` and `meshLevel`, which it owns.
 */
export interface PencilEntity {
  kind: PencilKind;
  /** Archetype id of the figure shader: humanoid, sproutling, puffcap, bristlehog, wisp, cragling, shellsnap, drop,
   * arrow, gear_item. */
  archetype: string;
  x: number;
  y: number;
  z: number;
  /** Facing, radians (0 faces +z). */
  yaw: number;
  scale: number;
  /** 0..1 spawn grow-in; 0 hides the figure. */
  grow: number;
  radius: number;
  height: number;
  /** 0..1 how fast it moves (walk blend). */
  move: number;
  /** Walk cycle phase, grows with the distance walked. */
  walk: number;
  /** Radians from its facing to the way it moves (0 ahead, pi backward): a humanoid's legs follow it (gait.ts). */
  way: number;
  /** Action id (0 none, 1 swing or attack, 2 cast, 3 hurt, 4 lunge, 5 shoot) and its 0..1 progress. */
  action: number;
  actionT: number;
  /** 0..1 white hit flash. */
  flash: number;
  /** 0..1 per-figure random, picks small variations. */
  seed: number;
  colors: Pencils;
  /** Archetype extra: the class kit of a humanoid, a creature variant. */
  extra: number;
  /** Height above the ground (hops, flyers). */
  lift: number;
  /** Face expression id (humanoid). */
  face: number;
  /**
   * Gear flags of a humanoid hero: 1 shield, 2 two-handed blade, 4 daggers. Townsfolk dress
   * (extra 1): 1 bare head, 2 a small cap, 4 no apron. Robed townsfolk (extra 2): 1 no staff.
   * A `gear_item` figure: its rarity class.
   */
  gear: number;
  /** A player's outfit row (`PencilView.gear.outfit`), 0 for the class kit. */
  outfit: number;
  /** Humanoid hair style, 0..7 (0 the classic cut). */
  hairStyle: number;
  /** Humanoid cloak cut: 0 none, 1 capelet, 2 long, 3 ragged, 4 house. */
  cloak: number;
  /** Drawn see-through where it hides behind the world (the player). */
  ghost: boolean;
  /** Under the pointer: outlined. */
  hover: boolean;
  /** Status tint mixed into the body colour, or null. */
  tint: Vec3 | null;
  /** Lights the ground around it at night. */
  glow: boolean;
  dead: boolean;
  /** 0 common, 1 elite, 2 boss or quarry. On a monster: its ink, rim and ground ring, and its minimap blip. */
  rank: number;
  /** The viewer's own nemesis (mmo.md §14.10): a ringed crimson minimap blip. */
  nemesis: boolean;
  /** Renderer-owned: smoothed ground occlusion and the pose held between 12 Hz drawings. */
  shade: number;
  pose: Float32Array;
  /** Renderer-owned: its slot in the sprite cache (sprite-cache.ts), -1 for none. */
  sprite: number;
  /** Renderer-owned: the baked mesh level it was last drawn at (baked/figure-pass.ts, debug only), 0 or 1. */
  meshLevel: number;
}

/** What the scene asks of the frame besides its figures. */
export interface PencilScene {
  entities: readonly PencilEntity[];
  /** The figure the camera follows and the map centres on. */
  player: PencilEntity;
  target: PencilEntity | null;
  /** Hour of day, 0..24. */
  hour: number;
  /** Scene seconds (animation, wind). */
  time: number;
  /** 0..1 red hurt vignette. */
  hurt: number;
  /** 0..1 fade from paper to picture. */
  fade: number;
  /** No reveal hole around the hero (title screen, death). */
  paused: boolean;
  /** Places the minimap marks in red (quest goals), as the reference marks a bounty; `r` (m) above 0 also washes the
   * area the goal is spread over. */
  marks?: readonly { x: number; z: number; r?: number }[];
  /** A dungeon's way out: a teal blip on the minimap. */
  exit?: { x: number; z: number } | null;
  /** The ink chests not opened yet (mmo.md §14.11): a ringed ink blip on the minimap. */
  inkChests?: readonly { x: number; z: number }[];
  /** Duel grounds (content areas of kind `duel`): a paper blip on the minimap. */
  grounds?: readonly { x: number; z: number }[];
  /**
   * Standing things that are not game entities (story objects, story-props.js): drawn like figures, with no shadow
   * blob, never picked.
   */
  props?: readonly PencilEntity[];
  /** A point the camera looks at instead of the player (a cutscene beat); keep it near the player. */
  focus?: { x: number; z: number } | null;
}

export function makeEntity(kind: PencilKind, archetype: string): PencilEntity {
  return {
    kind,
    archetype,
    x: 0,
    y: 0,
    z: 0,
    yaw: 0,
    scale: 1,
    grow: 1,
    radius: 0.4,
    height: 1.4,
    move: 0,
    walk: 0,
    way: 0,
    action: 0,
    actionT: 0,
    flash: 0,
    seed: Math.random(),
    colors: [
      [1, 1, 1],
      [1, 1, 1],
      [1, 1, 1],
    ],
    extra: 0,
    lift: 0,
    face: 0,
    gear: 0,
    outfit: 0,
    hairStyle: 0,
    cloak: 0,
    ghost: false,
    hover: false,
    tint: null,
    glow: false,
    dead: false,
    rank: 0,
    nemesis: false,
    shade: 1,
    pose: new Float32Array([0, 0, 0, -1, 0]),
    sprite: -1,
    meshLevel: 0,
  };
}
