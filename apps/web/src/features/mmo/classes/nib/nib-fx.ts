// The Storm-Nib (docs/content/skill-effects.md §4.11): iron pen nibs driven into the ground, the violet lightning
// between them, and what the other skills do through them. Nibs are event 50's marks and anybody's: the own one is full,
// a stranger's thin and quiet, an enemy's red. Ruled Bolt is `nib-bolt.ts`, the plate and the slots `nib-read.ts`,
// lightning that lasts a moment `nib-zaps.ts`.
//
// A nib and its lines are held quads put again each frame; everything that keeps state is made in the constructor.
import { story } from '@repo/contract';
import {
  FX_COLORS,
  LINE_FOE,
  LINE_OTHER,
  LINE_OWN,
  NIB_STRUCK,
  type PencilEntity,
  type SkillCastFx,
  WIRE_ARMED,
  WIRE_BROKEN,
  WIRE_FOE,
  WIRE_HOT,
  WIRE_JOINED,
  WIRE_OTHER,
  WIRE_SPARK,
  WIRE_STRIKE,
} from '@repo/renderer-three/pencil';

import { type EmberContext, type EmberPart, STORM } from '../ember/ember-kit';
import { type EmberMark, MARK_NIB, type MarkNews } from '../ember/ember-marks';
import { NibBolt, nibColor } from './nib-bolt';
import { NibRead } from './nib-read';
import { type NibColor, NibZaps } from './nib-zaps';

const { VIOLET, ASH } = FX_COLORS;
const UP = Math.PI / 2;
/** No avatar, no target. */
const NONE = 0xffff;
/** How far from the hero nibs are drawn; a stranger's ground ring and wire only nearer, and nearer still on a phone. */
const RANGE = 48;
const NEAR = 28;
const NEAR_LOW = 14;
/** Strangers' nibs drawn in a frame at most. */
const STRANGERS = 24;
const STRANGERS_LOW = 10;
/** A nib's half width by whose it is (`LINE_*`), how many times as tall it is, and its ring's radius. */
const HALF = [0.35, 0.28, 0.37] as const;
const TALL = 2;
const FOOT = [0.85, 0.65, 0.95] as const;
/** The share of the quad's half height under the ground: the point is sunk. */
const SUNK = 0.82;
/** Seconds a set nib falls, and a moved one flies; the height it falls from. */
const STAB_S = 0.16;
const FLIGHT_S = 0.22;
const DROP = 2.2;
/** Seconds after Back to the Nib in which a nib that moves or goes is its doing. */
const BACK_S = 1.5;
/** Seconds a nib stays lit by lightning. */
const LIT_S = 0.35;
/** A stub of the line of a pair too far apart, metres. */
const STUB = 2.4;
/** How near a Chain's end lies to a nib to be it, and to the figure to be its owner's own end. */
const AT_NIB = 0.4;
const AT_OWNER = 2.5;
/** Seconds between two sounds of lightning in the nibs. */
const STRUCK_EVERY = 0.25;
/** Static Margin's numbers when the content names none: the snap, Anchored Storm's reach and rings, the seconds. */
const SNAP = 3;
const EACH = 12;
const EACH_RADIUS = 2.5;
const RING_S = 5;
const NO_PARAMS: Readonly<Record<string, number>> = {};

export class NibFx implements EmberPart {
  private readonly zaps: NibZaps;
  private readonly bolt: NibBolt;
  private readonly read: NibRead;
  /** By mark record: until when a nib is still in the air, and until when lightning is in it. */
  private readonly airTo: Float64Array;
  private readonly litTo: Float64Array;
  /** By avatar: when it last cast Back to the Nib, and which fork. */
  private readonly backAt = new Float64Array(128);
  private readonly backFork = new Uint8Array(128);
  /** The first of a Living Storm's two sides from its owner, kept until the second comes in the same frame. */
  private legAt = -1;
  private legActor = -1;
  private legNib: EmberMark | null = null;
  /** When lightning last ran from one nib of an avatar to the other, and whose. */
  private midAt = -1;
  private midActor = -1;
  private struckCue = -1e9;

  constructor(private readonly ctx: EmberContext) {
    this.zaps = new NibZaps(ctx);
    this.bolt = new NibBolt(ctx, this.zaps);
    this.read = new NibRead(ctx);
    this.airTo = new Float64Array(ctx.marks.list.length);
    this.litTo = new Float64Array(ctx.marks.list.length);
    this.backAt.fill(-1e9);
  }

  reset(): void {
    this.zaps.reset();
    this.bolt.reset();
    this.read.reset();
    this.airTo.fill(0);
    this.litTo.fill(0);
    this.backAt.fill(-1e9);
    this.legAt = -1;
    this.legNib = null;
    this.midAt = -1;
    this.struckCue = -1e9;
  }

  mark(m: EmberMark, news: MarkNews): void {
    if (m.form !== MARK_NIB) return;
    const at = this.ctx.marks.list.indexOf(m);
    if (news === 'told') {
      this.airTo[at] = 0;
      this.litTo[at] = 0;
      return;
    }
    const kind = this.ctx.marks.kindOf(m, this.ctx.ownId, this.ctx.now);
    if (news === 'laid') this.stab(m, at, kind);
    else if (news === 'moved') this.dragged(m, at, kind);
    else this.gone(m, kind, news === 'taken');
  }

  cast(c: SkillCastFx, skill: number, key: string, fork: number): void {
    if (key === 'ruled_bolt') this.bolt.cast(c, skill, fork);
    else if (key === 'back_to_nib') {
      this.backAt[c.actor] = this.ctx.now;
      this.backFork[c.actor] = fork;
      // The lunge, along sparks.
      const kind = this.kindOf(c.actor);
      const mode = kind === LINE_FOE ? WIRE_FOE : WIRE_SPARK;
      this.zaps.add(c.x, c.z, c.ax, c.az, mode, nibColor(kind), -1, 0.32);
    }
  }

  /** Static Margin goes down on a nib (`rodSnap`, `eachRod`): its recipe is moved there before it is drawn. */
  aim(c: SkillCastFx, skill: number, key: string, fork: number): void {
    if (key !== 'stormring') return;
    // A stranger's learned numbers are not told: the content's, and the fork's by what the cast says.
    const p = c.own ? this.ctx.params(skill) : (story.SKILLS[skill]?.params ?? NO_PARAMS);
    const each = fork === 1 ? (p['eachRod'] ?? EACH) : 0;
    const reach = each || (p['rodSnap'] ?? SNAP);
    let near: EmberMark | null = null;
    let next: EmberMark | null = null;
    let best = reach * reach;
    let second = best;
    const list = this.ctx.marks.list;
    for (let i = 0; i < list.length; i++) {
      const m = list[i] as EmberMark;
      if (!m.used || m.form !== MARK_NIB || m.actor !== c.actor) continue;
      const d = (m.fx - c.x) ** 2 + (m.fz - c.z) ** 2;
      if (d <= best) {
        next = near;
        second = best;
        near = m;
        best = d;
      } else if (d <= second) {
        next = m;
        second = d;
      }
    }
    // A trap lies where it was set, on a nib or not.
    if (fork === 2) {
      c.caster = null;
      c.ax = c.x;
      c.az = c.z;
    }
    if (!near) return;
    c.caster = null;
    c.target = null;
    c.x = c.ax = near.fx;
    c.z = c.az = near.fz;
    if (each <= 0) return;
    const r = p['eachRadius'] ?? EACH_RADIUS;
    c.radius = r;
    if (!next) return;
    const kind = this.kindOf(c.actor);
    const alpha = kind === LINE_OWN ? 0.9 : 0.5;
    this.zaps.spot(next.fx, next.fz, r, nibColor(kind), alpha, p['duration'] ?? RING_S);
  }

  struck(actor: number, _other: number, element: number, dot: boolean): void {
    this.bolt.struck(actor, element, dot);
  }

  /** A storm blast on a nib (Squall's first circles fall there): the nib is lit. The ring is still the zone's. */
  blast(actor: number, x: number, z: number, _r: number, element: number): boolean {
    if (element !== STORM) return false;
    const m = this.nibAt(actor, x, z);
    if (!m) return false;
    const kind = this.kindOf(actor);
    this.light(m);
    this.zaps.fall(x, z, nibColor(kind), kind, 0.22);
    this.sizzle(m, kind);
    return false;
  }

  chain(actor: number, x: number, z: number, ax: number, az: number, other: number): boolean {
    if (actor >= 128) return false;
    const a = this.nibAt(actor, x, z);
    const b = this.nibAt(actor, ax, az);
    const nib = a ?? b;
    if (!nib) return false;
    const kind = this.kindOf(actor);
    const color = nibColor(kind);
    this.zaps.add(x, z, ax, az, kind === LINE_OTHER ? WIRE_SPARK : WIRE_STRIKE, color, kind, 0.26);
    if (a) this.light(a);
    if (b) this.light(b);
    if (other === NONE) {
      if (a && b) {
        this.midAt = this.ctx.now;
        this.midActor = actor;
        // Forked Tip: the beam touched one nib and ran on to the other.
        if (this.bolt.forked(actor)) {
          this.ctx.host.cue('nib:fork', b.fx, b.fz, kind === LINE_OWN, 0.6);
          return true;
        }
      } else if (this.side(actor, nib, a ? ax : x, a ? az : z, kind)) return true;
    }
    this.sizzle(nib, kind);
    return true;
  }

  evade(actor: number): void {
    this.bolt.evade(actor);
  }

  glows(skill: number, ready: boolean): boolean {
    return this.read.glows(skill, ready);
  }

  blocked(skill: number): boolean {
    return this.read.blocked(skill);
  }

  draw(hero: PencilEntity, time: number): void {
    this.read.look();
    const low = this.ctx.host.view.fx.low;
    const near = low ? NEAR_LOW : NEAR;
    let strangers = low ? STRANGERS_LOW : STRANGERS;
    const list = this.ctx.marks.list;
    for (let i = 0; i < list.length; i++) {
      const m = list[i] as EmberMark;
      if (!m.used || m.form !== MARK_NIB) continue;
      const d2 = (m.fx - hero.x) ** 2 + (m.fz - hero.z) ** 2;
      if (d2 > RANGE * RANGE) continue;
      const kind = this.ctx.marks.kindOf(m, this.ctx.ownId, time);
      if (kind === LINE_OTHER && strangers-- <= 0) continue;
      const close = kind !== LINE_OTHER || d2 < near * near;
      if (time >= (this.airTo[i] as number)) this.nib(m, i, kind, close, time);
      if (!close || (low && kind === LINE_OTHER)) continue;
      for (let j = i + 1; j < list.length; j++) {
        const n = list[j] as EmberMark;
        if (n.used && n.form === MARK_NIB && n.actor === m.actor) this.pair(m, n, kind);
      }
    }
    this.sides(hero);
    this.zaps.draw(hero, time);
    this.bolt.draw(hero, time);
    this.read.write(hero, time);
  }

  private nib(m: EmberMark, at: number, kind: number, ring: boolean, time: number): void {
    const { fx } = this.ctx.host.view;
    const left = Math.max(0, Math.min(0.99, (m.until - time) / m.total));
    const lit = time < (this.litTo[at] as number);
    const half = HALF[kind] ?? HALF[0];
    const alpha = kind === LINE_OTHER ? 0.65 : 1;
    const color = nibColor(kind);
    const y = m.y0 + half * TALL * SUNK;
    fx.along('nibpin', m.fx, y, m.fz, half, TALL, 0, UP, color, alpha, m.seed, kind + (lit ? NIB_STRUCK : 0) + left);
    if (!ring) return;
    const r = FOOT[kind] ?? FOOT[0];
    fx.put('nibfoot', m.fx, m.y0 + 0.07, m.fz, r, 0, 1, color, alpha, true, m.seed, kind + left);
  }

  /** The line between two nibs of one owner, or its two stubs when they stand too far apart. */
  private pair(m: EmberMark, n: EmberMark, kind: number): void {
    const dx = n.fx - m.fx;
    const dz = n.fz - m.fz;
    const d2 = dx * dx + dz * dz;
    const color = nibColor(kind);
    const reach = this.read.reach(m.actor);
    if (d2 > reach * reach) {
      if (kind === LINE_OTHER) return;
      const u = STUB / Math.sqrt(d2);
      this.zaps.wire(WIRE_BROKEN, m.fx, m.fz, m.fx + dx * u, m.fz + dz * u, color, 1, 0, m.seed);
      this.zaps.wire(WIRE_BROKEN, n.fx, n.fz, n.fx - dx * u, n.fz - dz * u, color, 1, 0, n.seed);
      return;
    }
    let mode = kind === LINE_FOE ? WIRE_FOE : WIRE_OTHER;
    if (kind === LINE_OWN) mode = this.armed(WIRE_JOINED);
    const alpha = kind === LINE_OTHER ? 0.6 : 1;
    this.zaps.wire(mode, m.fx, m.fz, n.fx, n.fz, color, alpha, this.heat(), m.seed);
  }

  /** The Living Storm's two sides from the hero to the nibs: where it will strike. */
  private sides(hero: PencilEntity): void {
    const a = this.read.first;
    const b = this.read.second;
    if (this.read.triangle === 0 || hero.dead || !a || !b) return;
    const mode = this.armed(WIRE_ARMED);
    // Fainter while Heat is low: the sides move with the hero and must not crowd the screen.
    const alpha = mode === WIRE_HOT ? 0.9 : 0.35 + 0.35 * this.heat();
    this.zaps.wire(mode, hero.x, hero.z, a.fx, a.fz, VIOLET, alpha, this.heat(), 0.31);
    this.zaps.wire(mode, hero.x, hero.z, b.fx, b.fz, VIOLET, alpha, this.heat(), 0.77);
  }

  /** The own wire's mode: `calm` while the triangle is not about to strike, or `WIRE_JOINED` without it. */
  private armed(calm: number): number {
    if (this.read.triangle === 2) return WIRE_HOT;
    return this.read.triangle === 1 ? WIRE_ARMED : calm;
  }

  private heat(): number {
    const o = this.ctx.owner;
    return o.maxHeat > 0 ? Math.min(0.99, o.heat / o.maxHeat) : 0;
  }

  /** A nib is driven in: it falls, the page tears, and the line to the other one crackles. */
  private stab(m: EmberMark, at: number, kind: number): void {
    const now = this.ctx.now;
    const own = kind === LINE_OWN;
    const color = nibColor(kind);
    const { fx } = this.ctx.host.view;
    this.airTo[at] = now + STAB_S;
    this.litTo[at] = 0;
    const o = this.ctx.options(HALF[0], STAB_S + 0.03, color);
    o.aspect = 1.4;
    o.vy = -DROP / STAB_S;
    fx.spawn('nibfly', m.fx, m.y0 + 0.5 + DROP, m.fz, o);
    const ripple = this.ctx.options(own ? 1.1 : 0.8, 0.35, color);
    ripple.ground = true;
    fx.spawn('ripple', m.fx, m.y0 + 0.08, m.fz, ripple);
    fx.dust(m.fx, m.y0, m.fz, own ? 3 : 1, ASH);
    this.ctx.host.cue('nib:set', m.fx, m.fz, own, 0.6);
    const list = this.ctx.marks.list;
    const reach = this.read.reach(m.actor);
    for (let i = 0; i < list.length; i++) {
      const n = list[i] as EmberMark;
      if (n === m || !n.used || n.form !== MARK_NIB || n.actor !== m.actor) continue;
      if ((n.fx - m.fx) ** 2 + (n.fz - m.fz) ** 2 > reach * reach) continue;
      const mode = kind === LINE_FOE ? WIRE_FOE : WIRE_SPARK;
      this.zaps.add(m.fx, m.fz, n.fx, n.fz, mode, color, kind, 0.3, STAB_S);
      this.ctx.host.cue('nib:link', m.fx, m.fz, own, 0.6);
      return;
    }
  }

  /** A nib moved: dragged along behind its owner, or traded places. */
  private dragged(m: EmberMark, at: number, kind: number): void {
    const now = this.ctx.now;
    const color = nibColor(kind);
    const { fx, world } = this.ctx.host.view;
    this.airTo[at] = now + FLIGHT_S;
    this.zaps.add(m.wasX, m.wasZ, m.fx, m.fz, WIRE_SPARK, color, kind, 0.4);
    const o = this.ctx.options(HALF[0], FLIGHT_S + 0.03, color);
    o.aspect = 1.4;
    o.vx = (m.fx - m.wasX) / FLIGHT_S;
    o.vz = (m.fz - m.wasZ) / FLIGHT_S;
    o.rot = 0.8;
    fx.spawn('nibfly', m.wasX, world.surface(m.wasX, m.wasZ) + 0.8, m.wasZ, o);
    fx.dust(m.wasX, world.surface(m.wasX, m.wasZ), m.wasZ, 2, ASH);
    const brought = now - (this.backAt[m.actor] ?? -1e9) < BACK_S && this.backFork[m.actor] === 2;
    this.ctx.host.cue(brought ? 'nib:drag' : 'nib:swap', m.fx, m.fz, kind === LINE_OWN, 0.6);
  }

  /** A nib is gone: pulled out by its owner, or spent. */
  private gone(m: EmberMark, kind: number, taken: boolean): void {
    const color = nibColor(kind);
    const { fx } = this.ctx.host.view;
    const pulled = taken && this.ctx.now - (this.backAt[m.actor] ?? -1e9) < BACK_S;
    if (!pulled) {
      fx.dust(m.fx, m.y0 + 0.4, m.fz, 2, ASH);
      return;
    }
    const o = this.ctx.options(HALF[0], 0.4, color);
    o.aspect = 1.4;
    o.vy = 5;
    o.gravity = 12;
    o.spin = 9;
    fx.spawn('nibfly', m.fx, m.y0 + 0.7, m.fz, o);
    for (let i = 0; i < (fx.low ? 2 : 5); i++) {
      const spark = this.ctx.options(0.2, 0.28, color);
      const turn = i * 1.4 + m.seed * 6;
      spark.vx = Math.cos(turn) * 3;
      spark.vz = Math.sin(turn) * 3;
      spark.vy = 2.5;
      spark.gravity = 9;
      spark.rot = turn;
      fx.spawn('spark', m.fx, m.y0 + 0.5, m.fz, spark);
    }
    fx.dust(m.fx, m.y0, m.fz, 3, ASH);
    this.ctx.host.cue('nib:pull', m.fx, m.fz, kind === LINE_OWN, 0.6);
  }

  /**
   * A jump between a nib and its owner, with nobody struck: one of the Living Storm's sides. With the side between the
   * nibs and the other one in the same frame the whole triangle strikes, and true.
   */
  private side(actor: number, nib: EmberMark, x: number, z: number, kind: number): boolean {
    const e = this.ctx.host.slots[actor] ?? null;
    if (!e || (e.x - x) ** 2 + (e.z - z) ** 2 > AT_OWNER * AT_OWNER) return false;
    const first = this.legNib;
    if (this.legAt !== this.ctx.now || this.legActor !== actor || !first || first === nib) {
      this.legAt = this.ctx.now;
      this.legActor = actor;
      this.legNib = nib;
      return false;
    }
    this.legAt = -1;
    if (this.midAt !== this.ctx.now || this.midActor !== actor) return false;
    this.triangle(e, first, nib, kind);
    return true;
  }

  private triangle(e: PencilEntity, a: EmberMark, b: EmberMark, kind: number): void {
    const color: NibColor = nibColor(kind);
    const own = kind === LINE_OWN;
    const { fx } = this.ctx.host.view;
    this.zaps.add(e.x, e.z, a.fx, a.fz, WIRE_STRIKE, color, kind, 0.45, 0, true);
    this.zaps.add(a.fx, a.fz, b.fx, b.fz, WIRE_STRIKE, color, kind, 0.45, 0, true);
    this.zaps.add(b.fx, b.fz, e.x, e.z, WIRE_STRIKE, color, kind, 0.45, 0, true);
    this.light(a);
    this.light(b);
    fx.spawn('spikes', e.x, e.y + 1, e.z, this.ctx.options(1.4, 0.25, color));
    fx.light(e.x, e.y + 1, e.z, 8, 0.3);
    if (own) fx.shake(0.18);
    this.struckCue = this.ctx.now;
    this.ctx.host.cue('nib:triangle', e.x, e.z, own, 1);
  }

  private light(m: EmberMark): void {
    this.litTo[this.ctx.marks.list.indexOf(m)] = this.ctx.now + LIT_S;
  }

  /** The sound of lightning in a nib, not one for every jump of a chain. */
  private sizzle(m: EmberMark, kind: number): void {
    if (this.ctx.now - this.struckCue < STRUCK_EVERY) return;
    this.struckCue = this.ctx.now;
    this.ctx.host.cue('nib:struck', m.fx, m.fz, kind === LINE_OWN, 0.4);
  }

  private kindOf(actor: number): number {
    if (actor === this.ctx.ownId) return LINE_OWN;
    return this.ctx.marks.hostile(actor, this.ctx.now) ? LINE_FOE : LINE_OTHER;
  }

  private nibAt(actor: number, x: number, z: number): EmberMark | null {
    const list = this.ctx.marks.list;
    for (let i = 0; i < list.length; i++) {
      const m = list[i] as EmberMark;
      if (!m.used || m.form !== MARK_NIB || m.actor !== actor) continue;
      if ((m.fx - x) ** 2 + (m.fz - z) ** 2 <= AT_NIB * AT_NIB) return m;
    }
    return null;
  }
}
