// Ruled Bolt (docs/content/skill-effects.md §4.11): the line ruled along the ground while the bolt is charged, then the
// thin hard beam. The cast event's delay stops at 0.63 s and the charge is longer, so the wind-up is followed here: by
// the caster's own cast pose, which also tells a charge cut short.
//
// Records are made in the constructor; a frame and an event allocate nothing.
import { content, story } from '@repo/contract';
import {
  FX_COLORS,
  LINE_FOE,
  LINE_OTHER,
  LINE_OWN,
  NIB_OVER,
  type PencilEntity,
  type SkillCastFx,
  WIRE_SPARK,
  WIRE_STRIKE,
} from '@repo/renderer-three/pencil';

import { type EmberContext, STORM } from '../ember/ember-kit';
import type { NibColor, NibZaps } from './nib-zaps';
import { applyChanges } from '../../skill-change';

const { VIOLET, RED, WHITE } = FX_COLORS;

/** Charges and beams drawn at once. */
const WINDS = 8;
const BEAMS = 6;
/** The figure's cast pose (`PencilEntity.action`). */
const POSE_CAST = 2;
/** The beam's own numbers when the content names none. */
const LENGTH = 16;
const CAST_S = 1.1;
/** Where it leaves the caster: forward along the aim and to the side (the sim's `muzzle`). */
const FORWARD = 0.6;
const SIDE = 0.15;
/** Half width of the ruled strip, of the beam in the air, and the beam's height over the caster's feet. */
const RULE_HALF = 1.05;
const BEAM_HALF = 0.45;
const BEAM_BIG = 0.65;
const BEAM_UP = 1.15;
const BEAM_S = 0.32;
/** How far from the hero a charge is drawn; the beam is 16 m, so well past the sight of it. */
const RANGE = 56;
/** The share of the charge past which a blow or a pose that ends reads as the shot. */
const NEARLY = 0.7;
const STRUCK_NEARLY = 0.85;
/** Seconds a pose may be missing before the charge is taken as dropped. */
const GONE_S = 0.15;
/** Seconds after the shot in which a jump between nibs is its fork. */
const FORK_S = 0.6;

export const nibColor = (kind: number): NibColor => (kind === LINE_FOE ? RED : VIOLET);

interface Wind {
  used: boolean;
  actor: number;
  from: number;
  /** The charge's length as told, and as the pose says it is. */
  base: number;
  dur: number;
  fork: number;
  dx: number;
  dz: number;
  length: number;
  progress: number;
  seen: boolean;
  pose: number;
  goneAt: number;
  seed: number;
}

interface Beam {
  until: number;
  x: number;
  y: number;
  z: number;
  dx: number;
  dz: number;
  length: number;
  kind: number;
  over: boolean;
  seed: number;
}

export class NibBolt {
  private readonly winds: Wind[];
  private readonly beams: Beam[];
  /** When each avatar's last forked bolt left. */
  private readonly forkedAt = new Float64Array(128);
  /** Others' charge times by `skill * 3 + fork`, built once each. */
  private readonly times = new Map<number, number>();
  private nextBeam = 0;

  constructor(
    private readonly ctx: EmberContext,
    private readonly zaps: NibZaps,
  ) {
    this.winds = Array.from({ length: WINDS }, (_, i) => ({
      used: false,
      actor: 0,
      from: 0,
      base: CAST_S,
      dur: CAST_S,
      fork: 0,
      dx: 0,
      dz: 1,
      length: LENGTH,
      progress: 0,
      seen: false,
      pose: 0,
      goneAt: 0,
      seed: i / WINDS,
    }));
    this.beams = Array.from({ length: BEAMS }, (_, i) => ({
      until: 0,
      x: 0,
      y: 0,
      z: 0,
      dx: 0,
      dz: 1,
      length: LENGTH,
      kind: LINE_OTHER,
      over: false,
      seed: i / BEAMS,
    }));
    this.forkedAt.fill(-1e9);
  }

  reset(): void {
    for (let i = 0; i < WINDS; i++) (this.winds[i] as Wind).used = false;
    for (let i = 0; i < BEAMS; i++) (this.beams[i] as Beam).until = 0;
    this.forkedAt.fill(-1e9);
  }

  /** Avatar `c.actor` starts to charge. */
  cast(c: SkillCastFx, skill: number, fork: number): void {
    const w = this.windOf(c.actor) ?? this.free();
    const dx = c.ax - c.x;
    const dz = c.az - c.z;
    const long = Math.sqrt(dx * dx + dz * dz);
    w.used = true;
    w.actor = c.actor;
    w.from = this.ctx.now;
    w.base = Math.max(0.3, c.own ? (this.ctx.params(skill)['castTime'] ?? CAST_S) : this.timeOf(skill, fork));
    w.dur = w.base;
    w.fork = fork;
    w.dx = long > 0.05 ? dx / long : 0;
    w.dz = long > 0.05 ? dz / long : 1;
    w.length = story.SKILLS[skill]?.params['length'] ?? LENGTH;
    w.progress = 0;
    w.seen = false;
    w.pose = 0;
    w.goneAt = 0;
    const over = fork === 2;
    this.ctx.host.cue('nib:rule', c.x, c.z, c.own, over ? 1 : 0.4);
    if (!c.own && this.ctx.marks.hostile(c.actor, this.ctx.now)) this.ctx.host.cue('nib:warn', c.x, c.z, false, 1);
  }

  /** A blow of avatar `actor`: a storm blow at the end of its charge is the bolt landing. */
  struck(actor: number, element: number, dot: boolean): void {
    if (dot || element !== STORM) return;
    const w = this.windOf(actor);
    if (w && w.progress >= STRUCK_NEARLY) this.fire(w);
  }

  /** Lightning ran from one nib of `actor` to the other: true when it is Forked Tip's, which also fires the charge. */
  forked(actor: number): boolean {
    const w = this.windOf(actor);
    if (w && w.fork === 1 && w.progress >= 0.5) this.fire(w);
    return this.ctx.now - (this.forkedAt[actor] ?? -1e9) < FORK_S;
  }

  /** Avatar `actor` evaded: its charge is gone. */
  evade(actor: number): void {
    const w = this.windOf(actor);
    if (w) this.fizzle(w);
  }

  draw(hero: PencilEntity, time: number): void {
    for (let i = 0; i < WINDS; i++) {
      const w = this.winds[i] as Wind;
      if (w.used) this.charge(w, hero, time);
    }
    const { fx } = this.ctx.host.view;
    for (let i = 0; i < BEAMS; i++) {
      const b = this.beams[i] as Beam;
      if (time >= b.until) continue;
      const left = Math.min(0.99, ((b.until - time) / BEAM_S) * 1.25);
      const half = b.over ? BEAM_BIG : BEAM_HALF;
      const x = b.x + (b.dx * b.length) / 2;
      const z = b.z + (b.dz * b.length) / 2;
      const aspect = b.length / 2 / half;
      const code = b.kind + (b.over ? NIB_OVER : 0) + left;
      const alpha = b.kind === LINE_OTHER ? 0.65 : 1;
      fx.along('nibbeam', x, b.y, z, half, aspect, Math.atan2(b.dx, b.dz), 0, nibColor(b.kind), alpha, b.seed, code);
    }
  }

  private charge(w: Wind, hero: PencilEntity, time: number): void {
    const e = this.ctx.host.slots[w.actor] ?? null;
    if (!e || e.dead) {
      w.used = false;
      return;
    }
    const elapsed = time - w.from;
    if (e.action === POSE_CAST && (w.seen || e.actionT <= elapsed / w.dur + 0.3)) {
      // A pose that starts over is the next cast's: this one went off.
      if (w.seen && e.actionT < w.pose - 0.35 && w.pose > NEARLY) return this.fire(w);
      w.seen = true;
      w.pose = e.actionT;
      w.goneAt = 0;
      // The pose runs at the caster's own cast speed.
      if (e.actionT > 0.08 && elapsed > 0.2)
        w.dur = Math.max(w.base * 0.5, Math.min(w.base * 1.6, elapsed / e.actionT));
    } else if (w.seen) {
      if (w.pose >= NEARLY) return this.fire(w);
      if (w.goneAt === 0) w.goneAt = time;
      else if (time - w.goneAt > GONE_S) return this.fizzle(w);
    } else if (elapsed >= w.dur) return this.fire(w);
    if (elapsed >= w.dur * 1.35) return this.fire(w);
    w.progress = Math.max(w.progress, Math.min(0.99, elapsed / w.dur));
    if ((e.x - hero.x) ** 2 + (e.z - hero.z) ** 2 > RANGE * RANGE) return;
    const { fx, world } = this.ctx.host.view;
    const kind = this.kindOf(w.actor);
    const mx = e.x + SIDE * w.dz + FORWARD * w.dx;
    const mz = e.z - SIDE * w.dx + FORWARD * w.dz;
    const x = mx + (w.dx * w.length) / 2;
    const z = mz + (w.dz * w.length) / 2;
    const code = kind + (w.fork === 2 ? NIB_OVER : 0) + w.progress;
    const alpha = kind === LINE_OTHER ? 0.5 : 1;
    const y = world.surface(x, z) + 0.1;
    const yaw = Math.atan2(w.dx, w.dz);
    const aspect = w.length / 2 / RULE_HALF;
    fx.put('nibrule', x, y, z, RULE_HALF, yaw, aspect, nibColor(kind), alpha, true, w.seed, code);
    // The charge gathers at the pen.
    const size = 0.14 + 0.3 * w.progress;
    fx.put('arc', mx, e.y + BEAM_UP, mz, size, time * 11, 1, nibColor(kind), alpha, false, w.seed, 0.3);
  }

  private fire(w: Wind): void {
    w.used = false;
    if (w.fork === 1) this.forkedAt[w.actor] = this.ctx.now;
    const e = this.ctx.host.slots[w.actor] ?? null;
    if (!e) return;
    const kind = this.kindOf(w.actor);
    const own = kind === LINE_OWN;
    const over = w.fork === 2;
    const color = nibColor(kind);
    const b = this.beams[this.nextBeam] as Beam;
    this.nextBeam = (this.nextBeam + 1) % BEAMS;
    b.until = this.ctx.now + BEAM_S;
    b.x = e.x + SIDE * w.dz + FORWARD * w.dx;
    b.z = e.z - SIDE * w.dx + FORWARD * w.dz;
    b.y = e.y + BEAM_UP;
    b.dx = w.dx;
    b.dz = w.dz;
    b.length = w.length;
    b.kind = kind;
    b.over = over;
    const ex = b.x + b.dx * b.length;
    const ez = b.z + b.dz * b.length;
    this.zaps.add(b.x, b.z, ex, ez, kind === LINE_OTHER ? WIRE_SPARK : WIRE_STRIKE, color, -1, 0.35);
    const { fx, world } = this.ctx.host.view;
    const o = this.ctx.options(over ? 1.1 : 0.7, 0.2, color);
    fx.spawn('spikes', b.x, b.y, b.z, o);
    if (!fx.low) fx.spawn('spikes', ex, world.surface(ex, ez) + 0.6, ez, this.ctx.options(0.6, 0.25, color));
    fx.light(b.x, b.y, b.z, over ? 7 : 5, 0.18);
    if (own) {
      fx.light((b.x + ex) / 2, b.y, (b.z + ez) / 2, over ? 8 : 6, 0.2);
      fx.shake(over ? 0.22 : 0.12);
    }
    this.ctx.host.cue('nib:beam', e.x, e.z, own, over ? 1 : 0.4);
  }

  /** A charge cut short: the ruled line is gone with a few loose sparks. */
  private fizzle(w: Wind): void {
    w.used = false;
    const e = this.ctx.host.slots[w.actor] ?? null;
    if (!e) return;
    const { fx } = this.ctx.host.view;
    fx.spawn('ring', e.x, e.y + BEAM_UP, e.z, this.ctx.options(0.5, 0.25, WHITE));
    fx.dust(e.x + w.dx * FORWARD, e.y + 0.6, e.z + w.dz * FORWARD, 2);
  }

  private kindOf(actor: number): number {
    if (actor === this.ctx.ownId) return LINE_OWN;
    return this.ctx.marks.hostile(actor, this.ctx.now) ? LINE_FOE : LINE_OTHER;
  }

  private windOf(actor: number): Wind | null {
    for (let i = 0; i < WINDS; i++) {
      const w = this.winds[i] as Wind;
      if (w.used && w.actor === actor) return w;
    }
    return null;
  }

  /** A free record, else the oldest; the own hero's is never given away. */
  private free(): Wind {
    let old: Wind | null = null;
    for (let i = 0; i < WINDS; i++) {
      const w = this.winds[i] as Wind;
      if (!w.used) return w;
      if (w.actor !== this.ctx.ownId && (!old || w.from < old.from)) old = w;
    }
    return old ?? (this.winds[0] as Wind);
  }

  private timeOf(skill: number, fork: number): number {
    const key = skill * 3 + fork;
    let t = this.times.get(key);
    if (t === undefined) {
      const row = story.SKILLS[skill];
      const changes = fork > 0 ? (row?.upgrades[fork - 1] ?? []) : [];
      t = applyChanges(row?.params ?? {}, changes)['castTime'] ?? CAST_S;
      this.times.set(key, t);
    }
    return t;
  }
}

/** The row of Ruled Bolt. */
export const RULED = content.SKILL.ruled_bolt;
