// The pencil effect of a skill cast: a recipe of ground marks and loose strokes per skill, with a default per
// behaviour, in phases (docs/content/skill-effects.md §3). Recipes are fixed tables (one file per class), every
// particle comes from the PencilFx pool through one shared options object, and the stamps of later phases wait in
// preallocated records (skill-schedule.ts), so a cast allocates nothing once the pool is warm.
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
} from '../pencil-fx';
import { RANK_IMPACT, RANK_RELEASE, RANK_WIND, copyCast, newSkillCastFx, type SkillCastFx } from '../skill-schedule';
import type { PencilEntity, Vec3 } from '../pencil-types';
import {
  BEHAVIOR,
  UNTIL_RELEASE,
  flat,
  scatter,
  upright,
  type PackFx,
  type Phase,
  type SkillFxRecipe,
  type Stamp,
} from './core';
import { CYBORG_FX } from './cyborg';
import { EMBERWRIGHT_FX } from './emberwright';
import { GLOSSATOR_FX } from './glossator';
import { STRIDER_FX } from './strider';
import { TAMER_FX } from './tamer';
import { WARDEN_FX } from './warden';

export { UNTIL_RELEASE, type SkillFxRecipe } from './core';

const { WHITE, DUST, SKY, LEAFY, POISON, OCHRE, CHAR, ASH } = FX_COLORS;

/** Skills with their own drawing, by content id. */
export const SKILL_FX: Record<string, SkillFxRecipe> = {
  ...WARDEN_FX,
  ...EMBERWRIGHT_FX,
  ...STRIDER_FX,
  ...TAMER_FX,
  ...GLOSSATOR_FX,
  ...CYBORG_FX,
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
  const heldMark = recipe.chain?.held;
  if (heldMark) fx.casts.openChain(c, release + heldMark / 1000);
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
