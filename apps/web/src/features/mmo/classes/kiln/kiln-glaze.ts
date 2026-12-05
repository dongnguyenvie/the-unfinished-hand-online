// Crackle Glaze's shells (docs/content/skill-effects.md §4.11, mmo.md §15.15): a crazed shell of pale orange glaze
// about whoever cast it, until it bursts or its time is over. The own one is as true as the owner words: it is there
// while the Barrier is, and its seams light as that is eaten. Another's is known from the cast, ended by its Blast or
// its time: faint for a stranger, red with the reach of its burst for an enemy. All records are made in the constructor.
import { content, story } from '@repo/contract';
import {
  FX_COLORS,
  FX_DECOR,
  FX_NORMAL,
  FX_RESERVED,
  KILN_CRACK,
  LINE_FOE,
  LINE_OTHER,
  LINE_OWN,
  type FxOpts,
  type PencilEntity,
  type SkillCastFx,
} from '@repo/renderer-three/pencil';

import { type EmberContext, type EmberOwner, FIRE } from '../ember/ember-kit';
import { applyChanges } from '../../skill-change';

export const GLAZE = content.SKILL.crackle_glaze;
type Color = NonNullable<FxOpts['color']>;
export const KILN_CLAY: Color = [0.89, 0.5, 0.26];
export const KILN_HOT: Color = [0.98, 0.72, 0.42];
export const KILN_ASH: Color = FX_COLORS.ASH;
const FOE: Color = FX_COLORS.RED;

/** The numbers of a shell by fork, for a cast of somebody else: the content's and the fork's, which the cast says. */
const FORKS: readonly Readonly<Record<string, number>>[] = [0, 1, 2].map((fork) => {
  const row = story.SKILLS[GLAZE];
  return applyChanges(row?.params ?? {}, fork > 0 ? (row?.upgrades[fork - 1] ?? []) : []);
});

const SHELLS = 16;
/** How far from the hero shells are drawn (a stranger's nearer on a phone), and strangers' in a frame at most. */
const RANGE = 40;
const NEAR_LOW = 20;
const STRANGERS = 8;
const STRANGERS_LOW = 4;
/** A shell's height over its width. */
const TALL = 1.3;
const UP = Math.PI / 2;
/** Seconds a Blast may lie off a shell's release or end, how near its figure, and how near its radius. */
const EARLY = 0.2;
const LATE = 0.8;
const AT = 3;
const RADIUS_OFF = 0.15;
/** Seconds the own shell waits for its Blast once the Barrier is gone, and for the Barrier after its release. */
const BLAST_WAIT = 0.35;
const RAISE_WAIT = 0.7;
/** The last seconds of a shell that bursts as it runs out: its reach is shown. */
const WARN_S = 0.8;
/** Seconds between two hums of the own shell. */
const HUM_EVERY = 1.6;

interface Shell {
  used: boolean;
  actor: number;
  /** When it is raised (the release) and when its time is over. */
  from: number;
  until: number;
  total: number;
  /** The reach of its burst; whether broken it bursts, and run out too. */
  radius: number;
  bursts: boolean;
  atEnd: boolean;
  /** The own one: the most Barrier seen on it (0: none yet), and when the Barrier went, 0 while it holds. */
  peak: number;
  gone: number;
  seed: number;
}

/** `n` shards of glaze thrown out from a point at `speed`; `alpha` below 1 for another's. */
export function shards(
  ctx: EmberContext,
  x: number,
  y: number,
  z: number,
  n: number,
  speed: number,
  color: Color,
  alpha: number,
): void {
  const { fx } = ctx.host.view;
  const count = fx.low ? (n + 1) >> 1 : n;
  for (let i = 0; i < count; i++) {
    const o = ctx.options(0.17 + (i % 3) * 0.05, 0.5 + (i % 4) * 0.07, color);
    const turn = (i / count) * Math.PI * 2 + x;
    o.alpha = alpha;
    o.vx = Math.cos(turn) * speed * (0.7 + (i % 3) * 0.2);
    o.vz = Math.sin(turn) * speed * (0.7 + (i % 3) * 0.2);
    o.vy = 2.4 + (i % 5) * 0.5;
    o.gravity = 11;
    o.rot = turn;
    o.spin = i % 2 === 0 ? 8 : -8;
    fx.spawn('kilnshard', x, y, z, o, FX_DECOR);
  }
}

export class KilnGlaze {
  private readonly list: readonly Shell[] = Array.from({ length: SHELLS }, () => ({
    used: false,
    actor: 0,
    from: 0,
    until: 0,
    total: 1,
    radius: 4,
    bursts: false,
    atEnd: false,
    peak: 0,
    gone: 0,
    seed: 0,
  }));
  private humAt = 0;

  constructor(private readonly ctx: EmberContext) {}

  reset(): void {
    for (let i = 0; i < SHELLS; i++) (this.list[i] as Shell).used = false;
    this.humAt = 0;
  }

  /** Any avatar's Crackle Glaze. */
  cast(c: SkillCastFx, fork: number): void {
    if (!c.own && c.dist > RANGE) return;
    const p = c.own ? this.ctx.params(GLAZE) : (FORKS[fork] ?? FORKS[0]);
    if (!p) return;
    const s = this.find(c.actor) ?? this.free();
    if (!s) return;
    s.used = true;
    s.actor = c.actor;
    s.from = this.ctx.now + c.delay;
    s.total = Math.max(0.5, p['duration'] ?? 6);
    s.until = s.from + s.total;
    s.radius = p['breakRadius'] ?? 4;
    s.bursts = (p['coefBreak'] ?? 0) > 0;
    s.atEnd = (p['breakExpire'] ?? 0) > 0;
    s.peak = 0;
    s.gone = 0;
    s.seed = ((c.actor * 7) % 19) / 19;
    if (!c.own) return;
    this.humAt = s.from + HUM_EVERY;
    this.ctx.host.cue('kiln:hum', c.x, c.z, true, this.heat());
  }

  /** The own Barrier, from an owner frame: the shell is eaten with it. */
  owner(now: Readonly<EmberOwner>): void {
    const s = this.find(this.ctx.ownId);
    if (!s || this.ctx.now < s.from - 0.05) return;
    if (now.barrier > 0) {
      if (now.barrier > s.peak) s.peak = now.barrier;
      s.gone = 0;
    } else if (s.peak > 0 && s.gone === 0) s.gone = this.ctx.now;
  }

  /** A fire Blast of `actor` as wide as its shell's burst, where it stands: the shell broke. */
  blast(actor: number, x: number, z: number, r: number, element: number): boolean {
    if (element !== FIRE) return false;
    const s = this.find(actor);
    if (!s || !s.bursts || Math.abs(r - s.radius) > RADIUS_OFF) return false;
    if (this.ctx.now < s.from - EARLY || this.ctx.now > s.until + LATE) return false;
    const e = this.ctx.host.slots[actor];
    if (e && (e.x - x) ** 2 + (e.z - z) ** 2 > AT * AT) return false;
    s.used = false;
    this.burst(s, x, z, r, this.kind(actor));
    return true;
  }

  /** An evade before the release: no shell was raised. */
  evade(actor: number): void {
    const s = this.find(actor);
    if (s && this.ctx.now < s.from) s.used = false;
  }

  draw(hero: PencilEntity, time: number): void {
    const low = this.ctx.host.view.fx.low;
    let strangers = low ? STRANGERS_LOW : STRANGERS;
    for (let i = 0; i < SHELLS; i++) {
      const s = this.list[i] as Shell;
      if (!s.used) continue;
      const own = s.actor === this.ctx.ownId;
      const e = own ? hero : this.ctx.host.slots[s.actor];
      if (!e || e.dead) {
        s.used = false;
        continue;
      }
      if (time < s.from) continue;
      if (own && this.over(s, e, time)) continue;
      if (time >= s.until) {
        // One that bursts as it runs out is kept for its Blast.
        if (!s.atEnd || time > s.until + LATE) s.used = false;
        continue;
      }
      const kind = this.kind(s.actor);
      const d2 = (e.x - hero.x) ** 2 + (e.z - hero.z) ** 2;
      if (d2 > RANGE * RANGE) continue;
      if (kind === LINE_OTHER && ((low && d2 > NEAR_LOW * NEAR_LOW) || strangers-- <= 0)) continue;
      this.shell(s, e, kind, time);
    }
  }

  /** What became of the own shell, once its Barrier is gone or never came. True when there is nothing to draw. */
  private over(s: Shell, e: PencilEntity, time: number): boolean {
    if (s.gone > 0) {
      if (time - s.gone < BLAST_WAIT) return true;
      // No Blast came: it was spent by a Vent, ran out, or does not burst.
      s.used = false;
      this.crumble(e);
      return true;
    }
    if (s.peak > 0 || time < s.from + RAISE_WAIT || this.ctx.owner.barrier > 0) return false;
    s.used = false;
    return true;
  }

  private shell(s: Shell, e: PencilEntity, kind: number, time: number): void {
    const { fx } = this.ctx.host.view;
    const own = kind === LINE_OWN;
    const tall = e.height * e.scale;
    const half = Math.max(0.72, tall * 0.5);
    const left = Math.max(0, Math.min(0.99, (s.until - time) / s.total));
    let crack = 0;
    if (own && s.peak > 0) {
      const whole = this.ctx.owner.barrier / s.peak;
      crack = whole > 0.85 ? 0 : whole > 0.55 ? 1 : whole > 0.25 ? 2 : 3;
    }
    const alpha = kind === LINE_OTHER ? 0.6 : 1;
    const color = kind === LINE_FOE ? FOE : KILN_HOT;
    const y = e.y + tall * 0.52 + e.lift;
    fx.along('kilnshell', e.x, y, e.z, half, TALL, 0, UP, color, alpha, s.seed, kind + KILN_CRACK * crack + left);
    const ending = s.atEnd && s.until - time < WARN_S;
    if (s.bursts && (kind === LINE_FOE || (own && ending))) {
      const near = ending ? 0.9 : 0;
      const faint = ending ? 1 : 0.65;
      fx.put('kilnreach', e.x, e.y + 0.08, e.z, s.radius, 0, 1, color, faint, true, s.seed, kind + near);
    }
    if (!own || time < this.humAt) return;
    this.humAt = time + HUM_EVERY;
    this.ctx.host.cue('kiln:hum', e.x, e.z, true, this.heat());
  }

  private burst(s: Shell, x: number, z: number, r: number, kind: number): void {
    const { fx, world } = this.ctx.host.view;
    const own = kind === LINE_OWN;
    const foe = kind === LINE_FOE;
    const color = foe ? FOE : KILN_CLAY;
    const alpha = kind === LINE_OTHER ? 0.6 : 1;
    const y = world.surface(x, z);
    const ring = this.ctx.options(r, 0.75, color);
    ring.alpha = alpha;
    ring.ground = true;
    ring.rot = s.seed * 6;
    fx.spawn('kilnburst', x, y + 0.1, z, ring, own || foe ? FX_RESERVED : FX_NORMAL);
    shards(this.ctx, x, y + 1.1, z, own || foe ? 12 : 6, 5, color, alpha);
    if (own || foe) fx.light(x, y + 1.2, z, 7, 0.28);
    if (own) fx.shake(0.14);
    this.ctx.host.cue(foe ? 'kiln:danger' : 'kiln:crack', x, z, own, 1);
  }

  /** The own shell is gone without a burst. */
  private crumble(e: PencilEntity): void {
    shards(this.ctx, e.x, e.y + e.height * e.scale * 0.6, e.z, 6, 1.6, KILN_HOT, 0.85);
    this.ctx.host.cue('kiln:crumble', e.x, e.z, true, 0.4);
  }

  private heat(): number {
    const o = this.ctx.owner;
    return o.maxHeat > 0 ? Math.min(1, o.heat / o.maxHeat) : 0;
  }

  private kind(actor: number): number {
    if (actor === this.ctx.ownId) return LINE_OWN;
    return this.ctx.marks.hostile(actor, this.ctx.now) ? LINE_FOE : LINE_OTHER;
  }

  private find(actor: number): Shell | null {
    for (let i = 0; i < SHELLS; i++) {
      const s = this.list[i] as Shell;
      if (s.used && s.actor === actor) return s;
    }
    return null;
  }

  /** A free record; with none, the one of another's that ends first. */
  private free(): Shell | null {
    let oldest: Shell | null = null;
    for (let i = 0; i < SHELLS; i++) {
      const s = this.list[i] as Shell;
      if (!s.used) return s;
      if (s.actor !== this.ctx.ownId && (!oldest || s.until < oldest.until)) oldest = s;
    }
    return oldest;
  }
}
