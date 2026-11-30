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

const { GOLD, WHITE, DUST, SKY, LEAFY, RED, FLAME, MUSTARD, FROST, INK, VIOLET, POISON, OCHRE, CHAR, ASH } = FX_COLORS;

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
  /** Metres toward the aim at which a `line` mark starts (without a length: where it is). */
  ahead?: number;
  /** Radians the mark is turned off the aim, about the caster: one ray of a fan. */
  turn?: number;
  /** Height over the ground of an upright mark; a mark without it lies on the ground. */
  up?: number;
  /** A mark that stays on the caster (on the struck monster for an on-hit stamp). */
  follow?: boolean;
  spin?: number;
  /** Milliseconds after its phase starts. */
  t?: number;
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
const pyreFlames = [0, 1, 2, 3].map((i) => more(out('flames', 0.9 + 1.7 * i, 0.6, 0.6, FLAME), { t: 80 * i }));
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
/** Avalanche's five circles: one every 2.2 m, the first 600 ms after the release and one every 220 ms. */
const boulders = (shape: FxType, size: number, life: number, color: Vec3, at: number, step: number): Stamp[] =>
  [0, 1, 2, 3, 4].map((i) => more(out(shape, 2.2 * (i + 1), size, life, color), { t: at + step * i }));
const hauling = (end: Stamp[]): SkillFxRecipe => ({
  wind: { stamps: [aimRing(UNTIL_RELEASE, WHITE)] },
  release: { stamps: [held(more(flat('ring', 'aim', radii(1.3), 2, WHITE), { grow: -0.6 }))] },
  impact: { stamps: end },
  pulse: { stamps: [line('streak', 1, 0.12, 0.25, WHITE)], to: 2000, atAim: true },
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
const chainWind: Phase = { stamps: [upright('asterisk', 'self', 0.3, UNTIL_RELEASE, 1.4, INK)] };
const chainArc: Phase = { stamps: [line('arc', 0, 0.6, 0.25, SKY)] };
const chainHit: Phase = { stamps: [upright('burst', 'self', 0.4, 0.18, 1, SKY)] };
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
const stormEdge = held(more(under('arc', radii(1), 5, INK), { spin: 5 }));

/** Skills with their own drawing, by content id. */
export const SKILL_FX: Record<string, SkillFxRecipe> = {
  // Warden
  strike: {
    wind: strikeWind,
    release: { stamps: [chalkArc(2)] },
    impact: { stamps: [flat('mark', 'aim', 0.6, 0.5, ASH)] },
    onHit: chalkDust(4),
  },
  'strike:a': {
    wind: strikeWind,
    release: { stamps: [chalkArc(2), line('strike', 2.2, 0.1, 0.3, RED)] },
    onHit: { stamps: [], scatter: scatter('mote', 'self', 4, RED, 0.3, 2, 1.4, 9, 0.1, 0.4) },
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
    onHit: { stamps: [], scatter: scatter('mote', 'self', 4, RED, 0.4, 1.4, 1.2, 6, 0.1, 0.6) },
  },
  pyreline: {
    wind: pyreWind,
    release: { stamps: [line('lane', 7, 0.5, 0.7, FLAME), ...pyreFlames] },
    impact: { stamps: [scorchLine(7, 0.4)] },
  },
  'pyreline:a': {
    wind: { stamps: spread(line('dots', 7, 0.25, UNTIL_RELEASE, FLAME), [-20, 0, 20]) },
    release: {
      stamps: [
        ...spread(line('lane', 7, 0.4, 0.6, FLAME), [-20, 0, 20]),
        ...spread(out('flames', 4, 0.6, 0.6, FLAME), [-20, 0, 20]),
      ],
    },
    impact: { stamps: [scorchLine(7, 0.4)] },
  },
  // Firebreak: the flames stand for the wall's three seconds.
  'pyreline:b': {
    wind: pyreWind,
    release: {
      stamps: [
        line('lane', 7, 0.5, 0.7, FLAME),
        ...[0, 1, 2, 3].map((i) => held(more(out('flames', 0.9 + 1.7 * i, 0.7, 3, FLAME), { up: 0.7 }))),
      ],
    },
    impact: { stamps: [scorchLine(7, 0.4)] },
  },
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
  // Fault Line: the crack stays for the zone's four seconds.
  'earthsplitter:a': split(held({ ...faultLine, life: 4, color: ASH }), []),
  // Aftershock.
  'earthsplitter:b': split(faultLine, [more(flat('shock', 'aim', radii(0.7), 0.38, WHITE), { t: 850 })]),
  brand: {
    wind: { stamps: [worn('sigil', 0.3, UNTIL_RELEASE, 1, FLAME)] },
    release: { stamps: [held(worn('flames', 0.6, 8, 1, FLAME))] },
    pulse: { stamps: [], scatter: scatter('spark', 'self', 2, FLAME, 0.3, 2, 1.4, 3, 0.12, 0.3), to: 8000 },
  },
  laststand: lastStand(10000),
  // Lasting.
  'laststand:a': lastStand(15000),
  avalanche: {
    wind: { stamps: boulders('dashring', 0.9, 0.7, ASH, 0, 0) },
    release: { stamps: [flat('slash', 'self', 1.8, 0.25, WHITE)] },
    impact: {
      stamps: [...boulders('shock', 1.6, 0.38, ASH, 600, 220), ...boulders('crack', 0.8, 0.9, ASH, 600, 220)],
      scatter: { ...flakes('line', 6, ASH), t: 900 },
    },
    shake: 0.15,
  },
  hauling: hauling([]),
  // Close Ranks: the end draws shut.
  'hauling:a': hauling([more(flat('shock', 'aim', radii(0.6), 0.35, WHITE), { t: 2000, grow: -1 })]),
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
  cinderling: {
    wind: moteWind,
    release: { stamps: [ember] },
    impact: { stamps: [emberStain], scatter: emberSparks(3) },
  },
  // Twin Motes.
  'cinderling:a': {
    wind: moteWind,
    release: { stamps: spread(ember, [-8, 8]) },
    impact: { stamps: [emberStain], scatter: emberSparks(2) },
  },
  // Kindle.
  'cinderling:b': {
    wind: moteWind,
    release: { stamps: [ember] },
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
  chainlightning: { wind: chainWind, release: chainArc, onHit: chainHit },
  // Grounding: a bolt comes down where the chain was aimed.
  'chainlightning:b': {
    wind: chainWind,
    release: chainArc,
    impact: { stamps: [more(pillar('aim', 0.5, 0.3, 4, INK), { t: 200, light: true })] },
    onHit: chainHit,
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
  // Downpour: three smaller drops. The first falls on the aim; the Blast events ring where the others fall.
  'inkfall:a': inkfall(0.7, flat('inkblot', 'aim', radii(0.7), 1.4, CHAR)),
  // Ink Lake.
  'inkfall:b': inkfall(1, held(flat('inkblot', 'aim', 0, 6, CHAR)), {
    stamps: [],
    scatter: scatter('spark', 'self', 2, FLAME, 0.3, 1.8, 1.4, 3, 0.12, 0.3),
    from: 900,
    to: 6900,
    every: 500,
  }),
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
  // Frost Vent: the fork changes the element, which the cast does not carry.
  'vent:a': {
    wind: ventWind,
    release: {
      stamps: [
        more(flat('shock', 'self', 0, 0.5, FROST), { light: true }),
        flat('snowflake', 'self', radii(0.7), 0.6, FROST),
      ],
      scatter: flakes('self', 8, ASH),
    },
    onHit: { stamps: [flat('hex', 'self', 0.6, 0.9, FROST)] },
    shake: 0.2,
  },
  // Chimney: a column toward the aim, not a ring.
  'vent:b': {
    wind: ventWind,
    release: {
      stamps: [
        line('lane', 6, 1.2, 0.5, FLAME),
        more(pillar('self', 1, 0.7, 3, FLAME), { light: true }),
        upright('flames', 'self', 0.9, 0.6, 1, FLAME),
      ],
      scatter: flakes('self', 8, ASH),
    },
    shake: 0.2,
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
    release: { stamps: [more(flat('sigil', 'self', 2.2, 1, SKY), { light: true })] },
    pulse: {
      stamps: [pillar('self', 0.3, 0.25, 8, SKY), flat('spikes', 'self', 0.5, 0.4, INK)],
      from: 200,
      to: 2800,
      every: 150,
    },
    shake: 0.15,
  },
  stormring: {
    wind: stormWind,
    release: { stamps: [held(under('ring', radii(1.3), 5, SKY)), stormEdge] },
    pulse: { stamps: [upright('burst', 'self', 0.3, 0.16, 1, SKY)], to: 5000, every: 400 },
  },
  // Pull of the Storm.
  'stormring:b': {
    wind: stormWind,
    release: { stamps: [held(more(under('vortex', radii(1), 5, SKY), { spin: -5, alpha: 0.6 })), stormEdge] },
    pulse: { stamps: [line('streak', 1, 0.12, 0.25, SKY)], to: 5000, every: 400 },
  },
  // Strider
  thornshot: now({
    stamps: [upright('burst', 'self', 0.42, 0.18, 1.3, POISON)],
    scatter: scatter('leaf', 'self', 5, POISON),
  }),
  venomburst: now({
    stamps: [flat('inkblot', 'aim', 0, 1, POISON)],
    scatter: scatter('puff', 'aim', 8, POISON, 1.6, 0.9, 0.5, 0, 0.3, 0.8),
  }),
  shadowfang: now({
    stamps: [flat('slash', 'self', 2.2, 0.28, VIOLET), flat('slash', 'aim', 1.2, 0.34, INK)],
    scatter: scatter('puff', 'self', 4, VIOLET, 0.4, 0.5, 0.8, 0, 0.18),
  }),
  grapple: now({
    stamps: [line('links', 8, 0.28, 0.45, DUST), flat('click', 'aim', 0.9, 0.5)],
  }),
  // Dropped at the hero's feet (the Scatter fork's own drawing is #209).
  caltrops: now({ stamps: [flat('spikes', 'self', 0, 1.4, INK)] }),
  // The draw: one ruler-straight graphite line along the aim, held as long as the string.
  longdraw: now({
    stamps: [line('lane', 14, 0.22, 0.9, INK), flat('ring', 'self', 1.1, 0.8, DUST)],
    scatter: scatter('mote', 'line', 10, INK, 0.15, 0.4, 0.2, 0.5, 0.06, 0.8),
  }),
  nightfall: now({
    stamps: [flat('inkblot', 'self', 0, 0.9, VIOLET), flat('shock', 'self', 0, 0.6, VIOLET)],
    scatter: scatter('puff', 'self', 10, INK, 3.5, 0.9, 0.7, 0, 0.35, 0.9),
  }),
  // Cyborg
  backprop: now({
    stamps: [upright('burst', 'self', 0.6, 0.2, 1.35, FLAME)],
    scatter: scatter('bit', 'self', 8, FLAME),
  }),
  quantize: now({ stamps: [flat('hex', 'self', 0, 0.7, FROST), flat('shock', 'self', 0, 0.5, FROST)] }),
  finetune: now({
    stamps: [flat('sigil', 'self', 1.3, 0.9, LEAFY)],
    scatter: scatter('bit', 'self', 9, LEAFY, 0.7, 1.4, 0, 0),
  }),
  rollout: now({ stamps: [line('lane', 12, 1.1, 0.5, SKY)], scatter: scatter('bit', 'line', 14, SKY, 0.8, 1) }),
  regularize: now({ stamps: [flat('scrawl', 'aim', 0, 1.1, VIOLET), flat('mark', 'aim', 0, 1.1, VIOLET)] }),
  benchmark: now({
    stamps: [flat('sigil', 'self', 0, 1.2, FLAME), flat('shock', 'self', 0, 0.6, FLAME)],
    scatter: scatter('bit', 'self', 18, MUSTARD, 6, 2),
  }),
  // Glossator: every mark is something a pen does to a page.
  inkflick: now({
    stamps: [upright('inkblot', 'self', 0.34, 0.22, 1.3, VIOLET)],
    scatter: scatter('mote', 'self', 5, INK),
  }),
  nibstroke: now({
    stamps: [flat('slash', 'self', 2, 0.26, INK), flat('underline', 'aim', 0.8, 0.4, INK)],
  }),
  rubric: now({
    stamps: [upright('asterisk', 'self', 0.45, 0.25, 1.35, RED)],
    scatter: scatter('spark', 'self', 4, RED),
  }),
  strikethrough: now({ stamps: [line('strike', 9, 0.6, 0.65, RED)] }),
  blot: now({
    stamps: [flat('inkblot', 'aim', 0, 1.1, VIOLET)],
    scatter: scatter('mote', 'aim', 12, INK, 0.8, 3, 2, 12, 0.12),
  }),
  redline: {
    release: {
      stamps: [flat('underline', 'aim', 1.4, 0.7, RED), upright('asterisk', 'aim', 0.55, 0.45, 1.6, RED)],
    },
    chain: { shape: 'strike', size: 0.06, life: 0.25, color: RED },
  },
  stet: now({
    stamps: [worn('hex', 1.2, 0.9, 0.9, MUSTARD), worn('asterisk', 0.4, 0.8, 2.4, MUSTARD)],
  }),
  write_word: now({
    stamps: [flat('asterisk', 'aim', 0.9, 1.1, VIOLET), flat('loop', 'aim', 0, 0.6, INK)],
    scatter: scatter('mote', 'aim', 5, INK, 0.4, 1.4),
  }),
  read_aloud: now({
    stamps: [flat('shock', 'self', 3, 0.5, VIOLET), flat('scrawl', 'self', 2.4, 0.8, INK)],
    scatter: scatter('mote', 'self', 8, INK, 1.6, 1.2),
  }),
  footnote: now({ stamps: [flat('asterisk', 'aim', 1, 1.3, VIOLET), flat('mark', 'aim', 0, 1.3, VIOLET)] }),
  turnpage: now({
    stamps: [line('lane', 7, 0.9, 0.45, DUST), upright('sheet', 'self', 0.9, 0.6, 1)],
    scatter: scatter('leaf', 'line', 12, WHITE, 0.8, 1.6),
  }),
  transpose: now({
    stamps: [
      flat('inkblot', 'self', 1.1, 0.6, INK),
      flat('loop', 'aim', 1.1, 0.7, RED),
      upright('caret', 'aim', 0.45, 0.6, 1.9, RED),
    ],
    scatter: scatter('mote', 'self', 8, INK, 0.5, 1.8, 1.4, 6, 0.12),
  }),
  circle: now({ stamps: [flat('loop', 'aim', 0, 1.2, RED)] }),
  palimpsest: now({
    stamps: [flat('sheet', 'self', 3.2, 1.1, DUST), flat('scrawl', 'self', 5, 1.2, VIOLET)],
    scatter: scatter('leaf', 'self', 18, WHITE, 5, 2.6),
  }),
  draft_sword: now({
    stamps: [flat('scrawl', 'self', 2, 0.8, INK)],
    scatter: scatter('mote', 'self', 6, INK),
  }),
  draft_archer: now({
    stamps: [flat('scrawl', 'self', 2, 0.8, VIOLET)],
    scatter: scatter('mote', 'self', 6, INK),
  }),
  first_draft: now({
    stamps: [flat('sheet', 'self', 4, 1.2, DUST), flat('scrawl', 'self', 5.5, 1.3, INK)],
    scatter: scatter('leaf', 'self', 14, WHITE, 4, 2.4),
  }),
  redpen: now({
    stamps: [flat('loop', 'self', 0, 1.2, RED), flat('zone', 'self', 0, 1.2, RED)],
    scatter: scatter('spark', 'self', 12, RED, 4, 2),
  }),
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
const MUST_READ: readonly FxType[] = ['word', 'warnring', 'warnlane'];

// Every recipe by number; 0 is "nothing to draw".
const RECIPES: SkillFxRecipe[] = [{ release: { stamps: [] } }];
const numbered = (table: Record<string, SkillFxRecipe>): ReadonlyMap<string, number> =>
  new Map(Object.entries(table).map(([key, recipe]) => [key, RECIPES.push(recipe) - 1]));
const BEHAVIOR_NUMBER = numbered(BEHAVIOR);
const SKILL_NUMBER = numbered(SKILL_FX);
/** The held marks of one cast of each recipe, by number. */
const HOLDS = RECIPES.map((r) =>
  [r.wind, r.release, r.impact].reduce((n, p) => n + (p?.stamps.filter((m) => m.held).length ?? 0), 0),
);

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
  return phase === PHASE_IMPACT ? recipe.impact : recipe.onHit;
}

// The direction from the caster toward the aim, set by `aimOf`; +z when they are one point.
let dirX = 0;
let dirZ = 1;

/** Sets the direction of `c` and returns the distance to its aim point. */
function aimOf(c: SkillCastFx): number {
  const dx = c.ax - c.x;
  const dz = c.az - c.z;
  const reach = Math.hypot(dx, dz);
  dirX = reach > 0.01 ? dx / reach : 0;
  dirZ = reach > 0.01 ? dz / reach : 1;
  return reach;
}

/** The seconds a mark sent over `reach` metres is in the air. */
function flightOf(reach: number): number {
  return Math.min(TRAVEL_MAX, Math.max(FLIGHT_MIN, reach / TRAVEL_SPEED));
}

function paintMark(fx: PencilFx, c: SkillCastFx, s: Stamp, wind: boolean): void {
  const full = c.own || c.party;
  if (fx.low && !full && OWN_AT_LOW.includes(s.shape)) return;
  const reach = aimOf(c);
  let ax = c.ax;
  let az = c.az;
  if (s.turn !== undefined) {
    const cos = Math.cos(s.turn);
    const sin = Math.sin(s.turn);
    const x = dirX * cos + dirZ * sin;
    dirZ = dirZ * cos - dirX * sin;
    dirX = x;
    ax = c.x + dirX * reach;
    az = c.z + dirZ * reach;
  }
  const radius = c.radius > 0 ? c.radius : FALLBACK_RADIUS;
  const size = s.size > 0 ? s.size : s.size < 0 ? -s.size * radius : radius;
  const o = reset(s.color ?? ELEMENT_FX[c.element] ?? WHITE, size, s.life === UNTIL_RELEASE ? c.delay : s.life);
  const ahead = s.ahead ?? 0;
  const half = s.len === undefined ? 0 : (s.len > 0 ? s.len : Math.max(1, reach - ahead)) / 2;
  let px = c.x;
  let pz = c.z;
  if (s.at === 'aim') {
    px = ax;
    pz = az;
  } else if (s.at === 'line') {
    px += dirX * (ahead + half);
    pz += dirZ * (ahead + half);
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
    o.rot = Math.atan2(dirX, dirZ);
    if (half > 0) o.aspect = half / size;
  } else {
    py += s.up;
    if (s.tall !== undefined) o.aspect = s.tall;
  }
  if (s.follow && c.caster) {
    o.follow = c.caster;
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
  const p = phaseOf(RECIPES[c.recipe] as SkillFxRecipe, phase);
  if (!p) return;
  const wind = phase === PHASE_WIND;
  if (stamp === SHAKE_STAMP) fx.shake((RECIPES[c.recipe] as SkillFxRecipe).shake ?? 0);
  else if (stamp < 0) paintScatter(fx, c, p, wind);
  else paintMark(fx, c, p.stamps[stamp] as Stamp, wind);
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
  if ((HOLDS[c.recipe] as number) > 0) fx.releaseHeld(c.actor);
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
  startPhase(fx, c, recipe.release, PHASE_RELEASE, release, RANK_RELEASE, false, bare);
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
  if (recipe.onHit) fx.casts.open(c, release - HIT_EARLY, release + flight + HIT_LATE);
  else fx.casts.close(c.actor);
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
  const chain = RECIPES[fx.casts.recipeOf(actor)]?.chain;
  const half = Math.hypot(ax - x, az - z) / 2;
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
export function skillFxHit(fx: PencilFx, actor: number, monster: PencilEntity): void {
  const struck = fx.casts.struck(actor);
  if (struck) {
    const onHit = (RECIPES[struck.recipe] as SkillFxRecipe).onHit;
    if (onHit) markStruck(fx, struck, onHit, PHASE_HIT, monster, false);
  }
  const lasting = fx.casts.pulsed(actor);
  if (lasting) {
    const pulse = (RECIPES[lasting.recipe] as SkillFxRecipe).pulse;
    if (pulse) markStruck(fx, lasting, pulse, PHASE_PULSE, monster, pulse.atAim === true);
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
 * The strokes of one cast, all phases together with one monster struck (and one pulse): `high`, and `low` as another hero's cast is
 * drawn at Graphics Low (no wind-up, thin strokes at their density).
 */
function strokesOf(recipe: SkillFxRecipe): { high: number; low: number } {
  let high = 0;
  let low = 0;
  for (const phase of [recipe.wind, recipe.release, recipe.impact, recipe.onHit, recipe.pulse]) {
    if (!phase) continue;
    const skipped = phase === recipe.wind;
    for (const s of phase.stamps) {
      high++;
      if (!skipped && !OWN_AT_LOW.includes(s.shape)) low += isThinFx(s.shape) ? LOW_DENSITY : 1;
    }
    const b = phase.scatter;
    if (!b) continue;
    high += b.count;
    if (!skipped) low += b.count * (isThinFx(b.shape) ? LOW_DENSITY : 1);
  }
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
