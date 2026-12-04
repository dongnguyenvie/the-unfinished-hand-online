// The pencil effect of a skill cast: a recipe of ground marks and loose strokes per skill, with a default per
// behaviour, in phases (docs/content/skill-effects.md §3). Recipes are fixed tables, every particle comes from the
// PencilFx pool through one shared options object, and the stamps of later phases wait in preallocated records
// (skill-schedule.ts), so a cast allocates nothing once the pool is warm.
import {
  ELEMENT_FX,
  FX_COLORS,
  FX_DECOR,
  FX_NORMAL,
  FX_RESERVED,
  isThinFx,
  type FxOpts,
  type FxType,
  type PencilFx,
} from './pencil-fx';
import { RANK_IMPACT, RANK_RELEASE, RANK_WIND, copyCast, newSkillCastFx, type SkillCastFx } from './skill-schedule';
import type { PencilEntity, Vec3 } from './pencil-types';
import { STRIDER_COLORS } from './strider-glyphs';

const {
  GOLD,
  WHITE,
  DUST,
  SKY,
  LEAFY,
  RED,
  FLAME,
  MUSTARD,
  FROST,
  INK,
  VIOLET,
  POISON,
  CYAN,
  INDIGO,
  OCHRE,
  CHAR,
  ASH,
} = FX_COLORS;

const DEG = Math.PI / 180;

/** Where a mark goes: on the caster, on the aim point, or along the line from the caster toward it. */
type At = 'self' | 'aim' | 'line';

interface Stamp {
  shape: FxType;
  at: At;
  /** Half size in world units (half width for a line); 0 takes the skill's radius, and below 0 that many radii. */
  size: number;
  life: number;
  color?: Vec3;
  /** Length of a line; 0 reaches to the aim point. */
  len?: number;
  /** Metres toward the aim at which a `line` mark starts (without a length: where it is); past the aim for `aim`. */
  ahead?: number;
  /** Metres across the line toward the aim. */
  side?: number;
  /** Radians an upright mark is turned; for a `word`, its hand (0 loop, 1 caret, 2 block). */
  rot?: number;
  /** Metres an upright mark falls, down to `up`, over its life. */
  fall?: number;
  /** Drawn for the player's own hero only. */
  own?: boolean;
  /** Drawn for other heroes only: the player's own Words are resource-fx.ts's held quads. */
  others?: boolean;
  /** Radians the mark is turned off the aim, about the caster: one ray of a fan. */
  turn?: number;
  /** Height over the ground of an upright mark; a mark without it lies on the ground. */
  up?: number;
  /** A mark that stays on the caster (on the struck monster for an on-hit stamp); on the target for an `aim` mark. */
  follow?: boolean;
  spin?: number;
  /** Milliseconds after its phase starts. */
  t?: number;
  /** A fan on the ground: half its angle in radians (`tornpage`). */
  fan?: number;
  /** Growth of the half size, metres a second. */
  grow?: number;
  alpha?: number;
  /** How many times as high as wide an upright mark is; it then stands on its height (a pillar). */
  tall?: number;
  /**
   * A held mark (§3.2): drawn complete for `life`, the time the skill's content lasts, and ended early by the caster's
   * next cast that holds marks of its own.
   */
  held?: boolean;
  /** Sent from the caster toward the aim: it moves for the flight and its `life` is not read. */
  fly?: boolean;
  /** A short light where it is drawn. */
  light?: boolean;
}

/** A stamp's `life` that lasts until the release (a wind-up mark). */
export const UNTIL_RELEASE = -1;

interface Scatter {
  shape: FxType;
  at: At;
  count: number;
  size: number;
  color?: Vec3;
  /** Start radius around the point (along the line for a line). */
  spread: number;
  rise: number;
  out: number;
  gravity: number;
  life: number;
  /** Milliseconds after its phase starts. */
  t?: number;
  /** Where the caster is when it comes due, not where the cast was made. */
  follow?: boolean;
}

interface Phase {
  stamps: readonly Stamp[];
  scatter?: Scatter;
}

interface Pulse {
  stamps: readonly Stamp[];
  scatter?: Scatter;
  /** Milliseconds after the release at which it starts (0) and ends. */
  from?: number;
  to: number;
  every?: number;
  /** A `line` of a pulse points at the cast's aim point, not at the caster. */
  atAim?: boolean;
  /** Critical hits only. */
  crit?: boolean;
}

/** Strokes at each Blast of the caster's of the skill's element, from `from` to `to` ms after the release. */
interface Falls extends Phase {
  /** `aim` is where the blast is. */
  from: number;
  to: number;
}

/** Strokes around each of the caster's companions: `self` is the companion, and the aim the cast's. */
interface PackFx {
  /** At the cast, and at the release. */
  wind?: Phase;
  release?: Phase;
  /** The aim is the caster instead: a `line` points back at the Tamer. */
  home?: boolean;
  /** The first companion only. */
  solo?: boolean;
}

/** What a trap draws when the sim springs it. */
interface Sprung {
  /** Its `aim` is where the trap went off. */
  stamps: readonly Stamp[];
  /** Metres across the aim at which the cast laid its traps. */
  sides: readonly number[];
  /** Milliseconds the traps stay armed. */
  to: number;
  /** For other heroes only: it ends their held Word. */
  others?: boolean;
}

export interface SkillFxRecipe {
  /** At the cast, drawn while the hero winds up. */
  wind?: Phase;
  /** At the release, the cast's hit delay. */
  release: Phase;
  /** At the aim point, once what was sent has travelled there. */
  impact?: Phase;
  /** On each monster the caster strikes around the release, drawn at the monster (`self`). */
  onHit?: Phase;
  /** While a lasting skill lasts: on the monsters it strikes, a few every `every` ms. */
  pulse?: Pulse;
  pack?: PackFx;
  sprung?: Sprung;
  falls?: Falls;
  /** Milliseconds from the release to the blow of a leap that takes longer than the on-hit window. */
  lands?: number;
  /** Camera shake at the release, own hero only. */
  shake?: number;
  /** Milliseconds from the release to the shake, for a blast that lands later. */
  shakeAt?: number;
  /** What each jump of the cast's Chain events draws, in place of an arc in the cast's element colour. */
  chain?: Chain;
}

/** A line from one struck figure to the next: its shape, half width, life and colour. */
interface Chain {
  shape: FxType;
  size: number;
  life: number;
  color: Vec3;
  /**
   * Milliseconds from the release it also marks the jumps that come after later casts: The Red Pen, whose basics each
   * send a free Redline.
   */
  held?: number;
}

/** A recipe that is all release. */
const now = (release: Phase): SkillFxRecipe => ({ release });

const flat = (shape: FxType, at: At, size: number, life: number, color?: Vec3): Stamp => ({
  shape,
  at,
  size,
  life,
  color,
});
const line = (shape: FxType, len: number, size: number, life: number, color?: Vec3): Stamp => ({
  shape,
  at: 'line',
  size,
  len,
  life,
  color,
});
const upright = (shape: FxType, at: At, size: number, life: number, up: number, color?: Vec3): Stamp => ({
  shape,
  at,
  size,
  life,
  up,
  color,
});
const worn = (shape: FxType, size: number, life: number, up: number, color?: Vec3): Stamp => ({
  shape,
  at: 'self',
  size,
  life,
  up,
  follow: true,
  color,
});
const scatter = (
  shape: FxType,
  at: At,
  count: number,
  color?: Vec3,
  spread = 0.4,
  rise = 1.6,
  out = 1.4,
  gravity = 3,
  size = 0.15,
  life = 0.55,
): Scatter => ({ shape, at, count, size, color, spread, rise, out, gravity, life });

type More = Partial<Stamp>;
/** `n` radii of the skill, for a stamp's size. */
const radii = (n: number): number => -n;
const more = (s: Stamp, m: More): Stamp => ({ ...s, ...m });
/** A mark on the ground that stays with the caster. */
const under = (shape: FxType, size: number, life: number, color?: Vec3): Stamp =>
  more(flat(shape, 'self', size, life, color), { follow: true });
const held = (s: Stamp): Stamp => more(s, { held: true });
/** An upright mark `tall` times as high as wide, standing on the ground at `at`. */
const pillar = (at: At, size: number, life: number, tall: number, color?: Vec3): Stamp =>
  more(upright('beam', at, size, life, size * tall, color), { tall });
/** The same mark turned to each of `turns` degrees off the aim. */
const spread = (s: Stamp, turns: readonly number[]): Stamp[] => turns.map((deg) => more(s, { turn: deg * DEG }));
/** A mark on the line toward the aim, `ahead` metres out. */
const out = (shape: FxType, ahead: number, size: number, life: number, color?: Vec3): Stamp => ({
  shape,
  at: 'line',
  ahead,
  size,
  life,
  color,
});

const BEHAVIOR: Record<string, SkillFxRecipe> = {
  melee: now({ stamps: [flat('slash', 'self', 2, 0.3)] }),
  projectile: now({ stamps: [upright('burst', 'self', 0.42, 0.18, 1.3)], scatter: scatter('spark', 'self', 5) }),
  nova: now({ stamps: [flat('shock', 'self', 0, 0.55)] }),
  blast: now({ stamps: [flat('mark', 'aim', 0, 0.8)] }),
  zone: now({ stamps: [flat('zone', 'aim', 0, 1.1)] }),
  dash: now({
    stamps: [line('lane', 6, 0.7, 0.45)],
    scatter: scatter('puff', 'self', 5, DUST, 0.5, 0.6, 0.9, 0, 0.18),
  }),
  leap: now({
    stamps: [flat('ring', 'aim', 0, 0.6)],
    scatter: scatter('puff', 'self', 5, DUST, 0.5, 0.6, 0.9, 0, 0.18),
  }),
  buff: now({ stamps: [flat('sigil', 'self', 1.4, 0.9)], scatter: scatter('spark', 'self', 6, GOLD) }),
  heal: now({
    stamps: [flat('ring', 'self', 1.6, 0.5)],
    scatter: scatter('heal', 'self', 7, LEAFY, 0.6, 1.1, 0, 0, 0.16, 0.9),
  }),
  barrier: now({ stamps: [worn('hex', 1.25, 0.9, 0.9)] }),
  chain: now({ stamps: [upright('burst', 'aim', 0.6, 0.25, 1)], scatter: scatter('spark', 'aim', 7) }),
  trap: now({ stamps: [flat('mark', 'aim', 0, 0.9)] }),
  inscribe: now({ stamps: [flat('mark', 'aim', 0, 0.9), flat('asterisk', 'aim', 1, 0.9)] }),
  mark: now({ stamps: [flat('sigil', 'aim', 1.2, 0.9)] }),
  beam: now({ stamps: [line('lane', 8, 0.7, 0.5)] }),
  // The aim of a swap is where its partner stood: both ends are marked.
  swap: now({
    stamps: [flat('loop', 'self', 1.1, 0.5), flat('loop', 'aim', 1.1, 0.5)],
    scatter: scatter('puff', 'self', 5, DUST, 0.5, 0.6, 0.9, 0, 0.18),
  }),
  command: now({ stamps: [line('streak', 3, 0.12, 0.3)] }),
  summon: now({
    stamps: [flat('dashring', 'aim', 0.8, 0.5)],
    scatter: { ...scatter('puff', 'aim', 5, OCHRE, 0.5, 0.6, 0.9, 0, 0.18), t: 150 },
  }),
  rally: now({ stamps: [{ ...flat('ring', 'self', 0.6, 0.6, OCHRE), grow: 4 }] }),
};

/** A guide ring on the aim point. */
const aimRing = (life: number, color: Vec3, size = 0): Stamp => flat('dashring', 'aim', size, life, color);
/** The "!" over a Taunted foe. */
const BANG = worn('bang', 0.35, 0.9, 2.4, WHITE);
/** Dust thrown up around a point. */
const dustUp = (at: At, count: number): Scatter => scatter('puff', at, count, DUST, 0.7, 0.7, 1.3, 0, 0.18, 0.5);
/** Chips and ash flakes flung up around a point. */
const flakes = (at: At, count: number, color: Vec3, rise = 3): Scatter =>
  scatter('bit', at, count, color, 0.6, rise, 1.8, 4, 0.12, 0.7);

// Warden: chalk.
const strikeWind: Phase = { stamps: [flat('slash', 'self', 0.6, UNTIL_RELEASE, ASH)] };
const chalkArc = (size: number): Stamp => flat('slash', 'self', size, 0.25, WHITE);
const chalkDust = (count: number): Phase => ({
  stamps: [],
  scatter: scatter('puff', 'self', count, WHITE, 0.4, 1.4, 1.4, 3, 0.12, 0.35),
});
const bashWind: Phase = { stamps: [worn('hex', 0.45, UNTIL_RELEASE, 1, WHITE)] };
const bashRelease: Phase = {
  stamps: [line('lane', 2.4, 0.9, 0.22, WHITE), flat('ripple', 'self', 1.6, 0.4, ASH)],
};
const cleaveWind: Phase = { stamps: [flat('dashring', 'self', 3, UNTIL_RELEASE, ASH)] };
const cleaveArc: Phase = {
  stamps: [flat('slash', 'self', 3, 0.32, WHITE), more(flat('slash', 'self', 2.7, 0.3, ASH), { t: 50 })],
};
const cracked = (size: number, life: number, color: Vec3): Phase => ({
  stamps: [flat('crack', 'self', size, life, color)],
});
const whirl = (spin: number, ms: number, pulse: Omit<Pulse, 'to'>): SkillFxRecipe => ({
  wind: { stamps: [under('vortex', 0.8, UNTIL_RELEASE, WHITE)] },
  release: {
    stamps: [
      held(more(under('vortex', radii(1), ms / 1000, WHITE), { spin, alpha: 0.7 })),
      // A held ring is drawn at three quarters of its size.
      held(under('ring', radii(1.3), ms / 1000, ASH)),
    ],
  },
  pulse: { ...pulse, to: ms },
});
const whirlDust: Omit<Pulse, 'to'> = {
  stamps: [],
  scatter: scatter('puff', 'self', 2, WHITE, 0.4, 1, 1, 0, 0.1, 0.3),
};
const pyreWind: Phase = { stamps: [line('dots', 7, 0.3, UNTIL_RELEASE, FLAME)] };
const scorchLine = (len: number, size: number): Stamp => more(line('inkblot', len, size, 1.5, CHAR), { alpha: 0.5 });
const ironWind: Phase = { stamps: [worn('hex', 1, UNTIL_RELEASE, 0.9, ASH)] };
const ironHex = worn('hex', 1.25, 0.9, 0.9, WHITE);
const leapWind: Phase = { stamps: [line('dots', 0, 0.2, 0.5, WHITE), aimRing(0.5, WHITE)] };
/** A leap fires as it is cast; what it lands with comes `air` ms later. */
const leapLand = (air: number, extra: Stamp[]): Phase => ({
  stamps: [
    more(flat('crack', 'aim', radii(0.8), 0.9, WHITE), { t: air }),
    more(flat('shock', 'aim', 0, 0.4, ASH), { t: air, light: true }),
    ...extra,
  ],
  scatter: { ...dustUp('aim', 6), t: air },
});
const comet = more(flat('streak', 'self', 0.4, 0, WHITE), { fly: true });
const skid: Phase = { stamps: [line('underline', 2, 0.6, 0.4, ASH), out('underline', 2.4, 0.6, 0.4, ASH)] };
const charge = (width: number, life: number): Phase => ({
  stamps: [line('lane', 9, width, life, WHITE)],
  scatter: dustUp('self', 5),
});
/** Earthsplitter's blast falls 450 ms after the release. */
const split = (crack: Stamp, extra: Stamp[]): SkillFxRecipe => ({
  wind: { stamps: [worn('ring', 1, UNTIL_RELEASE, 1.8, WHITE)] },
  release: { stamps: [flat('slash', 'self', 1.8, 0.25, WHITE)] },
  impact: {
    stamps: [more(crack, { t: 450 }), more(flat('shock', 'aim', 0, 0.4, ASH), { t: 450, light: true }), ...extra],
    scatter: { ...flakes('aim', 8, ASH), t: 450 },
  },
});
const faultLine = line('crack', 0, 0.8, 1.1, WHITE);
const lastStand = (ms: number): SkillFxRecipe => ({
  wind: { stamps: [more(pillar('self', 0.6, UNTIL_RELEASE, 3, WHITE), { follow: true })] },
  release: {
    stamps: [
      held(under('ring', 1.4, ms / 1000, WHITE)),
      more(held(worn('sigil', 0.8, ms / 1000, 2.6, WHITE)), { light: true }),
    ],
    // The end: the life the stand held back.
    scatter: { ...scatter('heal', 'self', 6, LEAFY, 0.6, 1.1, 0, 0, 0.16, 0.9), t: ms, follow: true },
  },
});

// Emberwright: crayon for fire, hatching for frost, graphite and sky blue for storm.
const sparkWind: Phase = { stamps: [upright('caret', 'self', 0.25, UNTIL_RELEASE, 1.3, INK)] };
const bolt = line('laser', 0, 0.08, 0.18, SKY);
const boltBurst = upright('burst', 'aim', 0.4, 0.18, 1, SKY);
const frostWind: Phase = { stamps: [upright('snowflake', 'self', 0.25, UNTIL_RELEASE, 1.3, FROST)] };
const shard = more(flat('streak', 'self', 0.2, 0, FROST), { fly: true });
const rimeStar = upright('snowflake', 'aim', 0.6, 0.4, 1, FROST);
const moteWind: Phase = { stamps: [upright('loop', 'self', 0.2, UNTIL_RELEASE, 1.2, FLAME)] };
const ember = more(upright('burst', 'self', 0.25, 0, 1, FLAME), { fly: true });
const emberStain = flat('inkblot', 'aim', 0.6, 0.7, CHAR);
const emberSparks = (count: number): Scatter => scatter('spark', 'aim', count, FLAME, 0.3, 1.8, 1.4, 3, 0.12, 0.3);
const boltWind: Phase = { stamps: [upright('scrawl', 'self', 0.4, UNTIL_RELEASE, 1.2, FLAME)] };
const emberBolt = more(flat('streak', 'self', 0.35, 0, FLAME), { fly: true });
const boltRelease: Phase = { stamps: [emberBolt], scatter: scatter('bit', 'self', 4, ASH, 0.3, 1.2, 1, 3, 0.1, 0.4) };
const boltImpact: Phase = {
  stamps: [more(flat('flames', 'aim', 0.8, 0.5, FLAME), { light: true }), flat('inkblot', 'aim', 0.7, 1.2, CHAR)],
};
const lanceWind: Phase = {
  stamps: [upright('strike', 'self', 0.6, UNTIL_RELEASE, 1.2, FROST)],
  scatter: scatter('puff', 'self', 2, WHITE, 0.3, 0.6, 0.5, 0, 0.14, 0.3),
};
const lance: Phase = { stamps: [line('laser', 10, 0.15, 0.26, FROST)] };
const frostChips = (count: number): Scatter => scatter('bit', 'self', count, FROST, 0.4, 1.6, 1.4, 4, 0.1, 0.4);
const ruleWind: Phase = { stamps: [upright('frostchime', 'self', 0.3, UNTIL_RELEASE, 1.4, FROST)] };
const ruleRelease: Phase = { stamps: [], scatter: scatter('puff', 'aim', 4, WHITE, 0.8, 0.5, 0.7, 0, 0.16, 0.5) };
const hammerWind: Phase = { stamps: [worn('frosthammer', 0.55, UNTIL_RELEASE, 2.1, FROST)] };
/** The ring of the hammer on what it struck. */
const hammerHit = (size: number): Phase => ({ stamps: [upright('frostring', 'self', size, 0.3, 1, FROST)] });
const chainWind: Phase = { stamps: [upright('asterisk', 'self', 0.3, UNTIL_RELEASE, 1.4, INK)] };
const chainArc: Phase = { stamps: [line('arc', 0, 0.6, 0.25, VIOLET)] };
const chainHit: Phase = { stamps: [upright('burst', 'self', 0.4, 0.18, 1, VIOLET)] };
const cauterWind: Phase = { stamps: [more(under('inkblot', 0.9, UNTIL_RELEASE, CHAR), { alpha: 0.5, grow: -2.5 })] };
const cauterTwist = more(under('vortex', 1.2, 0.6, FLAME), { spin: 6 });
const cauterHeal = (count: number): Scatter => scatter('heal', 'self', count, GOLD, 0.7, 1, 0, 0, 0.16, 0.9);
const wardWind: Phase = { stamps: [flat('dashring', 'self', 0, UNTIL_RELEASE, FROST)] };
const wreathWind: Phase = { stamps: [flat('ring', 'self', 0.9, UNTIL_RELEASE, FLAME)] };
/** A flame wreath of `count` tongues about the caster. */
const wreath = (count: number): Phase => ({
  stamps: [
    ...Array.from({ length: count }, (_, i) =>
      more(out('flames', 2.7, 0.5, 0.4, FLAME), { turn: (i * 360 * DEG) / count }),
    ),
    flat('shock', 'self', 0, 0.38, FLAME),
    held(more(under('ring', 1.4, 4, GOLD), { alpha: 0.4 })),
  ],
});
const emberLand: Stamp[] = [
  more(flat('flames', 'aim', 1, 0.6, FLAME), { t: 250, light: true }),
  more(flat('inkblot', 'aim', 1.2, 1.5, CHAR), { t: 250 }),
];
const emberHop: Phase = { stamps: [more(flat('streak', 'self', 0.4, 0, FLAME), { fly: true })] };
const hopWind: Phase = { stamps: [aimRing(0.25, FLAME, 1.2)] };
/** Inkfall's blot falls 900 ms after the release, and its guide stands until then. */
const fallWind: Phase = { stamps: [aimRing(1.1, CHAR), flat('mark', 'aim', 0, 1.1, FLAME)] };
const inkfall = (size: number, lake: Stamp, pulse?: Pulse): SkillFxRecipe => ({
  wind: fallWind,
  release: { stamps: [] },
  impact: {
    stamps: [
      more(lake, { t: 900 }),
      more(flat('flames', 'aim', radii(size * 0.8), 0.5, FLAME), { t: 900, light: true }),
    ],
    scatter: { ...flakes('aim', 6, CHAR), t: 900 },
  },
  pulse,
  shake: 0.1,
  shakeAt: 900,
});
const ventWind: Phase = { stamps: [flat('crack', 'self', 1.2, UNTIL_RELEASE, CHAR)] };
const firestorm = (size: number, extra: Stamp[]): SkillFxRecipe => ({
  wind: { stamps: [flat('vortex', 'self', 1, UNTIL_RELEASE, FLAME)] },
  release: {
    stamps: [
      held(more(under('vortex', radii(size), 9, FLAME), { spin: 6, alpha: 0.6 })),
      held(more(under('zone', radii(size), 9, FLAME), { alpha: 0.3 })),
      ...extra,
    ],
    scatter: { ...flakes('self', 6, ASH, 2), t: 9000, follow: true },
  },
  pulse: { stamps: [flat('flames', 'self', 0.35, 0.3, FLAME)], to: 9000, every: 500 },
});
const stormWind: Phase = { stamps: [under('dashring', 0, UNTIL_RELEASE, INK)] };
// The Kiln's fired clay. The shell, the shut door and what they burst into are the web app's (kiln-fx.ts).
const glazeWind: Phase = { stamps: [worn('kilnshard', 0.3, UNTIL_RELEASE, 2.1, OCHRE)] };
const glazeSet: Phase = { stamps: [], scatter: scatter('kilnshard', 'self', 6, OCHRE, 0.9, 1.2, -1.4, 3, 0.16, 0.45) };
// Wide Spark's six are thin strokes: six of the whole ember are over a basic skill's budget.
const littleEmber = more(ember, { shape: 'spark', size: 0.22 });
/** Embers of the Cinderling, each flying its own way, in degrees off the aim. */
const emberFan = (one: Stamp, turns: readonly number[]): Phase => ({ stamps: spread(one, turns) });
const stormEdge = held(more(under('arc', radii(1), 5, INK), { spin: 5 }));
// The Storm-Nib's violet. Its nibs, their lines and Ruled Bolt's charge and beam are the web app's (nib-fx.ts): the
// cast event's delay is shorter than that charge.
const setNibWind: Phase = { stamps: [upright('nibfly', 'self', 0.28, UNTIL_RELEASE, 2, VIOLET)] };
const lunge: Phase = {
  stamps: [line('lane', 0, 0.5, 0.35, VIOLET)],
  scatter: scatter('spark', 'self', 5, VIOLET, 0.4, 1.6, 1.4, 3, 0.14, 0.3),
};

// Strider: fine graphite and ruler lines; poison green and violet.
const nockWind: Phase = { stamps: [upright('caret', 'self', 0.2, UNTIL_RELEASE, 1.3, INK)] };
const arrow = more(flat('streak', 'self', 0.12, 0, INK), { fly: true });
const arrowHit: Phase = { stamps: [upright('burst', 'self', 0.3, 0.15, 1, INK)] };
/** A star over a struck foe: a crosshair or a stun. */
const foeStar = (life: number, color: Vec3, size = 0.3): Stamp => upright('asterisk', 'self', size, life, 2.4, color);
const FAN = [-18, -9, 0, 9, 18] as const;
const fan: Phase = { stamps: spread(line('dots', 6, 0.08, UNTIL_RELEASE, INK), FAN) };
const fanShot: Phase = { stamps: spread(arrow, FAN) };
// The Needle: dark steel and mustard thread. What it does to whoever it strikes, and every thread that stays, are
// strider-needle.ts's held quads.
const { STEEL, THREAD } = STRIDER_COLORS;
/** Two stitching strokes on the ground toward the foe, one after the other. */
const cuts: Stamp[] = [-0.28, 0.28].map((side, i) =>
  more(line('ndlneedle', 1.5, 0.085, 0.18, STEEL), { side, t: 60 * i }),
);
/** A loose end of thread, `len` metres out from the caster (0: as far as the aim). */
const looseEnd = (len: number, life: number): Stamp => line('ndlthread', len, 0.11, life, THREAD);
const thornWind: Phase = { stamps: [upright('spikes', 'self', 0.2, UNTIL_RELEASE, 1.3, POISON)] };
const thorn = more(flat('streak', 'self', 0.14, 0, POISON), { fly: true });
const drip: Phase = { stamps: [], scatter: scatter('mote', 'self', 4, POISON, 0.3, 1.6, 1.2, 4, 0.08, 0.6) };
// The Wind-Bow: folded paper and moving air. Its arrows in flight, lines of air, volley and eye are strider-wind.ts's
// held quads, which know whose they are: here the shreds of paper and the dust.
const { TEAL, PAPER } = STRIDER_COLORS;
/** Shreds of paper flung off a point. */
const shreds = (count: number, color: Vec3 = PAPER): Scatter =>
  scatter('bit', 'self', count, color, 0.35, 1.8, 1.5, 4, 0.11, 0.45);
const nocked: Phase = { stamps: [], scatter: scatter('puff', 'self', 2, WHITE, 0.3, 0.6, 0.5, 0, 0.14, 0.35) };
const snapped: Phase = { stamps: [], scatter: shreds(4) };
const windHit: Phase = { stamps: [], scatter: shreds(3, TEAL) };
/** A trap's loop, `side` metres across the aim, armed for the content's twelve seconds. */
const snare = (side: number): Stamp => held(more(flat('loop', 'aim', 0.8, 12, INK), { side }));
const snaretrap = (sides: readonly number[]): SkillFxRecipe => ({
  release: { stamps: sides.map(snare) },
  sprung: {
    stamps: [flat('links', 'aim', 0.6, 0.9, INK), upright('asterisk', 'aim', 0.3, 2, 2.4, INK)],
    sides,
    to: 12000,
  },
});
const caltrops = (at: At): SkillFxRecipe => ({
  release: {
    stamps: [held(flat('spikes', at, 0, 5, ASH))],
    scatter: scatter('bit', at, 6, ASH, 1.6, 1.6, 1, 4, 0.1, 0.4),
  },
  pulse: { stamps: [], scatter: scatter('spark', 'self', 2, ASH, 0.3, 1.6, 1.2, 3, 0.1, 0.25), to: 5000, every: 500 },
});
const mist: Scatter = scatter('puff', 'self', 3, WHITE, 0.5, 0.6, 0.8, 0, 0.15, 0.5);
const tumbleMarks: Stamp[] = [
  flat('arc', 'self', 0.6, 0.2, INK),
  line('lane', 5.5, 0.4, 0.35, WHITE),
  more(line('dots', 6, 0.08, 0.6, INK), { own: true }),
];
/** A leap lands 450 ms on: dust where the hero comes down. The hook, its line and the ring are strider-needle.ts's. */
const hookLand: Phase = {
  stamps: [],
  scatter: { ...scatter('puff', 'aim', 4, WHITE, 0.6, 0.7, 1.2, 0, 0.15, 0.5), t: 450 },
};
/** Taut Line: a needle left standing where the leap began, for as long as it can pull the hero back. */
const hookPin: Phase = {
  stamps: [
    held(more(upright('ndlneedle', 'self', 0.13, 3.45, 0.6, STEEL), { tall: 5, rot: Math.PI })),
    held(flat('ndlstitch', 'self', 0.75, 3.45, THREAD)),
  ],
};
/** Where the arrows of a rain fall, metres past and across the aim. */
const RAIN_AT: readonly (readonly [number, number])[] = [
  [0, 0],
  [1.8, -1.2],
  [-1.4, 1.6],
  [0.6, 2.4],
  [-2.2, -0.8],
  [2.4, 0.9],
  [-0.5, -2.3],
  [1.1, -0.3],
  [-1, 0.4],
  [0.2, 1.2],
];
/** An arrow coming down out of the air. */
const falling = (at: At, color: Vec3): Stamp => more(upright('streak', at, 0.14, 0.35, 0.3, color), { fall: 4.9 });
const rainShafts = (count: number, color: Vec3): Phase => ({
  stamps: RAIN_AT.slice(0, count).map(([ahead, side], i) => more(falling('aim', color), { ahead, side, t: 40 * i })),
});
const stuck = (color: Vec3): Scatter => ({ ...scatter('bit', 'aim', 6, color, 2.4, 0, 0, 0, 0.12, 0.6), t: 400 });
const rainWind = (color: Vec3): Phase => ({ stamps: [aimRing(UNTIL_RELEASE, color)] });
/** Four ticks closing on the quarry, then the mark that rides it for the content's eight seconds. */
const markWind: Phase = {
  stamps: [
    [0.9, 0],
    [-0.9, 0],
    [0, 0.9],
    [0, -0.9],
  ].map(([ahead, side]) => more(flat('caret', 'aim', 0.2, UNTIL_RELEASE, INK), { ahead, side })),
};
const huntersMark = (ring: number): SkillFxRecipe => ({
  wind: markWind,
  release: {
    stamps: [
      held(more(upright('asterisk', 'aim', 0.35, 8, 2.6, INK), { follow: true, spin: 1 })),
      flat('ring', 'aim', ring, 0.6, INK),
    ],
  },
});
/** The string drawn. A SkillCast's hit delay stops at 630 ms and the draw takes longer: the shot comes 200 ms on. */
const stringWind: Phase = { stamps: [], scatter: scatter('puff', 'self', 3, WHITE, 0.9, 0.4, 0.3, 0, 0.16, 0.55) };
const loosed: Phase = { stamps: [more(flat('ripple', 'self', 1.8, 0.35, PAPER), { t: 200, light: true })] };
const flask = more(upright('burst', 'self', 0.25, 0, 1, POISON), { fly: true });
/** A Venom Burst's circle falls 350 ms after the release. */
const venom = (flasks: Stamp[], size: number, extra: Stamp[]): SkillFxRecipe => ({
  wind: { stamps: [aimRing(UNTIL_RELEASE, POISON)] },
  release: { stamps: flasks },
  impact: {
    stamps: [more(flat('inkblot', 'aim', radii(size), 1.1, POISON), { t: 350 }), ...extra],
    scatter: { ...scatter('mote', 'aim', 6, POISON, 1, 2.4, 1.6, 6, 0.1, 0.5), t: 350 },
  },
});
const dusk: Phase = { stamps: [more(flat('ring', 'self', 0, UNTIL_RELEASE, STEEL), { grow: -0.5 })] };
/** A needle falling point down, `turn` degrees round the caster and `ahead` metres out. */
const needleFall = (turn: number, ahead: number, t: number): Stamp => ({
  ...upright('ndlneedle', 'line', 0.1, 0.36, 0.7, STEEL),
  ahead,
  turn: turn * DEG,
  tall: 6,
  rot: Math.PI,
  fall: 4,
  t,
});
const nightRelease: Phase = {
  stamps: [
    flat('zone', 'self', 0, 1.6, STEEL),
    // Every other needle is the player's own: another's dusk is thinner.
    ...[20, 80, 140, 200, 260, 320].map((turn, i) =>
      more(needleFall(turn, i & 1 ? 4.4 : 2.7, ((i * 5) % 6) * 40), { own: (i & 1) === 1 }),
    ),
  ],
};

// Tamer: ochre and charcoal. The companions draw themselves (pet-archetypes.js); these are the strokes around them.
const lash = (len: number): SkillFxRecipe => ({
  wind: { stamps: [upright('loop', 'self', 0.3, UNTIL_RELEASE, 1.2, CHAR)] },
  release: { stamps: [line('strike', len, 0.1, 0.22, OCHRE)] },
  // Pointed.
  onHit: { stamps: [upright('caret', 'self', 0.3, 1.2, 2.4, CHAR)] },
});
const sketching = (...stamps: Stamp[]): SkillFxRecipe => ({ wind: { stamps }, release: { stamps: [] } });
const featherTick = (side: number): Stamp =>
  more(upright('strike', 'self', 0.06, UNTIL_RELEASE, 1.6, OCHRE), { side, tall: 3.3, rot: side });
/** A stroke from a companion toward the pack's aim. */
const tug = line('streak', 1.2, 0.15, 0.3, OCHRE);
/** Three ticks at one end of a swap. */
const scamperTicks = (at: At): Stamp[] =>
  [-0.4, 0, 0.4].map((side) => more(upright('streak', at, 0.2, 0.25, 1, OCHRE), { side }));
/** A Bound is 500 ms in the air. */
const boundLand = (extra: Stamp[]): Phase => ({
  stamps: [more(flat('ripple', 'aim', 1.6, 0.4, CHAR), { t: 500 }), ...extra],
  scatter: { ...dustUp('aim', 6), t: 500 },
});
const bound: SkillFxRecipe = {
  release: { stamps: [aimRing(0.5, OCHRE, 1.4), flat('streak', 'self', 0.35, 0.3, OCHRE)] },
  impact: boundLand([]),
};

// Glossator: indigo ink and the red pen. The player's own Words are held quads of resource-fx.ts.
/** The bold loop: the hand of Night (`word`'s variant 0). */
const LOOP_HAND = 0;
/** Another hero's Word: the ink it was primed in is not seen, so it is written in Night. */
const theirWord = (m: Stamp): Stamp => more(m, { others: true, rot: LOOP_HAND, color: INDIGO });
const beadWind: Phase = { stamps: [upright('mote', 'self', 0.12, UNTIL_RELEASE, 1.3, INDIGO)] };
/** A drop sent from the quill to the aim. */
const bead = more(upright('mote', 'self', 0.18, 0, 1, INDIGO), { fly: true });
const blotted = (size: number, life: number, color: Vec3 = INDIGO): Stamp => flat('inkblot', 'aim', size, life, color);
const drops = (count: number, color: Vec3, life = 0.4): Scatter =>
  scatter('mote', 'aim', count, color, 0.4, 2.2, 1.6, 8, 0.08, life);
const nibWind: Phase = {
  stamps: [-0.25, 0.25].map((side) =>
    more(upright('strike', 'self', 0.06, UNTIL_RELEASE, 1.1, ASH), { side, tall: 5, rot: side * 3 }),
  ),
};
// Two slashes, the Red-Pen's cut sign: red ink on the blade's stroke.
const nibArcs = (size: number, life: number, color: Vec3 = ASH): Stamp[] => [
  flat('slash', 'self', size, life, color),
  more(flat('slash', 'self', size, life, color), { t: 70, turn: 70 * DEG }),
];
const nibHit: Phase = { stamps: [upright('strike', 'self', 0.08, 0.4, 1.1, ASH)] };
const redBead: Phase = { stamps: [upright('mote', 'self', 0.12, UNTIL_RELEASE, 1.3, RED)] };
const redStreak = more(upright('streak', 'self', 0.18, 0, 1, RED), { fly: true });
const penWind: Phase = { stamps: [more(worn('strike', 0.6, UNTIL_RELEASE, 1.6, INDIGO), { tall: 0.2 })] };
const struckLine = line('strike', 9, 0.35, 0.7, INDIGO);
/** The Blot a finisher with 80 ink leaves: the sim's own blast, a moment after the strike. */
const finisherBlot: Falls = { stamps: [blotted(0.9, 1.2)], from: 100, to: 900 };
const struckOut = (extra: Stamp[]): SkillFxRecipe => ({
  wind: penWind,
  release: { stamps: [struckLine, ...extra] },
  falls: finisherBlot,
});
/** A Blot falls 400 ms after the release. */
const blotFall = (lands: Phase, pulse?: Pulse): SkillFxRecipe => ({
  wind: { stamps: [upright('mote', 'aim', 0.4, UNTIL_RELEASE, 2.4, INDIGO)] },
  release: { stamps: [] },
  falls: { ...lands, from: 250, to: 900 },
  pulse,
});
const blotPool = (size: number, life: number): Stamp => flat('inkblot', 'aim', size, life, INDIGO);
const blotDrops = drops(6, INDIGO);
const writeWind: Phase = { stamps: [flat('mark', 'aim', 0.6, UNTIL_RELEASE, INDIGO)] };
const written = (size: number, extra: Stamp[]): SkillFxRecipe => ({
  wind: writeWind,
  release: { stamps: [held(theirWord(flat('word', 'aim', size, 20))), ...extra] },
  // Another hero's Word goes when its blast comes.
  sprung: { stamps: [], sides: [0], to: 20000, others: true },
});
const stetWind: Phase = { stamps: [line('dots', 1.4, 0.1, UNTIL_RELEASE, RED)] };
const stet = (extra: Stamp[]): SkillFxRecipe => ({
  wind: stetWind,
  release: {
    stamps: [more(under('ring', 1, 0.5, WHITE), { grow: -0.4 }), ...extra],
    scatter: scatter('bit', 'self', 4, WHITE, 0.6, 2.6, 0.2, 0, 0.1, 0.5),
  },
});
/** The Words of Binding at the feet; the player's own are resource-fx.ts's. */
const binding: SkillFxRecipe = {
  wind: { stamps: [upright('asterisk', 'self', 0.2, UNTIL_RELEASE, 0.4, INDIGO)] },
  release: { stamps: [flat('loop', 'self', 1, 0.9, INDIGO), theirWord(flat('word', 'self', 0.8, 2.5))] },
};
const turnedPage: Stamp[] = [
  line('lane', 7, 0.6, 0.4, ASH),
  upright('sheet', 'self', 0.8, 0.5, 1, WHITE),
  more(line('inkblot', 7, 0.4, 1.5, INDIGO), { alpha: 0.5 }),
];
const proofMark: Stamp[] = [
  line('loop', 0, 0.4, 0.4, RED),
  upright('streak', 'self', 0.2, 0.25, 1, RED),
  upright('streak', 'aim', 0.2, 0.25, 1, RED),
  upright('caret', 'self', 0.3, 0.7, 2.2, RED),
  upright('caret', 'aim', 0.3, 0.7, 2.2, RED),
];
const circled = (rings: Stamp[]): SkillFxRecipe => ({
  wind: { stamps: [upright('caret', 'aim', 0.2, UNTIL_RELEASE, 2, RED)] },
  release: { stamps: rings },
});
const circleRing = held(flat('loop', 'aim', radii(1), 9, RED));
/** One jump of a red line, for Redline and the free ones of The Red Pen. */
const redJump: Chain = { shape: 'strike', size: 0.06, life: 0.25, color: RED };
// The Sketch-Guard: graphite and blueprint blue (gloss-guard.ts draws the soldiers' own marks).
const BLUEPRINT: Vec3 = [0.29, 0.455, 0.68];
const GRAPHITE: Vec3 = [0.36, 0.34, 0.33];
// The Blank Page: green-ochre ink on paper white (gloss-kit.ts's PAGE_GREEN is the same ink for the Words).
const GREEN: Vec3 = [0.42, 0.5, 0.17];
const sketchWind: Phase = { stamps: [flat('scrawl', 'self', 0.8, UNTIL_RELEASE, GRAPHITE)] };
const draft: SkillFxRecipe = {
  wind: sketchWind,
  release: {
    stamps: [flat('dashring', 'self', 1.6, 0.8, BLUEPRINT)],
    scatter: scatter('bit', 'self', 4, GRAPHITE, 0.8, 1.4, 1.2, 3, 0.1, 0.5),
  },
  falls: { stamps: [blotted(0.9, 1.2)], from: 100, to: 700 },
};
/** Palimpsest's two readings come 600 and 1100 ms after the release. */
const palimpsest = (color: Vec3, second: Vec3, onHit?: Phase): SkillFxRecipe => ({
  wind: { stamps: [more(flat('word', 'self', 2, UNTIL_RELEASE, ASH), { alpha: 0.3 })] },
  release: {
    stamps: [0, 120, 240].map((deg) =>
      more(out('word', 2, 0.7, 0.6, INDIGO), { turn: deg * DEG, others: true, rot: LOOP_HAND }),
    ),
  },
  impact: {
    stamps: [
      more(flat('shock', 'self', 0, 0.4, color), { t: 600, light: true }),
      more(flat('shock', 'self', 0, 0.4, second), { t: 1100 }),
    ],
  },
  onHit,
});

// Cyborg: the cyan technical pen on graph paper. Skills that send jumps or blasts draw on the sim's own events.
const lockWind: Phase = { stamps: [upright('caret', 'self', 0.2, UNTIL_RELEASE, 1.3, CYAN)] };
const laser = line('laser', 22, 0.06, 0.16, CYAN);
const laserHit: Phase = { stamps: [], scatter: scatter('bit', 'self', 2, CYAN, 0.3, 1.6, 1.4, 4, 0.08, 0.25) };
const laserJumps: Chain = { shape: 'laser', size: 0.06, life: 0.2, color: CYAN };
const fistWind: Phase = {
  stamps: [-0.25, 0.25].map((side) => more(worn('strike', 0.5, UNTIL_RELEASE, 1, CYAN), { side, tall: 0.2 })),
};
const rails = (turns: readonly number[]): Stamp[] =>
  turns.flatMap((deg) =>
    [-0.25, 0.25].map((side) => more(line('strike', 22, 0.04, UNTIL_RELEASE, CYAN), { side, turn: deg * DEG })),
  );
const scanBeam = (size: number): Stamp => line('beam', 22, size, 0.45, CYAN);
const scanned: Phase = { stamps: [], scatter: scatter('bit', 'self', 1, WHITE, 0.2, 1.4, 1, 3, 0.08, 0.2) };
const HEADS = [-18, 0, 18] as const;
const descentWind: Phase = {
  stamps: [1, 0.7, 0.4].map((n) => flat('dashring', 'aim', radii(n), UNTIL_RELEASE, CYAN)),
};
const descent = (impact?: Phase): SkillFxRecipe => ({
  wind: descentWind,
  release: { stamps: [] },
  impact,
  // The last of the strikes has fallen by then, Enhance's four more with it.
  falls: { stamps: [pillar('aim', 0.4, 0.22, 5, CYAN), flat('ring', 'aim', 1.2, 0.4, CYAN)], from: 200, to: 1500 },
});
const wallWind: Phase = { stamps: [flat('hex', 'self', 0.9, UNTIL_RELEASE, CYAN)] };
const firewall = (extra: Stamp[]): SkillFxRecipe => ({
  wind: wallWind,
  release: {
    stamps: [
      held(more(worn('hex', 0.9, 6, 0.9, CYAN), { alpha: 0.5 })),
      flat('ripple', 'self', 0, 0.4, CYAN),
      ...extra,
    ],
  },
  onHit: { stamps: [], scatter: scatter('spark', 'self', 2, CYAN, 0.3, 1.8, 1.4, 3, 0.12, 0.3) },
});
const hallucination = (impact?: Phase): SkillFxRecipe => ({
  wind: {
    stamps: [flat('ring', 'self', 0, UNTIL_RELEASE, VIOLET), flat('ring', 'self', radii(0.8), UNTIL_RELEASE, CYAN)],
  },
  release: {
    stamps: [more(flat('shock', 'self', 0, 0.4, VIOLET), { light: true })],
    scatter: scatter('bit', 'self', 6, CYAN, 2.5, 1.6, 1.4, 3, 0.1, 0.4),
  },
  impact,
  onHit: { stamps: [upright('loop', 'self', 0.3, 0.9, 2.2, VIOLET)] },
});
const drones = (hit: Pulse['stamps'], scatterOf?: Scatter): SkillFxRecipe => ({
  wind: { stamps: [-0.7, 0.7].map((side) => more(worn('hex', 0.15, UNTIL_RELEASE, 1.6, CYAN), { side })) },
  release: { stamps: [flat('ripple', 'self', 1.6, 0.4, CYAN)] },
  pulse: { stamps: hit, scatter: scatterOf, to: 8000 },
});
const droneTick = scatter('bit', 'self', 1, CYAN, 0.2, 1.4, 1, 3, 0.08, 0.2);
/** A Singularity pulls for 3.5 seconds, then collapses. */
const collapse = (end: Stamp[]): SkillFxRecipe => ({
  wind: { stamps: [more(flat('vortex', 'aim', 0, UNTIL_RELEASE, CYAN), { spin: -3 })] },
  release: {
    stamps: [
      held(more(flat('vortex', 'aim', 0, 3.5, INK), { spin: -6 })),
      held(more(flat('grid', 'aim', 0, 3.5, CYAN), { alpha: 0.4 })),
    ],
  },
  impact: { stamps: end },
});
/** Scaling Law lands 1100 ms after the release. */
const scalingLaw = (extra: Stamp[]): SkillFxRecipe => ({
  wind: { stamps: [aimRing(UNTIL_RELEASE, CYAN)] },
  release: { stamps: [aimRing(1.1, CYAN)] },
  impact: {
    stamps: [
      more(pillar('aim', 4.4, 0.5, 2, CYAN), { t: 1100 }),
      more(flat('grid', 'aim', 0, 1.2, CYAN), { t: 1100 }),
      more(flat('shock', 'aim', 0, 0.45, CYAN), { t: 1100, light: true }),
      ...extra,
    ],
  },
  shake: 0.2,
  shakeAt: 1100,
});
const gradientWind: Phase = { stamps: [upright('caret', 'self', 0.25, UNTIL_RELEASE, 1.2, FLAME)] };
const backShot = more(upright('streak', 'self', 0.2, 0, 1, FLAME), { fly: true });
const backprop = (shots: Stamp[]): SkillFxRecipe => ({
  wind: gradientWind,
  release: { stamps: shots },
  impact: { stamps: [upright('burst', 'aim', 0.6, 0.18, 1, CYAN)] },
  onHit: { stamps: [], scatter: scatter('spark', 'self', 2, FLAME, 0.3, 1.8, 1.4, 3, 0.12, 0.3) },
});
const quantize = (impact?: Phase): SkillFxRecipe => ({
  wind: { stamps: [more(flat('grid', 'self', 0, UNTIL_RELEASE, FROST), { alpha: 0.5 })] },
  release: { stamps: [flat('shock', 'self', 0, 0.4, FROST)] },
  impact,
  onHit: { stamps: [flat('hex', 'self', 0.6, 1.2, FROST)] },
});
const ROLL = 12;
/** The flag where the dash began. */
const checkpoint = held(flat('pin', 'self', 0.3, 3, CYAN));
/** A dash `len` metres long (0: to the aim point), and the dots back to its flag once the hero is there. */
const rolled = (len: number, extra: Stamp[]): SkillFxRecipe => ({
  release: {
    stamps: [
      checkpoint,
      line('lane', len, 0.5, 0.4, CYAN),
      more(line('dots', len, 0.08, 0.9, CYAN), { t: 300 }),
      ...extra,
    ],
  },
});
const benchmark = (size: number, extra: Stamp[]): SkillFxRecipe => ({
  wind: {
    stamps: [
      more(flat('ring', 'self', 1, UNTIL_RELEASE, GOLD), { grow: 6 }),
      more(flat('ring', 'self', 1.8, UNTIL_RELEASE, GOLD), { grow: 8 }),
    ],
  },
  release: {
    stamps: [
      held(more(under('zone', radii(size), 6, FLAME), { alpha: 0.3 })),
      held(more(under('grid', radii(size), 6, CYAN), { alpha: 0.3 })),
      ...extra,
    ],
  },
  pulse: { stamps: [], scatter: scatter('bit', 'self', 1, CYAN, 0.2, 1.4, 1, 3, 0.08, 0.25), to: 6000 },
});

/** Skills with their own drawing, by content id. */
// The Debt Ledger: ruled lines and red pencil.
/** The entry struck through over a foe another hero collects from; the player's own collecting is branch-fx.ts's. */
const redRule = more(upright('strike', 'self', 0.75, 0.4, 1.2, RED), { tall: 0.15, rot: Math.PI / 2, others: true });
const ledgerCuts = (size: number): Stamp[] => [
  more(line('strike', size, 0.11, 0.3, RED), { turn: -0.35 }),
  more(line('strike', size, 0.11, 0.3, RED), { turn: 0.35, t: 90 }),
];
/** Page-Ripper's cone: its reach, and half its angle. */
const PAGE_REACH = 9;
const PAGE_HALF = 0.6;

export const SKILL_FX: Record<string, SkillFxRecipe> = {
  // Warden
  strike: {
    wind: strikeWind,
    release: { stamps: [chalkArc(2)] },
    impact: { stamps: [flat('mark', 'aim', 0.6, 0.5, ASH)] },
    onHit: chalkDust(4),
  },
  // Pommel Check: the blunt end.
  'strike:a': {
    wind: strikeWind,
    release: { stamps: [chalkArc(1.6), line('strike', 2, 0.16, 0.3, ASH)] },
    onHit: {
      stamps: [flat('ripple', 'self', 0.9, 0.35, ASH)],
      scatter: scatter('puff', 'self', 3, WHITE, 0.4, 1.2, 1.2, 3, 0.12, 0.35),
    },
  },
  'strike:b': { wind: strikeWind, release: { stamps: [chalkArc(2.8)] }, onHit: chalkDust(3) },
  bash: { wind: bashWind, release: bashRelease, onHit: { stamps: [BANG] } },
  'bash:a': {
    wind: bashWind,
    release: { stamps: [flat('shock', 'self', 2, 0.4, WHITE)] },
    onHit: { stamps: [BANG] },
  },
  'bash:b': {
    wind: bashWind,
    release: bashRelease,
    onHit: { stamps: [BANG], scatter: scatter('spark', 'self', 2, GOLD, 0.3, 3, 1.4, 3, 0.14, 0.35) },
  },
  cinderstroke: {
    wind: { stamps: [flat('slash', 'self', 0.6, UNTIL_RELEASE, FLAME)] },
    release: {
      stamps: [flat('slash', 'self', 2, 0.28, WHITE), more(flat('slash', 'self', 1.9, 0.26, FLAME), { t: 40 })],
    },
    onHit: { stamps: [upright('flames', 'self', 0.4, 0.6, 0.8, FLAME)], scatter: flakes('self', 2, ASH, 2) },
  },
  'cinderstroke:a': {
    wind: { stamps: [flat('slash', 'self', 0.6, UNTIL_RELEASE, FLAME)] },
    release: { stamps: [flat('slash', 'self', 2.8, 0.3, FLAME)] },
    onHit: { stamps: [upright('flames', 'self', 0.4, 0.6, 0.8, FLAME)], scatter: flakes('self', 3, ASH, 2) },
  },
  cleave: { wind: cleaveWind, release: cleaveArc, onHit: cracked(0.5, 0.7, ASH) },
  // Full Circle.
  'cleave:a': {
    wind: cleaveWind,
    release: { stamps: [flat('shock', 'self', 3, 0.38, WHITE), flat('ring', 'self', 3, 0.45, ASH)] },
    onHit: cracked(0.5, 0.7, ASH),
  },
  // Sundering.
  'cleave:b': { wind: cleaveWind, release: cleaveArc, onHit: cracked(0.6, 0.9, RED) },
  // A spin that walks: its marks stay on the hero while it lasts.
  whirl: whirl(9, 2000, whirlDust),
  // Undertow draws in: it spins the other way, and its pulse points back at the hero.
  'whirl:a': whirl(-9, 2000, { stamps: [line('streak', 1, 0.12, 0.25, WHITE)] }),
  // Long Spin runs until the Rage is gone, about six seconds of drain from a full bar.
  'whirl:b': whirl(9, 6000, whirlDust),
  reaping: {
    wind: { stamps: [flat('arc', 'self', 1.6, UNTIL_RELEASE, RED)] },
    release: {
      stamps: [flat('slash', 'self', 2.8, 0.32, RED), more(flat('slash', 'self', 2.5, 0.28, WHITE), { t: 40 })],
    },
    onHit: { stamps: [redRule], scatter: scatter('mote', 'self', 4, RED, 0.4, 1.4, 1.2, 6, 0.1, 0.6) },
  },
  // Broad Scythe: all the way round.
  'reaping:b': {
    wind: { stamps: [flat('arc', 'self', 1.6, UNTIL_RELEASE, RED)] },
    release: { stamps: [flat('shock', 'self', 2.8, 0.36, RED), flat('slash', 'self', 2.8, 0.3, WHITE)] },
    onHit: { stamps: [redRule], scatter: scatter('mote', 'self', 3, RED, 0.4, 1.4, 1.2, 6, 0.1, 0.6) },
  },
  // The Debt Ledger. The tally, what is collected and what it is worth are branch-fx.ts's.
  debt_cut: {
    wind: { stamps: [line('dots', 1.8, 0.07, UNTIL_RELEASE, RED)] },
    release: { stamps: ledgerCuts(1.9) },
    onHit: { stamps: [more(upright('strike', 'self', 0.08, 0.3, 1.2, RED), { tall: 4 })] },
  },
  call_in: {
    wind: { stamps: [line('underline', 3, 0.5, 0.3, RED)] },
    release: {
      stamps: [line('lane', 8, 0.75, 0.4, RED), more(line('strike', 8, 0.13, 0.55, RED), { t: 60 })],
      scatter: scatter('bit', 'line', 6, WHITE, 0.4, 1.8, 0.8, 4, 0.12, 0.6),
    },
    onHit: { stamps: [redRule] },
  },
  page_ripper: {
    wind: { stamps: [more(flat('tornpage', 'self', 3, 0.5, RED), { fan: PAGE_HALF, alpha: 0.5 })] },
    release: {
      stamps: [
        more(flat('tornpage', 'self', PAGE_REACH, 1, RED), { fan: PAGE_HALF, light: true }),
        ...[2.4, 4.4, 6.4].map((ahead, i) =>
          more(out('sheet', ahead, 0.55, 0.9, WHITE), { up: 1.1, side: i % 2 ? 1.3 : -1.1, t: 120 * i }),
        ),
      ],
      scatter: { ...scatter('bit', 'line', 8, WHITE, 1.2, 2.6, 1, 4, 0.14, 0.9), t: 100 },
    },
    onHit: { stamps: [redRule] },
    shake: 0.18,
  },
  // Cinder Oath. The lines, the waves and what is taken up are branch-fx.ts's, from the sim's own events.
  pyreline: { wind: pyreWind, release: { stamps: [line('lane', 7, 0.5, 0.4, FLAME)] } },
  // Three Pyres: a fan of short ones.
  'pyreline:a': {
    wind: { stamps: spread(line('dots', 5, 0.25, UNTIL_RELEASE, FLAME), [-15, 0, 15]) },
    release: { stamps: spread(line('lane', 5, 0.4, 0.4, FLAME), [-15, 0, 15]) },
  },
  take_fire: {
    release: {
      stamps: [line('lane', 8, 0.6, 0.45, FLAME), more(under('ring', 1.6, 0.45, FLAME), { grow: -1.6 })],
      scatter: flakes('self', 5, ASH),
    },
  },
  // Its boards and its shove are branch-fx.ts's.
  keep_door: { release: { stamps: [], scatter: dustUp('self', 5) } },
  rally: {
    wind: { stamps: [worn('caret', 0.5, UNTIL_RELEASE, 1.4, WHITE)] },
    release: {
      stamps: [
        more(flat('ring', 'self', 2.5, 0.6, WHITE), { grow: 1 }),
        more(flat('ring', 'self', 2.5, 0.6, MUSTARD), { t: 120 }),
      ],
      scatter: scatter('spark', 'self', 5, GOLD, 0.4, 2, 1.4, 3, 0.14, 0.5),
    },
  },
  // The Barrier it raises is the resource effect (resource-fx.ts): one ring, from the Barrier held.
  ironhide: { wind: ironWind, release: { stamps: [ironHex] } },
  // Spiked.
  'ironhide:a': { wind: ironWind, release: { stamps: [ironHex, worn('spikes', 1.3, 0.6, 0.9, WHITE)] } },
  shieldwall: {
    wind: { stamps: [line('underline', 2, 0.4, UNTIL_RELEASE, WHITE)] },
    release: {
      stamps: [flat('shock', 'self', 0, 0.45, WHITE), worn('hex', 1.3, 0.9, 0.9, WHITE)],
      scatter: dustUp('self', 6),
    },
    onHit: { stamps: [BANG] },
  },
  leap: { wind: leapWind, release: { stamps: [comet] }, impact: leapLand(500, []) },
  // Quake.
  'leap:a': {
    wind: leapWind,
    release: { stamps: [comet] },
    impact: leapLand(500, [more(flat('shock', 'aim', radii(1.2), 0.45, WHITE), { t: 750 })]),
  },
  charge: { wind: skid, release: charge(0.8, 0.45), onHit: { stamps: [BANG] } },
  // Battering Ram.
  'charge:b': {
    wind: skid,
    release: charge(1.3, 0.5),
    onHit: { stamps: [BANG, line('streak', 0.8, 0.15, 0.3, ASH)] },
  },
  earthsplitter: split(faultLine, []),
  // Fault Line: a lane ahead, from the feet.
  'earthsplitter:a': split(line('crack', 6, 0.8, 1.3, WHITE), []),
  // Chalk Counter: the Barrier it breaks goes with the blow.
  'earthsplitter:b': split(faultLine, [more(flat('doorfoot', 'aim', radii(0.9), 0.5, WHITE), { t: 450 })]),
  brand: {
    wind: { stamps: [worn('sigil', 0.3, UNTIL_RELEASE, 1, FLAME)] },
    release: { stamps: [held(worn('flames', 0.6, 8, 1, FLAME))] },
    pulse: { stamps: [], scatter: scatter('spark', 'self', 2, FLAME, 0.3, 2, 1.4, 3, 0.12, 0.3), to: 8000 },
  },
  laststand: lastStand(10000),
  // Lasting.
  'laststand:a': lastStand(15000),
  // The boulders fall along the lines, where the sim says: each Blast is one.
  avalanche: {
    wind: { stamps: [worn('spikes', 1.1, UNTIL_RELEASE, 1.6, FLAME)] },
    release: { stamps: [flat('slash', 'self', 1.8, 0.25, WHITE)] },
    falls: {
      stamps: [
        flat('shock', 'aim', radii(0.9), 0.38, ASH),
        flat('crack', 'aim', 1.2, 0.9, CHAR),
        more(upright('flames', 'aim', 1.1, 0.6, 0.9, FLAME), { light: true }),
      ],
      scatter: flakes('aim', 4, ASH),
      from: 200,
      to: 3200,
    },
    shake: 0.15,
  },
  // One hard drag: a chain out and back.
  hauling: {
    wind: { stamps: [aimRing(UNTIL_RELEASE, WHITE)] },
    release: { stamps: [line('links', 0, 0.16, 0.35, WHITE)] },
    impact: {
      stamps: [flat('ring', 'aim', radii(1), 0.35, WHITE), more(line('streak', 0, 0.3, 0.3, WHITE), { t: 60 })],
    },
    onHit: { stamps: [line('links', 2.2, 0.12, 0.4, WHITE)] },
  },
  // Emberwright
  spark: { wind: sparkWind, release: { stamps: [bolt] }, impact: { stamps: [boltBurst] } },
  // Forked Spark.
  'spark:a': {
    wind: sparkWind,
    release: { stamps: spread(more(bolt, { size: 0.07 }), [-15, 0, 15]) },
    onHit: { stamps: [upright('burst', 'self', 0.6, 0.18, 1, SKY)] },
  },
  frostshard: {
    wind: frostWind,
    release: { stamps: [shard], scatter: scatter('bit', 'self', 3, WHITE, 0.3, 1, 1, 3, 0.08, 0.3) },
    impact: { stamps: [rimeStar], scatter: scatter('puff', 'aim', 2, WHITE, 0.3, 0.6, 0.8, 0, 0.12, 0.4) },
  },
  // Shatter.
  'frostshard:a': {
    wind: frostWind,
    release: { stamps: [shard] },
    impact: { stamps: [rimeStar] },
    onHit: { stamps: [], scatter: scatter('bit', 'self', 5, FROST, 0.4, 2, 1.8, 4, 0.1, 0.45) },
  },
  // Hoarfrost.
  'frostshard:b': {
    wind: frostWind,
    release: { stamps: spread(shard, [-12, 0, 12]) },
    impact: { stamps: [rimeStar] },
    onHit: { stamps: [flat('snowflake', 'self', 0.35, 0.35, FROST)] },
  },
  // Three embers; Wide Spark six smaller ones in a half circle, Single Coal one great one.
  cinderling: {
    wind: moteWind,
    release: emberFan(ember, [-24, 0, 24]),
    impact: { stamps: [], scatter: emberSparks(2) },
  },
  'cinderling:a': {
    wind: moteWind,
    release: emberFan(littleEmber, [-79, -47, -16, 16, 47, 79]),
    impact: { stamps: [emberStain] },
  },
  'cinderling:b': {
    wind: moteWind,
    release: { stamps: [more(ember, { size: 0.45 })] },
    impact: {
      stamps: [emberStain, more(upright('burst', 'aim', 0.6, 0.22, 1, FLAME), { light: true })],
      scatter: emberSparks(2),
    },
  },
  emberbolt: { wind: boltWind, release: boltRelease, impact: boltImpact },
  // Trefoil.
  'emberbolt:a': {
    wind: boltWind,
    release: { ...boltRelease, stamps: spread(more(emberBolt, { size: 0.25 }), [-14, 0, 14]) },
    impact: { stamps: spread(flat('flames', 'aim', 0.6, 0.5, FLAME), [-14, 0, 14]) },
  },
  // Slow Burn.
  'emberbolt:b': {
    wind: boltWind,
    release: boltRelease,
    impact: boltImpact,
    onHit: { stamps: [upright('flames', 'self', 0.35, 1.5, 0.6, FLAME)] },
  },
  icelance: {
    wind: lanceWind,
    release: lance,
    onHit: { stamps: [flat('snowflake', 'self', 0.45, 0.5, FROST)], scatter: frostChips(3) },
  },
  // Rime: a beam held for its four ticks.
  'icelance:a': {
    wind: lanceWind,
    release: { stamps: [held(line('beam', 9, 0.9, 0.5, FROST))] },
    pulse: { stamps: [], scatter: frostChips(2), to: 500, every: 100 },
  },
  // Shatterpoint.
  'icelance:b': { wind: lanceWind, release: lance, onHit: { stamps: [flat('hex', 'self', 0.6, 0.9, FROST)] } },
  chainlightning: {
    wind: chainWind,
    release: chainArc,
    onHit: chainHit,
    chain: { shape: 'arc', size: 0.35, life: 0.25, color: VIOLET },
  },
  // Cauterize. The Heat under the hero goes by itself as it is vented (resource-fx.ts).
  mend: { wind: cauterWind, release: { stamps: [cauterTwist], scatter: cauterHeal(6) } },
  // Searing.
  'mend:a': {
    wind: cauterWind,
    release: { stamps: [cauterTwist, flat('ring', 'self', 3, 0.4, FLAME)], scatter: cauterHeal(4) },
    onHit: { stamps: [], scatter: scatter('spark', 'self', 2, FLAME, 0.3, 1.8, 1.4, 3, 0.12, 0.3) },
  },
  frostward: {
    wind: wardWind,
    release: { stamps: [flat('shock', 'self', 0, 0.45, FROST), held(under('ring', 1.6, 5, FROST))] },
    onHit: { stamps: [flat('hex', 'self', 0.6, 1.2, FROST)] },
  },
  // Cold Snap: wider, and no Barrier.
  'frostward:b': {
    wind: { stamps: [flat('dashring', 'self', radii(1.5), UNTIL_RELEASE, FROST)] },
    release: { stamps: [flat('shock', 'self', radii(1.5), 0.5, FROST)] },
    onHit: { stamps: [flat('snowflake', 'self', 0.4, 0.5, FROST)] },
  },
  flamewreath: { wind: wreathWind, release: wreath(5) },
  // Wreath of Thorns: the second ring.
  'flamewreath:a': {
    wind: wreathWind,
    release: wreath(4),
    impact: { stamps: [more(flat('shock', 'self', radii(0.7), 0.35, FLAME), { t: 450 })] },
  },
  galestep: {
    wind: { stamps: [flat('arc', 'self', 0.8, 0.2, WHITE)] },
    release: {
      stamps: [line('lane', 6, 0.6, 0.4, WHITE), ...[1, 3, 5].map((m) => out('flames', m, 0.5, 0.9, FLAME))],
    },
    impact: { stamps: [scorchLine(6, 0.35)] },
  },
  emberstep: { wind: hopWind, release: emberHop, impact: { stamps: emberLand } },
  // Banked Coals: the blot burns on for the zone's five seconds.
  'emberstep:a': {
    wind: hopWind,
    release: emberHop,
    impact: { stamps: [emberLand[0] as Stamp, held(more(emberLand[1] as Stamp, { life: 5 }))] },
    pulse: {
      stamps: [],
      scatter: scatter('spark', 'self', 2, FLAME, 0.3, 1.8, 1.4, 3, 0.12, 0.3),
      from: 250,
      to: 5250,
      every: 500,
    },
  },
  inkfall: inkfall(1, flat('inkblot', 'aim', 0, 1.4, CHAR)),
  // Thick Blot: one wide drop at the caster's feet, whose ground burns on.
  'inkfall:a': {
    wind: { stamps: [flat('dashring', 'self', radii(1.4), 1.1, CHAR), flat('mark', 'self', radii(1.4), 1.1, FLAME)] },
    release: { stamps: [] },
    impact: {
      stamps: [
        more(held(flat('inkblot', 'self', radii(1.4), 5, CHAR)), { t: 900 }),
        more(flat('flames', 'self', radii(1.1), 0.5, FLAME), { t: 900, light: true }),
      ],
      scatter: { ...flakes('self', 6, CHAR), t: 900 },
    },
    pulse: {
      stamps: [],
      scatter: scatter('spark', 'self', 2, FLAME, 0.3, 1.8, 1.4, 3, 0.12, 0.3),
      from: 900,
      to: 5900,
      every: 500,
    },
    shake: 0.1,
    shakeAt: 900,
  },
  // Split Ink: each drop finds its foe; the Blast events ring where they fall.
  'inkfall:b': inkfall(1, flat('inkblot', 'aim', 0, 1.4, CHAR)),
  vent: {
    wind: ventWind,
    release: {
      stamps: [
        more(flat('shock', 'self', 0, 0.5, FLAME), { light: true }),
        more(flat('ring', 'self', 0, 0.8, CHAR), { alpha: 0.5 }),
      ],
      scatter: flakes('self', 8, ASH),
    },
    shake: 0.2,
  },
  // Backdraft: all or nothing, so the ground cracks wider. A shut door's Vent is drawn over this (kiln-fx.ts).
  'vent:a': {
    wind: ventWind,
    release: {
      stamps: [
        more(flat('shock', 'self', 0, 0.5, FLAME), { light: true }),
        flat('crack', 'self', radii(0.8), 0.8, CHAR),
      ],
      scatter: flakes('self', 8, ASH),
    },
    shake: 0.2,
  },
  // Residual Heat: a ring of it stays warm about the feet.
  'vent:b': {
    wind: ventWind,
    release: {
      stamps: [
        more(flat('shock', 'self', 0, 0.5, FLAME), { light: true }),
        more(flat('ring', 'self', radii(0.45), 1.4, OCHRE), { alpha: 0.7 }),
      ],
      scatter: flakes('self', 6, ASH),
    },
    shake: 0.15,
  },
  firestorm: firestorm(1, []),
  // Wide.
  'firestorm:a': firestorm(1.3, []),
  // Eye of the Storm: the inner ring that hits harder.
  'firestorm:b': firestorm(1, [held(under('ring', 3.3, 9, GOLD))]),
  deepfreeze: {
    wind: { stamps: [more(flat('snowflake', 'self', 1.2, UNTIL_RELEASE, FROST), { spin: 2 })] },
    release: {
      stamps: [more(flat('shock', 'self', 0, 0.55, FROST), { light: true }), flat('snowflake', 'self', 0, 0.7, FROST)],
    },
    onHit: { stamps: [flat('hex', 'self', 0.7, 1.5, FROST)] },
    shake: 0.15,
  },
  // The strikes fall one by one over the next seconds: each foe struck gets its bolt from the pulse.
  stormcall: {
    wind: { stamps: [more(flat('cloud', 'aim', 4, UNTIL_RELEASE, INK), { alpha: 0.5 })] },
    release: { stamps: [more(flat('sigil', 'self', 2.2, 1, VIOLET), { light: true })] },
    pulse: {
      stamps: [pillar('self', 0.3, 0.25, 8, VIOLET), flat('spikes', 'self', 0.5, 0.4, INK)],
      from: 200,
      to: 2800,
      every: 150,
    },
    shake: 0.15,
  },
  stormring: {
    wind: stormWind,
    release: { stamps: [held(under('ring', radii(1.3), 5, VIOLET)), stormEdge] },
    pulse: { stamps: [upright('burst', 'self', 0.3, 0.16, 1, VIOLET)], to: 5000, every: 400 },
  },
  // Arc Trap: a still, broken ring that waits ten seconds where it was laid, and one burst when it is stepped in.
  'stormring:b': {
    wind: stormWind,
    release: {
      stamps: [
        held(flat('dashring', 'self', radii(1), 10, VIOLET)),
        held(more(flat('sigil', 'self', radii(0.55), 10, INK), { alpha: 0.7 })),
      ],
    },
    sprung: {
      stamps: [
        more(upright('burst', 'aim', 1.2, 0.3, 1.2, VIOLET), { light: true }),
        flat('spikes', 'aim', radii(1), 0.35, VIOLET),
      ],
      sides: [0],
      to: 10000,
    },
  },
  crackle_glaze: { wind: glazeWind, release: glazeSet },
  set_nib: { wind: setNibWind, release: { stamps: [] } },
  ruled_bolt: { release: { stamps: [] } },
  back_to_nib: { release: lunge, onHit: { stamps: [upright('burst', 'self', 0.4, 0.18, 1, VIOLET)] } },
  // The lines, the crossings and what the hammer eats are the Emberwright's own layer.
  frost_rule: { wind: ruleWind, release: ruleRelease },
  // Snap Frost: the ice already creaks where the line is drawn.
  'frost_rule:a': { wind: ruleWind, release: { ...ruleRelease, stamps: [flat('frostcrack', 'aim', 0.8, 0.5, FROST)] } },
  // Crossbar: the second stroke.
  'frost_rule:b': {
    wind: ruleWind,
    release: { ...ruleRelease, stamps: [upright('frostchime', 'aim', 0.6, 0.35, 0.9, FROST)] },
  },
  hammer_tap: {
    wind: hammerWind,
    release: { stamps: [flat('frostsweep', 'self', 4.5, 0.38, FROST)], scatter: frostChips(4) },
    onHit: hammerHit(0.55),
  },
  // Full Swing: no arc, the whole weight on one.
  'hammer_tap:a': {
    wind: hammerWind,
    release: {
      stamps: [upright('frosthammer', 'aim', 0.8, 0.28, 1.4, FROST), flat('shock', 'aim', 1.2, 0.35, FROST)],
      scatter: frostChips(4),
    },
    onHit: hammerHit(0.9),
  },
  // Strider
  quickshot: { wind: nockWind, release: { stamps: [arrow] }, onHit: arrowHit },
  // Split.
  'quickshot:a': {
    wind: nockWind,
    release: { stamps: [more(arrow, { side: -0.15 }), more(arrow, { side: 0.15 })] },
    onHit: arrowHit,
  },
  twincut: { release: { stamps: cuts } },
  // Viper Cuts.
  'twincut:a': {
    release: { stamps: cuts },
    onHit: { stamps: [], scatter: scatter('mote', 'self', 3, POISON, 0.3, 1.8, 1.2, 6, 0.08, 0.5) },
  },
  // Lunge: the thread it darts along.
  'twincut:b': { release: { stamps: [looseEnd(0, 0.35), ...cuts] } },
  thornshot: { wind: thornWind, release: { stamps: [thorn] }, onHit: drip },
  // Thorn Spray.
  'thornshot:a': { wind: thornWind, release: { stamps: spread(thorn, [-12, 0, 12]) }, onHit: drip },
  // Burst Pod: the Blast event rings where a pod goes off.
  'thornshot:b': {
    wind: thornWind,
    release: { stamps: [thorn] },
    impact: { stamps: [flat('inkblot', 'aim', 0.7, 0.9, POISON)] },
    onHit: drip,
  },
  arrowfan: { wind: fan, release: fanShot, onHit: arrowHit },
  // Hobble.
  'arrowfan:b': { wind: fan, release: fanShot, onHit: { stamps: [flat('links', 'self', 0.3, 0.7, ASH)] } },
  piercingshot: { wind: nocked, release: snapped, onHit: windHit },
  // Exposing. Twin Draw's second arrow is strider-wind.ts's.
  'piercingshot:a': {
    wind: nocked,
    release: snapped,
    onHit: { stamps: [upright('caret', 'self', 0.3, 1.5, 2.4, RED)] },
  },
  // The paper snaps off the string. The arrow, its wait, its way home and what it cuts are strider-wind.ts's.
  folded_arrow: { wind: nocked, release: snapped },
  // The strokes at the boots and the bow are strider-wind.ts's.
  run_wind: { release: { stamps: [flat('ripple', 'self', 1.6, 0.4, PAPER)], scatter: shreds(4, TEAL) } },
  // The pouch bursts: steel-grey smoke and the ends of its drawstring. The stitched ring is the Stun's reach
  // (strider-needle.ts).
  smokepouch: {
    release: {
      stamps: [flat('cloud', 'self', 0, 1.4, STEEL), ...spread(more(looseEnd(1.6, 0.9), { ahead: 1 }), [25, 150, 265])],
      scatter: scatter('puff', 'self', 5, ASH, 2, 0.8, 0.8, 0, 0.3, 0.9),
    },
  },
  snaretrap: snaretrap([0]),
  // Noose Line: three traps 2.4 m apart.
  'snaretrap:a': snaretrap([-2.4, 0, 2.4]),
  // Dropped at the hero's feet; the Scatter fork throws them to the aim.
  caltrops: caltrops('self'),
  'caltrops:b': caltrops('aim'),
  tumble: { release: { stamps: tumbleMarks, scatter: mist } },
  // Caltrop Roll: what it leaves lies for the trail's three seconds.
  'tumble:b': {
    release: {
      stamps: [...tumbleMarks, ...[1, 2.75, 4.5].map((m) => held(out('spikes', m, 0.5, 3, ASH)))],
      scatter: mist,
    },
  },
  grapple: { release: { stamps: [] }, impact: hookLand },
  // Backstep Hook: a row of stitches over the head while an Opening struck readies the hook again.
  'grapple:a': {
    release: {
      stamps: [more(worn('ndlstitch', 0.36, 1.5, 2.45, THREAD), { tall: 0.5, own: true, t: 450 })],
    },
    impact: hookLand,
  },
  'grapple:b': { release: hookPin, impact: hookLand },
  // The thread and the stroke through the foe are strider-needle.ts's: here the dust of the step.
  thread_through: {
    release: { stamps: [], scatter: scatter('puff', 'self', 3, WHITE, 0.4, 0.6, 0.8, 0, 0.15, 0.4) },
  },
  rainofarrows: {
    wind: rainWind(INK),
    release: rainShafts(10, INK),
    impact: { stamps: [], scatter: stuck(INK) },
  },
  // Fire Arrows.
  'rainofarrows:b': {
    wind: rainWind(FLAME),
    release: rainShafts(8, FLAME),
    impact: {
      stamps: [-1.4, 1.4].map((side) => more(flat('flames', 'aim', 0.5, 0.4, FLAME), { side, t: 400 })),
      scatter: stuck(FLAME),
    },
  },
  huntersmark: huntersMark(0.9),
  // Pack Hunt: all within 4 m are Marked.
  'huntersmark:a': huntersMark(4),
  longdraw: { wind: stringWind, release: loosed, onHit: { stamps: [], scatter: shreds(6) } },
  // Pinning.
  'longdraw:b': { wind: stringWind, release: loosed, onHit: { stamps: [flat('pin', 'self', 0.35, 0.9, TEAL)] } },
  // The volley follows the hero: its air and its arrows are strider-wind.ts's.
  hundredarrows: {
    wind: nocked,
    release: { stamps: [flat('ripple', 'self', 3.5, 0.5, TEAL)], scatter: shreds(6) },
  },
  // The eye over the head is strider-wind.ts's.
  hawkseye: {
    release: { stamps: [flat('ripple', 'self', 2, 0.4, TEAL)] },
    // Its crits Mark.
    pulse: { stamps: [upright('caret', 'self', 0.3, 1.2, 2.4, RED)], to: 8000, crit: true },
  },
  venomburst: venom([flask], 1, []),
  // Three Vials: the first falls on the aim; the Blast events ring where the others fall.
  'venomburst:a': venom(spread(flask, [-12, 0, 12]), 0.75, []),
  // Lingering: the pool's six seconds.
  'venomburst:b': venom([flask], 1, [held(more(flat('cloud', 'aim', 0, 6, POISON), { t: 350, alpha: 0.5 }))]),
  // The needles drawn back, and each cut through its foe, are strider-needle.ts's: here the thread that follows them.
  shadowfang: { release: { stamps: [looseEnd(2.4, 0.3)] } },
  // Flurry: two ends of it.
  'shadowfang:a': { release: { stamps: spread(looseEnd(2.4, 0.3), [-22, 22]) } },
  // The dusk falls like a cloth full of needles; the stitched ring and the foes sewn shut are strider-needle.ts's.
  nightfall: { wind: dusk, release: nightRelease },
  // Dusk Echo.
  'nightfall:b': {
    wind: dusk,
    release: nightRelease,
    impact: {
      stamps: [
        more(flat('shock', 'self', 0, 0.4, STEEL), { t: 350 }),
        more(flat('ndlstitch', 'self', 0, 0.7, THREAD), { t: 350 }),
      ],
    },
  },
  // Tamer
  lash: lash(3.6),
  // Crack: the longer reach.
  'lash:a': lash(4.4),
  sic: {
    wind: { stamps: [upright('loop', 'self', 0.2, UNTIL_RELEASE, 1.6, OCHRE)] },
    release: { stamps: [flat('ring', 'aim', 0.9, 0.4, OCHRE)] },
    pack: { release: { stamps: [tug] } },
  },
  sketch_mastiff: sketching(flat('inkblot', 'self', 0.6, UNTIL_RELEASE, CHAR)),
  sketch_finch: sketching(...[-0.4, 0, 0.4].map(featherTick)),
  sketch_beetle: sketching(flat('scrawl', 'self', 0.6, UNTIL_RELEASE, POISON)),
  sketch_moth: sketching(more(upright('inkblot', 'self', 0.3, UNTIL_RELEASE, 1.4, ASH), { alpha: 0.6 })),
  whipcrack: {
    wind: { stamps: [more(flat('arc', 'self', 3.4, UNTIL_RELEASE, OCHRE), { alpha: 0.5 })] },
    release: { stamps: [flat('slash', 'self', 3.4, 0.28, CHAR)] },
    onHit: { stamps: [upright('asterisk', 'self', 0.25, 0.7, 2.2, CHAR)] },
    pack: { release: { stamps: [upright('burst', 'self', 0.35, 0.18, 1, OCHRE)] } },
  },
  // The pack leaps as the order lands, so the ring is drawn with it.
  pounce: {
    release: {
      stamps: [flat('ring', 'aim', 1.4, 0.5, CHAR)],
      scatter: dustUp('aim', 5),
    },
    pack: { wind: { stamps: [line('dots', 0, 0.06, UNTIL_RELEASE, OCHRE)] } },
    shake: 0.1,
  },
  heel: {
    wind: { stamps: [more(flat('ring', 'self', 1, UNTIL_RELEASE, CHAR), { grow: -0.5 })] },
    release: { stamps: [flat('ring', 'self', 1.4, 0.6, OCHRE)] },
    pack: { home: true, release: { stamps: [tug, flat('ring', 'self', 0.8, 0.6, OCHRE)] } },
  },
  redraw: {
    wind: { stamps: [flat('scrawl', 'self', 1, UNTIL_RELEASE, ASH)] },
    release: { stamps: [] },
    pack: {
      release: { stamps: [flat('ring', 'self', 0.8, 0.6, LEAFY), upright('heal', 'self', 0.14, 0.7, 1, LEAFY)] },
    },
  },
  scamper: {
    release: {
      stamps: [
        line('links', 0, 0.08, 0.3, CHAR),
        flat('ripple', 'aim', 1.6, 0.4, CHAR),
        ...scamperTicks('self'),
        ...scamperTicks('aim'),
      ],
    },
  },
  bound,
  // Stampede: the stun lands with the pack.
  'bound:a': {
    ...bound,
    impact: boundLand([more(flat('shock', 'aim', 2.2, 0.4, CHAR), { t: 500 })]),
    onHit: { stamps: [foeStar(0.9, WHITE)] },
    lands: 500,
  },
  // The pawprints on the Tamer's own hero rush in with the wind-up (resource-fx.ts).
  bold_strokes: {
    wind: { stamps: [more(flat('ring', 'self', 1.2, UNTIL_RELEASE, OCHRE), { grow: -1 })] },
    release: { stamps: [] },
    pack: { release: { stamps: [held(under('ring', 0.9, 8, CHAR))] } },
  },
  crowded_margin: {
    wind: { stamps: [flat('scrawl', 'self', 1.6, UNTIL_RELEASE, OCHRE)] },
    release: { stamps: [flat('shock', 'self', 2.5, 0.5, MUSTARD)] },
    pack: { release: { stamps: [], scatter: scatter('spark', 'self', 3, GOLD, 0.4, 2, 1.4, 3, 0.14, 0.6) } },
  },
  // One companion, drawn great.
  great_sketch: {
    release: { stamps: [] },
    pack: {
      solo: true,
      wind: { stamps: [flat('sigil', 'self', 1.6, UNTIL_RELEASE, CHAR)] },
      release: { stamps: [more(flat('shock', 'self', 2, 0.5, CHAR), { light: true })] },
    },
    shake: 0.15,
  },
  // Glossator
  inkflick: {
    wind: beadWind,
    release: { stamps: [bead] },
    impact: { stamps: [blotted(0.6, 0.6)], scatter: drops(3, INDIGO) },
  },
  // Spatter.
  'inkflick:a': {
    wind: beadWind,
    release: { stamps: spread(more(bead, { size: 0.12 }), [-10, 0, 10]) },
    impact: { stamps: spread(blotted(0.6, 0.6), [-10, 10]) },
  },
  'inkflick:b': {
    wind: beadWind,
    release: { stamps: [bead] },
    impact: { stamps: [more(blotted(0.7, 2), { alpha: 0.6 })], scatter: drops(3, INDIGO) },
  },
  nibstroke: { wind: nibWind, release: { stamps: nibArcs(1.7, 0.2, RED) }, onHit: nibHit },
  'nibstroke:a': {
    wind: nibWind,
    release: { stamps: nibArcs(1.7, 0.2, RED) },
    onHit: { stamps: [upright('asterisk', 'self', 0.3, 0.5, 1.1, RED)] },
  },
  'nibstroke:b': { wind: nibWind, release: { stamps: nibArcs(2.6, 0.24, RED) }, onHit: nibHit },
  rubric: {
    wind: redBead,
    release: { stamps: [redStreak] },
    // The red drop, where it lands.
    impact: { stamps: [blotted(0.6, 0.6, RED)], scatter: drops(3, RED) },
    onHit: { stamps: [], scatter: scatter('spark', 'self', 3, FLAME, 0.3, 1.8, 1.4, 3, 0.1, 0.3) },
  },
  // Red Spill.
  'rubric:b': {
    wind: redBead,
    release: { stamps: [redStreak] },
    impact: { stamps: [blotted(0.9, 0.7, RED)], scatter: drops(4, RED) },
  },
  strikethrough: struckOut([]),
  // Second Pass.
  'strikethrough:a': struckOut([more(struckLine, { size: 0.3, life: 0.6, side: 0.5, t: 250 })]),
  'strikethrough:b': { ...struckOut([]), onHit: { stamps: [upright('caret', 'self', 0.3, 1.2, 2.2, RED)] } },
  blot: blotFall({ stamps: [blotPool(radii(1), 1.5)], scatter: blotDrops }),
  // Spilling: each of the three blasts draws its own, at the fork's radius.
  'blot:a': blotFall({ stamps: [blotPool(radii(0.7), 1.5)] }),
  // Soak.
  'blot:b': blotFall(
    { stamps: [held(blotPool(radii(1), 5))], scatter: blotDrops },
    { stamps: [flat('ripple', 'self', 0.6, 0.3, INDIGO)], from: 400, to: 5400, every: 500 },
  ),
  write_word: written(0.9, []),
  // A mending Word: a pen mark at the aim and a ripple where it is written. The Word itself is gloss-blank.ts's (the
  // others') or resource-fx.ts's (the hero's), so no held word is drawn here.
  word_mending: {
    wind: { stamps: [flat('mark', 'aim', 0.6, UNTIL_RELEASE, GREEN)] },
    release: { stamps: [flat('ripple', 'aim', 2.4, 0.5, GREEN)] },
  },
  // Stand By You: the dots close in on the figure as it is wound up, and at the release a ring and paper bits. The
  // ring that holds is gloss-blank.ts's stetring.
  stet_other: {
    wind: { stamps: [line('dots', 1.4, 0.1, UNTIL_RELEASE, GREEN)] },
    release: {
      stamps: [more(under('ring', 1, 0.5, GREEN), { grow: -0.4 })],
      scatter: scatter('bit', 'self', 4, WHITE, 0.6, 2.6, 0.2, 0, 0.1, 0.5),
    },
  },
  // Bold Type.
  'write_word:a': written(1.3, []),
  // Living Word: the tripwire is drawn as it is written.
  'write_word:b': written(0.9, [flat('dashring', 'aim', 1.2, 1.2, INDIGO)]),
  stet: stet([]),
  // Let It Stand.
  'stet:a': stet([held(under('ring', 1.2, 6, INDIGO))]),
  footnote: binding,
  turnpage: { release: { stamps: turnedPage } },
  // Dog-Ear: the Word is written halfway along.
  'turnpage:a': {
    release: { stamps: [...turnedPage, theirWord(out('word', 3.5, 0.7, 2.5))] },
  },
  transpose: { release: { stamps: proofMark } },
  circle: circled([circleRing]),
  // Ring Twice: the second ring is at the fork's radius.
  'circle:a': circled([circleRing, more(held(flat('loop', 'aim', 5, 9, RED)), { t: 150 })]),
  // Hand It Back: a red stroke along the dash, and the stamp where it ends.
  hand_back: {
    wind: { stamps: [line('dots', 7, 0.1, UNTIL_RELEASE, RED)] },
    release: { stamps: [line('strike', 7, 0.2, 0.6, RED)] },
    impact: { stamps: [flat('burst', 'aim', 0.6, 0.2, RED)] },
  },
  redline: {
    wind: { stamps: [upright('caret', 'aim', 0.2, UNTIL_RELEASE, 2.2, RED)] },
    release: { stamps: [flat('underline', 'aim', 0.8, 0.5, RED)] },
    chain: redJump,
    onHit: { stamps: [upright('caret', 'self', 0.25, 0.7, 2.2, RED)] },
  },
  // The Words themselves flare and burst (resource-fx.ts).
  read_aloud: {
    release: { stamps: [flat('ripple', 'self', 6, 0.45, INDIGO), upright('sheet', 'self', 0.8, 0.5, 1, WHITE)] },
  },
  draft_sword: draft,
  draft_archer: draft,
  first_draft: {
    wind: { stamps: [flat('scrawl', 'self', 2.2, UNTIL_RELEASE, GRAPHITE)] },
    release: {
      stamps: [flat('dashring', 'self', 2.5, 0.9, BLUEPRINT)],
      scatter: scatter('bit', 'self', 10, GRAPHITE, 2, 2, 1.6, 3, 0.12, 0.7),
    },
  },
  // Form Up: a blueprint ruled line flashes ahead, where the Wall is ruled.
  form_up: {
    wind: { stamps: [line('dots', 6, 0.08, UNTIL_RELEASE, BLUEPRINT)] },
    release: { stamps: [line('laser', 10, 0.12, 0.3, BLUEPRINT)] },
  },
  // Rub Out: the eraser's crumbs at the caster, and no shock (the sweep is gloss-guard.ts's).
  rub_out: {
    release: { stamps: [], scatter: scatter('bit', 'self', 5, GRAPHITE, 0.6, 1.4, 1.2, 3, 0.1, 0.6) },
  },
  palimpsest: palimpsest(INDIGO, RED),
  // Overwritten.
  'palimpsest:a': palimpsest(FROST, FROST, { stamps: [flat('hex', 'self', 0.6, 1.2, FROST)] }),
  redpen: {
    wind: { stamps: [more(worn('strike', 0.4, UNTIL_RELEASE, 1.2, RED), { tall: 0.2 })] },
    release: { stamps: [held(more(under('ring', 1, 8, RED), { alpha: 0.6 }))] },
    // The free Redline of each basic while the pen is held.
    chain: { ...redJump, held: 8000 },
  },
  // Cyborg
  pulselaser: { wind: lockWind, release: { stamps: [laser] }, onHit: laserHit },
  // Overcharged Cells.
  'pulselaser:a': {
    wind: lockWind,
    release: { stamps: [laser] },
    impact: { stamps: [more(upright('burst', 'aim', 0.6, 0.2, 1, CYAN), { light: true })] },
    onHit: laserHit,
  },
  // Branching Logic.
  'pulselaser:b': { wind: lockWind, release: { stamps: [laser] }, chain: laserJumps, onHit: laserHit },
  rocketfist: {
    wind: fistWind,
    release: { stamps: [out('hex', 1.2, 0.6, 0.22, CYAN), more(out('hex', 2, 0.9, 0.22, CYAN), { t: 60 })] },
    impact: { stamps: [flat('grid', 'aim', 1.2, 0.7, CYAN)] },
    onHit: { stamps: [flat('crack', 'self', 0.6, 0.6, CYAN)] },
  },
  attentionbeam: { wind: { stamps: rails([0]) }, release: { stamps: [scanBeam(0.4)] }, onHit: scanned },
  // Multi-Head Attention.
  'attentionbeam:a': {
    wind: { stamps: rails(HEADS) },
    release: { stamps: spread(scanBeam(0.3), HEADS) },
    onHit: scanned,
  },
  gradientdescent: descent({ stamps: [more(flat('ripple', 'aim', 0, 0.4, CYAN), { t: 700, light: true })] }),
  // Local Minimum.
  'gradientdescent:b': descent({
    stamps: [
      more(flat('ripple', 'aim', 0, 0.4, CYAN), { t: 700, light: true }),
      held(more(flat('zone', 'aim', radii(1), 3.8, FLAME), { alpha: 0.4 })),
    ],
  }),
  tokenstorm: {
    wind: { stamps: [upright('hex', 'self', 0.25, UNTIL_RELEASE, 1.4, CYAN)] },
    release: { stamps: [flat('ripple', 'self', 1.2, 0.3, CYAN)] },
    chain: { shape: 'laser', size: 0.05, life: 0.2, color: CYAN },
    onHit: { stamps: [], scatter: scatter('bit', 'self', 1, CYAN, 0.2, 1.6, 1.2, 3, 0.08, 0.3) },
  },
  firewall: firewall([]),
  // Burn-In.
  'firewall:b': firewall([held(more(flat('ring', 'self', 0, 4, FLAME), { alpha: 0.4 }))]),
  hallucination: hallucination(),
  // Deep Dream: the second wave.
  'hallucination:b': hallucination({ stamps: [more(flat('shock', 'self', radii(0.8), 0.4, VIOLET), { t: 350 })] }),
  // A leap fires as it is cast and is 240 ms in the air.
  phaseshift: {
    release: {
      stamps: [flat('sigil', 'aim', 1, 0.24, CYAN)],
      scatter: scatter('streak', 'self', 4, CYAN, 0.4, 1, 2, 0, 0.15, 0.2),
    },
    impact: {
      stamps: [
        more(pillar('aim', 0.5, 0.3, 5, CYAN), { t: 240, light: true }),
        more(flat('grid', 'aim', 1.2, 0.6, CYAN), { t: 240 }),
      ],
    },
  },
  droneswarm: drones([], droneTick),
  // Explosive Payloads.
  'droneswarm:b': drones([upright('burst', 'self', 0.35, 0.18, 1, CYAN)]),
  overclock: {
    wind: { stamps: [worn('arc', 0.6, UNTIL_RELEASE, 1.2, RED)] },
    release: { stamps: [flat('ripple', 'self', 1.8, 0.4, CYAN), worn('hex', 1, 0.6, 0.9, WHITE)] },
  },
  singularity: collapse([more(flat('shock', 'aim', 0, 0.35, CYAN), { t: 3500, light: true })]),
  // Hawking Radiation.
  'singularity:b': collapse([
    more(flat('shock', 'aim', 0, 0.4, CYAN), { t: 3500, light: true, grow: -1 }),
    more(upright('burst', 'aim', 1, 0.25, 1, WHITE), { t: 3750 }),
  ]),
  scalinglaw: scalingLaw([]),
  // Emergent Abilities: the second strike.
  'scalinglaw:a': scalingLaw([more(flat('shock', 'aim', radii(0.7), 0.4, CYAN), { t: 1700 })]),
  backprop: backprop([backShot]),
  // Batch.
  'backprop:a': backprop([-0.4, 0, 0.4].map((side) => more(backShot, { side }))),
  quantize: quantize(),
  // Two Passes.
  'quantize:a': quantize({ stamps: [more(flat('shock', 'self', radii(0.8), 0.38, FROST), { t: 350 })] }),
  finetune: {
    wind: { stamps: spread(out('caret', 0.9, 0.15, UNTIL_RELEASE, LEAFY), [0, 120, 240]) },
    release: {
      stamps: [flat('ring', 'self', 1.2, 0.5, LEAFY)],
      scatter: scatter('heal', 'self', 5, LEAFY, 0.6, 1.1, 0, 0, 0.14, 0.8),
    },
  },
  rollout: rolled(ROLL, []),
  // Rollback: the dash runs to its aim, where the hero stood.
  'rollout:a': rolled(0, []),
  // Slow Zone.
  'rollout:b': rolled(ROLL, [held(more(line('grid', ROLL, 0.8, 3, CYAN), { alpha: 0.5 }))]),
  // A Mark deals no damage: the ring shows how far it spreads, the caret the foe it was cast on.
  regularize: {
    wind: { stamps: [flat('sigil', 'aim', radii(1), 0.3, VIOLET)] },
    release: {
      stamps: [
        flat('ring', 'aim', 0, 0.9, VIOLET),
        more(upright('caret', 'aim', 0.3, 1.5, 2.4, CYAN), { follow: true }),
      ],
    },
  },
  benchmark: benchmark(1, []),
  // Broader Suite.
  'benchmark:a': benchmark(1.3, []),
  // Gravity Well.
  'benchmark:b': benchmark(1, [held(more(under('vortex', radii(1), 6, CYAN), { spin: -4 }))]),
};

/** Radius used when a mark takes the skill's radius and the skill has none. */
const FALLBACK_RADIUS = 1.4;
/** A wind-up shorter than this (seconds) is not drawn on its own: its stamps come with the release. */
const MERGE_UNDER = 0.12;
/** What a projectile, chain or beam sends toward the aim, metres a second, and the longest it is waited for. */
const TRAVEL_SPEED = 28;
const TRAVEL_MAX = 0.45;
/**
 * The on-hit window, seconds around the release. It opens a little early: the cast and its damage reach the client in
 * separate messages, which a slow link can bring closer together than the sim sent them.
 */
const HIT_EARLY = 0.1;
const HIT_LATE = 0.45;

const PHASE_WIND = 0;
const PHASE_RELEASE = 1;
const PHASE_IMPACT = 2;
const PHASE_HIT = 3;
const PHASE_PULSE = 4;
const PHASE_PACK_WIND = 5;
const PHASE_PACK = 6;
/** How near a blast must fall to the trap it springs, in metres. */
const SPRING_NEAR = 0.5;
/** A pending record that is the recipe's camera shake, in place of a stamp. */
const SHAKE_STAMP = -2;

/**
 * Another hero outside the party: beyond the first distance only the release stamps are drawn, beyond the second
 * nothing (§6.3).
 */
const FAR_BARE = 30;
const FAR_GONE = 50;
/** A pulse every this long unless the recipe says, and the shortest flight of a mark that is sent. */
const PULSE_EVERY = 300;
const FLIGHT_MIN = 0.08;

/** Left out for other heroes at Graphics Low. */
const OWN_AT_LOW: readonly FxType[] = ['dashring', 'dots', 'sheet'];
/** Marks the player has to read: never held back by a crowd's effects. */
const MUST_READ: readonly FxType[] = ['word', 'warnring', 'warnlane', 'warnfan'];

/** Companions one cast draws around (a Tamer's roster, `pets::PET_SLOTS`). */
const PACK_MAX = 3;

// Every recipe by number; 0 is "nothing to draw".
const RECIPES: SkillFxRecipe[] = [{ release: { stamps: [] } }];
const numbered = (table: Record<string, SkillFxRecipe>): ReadonlyMap<string, number> =>
  new Map(Object.entries(table).map(([key, recipe]) => [key, RECIPES.push(recipe) - 1]));
const BEHAVIOR_NUMBER = numbered(BEHAVIOR);
const SKILL_NUMBER = numbered(SKILL_FX);
/** The held marks of one cast of each recipe, by number: another hero's, and the player's own. */
const heldIn = (p: Phase | undefined, own: boolean): number =>
  p?.stamps.filter((m) => m.held && !(own ? m.others : m.own)).length ?? 0;
const packSize = (r: SkillFxRecipe): number => (r.pack?.solo ? 1 : PACK_MAX);
const holds = (own: boolean): number[] =>
  RECIPES.map(
    (r) =>
      heldIn(r.wind, own) +
      heldIn(r.release, own) +
      heldIn(r.impact, own) +
      heldIn(r.falls, own) +
      heldIn(r.pack?.release, own) * packSize(r),
  );
const HOLDS = holds(false);
const OWN_HOLDS = holds(true);

/**
 * The recipe numbers of a content's skills, made once when the content loads: three per skill row (no fork, fork `:a`,
 * fork `:b`). A fork without its own recipe takes the skill's, and a skill without one its behaviour's default. A cast
 * then reads one number: `table[skill * 3 + fork]`.
 */
export function skillFxIndex(
  keys: readonly string[],
  info: readonly (readonly [string, number, string, ...unknown[]])[],
): Uint16Array {
  const table = new Uint16Array(keys.length * 3);
  keys.forEach((key, i) => {
    const plain = SKILL_NUMBER.get(key) ?? BEHAVIOR_NUMBER.get(info[i]?.[2] ?? '') ?? 0;
    table[i * 3] = plain;
    table[i * 3 + 1] = SKILL_NUMBER.get(`${key}:a`) ?? plain;
    table[i * 3 + 2] = SKILL_NUMBER.get(`${key}:b`) ?? plain;
  });
  return table;
}

const opts: FxOpts = {};

function reset(color: Vec3, size: number, life: number): FxOpts {
  opts.color = color;
  opts.size = size;
  opts.life = life;
  opts.alpha = 1;
  opts.vx = 0;
  opts.vy = 0;
  opts.vz = 0;
  opts.grow = 0;
  opts.gravity = 0;
  opts.drag = 0;
  opts.rot = 0;
  opts.spin = 0;
  opts.ground = false;
  opts.aspect = 1;
  opts.follow = null;
  opts.dy = 0;
  opts.held = 0;
  opts.owner = -1;
  return opts;
}

export interface FxGround {
  surface(x: number, z: number): number;
}

/** The ground of the view that cast last: what a stamp that comes due is laid on. */
let ground: FxGround = { surface: () => 0 };

function phaseOf(recipe: SkillFxRecipe, phase: number): Phase | undefined {
  if (phase === PHASE_WIND) return recipe.wind;
  if (phase === PHASE_RELEASE) return recipe.release;
  if (phase === PHASE_PULSE) return recipe.pulse;
  if (phase === PHASE_PACK_WIND) return recipe.pack?.wind;
  if (phase === PHASE_PACK) return recipe.pack?.release;
  return phase === PHASE_IMPACT ? recipe.impact : recipe.onHit;
}

// The direction (x, z) from the caster toward the aim, set by `aimOf`; +z when they are one point. In a Float64Array:
// V8 boxes a fraction written to a module `let` in a new HeapNumber.
const dir = new Float64Array(2);
const X = 0;
const Z = 1;

/** Sets the direction of `c` and returns the distance to its aim point. */
function aimOf(c: SkillCastFx): number {
  const dx = c.ax - c.x;
  const dz = c.az - c.z;
  // Not Math.hypot, which allocates in V8.
  const reach = Math.sqrt(dx * dx + dz * dz);
  dir[X] = reach > 0.01 ? dx / reach : 0;
  dir[Z] = reach > 0.01 ? dz / reach : 1;
  return reach;
}

/** The seconds a mark sent over `reach` metres is in the air. */
function flightOf(reach: number): number {
  return Math.min(TRAVEL_MAX, Math.max(FLIGHT_MIN, reach / TRAVEL_SPEED));
}

function paintMark(fx: PencilFx, c: SkillCastFx, s: Stamp, wind: boolean): void {
  const full = c.own || c.party;
  if ((s.own && !c.own) || (s.others && c.own) || (fx.low && !full && OWN_AT_LOW.includes(s.shape))) return;
  const reach = aimOf(c);
  let ax = c.ax;
  let az = c.az;
  if (s.turn !== undefined) {
    const cos = Math.cos(s.turn);
    const sin = Math.sin(s.turn);
    const x = (dir[X] as number) * cos + (dir[Z] as number) * sin;
    dir[Z] = (dir[Z] as number) * cos - (dir[X] as number) * sin;
    dir[X] = x;
    ax = c.x + x * reach;
    az = c.z + (dir[Z] as number) * reach;
  }
  const dirX = dir[X] as number;
  const dirZ = dir[Z] as number;
  const radius = c.radius > 0 ? c.radius : FALLBACK_RADIUS;
  const size = s.size > 0 ? s.size : s.size < 0 ? -s.size * radius : radius;
  const o = reset(s.color ?? ELEMENT_FX[c.element] ?? WHITE, size, s.life === UNTIL_RELEASE ? c.delay : s.life);
  const ahead = s.ahead ?? 0;
  const half = s.len === undefined ? 0 : (s.len > 0 ? s.len : Math.max(1, reach - ahead)) / 2;
  let px = c.x;
  let pz = c.z;
  if (s.at === 'aim') {
    px = ax + dirX * ahead;
    pz = az + dirZ * ahead;
  } else if (s.at === 'line') {
    px += dirX * (ahead + half);
    pz += dirZ * (ahead + half);
  }
  if (s.side !== undefined) {
    px -= dirZ * s.side;
    pz += dirX * s.side;
  }
  if (s.fly) {
    o.life = flightOf(reach);
    o.vx = dirX * TRAVEL_SPEED;
    o.vz = dirZ * TRAVEL_SPEED;
  }
  let py = ground.surface(px, pz);
  if (s.up === undefined) {
    py += 0.08;
    o.ground = true;
    // The rotation that turns a mark's own +y toward the aim.
    o.rot = s.shape === 'word' ? (s.rot ?? 0) : Math.atan2(dirX, dirZ);
    if (half > 0) o.aspect = half / size;
    if (s.fan !== undefined) o.aspect = 1 + s.fan / 10;
  } else {
    py += s.up;
    if (s.tall !== undefined) o.aspect = s.tall;
    o.rot = s.rot ?? 0;
    if (s.fall !== undefined) {
      py += s.fall;
      o.vy = -s.fall / (o.life as number);
    }
  }
  const on = s.at === 'aim' ? c.target : c.caster;
  if (s.follow && on) {
    o.follow = on;
    o.dy = s.up ?? 0.08;
  }
  if (s.held) {
    o.held = o.life;
    o.owner = c.actor;
  }
  o.alpha = s.alpha ?? 1;
  o.spin = s.spin ?? 0;
  o.grow = s.grow ?? 0;
  const band = MUST_READ.includes(s.shape) || (s.held && c.own) ? FX_RESERVED : wind && !full ? FX_DECOR : FX_NORMAL;
  fx.spawn(s.shape, px, py, pz, o, band);
  if (s.light) fx.light(px, py + 1, pz, Math.min(8, Math.max(3.5, size * 1.4)), 0.3);
}

function paintScatter(fx: PencilFx, c: SkillCastFx, phase: Phase, wind: boolean): void {
  const b = phase.scatter;
  if (!b) return;
  const reach = aimOf(c);
  const dirX = dir[X] as number;
  const dirZ = dir[Z] as number;
  const base = ELEMENT_FX[c.element] ?? WHITE;
  const band = isThinFx(b.shape) || (wind && !c.own && !c.party) ? FX_DECOR : FX_NORMAL;
  const here = b.follow ? c.caster : null;
  const fromX = here ? here.x : c.x;
  const fromZ = here ? here.z : c.z;
  for (let i = 0; i < b.count; i++) {
    const a = Math.random() * 6.283;
    const along = b.at === 'line' ? ((i + Math.random()) / b.count) * (phase.stamps[0]?.len || reach) : 0;
    const r = Math.random() * b.spread;
    const cx = b.at === 'aim' ? c.ax : fromX + dirX * along;
    const cz = b.at === 'aim' ? c.az : fromZ + dirZ * along;
    const px = cx + Math.cos(a) * r;
    const pz = cz + Math.sin(a) * r;
    const o = reset(b.color ?? base, b.size * (0.75 + Math.random() * 0.5), b.life * (0.75 + Math.random() * 0.5));
    o.vx = Math.cos(a) * b.out;
    o.vy = b.rise * (0.6 + Math.random() * 0.8);
    o.vz = Math.sin(a) * b.out;
    o.gravity = b.gravity;
    o.drag = 1.5;
    o.rot = a;
    fx.spawn(b.shape, px, ground.surface(px, pz) + 0.7, pz, o, band);
  }
}

/** Draws one waiting stamp of a recipe, or the scatter of one of its phases (`stamp` -1). */
function paintDue(fx: PencilFx, c: SkillCastFx, phase: number, stamp: number): void {
  const recipe = RECIPES[c.recipe] as SkillFxRecipe;
  const p = phaseOf(recipe, phase);
  if (!p) return;
  if (stamp === SHAKE_STAMP) fx.shake(recipe.shake ?? 0);
  else if (phase === PHASE_PACK_WIND || phase === PHASE_PACK) {
    paintPack(fx, c, recipe.pack as PackFx, p, stamp, phase === PHASE_PACK_WIND);
  } else paintOne(fx, c, p, stamp, phase === PHASE_WIND);
}

function paintOne(fx: PencilFx, c: SkillCastFx, p: Phase, stamp: number, wind: boolean): void {
  if (stamp < 0) paintScatter(fx, c, p, wind);
  else paintMark(fx, c, p.stamps[stamp] as Stamp, wind);
}

const packCast = newSkillCastFx();
const pack: PencilEntity[] = [];

/** The same stroke around each companion, where it is now. */
function paintPack(fx: PencilFx, c: SkillCastFx, how: PackFx, p: Phase, stamp: number, wind: boolean): void {
  const n = fx.casts.companions?.(c.actor, pack, how.solo ? 1 : PACK_MAX) ?? 0;
  for (let i = 0; i < n; i++) {
    const pet = pack[i] as PencilEntity;
    copyCast(packCast, c);
    packCast.caster = pet;
    packCast.target = null;
    packCast.x = pet.x;
    packCast.z = pet.z;
    if (how.home) {
      packCast.ax = c.caster?.x ?? c.x;
      packCast.az = c.caster?.z ?? c.z;
    }
    paintOne(fx, packCast, p, stamp, wind);
  }
}

/**
 * Draws the phase that starts `start` seconds from now: what is due at once is drawn, the rest waits in the ring. In a
 * merged wind-up (`merged`), a mark that only lasts until the release is left out.
 */
function startPhase(
  fx: PencilFx,
  c: SkillCastFx,
  p: Phase,
  phase: number,
  start: number,
  rank: number,
  merged: boolean,
  bare = false,
): void {
  for (let i = 0; i < p.stamps.length; i++) {
    const s = p.stamps[i] as Stamp;
    if (merged && s.life === UNTIL_RELEASE) continue;
    const after = start + (s.t ?? 0) / 1000;
    if (after > 0) fx.casts.add(c, phase, i, rank, after);
    else paintDue(fx, c, phase, i);
  }
  if (!p.scatter || bare) return;
  const after = start + (p.scatter.t ?? 0) / 1000;
  if (after > 0) fx.casts.add(c, phase, -1, rank, after);
  else paintDue(fx, c, phase, -1);
}

/** Draws a cast: its wind-up now, and its release, impact and on-hit windows when their time comes. */
export function castSkillFx(fx: PencilFx, floor: FxGround, c: SkillCastFx): void {
  const recipe = RECIPES[c.recipe];
  if (!recipe) return;
  ground = floor;
  fx.casts.paint = paintDue;
  // Kept at any distance: the chain's jumps arrive as events of their own.
  fx.casts.last(c.actor, c.recipe, c.element);
  // A set of held marks takes the place of the caster's last one, however far the caster is.
  if (((c.own ? OWN_HOLDS : HOLDS)[c.recipe] as number) > 0) fx.releaseHeld(c.actor);
  if (recipe.pulse) fx.casts.closePulse(c.actor);
  const full = c.own || c.party;
  if (!full && c.dist > FAR_GONE) {
    fx.casts.close(c.actor);
    return;
  }
  const bare = !full && c.dist > FAR_BARE;
  const release = c.delay;
  const merged = release < MERGE_UNDER;
  // At Graphics Low, heroes outside the party have no wind-up.
  if (recipe.wind && !bare && (full || !fx.low)) {
    startPhase(fx, c, recipe.wind, PHASE_WIND, merged ? release : 0, RANK_WIND, merged);
  }
  const packWind = recipe.pack?.wind;
  if (packWind && !bare && (full || !fx.low)) {
    startPhase(fx, c, packWind, PHASE_PACK_WIND, merged ? release : 0, RANK_WIND, merged);
  }
  startPhase(fx, c, recipe.release, PHASE_RELEASE, release, RANK_RELEASE, false, bare);
  const packRelease = recipe.pack?.release;
  if (packRelease) startPhase(fx, c, packRelease, PHASE_PACK, release, RANK_RELEASE, false, bare);
  if (bare) {
    fx.casts.close(c.actor);
    return;
  }
  if (recipe.shake && c.own) {
    const after = release + (recipe.shakeAt ?? 0) / 1000;
    if (after > 0) fx.casts.add(c, PHASE_RELEASE, SHAKE_STAMP, RANK_RELEASE, after);
    else fx.shake(recipe.shake);
  }
  const travels = c.behavior === 'projectile' || c.behavior === 'chain' || c.behavior === 'beam';
  const flight = travels ? Math.min(TRAVEL_MAX, aimOf(c) / TRAVEL_SPEED) : 0;
  if (recipe.impact) startPhase(fx, c, recipe.impact, PHASE_IMPACT, release + flight, RANK_IMPACT, false);
  // A new cast ends the one before it, whether or not it marks what it strikes.
  const late = flight + (recipe.lands ?? 0) / 1000 + HIT_LATE;
  if (recipe.onHit) fx.casts.open(c, release - HIT_EARLY, release + late);
  else fx.casts.close(c.actor);
  const sprung = recipe.sprung;
  if (sprung && !(sprung.others && c.own)) fx.casts.arm(c, release + sprung.to / 1000);
  const falls = recipe.falls;
  if (falls) fx.casts.openFalls(c, release + falls.from / 1000, release + falls.to / 1000);
  const held = recipe.chain?.held;
  if (held) fx.casts.openChain(c, release + held / 1000);
  const pulse = recipe.pulse;
  if (pulse) {
    const from = release + (pulse.from ?? 0) / 1000 - HIT_EARLY;
    fx.casts.openPulse(c, from, release + pulse.to / 1000 + HIT_LATE, (pulse.every ?? PULSE_EVERY) / 1000);
  }
}

/** The jump of a chain by a caster with no cast on record: an arc in the storm colour. */
const PLAIN_ARC = 3;

/**
 * One jump of a chain by the avatar in slot `actor`, from (x, z) to (ax, az): the chain mark of the recipe it cast
 * last, or an arc in that cast's element colour.
 */
export function skillFxChain(
  fx: PencilFx,
  floor: FxGround,
  actor: number,
  x: number,
  z: number,
  ax: number,
  az: number,
): void {
  const pen = fx.casts.chained(actor);
  const chain = RECIPES[pen ? pen.recipe : fx.casts.recipeOf(actor)]?.chain;
  const half = Math.sqrt((ax - x) * (ax - x) + (az - z) * (az - z)) / 2;
  if (half < 0.05) return;
  const size = chain?.size ?? 0.35;
  const element = fx.casts.recipeOf(actor) === 0 ? PLAIN_ARC : fx.casts.elementOf(actor);
  const o = reset(chain?.color ?? ELEMENT_FX[element] ?? SKY, size, chain?.life ?? 0.25);
  o.ground = true;
  o.aspect = half / size;
  o.rot = Math.atan2(ax - x, az - z);
  const mx = (x + ax) / 2;
  const mz = (z + az) / 2;
  fx.spawn(chain?.shape ?? 'arc', mx, floor.surface(mx, mz) + 0.8, mz, o);
}

const hitCast = newSkillCastFx();

/**
 * Draws a phase of `struck`'s recipe on `monster`: its `self` is the monster, and its aim the caster (or, with
 * `atAim`, the cast's aim point), so a `line` points back at what struck or pulls it.
 */
function markStruck(
  fx: PencilFx,
  struck: SkillCastFx,
  p: Phase,
  phase: number,
  monster: PencilEntity,
  atAim: boolean,
): void {
  const ax = atAim ? struck.ax : (struck.caster?.x ?? struck.x);
  const az = atAim ? struck.az : (struck.caster?.z ?? struck.z);
  copyCast(hitCast, struck);
  hitCast.caster = monster;
  hitCast.x = monster.x;
  hitCast.z = monster.z;
  hitCast.ax = ax;
  hitCast.az = az;
  startPhase(fx, hitCast, p, phase, 0, RANK_IMPACT, false);
}

/**
 * A monster took damage (not over time) from the avatar in slot `actor`: the on-hit stamps of that caster's cast, and
 * the pulse of its lasting skill, are drawn on it while their windows are open.
 */
export function skillFxHit(fx: PencilFx, actor: number, monster: PencilEntity, crit: boolean): void {
  const struck = fx.casts.struck(actor);
  if (struck) {
    const onHit = (RECIPES[struck.recipe] as SkillFxRecipe).onHit;
    if (onHit) markStruck(fx, struck, onHit, PHASE_HIT, monster, false);
  }
  // A pulse of critical hits does not spend its marks on the others.
  const open = fx.casts.pulsing(actor);
  const skip = !crit && open !== null && (RECIPES[open.recipe] as SkillFxRecipe).pulse?.crit === true;
  const lasting = skip ? null : fx.casts.pulsed(actor);
  if (lasting) {
    const pulse = (RECIPES[lasting.recipe] as SkillFxRecipe).pulse;
    if (pulse) markStruck(fx, lasting, pulse, PHASE_PULSE, monster, pulse.atAim === true);
  }
}

// What the companion events draw (§3.6), by `pets.json` key. Sketch soldiers and other kinds have no row.
const PET_SKETCHED: Record<string, Phase> = {
  blotmastiff: {
    stamps: [flat('scrawl', 'self', 0.9, 0.5, CHAR)],
    scatter: scatter('puff', 'self', 4, DUST, 0.6, 0.7, 1.1, 0, 0.15, 0.4),
  },
  quillfinch: { stamps: [], scatter: scatter('leaf', 'self', 4, OCHRE, 0.4, 1.4, 1.2, 3, 0.1, 0.6) },
  hatchbeetle: {
    stamps: [flat('hex', 'self', 0.6, 0.5, CHAR)],
    scatter: scatter('puff', 'self', 3, POISON, 0.5, 0.6, 0.8, 0, 0.18, 0.5),
  },
  smudgemoth: { stamps: [], scatter: scatter('mote', 'self', 5, DUST, 0.4, 1, 0.4, 0, 0.08, 0.9) },
};
/** Brood Burst: the cloud a Hatch Beetle leaves when the blast of its fall comes. */
const BROOD_BURST: Phase = { stamps: [flat('cloud', 'self', 1.6, 1.2, POISON)] };
const PET_MENDED: Phase = { stamps: [upright('heal', 'self', 0.25, 0.6, 1, LEAFY)] };

// A sketch soldier is shaved onto the page, and rubbed off it.
const shavings = (count: number): Phase => ({
  stamps: [],
  scatter: scatter('bit', 'self', count, ASH, 0.4, 1.4, 1.2, 3, 0.1, 0.5),
});
PET_SKETCHED.draftsword = PET_SKETCHED.draftbow = shavings(4);
const SOLDIER_GONE = shavings(3);

const petCast = newSkillCastFx();
// Where a Hatch Beetle last fell: a burst on its fall is a Blast event at the same point, right after.
const fell = new Float64Array([Number.NaN, Number.NaN]);

function paintAt(fx: PencilFx, floor: FxGround, p: Phase, x: number, z: number): void {
  ground = floor;
  petCast.x = petCast.ax = x;
  petCast.z = petCast.az = z;
  for (let i = 0; i < p.stamps.length; i++) paintMark(fx, petCast, p.stamps[i] as Stamp, false);
  if (p.scatter) paintScatter(fx, petCast, p, false);
}

/** A companion of kind `key` was sketched at a point. False when the kind has no strokes of its own. */
export function petSummonedFx(fx: PencilFx, floor: FxGround, key: string, x: number, z: number): boolean {
  const p = PET_SKETCHED[key];
  if (p) paintAt(fx, floor, p, x, z);
  return p !== undefined;
}

/** A companion of kind `key` fell at a point. */
export function petFellFx(fx: PencilFx, floor: FxGround, key: string, x: number, z: number): void {
  if (key === 'draftsword' || key === 'draftbow') paintAt(fx, floor, SOLDIER_GONE, x, z);
  fell[X] = key === 'hatchbeetle' ? x : Number.NaN;
  fell[Z] = z;
}

/** A companion mended someone standing at a point. */
export function petMendFx(fx: PencilFx, floor: FxGround, x: number, z: number): void {
  paintAt(fx, floor, PET_MENDED, x, z);
}

function burstOfFallen(fx: PencilFx, floor: FxGround, x: number, z: number): void {
  const dx = (fell[X] as number) - x;
  const dz = (fell[Z] as number) - z;
  const here = dx * dx + dz * dz <= SPRING_NEAR * SPRING_NEAR;
  // Only the first blast after the fall can be its burst.
  fell[X] = Number.NaN;
  if (here) paintAt(fx, floor, BROOD_BURST, x, z);
}

/** Draws a phase at once for an event of `from`'s caster: from `(x, z)` toward `(ax, az)`, on nobody. */
function paintEvent(fx: PencilFx, from: SkillCastFx, p: Phase, x: number, z: number, ax: number, az: number): void {
  copyCast(hitCast, from);
  hitCast.caster = null;
  hitCast.target = null;
  hitCast.x = x;
  hitCast.z = z;
  hitCast.ax = ax;
  hitCast.az = az;
  for (let i = 0; i < p.stamps.length; i++) paintMark(fx, hitCast, p.stamps[i] as Stamp, false);
  if (p.scatter) paintScatter(fx, hitCast, p, false);
}

/** A blast of the avatar in slot `actor` at a point: what it lands, springs or bursts is drawn there. */
export function skillFxBlast(
  fx: PencilFx,
  floor: FxGround,
  actor: number,
  x: number,
  z: number,
  element: number,
): void {
  ground = floor;
  burstOfFallen(fx, floor, x, z);
  const falling = fx.casts.falling(actor);
  const falls = falling ? (RECIPES[falling.recipe] as SkillFxRecipe).falls : undefined;
  if (falling && falls && falling.element === element) {
    paintEvent(fx, falling, falls, falling.x, falling.z, x, z);
  }
  const c = fx.casts.armed(actor);
  const sprung = c ? (RECIPES[c.recipe] as SkillFxRecipe).sprung : undefined;
  if (!c || !sprung) return;
  aimOf(c);
  const dirX = dir[X] as number;
  const dirZ = dir[Z] as number;
  for (let i = 0; i < sprung.sides.length; i++) {
    const side = sprung.sides[i] as number;
    const dx = c.ax - dirZ * side - x;
    const dz = c.az + dirX * side - z;
    if (dx * dx + dz * dz > SPRING_NEAR * SPRING_NEAR) continue;
    fx.releaseHeldAt(actor, x, z, SPRING_NEAR);
    copyCast(hitCast, c);
    hitCast.target = null;
    hitCast.ax = x;
    hitCast.az = z;
    for (let k = 0; k < sprung.stamps.length; k++) paintMark(fx, hitCast, sprung.stamps[k] as Stamp, false);
    return;
  }
}

/** Strokes one cast may use by skill category, `[High, Low]` (docs/content/skill-effects.md §6.1). */
const BUDGET: Record<string, readonly [number, number]> = {
  basic: [8, 4],
  core: [14, 7],
  defensive: [14, 7],
  mobility: [14, 7],
  mastery: [18, 9],
  ultimate: [28, 14],
};
/** The share of the thin strokes drawn at Graphics Low (its fx density). */
const LOW_DENSITY = 0.45;

/** Held marks one hero's cast may leave (§6.1). */
const HELD_MAX = 6;

/**
 * The strokes of one cast, all phases together with one monster struck (and one pulse), a full pack of companions and
 * one trap sprung, one blast fallen and one chain jump: `high`, and `low` as another hero's cast is drawn at Graphics
 * Low (no wind-up, thin strokes at their density).
 */
function strokesOf(recipe: SkillFxRecipe): { high: number; low: number } {
  let high = 0;
  let low = 0;
  const add = (phase: Phase | undefined, times: number, skipped: boolean): void => {
    if (!phase) return;
    for (const s of phase.stamps) {
      if (!s.others) high += times;
      if (!skipped && !s.own && !OWN_AT_LOW.includes(s.shape)) low += times * (isThinFx(s.shape) ? LOW_DENSITY : 1);
    }
    const b = phase.scatter;
    if (!b) return;
    high += times * b.count;
    if (!skipped) low += times * b.count * (isThinFx(b.shape) ? LOW_DENSITY : 1);
  };
  add(recipe.wind, 1, true);
  for (const p of [recipe.release, recipe.impact, recipe.onHit, recipe.pulse, recipe.falls]) add(p, 1, false);
  // One jump of its chain.
  if (recipe.chain) {
    high += 1;
    low += isThinFx(recipe.chain.shape) ? LOW_DENSITY : 1;
  }
  add(recipe.pack?.wind, packSize(recipe), true);
  add(recipe.pack?.release, packSize(recipe), false);
  // One trap springing.
  add(recipe.sprung, 1, false);
  return { high, low };
}

/**
 * A debug check (the caller asks for it only with the debug kit): logs every recipe over the stroke budget of the
 * category of a skill that draws it.
 */
export function checkSkillFxBudget(
  keys: readonly string[],
  table: Uint16Array,
  categoryOf: (skill: number) => string,
): void {
  keys.forEach((key, i) => {
    const category = categoryOf(i);
    const budget = BUDGET[category];
    if (!budget) return;
    for (let fork = 0; fork < 3; fork++) {
      const recipe = table[i * 3 + fork] as number;
      if (fork > 0 && recipe === table[i * 3]) continue;
      const { high, low } = strokesOf(RECIPES[recipe] as SkillFxRecipe);
      const name = fork === 0 ? key : `${key}:${fork === 1 ? 'a' : 'b'}`;
      if ((HOLDS[recipe] as number) > HELD_MAX)
        console.warn(`skill-fx over budget: ${name} holds ${HOLDS[recipe]} marks`);
      if (high <= budget[0] && low <= budget[1]) continue;
      console.warn(
        `skill-fx over budget: ${name} (${category}) ${high} strokes High, ${low.toFixed(1)} Low; budget ${budget[0]} and ${budget[1]}`,
      );
    }
  });
}
