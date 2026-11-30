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

const { GOLD, WHITE, DUST, SKY, LEAFY, RED, FLAME, MUSTARD, FROST, INK, VIOLET, POISON, OCHRE } = FX_COLORS;

/** Where a mark goes: on the caster, on the aim point, or along the line from the caster toward it. */
type At = 'self' | 'aim' | 'line';

interface Stamp {
  shape: FxType;
  at: At;
  /** Half size in world units (half width for a line); 0 takes the skill's radius. */
  size: number;
  life: number;
  color?: Vec3;
  /** Length of a line. */
  len?: number;
  /** Height over the ground of an upright mark; a mark without it lies on the ground. */
  up?: number;
  /** An upright mark that stays on the caster (on the struck monster for an on-hit stamp). */
  follow?: boolean;
  spin?: number;
  /** Milliseconds after its phase starts. */
  t?: number;
  /** Growth of the half size, metres a second. */
  grow?: number;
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
}

interface Phase {
  stamps: readonly Stamp[];
  scatter?: Scatter;
}

export interface SkillFxRecipe {
  /** At the cast, drawn while the hero winds up. */
  wind?: Phase;
  /** At the release, the cast's hit delay. */
  release: Phase;
  /** At the aim point, once what was sent has travelled there. */
  impact?: Phase;
  /** On each monster the caster strikes around the release. */
  onHit?: Phase;
  /** Camera shake at the release, own hero only. */
  shake?: number;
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

/** Skills with their own drawing, by content id. */
export const SKILL_FX: Record<string, SkillFxRecipe> = {
  // Warden
  cinderstroke: now({
    stamps: [flat('slash', 'self', 1.9, 0.3, FLAME)],
    scatter: scatter('spark', 'aim', 7, FLAME, 0.3, 1.8),
  }),
  reaping: now({
    stamps: [flat('slash', 'self', 2.6, 0.34, RED), flat('ring', 'self', 2.4, 0.35, RED)],
    scatter: scatter('mote', 'self', 8, RED, 1.6, 1, 0.8, 7, 0.09),
  }),
  pyreline: now({
    stamps: [line('strike', 7, 0.8, 0.8, FLAME)],
    scatter: scatter('spark', 'line', 14, FLAME, 0.5, 2.4, 0.5, 1, 0.18),
  }),
  shieldwall: now({ stamps: [worn('hex', 1.7, 1.1, 0.9, MUSTARD), flat('shock', 'self', 3, 0.5, MUSTARD)] }),
  hauling: now({
    stamps: [line('links', 7, 0.45, 0.6, MUSTARD), flat('vortex', 'aim', 0, 1.2, DUST)],
  }),
  // A spin that walks: its mark stays on the hero for the two seconds, not at the aim.
  whirl: now({
    stamps: [worn('vortex', 2.2, 2, 0.7, WHITE), flat('ring', 'self', 0, 0.5, WHITE)],
    scatter: scatter('puff', 'self', 8, DUST, 1.8, 0.7, 1.6, 0, 0.2),
  }),
  // Boulders fall in a line toward the aim.
  avalanche: {
    release: {
      stamps: [line('lane', 11, 1.6, 1.3, DUST)],
      scatter: scatter('puff', 'line', 16, DUST, 0.9, 1.8, 0.8, 3, 0.3, 0.8),
    },
    shake: 0.15,
  },
  // Emberwright
  cinderling: now({
    stamps: [upright('flames', 'self', 0.5, 0.25, 1.35, FLAME)],
    scatter: scatter('spark', 'self', 4, FLAME),
  }),
  flamewreath: now({
    stamps: [flat('flames', 'self', 0, 0.75, FLAME)],
    scatter: scatter('spark', 'self', 12, FLAME, 2, 2.2),
  }),
  emberstep: now({
    stamps: [flat('flames', 'self', 1.6, 0.55, FLAME), flat('mark', 'aim', 0, 0.5, FLAME)],
    scatter: scatter('puff', 'self', 7, FLAME, 0.6, 1, 1, 0, 0.2),
  }),
  stormcall: {
    release: {
      stamps: [flat('sigil', 'self', 2.2, 1, SKY), upright('arc', 'self', 1.8, 0.45, 2.4, SKY)],
      scatter: scatter('spark', 'self', 10, SKY, 3, 3),
    },
    shake: 0.15,
  },
  vent: {
    release: {
      stamps: [flat('flames', 'self', 0, 0.6, FLAME), flat('shock', 'self', 0, 0.5, FLAME)],
      scatter: scatter('puff', 'self', 14, DUST, 2.2, 2.4, 2, 0, 0.26, 0.8),
    },
    shake: 0.2,
  },
  stormring: now({
    stamps: [flat('sigil', 'self', 0, 1.4, SKY), flat('shock', 'self', 0, 0.6, SKY)],
    scatter: scatter('spark', 'self', 8, SKY, 3, 1.6),
  }),
  // The lance's streak, which is also the beam of its Rime fork.
  icelance: now({
    stamps: [line('lane', 9, 0.7, 0.8, FROST), flat('snowflake', 'self', 1.2, 0.8, FROST)],
    scatter: scatter('mote', 'line', 14, WHITE, 0.4, 0.8, 0.4, 0.5, 0.07, 0.9),
  }),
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
/** A pending record that is the release's camera shake, in place of a stamp. */
const SHAKE_STAMP = -2;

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

function paintMark(fx: PencilFx, c: SkillCastFx, s: Stamp, wind: boolean): void {
  if (fx.low && !c.own && OWN_AT_LOW.includes(s.shape)) return;
  aimOf(c);
  const size = s.size > 0 ? s.size : c.radius > 0 ? c.radius : FALLBACK_RADIUS;
  const o = reset(s.color ?? ELEMENT_FX[c.element] ?? WHITE, size, s.life === UNTIL_RELEASE ? c.delay : s.life);
  const half = (s.len ?? 0) / 2;
  const px = s.at === 'aim' ? c.ax : s.at === 'line' ? c.x + dirX * half : c.x;
  const pz = s.at === 'aim' ? c.az : s.at === 'line' ? c.z + dirZ * half : c.z;
  let py = ground.surface(px, pz);
  if (s.up === undefined) {
    py += 0.08;
    o.ground = true;
    // The rotation that turns a mark's own +y toward the aim.
    o.rot = Math.atan2(dirX, dirZ);
    if (s.at === 'line') o.aspect = half / size;
  } else {
    py += s.up;
    if (s.follow && c.caster) {
      o.follow = c.caster;
      o.dy = s.up;
    }
  }
  o.spin = s.spin ?? 0;
  o.grow = s.grow ?? 0;
  fx.spawn(s.shape, px, py, pz, o, MUST_READ.includes(s.shape) ? FX_RESERVED : wind && !c.own ? FX_DECOR : FX_NORMAL);
}

function paintScatter(fx: PencilFx, c: SkillCastFx, phase: Phase, wind: boolean): void {
  const b = phase.scatter;
  if (!b) return;
  const reach = aimOf(c);
  const base = ELEMENT_FX[c.element] ?? WHITE;
  const band = isThinFx(b.shape) || (wind && !c.own) ? FX_DECOR : FX_NORMAL;
  for (let i = 0; i < b.count; i++) {
    const a = Math.random() * 6.283;
    const along = b.at === 'line' ? ((i + Math.random()) / b.count) * (phase.stamps[0]?.len ?? reach) : 0;
    const r = Math.random() * b.spread;
    const cx = b.at === 'aim' ? c.ax : c.x + dirX * along;
    const cz = b.at === 'aim' ? c.az : c.z + dirZ * along;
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
): void {
  for (let i = 0; i < p.stamps.length; i++) {
    const s = p.stamps[i] as Stamp;
    if (merged && s.life === UNTIL_RELEASE) continue;
    const after = start + (s.t ?? 0) / 1000;
    if (after > 0) fx.casts.add(c, phase, i, rank, after);
    else paintDue(fx, c, phase, i);
  }
  if (!p.scatter) return;
  const after = start + (p.scatter.t ?? 0) / 1000;
  if (after > 0) fx.casts.add(c, phase, -1, rank, after);
  else paintDue(fx, c, phase, -1);
}

/** Draws a cast: its wind-up now, and its release, impact and on-hit window when their time comes. */
export function castSkillFx(fx: PencilFx, floor: FxGround, c: SkillCastFx): void {
  const recipe = RECIPES[c.recipe];
  if (!recipe) return;
  ground = floor;
  fx.casts.paint = paintDue;
  const release = c.delay;
  const merged = release < MERGE_UNDER;
  // At Graphics Low, other heroes have no wind-up.
  if (recipe.wind && (c.own || !fx.low)) {
    startPhase(fx, c, recipe.wind, PHASE_WIND, merged ? release : 0, RANK_WIND, merged);
  }
  startPhase(fx, c, recipe.release, PHASE_RELEASE, release, RANK_RELEASE, false);
  if (recipe.impact) {
    const travels = c.behavior === 'projectile' || c.behavior === 'chain' || c.behavior === 'beam';
    const flight = travels ? Math.min(TRAVEL_MAX, aimOf(c) / TRAVEL_SPEED) : 0;
    startPhase(fx, c, recipe.impact, PHASE_IMPACT, release + flight, RANK_IMPACT, false);
  }
  if (recipe.shake && c.own) {
    if (release > 0) fx.casts.add(c, PHASE_RELEASE, SHAKE_STAMP, RANK_RELEASE, release);
    else fx.shake(recipe.shake);
  }
  fx.casts.last(c.actor, c.recipe, c.element);
  // A new cast ends the one before it, whether or not it marks what it strikes.
  if (recipe.onHit) fx.casts.open(c, release - HIT_EARLY, release + HIT_LATE);
  else fx.casts.close(c.actor);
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
 * A monster took damage (not over time) from the avatar in slot `actor`: inside that caster's on-hit window, the
 * cast's on-hit stamps are drawn on it.
 */
export function skillFxHit(fx: PencilFx, actor: number, monster: PencilEntity): void {
  const struck = fx.casts.struck(actor);
  if (!struck) return;
  const onHit = (RECIPES[struck.recipe] as SkillFxRecipe).onHit;
  if (!onHit) return;
  copyCast(hitCast, struck);
  hitCast.caster = monster;
  hitCast.x = hitCast.ax = monster.x;
  hitCast.z = hitCast.az = monster.z;
  startPhase(fx, hitCast, onHit, PHASE_HIT, 0, RANK_IMPACT, false);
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

/**
 * The strokes of one cast, all phases together with one monster struck: `high`, and `low` as another hero's cast is
 * drawn at Graphics Low (no wind-up, thin strokes at their density).
 */
function strokesOf(recipe: SkillFxRecipe): { high: number; low: number } {
  let high = 0;
  let low = 0;
  for (const phase of [recipe.wind, recipe.release, recipe.impact, recipe.onHit]) {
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
      if (high <= budget[0] && low <= budget[1]) continue;
      const name = fork === 0 ? key : `${key}:${fork === 1 ? 'a' : 'b'}`;
      console.warn(
        `skill-fx over budget: ${name} (${category}) ${high} strokes High, ${low.toFixed(1)} Low; budget ${budget[0]} and ${budget[1]}`,
      );
    }
  });
}
