// The pencil effect of a skill cast: a recipe of ground marks and loose strokes per skill, with a default per
// behaviour. Recipes are fixed tables and every particle comes from the PencilFx pool through one shared options
// object, so a cast allocates nothing once the pool is warm.
import { FX_COLORS, type FxOpts, type FxType, type PencilFx } from './pencil-fx';
import type { PencilEntity, Vec3 } from './pencil-types';

const { GOLD, WHITE, DUST, SKY, LEAFY, RED, FLAME, MUSTARD, FROST, INK, VIOLET, POISON } = FX_COLORS;
const ELEMENT_FX: readonly Vec3[] = [WHITE, FLAME, FROST, SKY, POISON, VIOLET];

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
  /** An upright mark that stays on the caster. */
  follow?: boolean;
  spin?: number;
}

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
}

export interface SkillFxRecipe {
  stamps: readonly Stamp[];
  scatter?: Scatter;
}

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
  melee: { stamps: [flat('slash', 'self', 2, 0.3)] },
  projectile: { stamps: [upright('burst', 'self', 0.42, 0.18, 1.3)], scatter: scatter('spark', 'self', 5) },
  nova: { stamps: [flat('shock', 'self', 0, 0.55)] },
  blast: { stamps: [flat('mark', 'aim', 0, 0.8)] },
  zone: { stamps: [flat('zone', 'aim', 0, 1.1)] },
  dash: { stamps: [line('lane', 6, 0.7, 0.45)], scatter: scatter('puff', 'self', 5, DUST, 0.5, 0.6, 0.9, 0, 0.18) },
  leap: { stamps: [flat('ring', 'aim', 0, 0.6)], scatter: scatter('puff', 'self', 5, DUST, 0.5, 0.6, 0.9, 0, 0.18) },
  buff: { stamps: [flat('sigil', 'self', 1.4, 0.9)], scatter: scatter('spark', 'self', 6, GOLD) },
  heal: {
    stamps: [flat('ring', 'self', 1.6, 0.5)],
    scatter: scatter('heal', 'self', 7, LEAFY, 0.6, 1.1, 0, 0, 0.16, 0.9),
  },
  barrier: { stamps: [worn('hex', 1.25, 0.9, 0.9)] },
  chain: { stamps: [upright('burst', 'aim', 0.6, 0.25, 1)], scatter: scatter('spark', 'aim', 7) },
  trap: { stamps: [flat('mark', 'aim', 0, 0.9)] },
  mark: { stamps: [flat('sigil', 'aim', 1.2, 0.9)] },
  beam: { stamps: [line('lane', 8, 0.7, 0.5)] },
  // The aim of a swap is where its partner stood: both ends are marked.
  swap: {
    stamps: [flat('loop', 'self', 1.1, 0.5), flat('loop', 'aim', 1.1, 0.5)],
    scatter: scatter('puff', 'self', 5, DUST, 0.5, 0.6, 0.9, 0, 0.18),
  },
};

/** Skills with their own drawing, by content id. */
export const SKILL_FX: Record<string, SkillFxRecipe> = {
  // Warden
  cinderstroke: {
    stamps: [flat('slash', 'self', 1.9, 0.3, FLAME)],
    scatter: scatter('spark', 'aim', 7, FLAME, 0.3, 1.8),
  },
  reaping: {
    stamps: [flat('slash', 'self', 2.6, 0.34, RED), flat('ring', 'self', 2.4, 0.35, RED)],
    scatter: scatter('mote', 'self', 8, RED, 1.6, 1, 0.8, 7, 0.09),
  },
  pyreline: {
    stamps: [line('strike', 7, 0.8, 0.8, FLAME)],
    scatter: scatter('spark', 'line', 14, FLAME, 0.5, 2.4, 0.5, 1, 0.18),
  },
  shieldwall: { stamps: [worn('hex', 1.7, 1.1, 0.9, MUSTARD), flat('shock', 'self', 3, 0.5, MUSTARD)] },
  hauling: {
    stamps: [line('links', 7, 0.45, 0.6, MUSTARD), flat('vortex', 'aim', 0, 1.2, DUST)],
  },
  // A spin that walks: its mark stays on the hero for the two seconds, not at the aim.
  whirl: {
    stamps: [worn('vortex', 2.2, 2, 0.7, WHITE), flat('ring', 'self', 0, 0.5, WHITE)],
    scatter: scatter('puff', 'self', 8, DUST, 1.8, 0.7, 1.6, 0, 0.2),
  },
  // Boulders fall in a line toward the aim.
  avalanche: {
    stamps: [line('lane', 11, 1.6, 1.3, DUST)],
    scatter: scatter('puff', 'line', 16, DUST, 0.9, 1.8, 0.8, 3, 0.3, 0.8),
  },
  // Emberwright
  cinderling: {
    stamps: [upright('flames', 'self', 0.5, 0.25, 1.35, FLAME)],
    scatter: scatter('spark', 'self', 4, FLAME),
  },
  flamewreath: {
    stamps: [flat('flames', 'self', 0, 0.75, FLAME)],
    scatter: scatter('spark', 'self', 12, FLAME, 2, 2.2),
  },
  emberstep: {
    stamps: [flat('flames', 'self', 1.6, 0.55, FLAME), flat('mark', 'aim', 0, 0.5, FLAME)],
    scatter: scatter('puff', 'self', 7, FLAME, 0.6, 1, 1, 0, 0.2),
  },
  stormcall: {
    stamps: [flat('sigil', 'self', 2.2, 1, SKY), upright('arc', 'self', 1.8, 0.45, 2.4, SKY)],
    scatter: scatter('spark', 'self', 10, SKY, 3, 3),
  },
  vent: {
    stamps: [flat('flames', 'self', 0, 0.6, FLAME), flat('shock', 'self', 0, 0.5, FLAME)],
    scatter: scatter('puff', 'self', 14, DUST, 2.2, 2.4, 2, 0, 0.26, 0.8),
  },
  stormring: {
    stamps: [flat('sigil', 'self', 0, 1.4, SKY), flat('shock', 'self', 0, 0.6, SKY)],
    scatter: scatter('spark', 'self', 8, SKY, 3, 1.6),
  },
  // The lance's streak, which is also the beam of its Rime fork.
  icelance: {
    stamps: [line('lane', 9, 0.7, 0.8, FROST), flat('snowflake', 'self', 1.2, 0.8, FROST)],
    scatter: scatter('mote', 'line', 14, WHITE, 0.4, 0.8, 0.4, 0.5, 0.07, 0.9),
  },
  // Strider
  thornshot: {
    stamps: [upright('burst', 'self', 0.42, 0.18, 1.3, POISON)],
    scatter: scatter('leaf', 'self', 5, POISON),
  },
  venomburst: {
    stamps: [flat('inkblot', 'aim', 0, 1, POISON)],
    scatter: scatter('puff', 'aim', 8, POISON, 1.6, 0.9, 0.5, 0, 0.3, 0.8),
  },
  shadowfang: {
    stamps: [flat('slash', 'self', 2.2, 0.28, VIOLET), flat('slash', 'aim', 1.2, 0.34, INK)],
    scatter: scatter('puff', 'self', 4, VIOLET, 0.4, 0.5, 0.8, 0, 0.18),
  },
  grapple: {
    stamps: [line('links', 8, 0.28, 0.45, DUST), flat('click', 'aim', 0.9, 0.5)],
  },
  caltrops: { stamps: [flat('spikes', 'aim', 0, 1.4, INK)] },
  nightfall: {
    stamps: [flat('inkblot', 'self', 0, 0.9, VIOLET), flat('shock', 'self', 0, 0.6, VIOLET)],
    scatter: scatter('puff', 'self', 10, INK, 3.5, 0.9, 0.7, 0, 0.35, 0.9),
  },
  // Cyborg
  backprop: { stamps: [upright('burst', 'self', 0.6, 0.2, 1.35, FLAME)], scatter: scatter('bit', 'self', 8, FLAME) },
  quantize: { stamps: [flat('hex', 'self', 0, 0.7, FROST), flat('shock', 'self', 0, 0.5, FROST)] },
  finetune: {
    stamps: [flat('sigil', 'self', 1.3, 0.9, LEAFY)],
    scatter: scatter('bit', 'self', 9, LEAFY, 0.7, 1.4, 0, 0),
  },
  rollout: { stamps: [line('lane', 12, 1.1, 0.5, SKY)], scatter: scatter('bit', 'line', 14, SKY, 0.8, 1) },
  regularize: { stamps: [flat('scrawl', 'aim', 0, 1.1, VIOLET), flat('mark', 'aim', 0, 1.1, VIOLET)] },
  benchmark: {
    stamps: [flat('sigil', 'self', 0, 1.2, FLAME), flat('shock', 'self', 0, 0.6, FLAME)],
    scatter: scatter('bit', 'self', 18, MUSTARD, 6, 2),
  },
  // Glossator: every mark is something a pen does to a page.
  inkflick: { stamps: [upright('inkblot', 'self', 0.34, 0.22, 1.3, VIOLET)], scatter: scatter('mote', 'self', 5, INK) },
  nibstroke: {
    stamps: [flat('slash', 'self', 2, 0.26, INK), flat('underline', 'aim', 0.8, 0.4, INK)],
  },
  rubric: { stamps: [upright('asterisk', 'self', 0.45, 0.25, 1.35, RED)], scatter: scatter('spark', 'self', 4, RED) },
  strikethrough: { stamps: [line('strike', 9, 0.6, 0.65, RED)] },
  blot: {
    stamps: [flat('inkblot', 'aim', 0, 1.1, VIOLET)],
    scatter: scatter('mote', 'aim', 12, INK, 0.8, 3, 2, 12, 0.12),
  },
  redline: {
    stamps: [flat('underline', 'aim', 1.4, 0.7, RED), upright('asterisk', 'aim', 0.55, 0.45, 1.6, RED)],
  },
  whiteout: {
    stamps: [flat('shock', 'self', 0, 0.55, WHITE), flat('sheet', 'self', 1.6, 0.7, FROST)],
    scatter: scatter('puff', 'self', 12, WHITE, 2.6, 0.8, 0.7, 0, 0.32),
  },
  stet: {
    stamps: [worn('hex', 1.2, 0.9, 0.9, MUSTARD), worn('asterisk', 0.4, 0.8, 2.4, MUSTARD)],
  },
  footnote: { stamps: [flat('asterisk', 'aim', 1, 1.3, VIOLET), flat('mark', 'aim', 0, 1.3, VIOLET)] },
  correction: {
    stamps: [upright('caret', 'self', 0.55, 0.9, 2.5, FROST), flat('ring', 'self', 1.6, 0.5, FROST)],
    scatter: scatter('heal', 'self', 7, FROST, 0.6, 1.1, 0, 0, 0.16, 0.9),
  },
  turnpage: {
    stamps: [line('lane', 7, 0.9, 0.45, DUST), upright('sheet', 'self', 0.9, 0.6, 1)],
    scatter: scatter('leaf', 'line', 12, WHITE, 0.8, 1.6),
  },
  transpose: {
    stamps: [
      flat('inkblot', 'self', 1.1, 0.6, INK),
      flat('loop', 'aim', 1.1, 0.7, RED),
      upright('caret', 'aim', 0.45, 0.6, 1.9, RED),
    ],
    scatter: scatter('mote', 'self', 8, INK, 0.5, 1.8, 1.4, 6, 0.12),
  },
  circle: { stamps: [flat('loop', 'aim', 0, 1.2, RED)] },
  underline: {
    stamps: [flat('underline', 'self', 1.5, 0.9, RED), worn('asterisk', 0.3, 0.7, 2.4, RED)],
  },
  ditto: {
    stamps: [worn('caret', 0.32, 0.7, 2.4, INK), flat('loop', 'self', 1.3, 0.8, INK)],
    scatter: scatter('mote', 'self', 6, INK),
  },
  palimpsest: {
    stamps: [flat('sheet', 'self', 3.2, 1.1, DUST), flat('scrawl', 'self', 5, 1.2, VIOLET)],
    scatter: scatter('leaf', 'self', 18, WHITE, 5, 2.6),
  },
  draft_sword: {
    stamps: [flat('scrawl', 'self', 2, 0.8, INK)],
    scatter: scatter('mote', 'self', 6, INK),
  },
  draft_archer: {
    stamps: [flat('scrawl', 'self', 2, 0.8, VIOLET)],
    scatter: scatter('mote', 'self', 6, INK),
  },
  first_draft: {
    stamps: [flat('sheet', 'self', 4, 1.2, DUST), flat('scrawl', 'self', 5.5, 1.3, INK)],
    scatter: scatter('leaf', 'self', 14, WHITE, 4, 2.4),
  },
  redpen: {
    stamps: [flat('loop', 'self', 0, 1.2, RED), flat('zone', 'self', 0, 1.2, RED)],
    scatter: scatter('spark', 'self', 12, RED, 4, 2),
  },
  blankpage: {
    stamps: [flat('sheet', 'self', 0, 1.2, WHITE), flat('shock', 'self', 0, 0.7, WHITE)],
    scatter: scatter('leaf', 'self', 24, WHITE, 5, 2.4),
  },
};

/** Radius used when a mark takes the skill's radius and the skill has none. */
const FALLBACK_RADIUS = 1.4;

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

/**
 * Draws the cast of skill `key`. The caster stands at (x, z) and (ax, az) is the aim point; `element` indexes
 * physical, fire, frost, storm, poison, shadow.
 */
export function castSkillFx(
  fx: PencilFx,
  ground: FxGround,
  key: string,
  behavior: string,
  element: number,
  radius: number,
  caster: PencilEntity | null,
  x: number,
  z: number,
  ax: number,
  az: number,
): void {
  const recipe = SKILL_FX[key] ?? BEHAVIOR[behavior];
  if (!recipe) return;
  const base = ELEMENT_FX[element] ?? WHITE;
  let dx = ax - x;
  let dz = az - z;
  const reach = Math.hypot(dx, dz);
  if (reach > 0.01) {
    dx /= reach;
    dz /= reach;
  } else {
    dx = 0;
    dz = 1;
  }
  // The rotation that turns a mark's own +y toward the aim.
  const turn = Math.atan2(dx, dz);

  for (const s of recipe.stamps) {
    const size = s.size > 0 ? s.size : radius > 0 ? radius : FALLBACK_RADIUS;
    const o = reset(s.color ?? base, size, s.life);
    const half = (s.len ?? 0) / 2;
    const px = s.at === 'aim' ? ax : s.at === 'line' ? x + dx * half : x;
    const pz = s.at === 'aim' ? az : s.at === 'line' ? z + dz * half : z;
    let py = ground.surface(px, pz);
    if (s.up === undefined) {
      py += 0.08;
      o.ground = true;
      o.rot = turn;
      if (s.at === 'line') o.aspect = half / size;
    } else {
      py += s.up;
      if (s.follow && caster) {
        o.follow = caster;
        o.dy = s.up;
      }
    }
    o.spin = s.spin ?? 0;
    fx.spawn(s.shape, px, py, pz, o);
  }

  const b = recipe.scatter;
  if (!b) return;
  for (let i = 0; i < b.count; i++) {
    const a = Math.random() * 6.283;
    const along = b.at === 'line' ? ((i + Math.random()) / b.count) * (recipe.stamps[0]?.len ?? reach) : 0;
    const r = Math.random() * b.spread;
    const cx = b.at === 'aim' ? ax : x + dx * along;
    const cz = b.at === 'aim' ? az : z + dz * along;
    const px = cx + Math.cos(a) * r;
    const pz = cz + Math.sin(a) * r;
    const o = reset(b.color ?? base, b.size * (0.75 + Math.random() * 0.5), b.life * (0.75 + Math.random() * 0.5));
    o.vx = Math.cos(a) * b.out;
    o.vy = b.rise * (0.6 + Math.random() * 0.8);
    o.vz = Math.sin(a) * b.out;
    o.gravity = b.gravity;
    o.drag = 1.5;
    o.rot = a;
    fx.spawn(b.shape, px, ground.surface(px, pz) + 0.7, pz, o);
  }
}
