// Frost-Ink's cold lines (docs/content/skill-effects.md §4.11): the marks of frost of event 50 (Frost Rule, Rime Beam),
// drawn as held quads, and who crosses them. A crossing deals nothing and sends no event, so it is found here: every foe
// near a line keeps its side of it from frame to frame. Whether a line goes off once (Snap Frost) or is an arm of a
// Crossbar is the own hero's learned fork, a stranger's as their cast said. All records are made in the constructor.
import { content } from '@repo/contract';
import {
  FROST_ICE,
  FROST_PAIR,
  FROST_SNAP,
  FX_COLORS,
  FX_DECOR,
  FX_NORMAL,
  FX_RESERVED,
  LINE_FOE,
  LINE_OTHER,
  LINE_OWN,
  type PencilEntity,
} from '@repo/renderer-three/pencil';

import type { EmberContext } from '../ember/ember-kit';
import { type EmberMark, MARK_RULE, type MarkNews } from '../ember/ember-marks';

export const RULE = content.SKILL.frost_rule;
const { FROST, RED, WHITE, SKY } = FX_COLORS;
/** How far from the hero lines are drawn; a stranger's crossings are looked for only nearer, and not on a phone. */
const RANGE = 48;
const NEAR = 24;
/** Strangers' lines drawn in a frame at most. */
const STRANGERS = 20;
const STRANGERS_LOW = 8;
/** Seconds in which a line is drawn on from its first end. */
const DRAW_ON_S = 0.22;
/** A drawn rim needs some width to be seen; the crossing itself is the true width. */
const WIDE = 0.65;
const MARKS = 64;
const AVATARS = 128;
/** Figures a line keeps the side of, and how far past its band they are taken up. */
const WATCHED = 20;
const MARGIN = 2.5;
/** Seconds before the same foe sounds on the same line again: the sim's `crossEvery`. */
const CROSS_EVERY = 1;
/** Seconds between two chimes of own lines, of strangers', and between two of being caught. */
const CHIME_GAP = 0.18;
const OTHER_GAP = 0.7;
const CAUGHT_GAP = 0.6;
/** Lines just taken up, kept for the Blast of a Snap Frost; and how near and how soon it comes. */
const TAKEN = 8;
const SNAP_S = 0.25;
const SNAP_NEAR = 0.4;
/** A line goes into the Freeze when it is laid this soon after the Freeze fell: it was that cast's. */
const ICE_S = 1.5;

export class FrostLines {
  /** The own rules on the ground; the two arms of a Crossbar are one. */
  ownRules = 0;
  /** By mark record: when it was drawn on from, and its FROST_* bits. */
  private readonly drawFrom = new Float64Array(MARKS);
  private readonly style = new Uint8Array(MARKS);
  /** `WATCHED` figures a mark record: the slot, its side and whether it was in the band, the frame, its quiet time. */
  private readonly who = new Int16Array(MARKS * WATCHED);
  private readonly side = new Uint8Array(MARKS * WATCHED);
  private readonly stamp = new Int32Array(MARKS * WATCHED);
  private readonly quietTo = new Float64Array(MARKS * WATCHED);
  private frame = 2;
  /** Where the crossing `stepped` found lies on its line. */
  private crossX = 0;
  private crossZ = 0;
  /** By avatar: the fork of its last Frost Rule, and when a Line-Break of it strikes. */
  private readonly fork = new Uint8Array(AVATARS);
  private readonly strikeFrom = new Float64Array(AVATARS);
  private readonly strikeTo = new Float64Array(AVATARS);
  private readonly takenBy = new Int16Array(TAKEN);
  private readonly takenX = new Float32Array(TAKEN);
  private readonly takenZ = new Float32Array(TAKEN);
  private readonly takenAt = new Float64Array(TAKEN);
  private takenNo = 0;
  private iceTo = 0;
  private laidCue = -1e9;
  private chimeCue = -1e9;
  private otherCue = -1e9;
  private caughtCue = -1e9;
  private struckCue = -1e9;

  constructor(private readonly ctx: EmberContext) {
    this.reset();
  }

  reset(): void {
    this.drawFrom.fill(-1e9);
    this.style.fill(0);
    this.who.fill(-1);
    this.stamp.fill(0);
    this.quietTo.fill(0);
    this.frame = 2;
    this.fork.fill(0);
    this.strikeFrom.fill(0);
    this.strikeTo.fill(-1);
    this.takenAt.fill(-1e9);
    this.ownRules = 0;
    this.iceTo = 0;
    this.laidCue = this.chimeCue = this.otherCue = this.caughtCue = this.struckCue = -1e9;
  }

  /** Avatar `actor` cast Frost Rule with `fork`. */
  ruled(actor: number, fork: number): void {
    this.fork[actor] = fork;
  }

  /** Avatar `actor` cast a Line-Break that strikes in `delay` seconds: lines of theirs that go out then were struck. */
  strikes(actor: number, delay: number): void {
    this.strikeFrom[actor] = this.ctx.now + delay - 0.3;
    this.strikeTo[actor] = this.ctx.now + delay + 0.6;
  }

  /** The own Freeze fell. */
  freezeFell(): void {
    this.iceTo = this.ctx.now + ICE_S;
  }

  mark(m: EmberMark, news: MarkNews): void {
    if (m.form !== MARK_RULE) return;
    const at = this.ctx.marks.list.indexOf(m);
    const kind = this.ctx.marks.kindOf(m, this.ctx.ownId, this.ctx.now);
    if (news === 'taken') this.took(m, kind);
    else if (news === 'ended') this.crumble(m, kind, 2);
    else {
      this.who.fill(-1, at * WATCHED, (at + 1) * WATCHED);
      this.stamp.fill(0, at * WATCHED, (at + 1) * WATCHED);
      this.style[at] = this.styleOf(m, kind, news === 'laid');
      this.drawFrom[at] = news === 'laid' ? this.ctx.now : -1e9;
      if (news === 'laid') this.laid(m, kind);
    }
  }

  /** A frost Blast of `actor`: true when it is a line of theirs that has just gone off (Snap Frost). */
  blast(actor: number, x: number, z: number, r: number): boolean {
    const now = this.ctx.now;
    for (let i = 0; i < TAKEN; i++) {
      if (this.takenBy[i] !== actor || now - (this.takenAt[i] as number) > SNAP_S) continue;
      if (((this.takenX[i] as number) - x) ** 2 + ((this.takenZ[i] as number) - z) ** 2 > SNAP_NEAR * SNAP_NEAR)
        continue;
      this.takenAt[i] = -1e9;
      this.snap(actor, x, z, r);
      return true;
    }
    return false;
  }

  /** Whether an own line lies within `within` of the hero. */
  anyOwn(hero: PencilEntity, within: number): boolean {
    return this.beside(hero.x, hero.z, within, hero, within);
  }

  /** Whether (x, z) is within `reach` of an own line that is itself within `within` of the hero. */
  beside(x: number, z: number, reach: number, hero: PencilEntity, within: number): boolean {
    const list = this.ctx.marks.list;
    for (let i = 0; i < MARKS; i++) {
      const m = list[i] as EmberMark;
      if (!m.used || m.form !== MARK_RULE || m.actor !== this.ctx.ownId) continue;
      if (distance2(m, hero.x, hero.z) <= within * within && distance2(m, x, z) <= reach * reach) return true;
    }
    return false;
  }

  draw(hero: PencilEntity, time: number): void {
    this.frame++;
    const low = this.ctx.host.view.fx.low;
    let strangers = low ? STRANGERS_LOW : STRANGERS;
    let own = 0;
    const list = this.ctx.marks.list;
    for (let i = 0; i < MARKS; i++) {
      const m = list[i] as EmberMark;
      if (!m.used || m.form !== MARK_RULE) continue;
      const kind = this.ctx.marks.kindOf(m, this.ctx.ownId, time);
      if (kind === LINE_OWN && !this.twin(m, i)) own++;
      const d2 = ((m.fx + m.tx) / 2 - hero.x) ** 2 + ((m.fz + m.tz) / 2 - hero.z) ** 2;
      if (d2 > RANGE * RANGE) continue;
      if (kind === LINE_OTHER && strangers-- <= 0) continue;
      this.line(m, i, kind, time);
      // One that goes off once is told by its Blast.
      if ((this.style[i] as number) & FROST_SNAP) continue;
      if (kind === LINE_OTHER && (low || d2 > NEAR * NEAR)) continue;
      this.crossings(m, i, kind, hero, time);
    }
    this.ownRules = own;
  }

  private line(m: EmberMark, at: number, kind: number, time: number): void {
    const on = Math.max(0.05, Math.min(1, (time - (this.drawFrom[at] as number)) / DRAW_ON_S));
    const left = Math.max(0, Math.min(0.99, (m.until - time) / m.total));
    const long = Math.max(0.5, length(m));
    const wide = Math.max(WIDE, m.r + 0.12);
    const half = (long / 2) * on;
    this.ctx.host.view.fx.put(
      'frostline',
      m.fx + ((m.tx - m.fx) / 2) * on,
      m.ym + 0.075,
      m.fz + ((m.tz - m.fz) / 2) * on,
      wide,
      Math.atan2(m.tx - m.fx, m.tz - m.fz),
      Math.max(1, half / wide),
      kind === LINE_FOE ? RED : kind === LINE_OWN ? FROST : SKY,
      kind === LINE_OTHER ? 0.6 : 1,
      true,
      m.seed,
      kind + (this.style[at] as number) + left,
    );
  }

  private crossings(m: EmberMark, at: number, kind: number, hero: PencilEntity, time: number): void {
    const { foes, slots } = this.ctx.host;
    if (kind === LINE_FOE) {
      if (!hero.dead && this.stepped(m, at, this.ctx.ownId, hero.x, hero.z, hero.radius, time)) this.caught(time);
      return;
    }
    const mx = (m.fx + m.tx) / 2;
    const mz = (m.fz + m.tz) / 2;
    const far = length(m) / 2 + m.r + MARGIN + 2;
    for (let i = 0; i < foes.n; i++) {
      const x = foes.x[i] as number;
      const z = foes.z[i] as number;
      if ((x - mx) ** 2 + (z - mz) ** 2 > far * far) continue;
      const slot = foes.slot[i] as number;
      if (this.stepped(m, at, slot, x, z, slots[slot]?.radius ?? 0.4, time)) this.chime(kind, time);
    }
    if (kind !== LINE_OWN) return;
    // A player the hero may hurt crosses the own lines too.
    for (let a = 0; a < AVATARS; a++) {
      const e = slots[a];
      if (a === this.ctx.ownId || !e || e.kind !== 'player' || e.dead) continue;
      if ((e.x - mx) ** 2 + (e.z - mz) ** 2 > far * far || !this.ctx.marks.hostile(a, time)) continue;
      if (this.stepped(m, at, a, e.x, e.z, e.radius, time)) this.chime(kind, time);
    }
  }

  /**
   * Whether the figure in `slot` has just stepped into the line or passed over it, as the sim counts a crossing: one
   * that stood in it when it was first seen, or stands in it still, has not.
   */
  private stepped(m: EmberMark, at: number, slot: number, x: number, z: number, body: number, time: number): boolean {
    const dx = m.tx - m.fx;
    const dz = m.tz - m.fz;
    const long2 = dx * dx + dz * dz;
    const t = long2 > 0 ? ((x - m.fx) * dx + (z - m.fz) * dz) / long2 : 0;
    const c = t < 0 ? 0 : t > 1 ? 1 : t;
    const px = m.fx + dx * c;
    const pz = m.fz + dz * c;
    const d2 = (x - px) ** 2 + (z - pz) ** 2;
    const r = m.r + body;
    if (d2 > (r + MARGIN) ** 2) return false;
    const base = at * WATCHED;
    let found = -1;
    let free = -1;
    for (let k = base; k < base + WATCHED; k++) {
      if (this.who[k] === slot) {
        found = k;
        break;
      }
      if (free < 0 && (this.stamp[k] as number) < this.frame - 1) free = k;
    }
    const inside = d2 <= r * r ? 1 : 0;
    const side = dx * (z - m.fz) - dz * (x - m.fx) > 0 ? 2 : 0;
    const k = found >= 0 ? found : free;
    if (k < 0) return false;
    const seen = found >= 0 && this.stamp[k] === this.frame - 1;
    const was = this.side[k] as number;
    if (found < 0) this.quietTo[k] = 0;
    this.who[k] = slot;
    this.side[k] = inside | side;
    this.stamp[k] = this.frame;
    if (!seen || was & 1) return false;
    if (!inside && ((was & 2) === side || t < 0 || t > 1)) return false;
    if (time < (this.quietTo[k] as number)) return false;
    this.quietTo[k] = time + CROSS_EVERY;
    this.crossX = px;
    this.crossZ = pz;
    return true;
  }

  /** A foe crossed an own line or a stranger's: a glint where it did, and the high chime. */
  private chime(kind: number, time: number): void {
    const own = kind === LINE_OWN;
    const x = this.crossX;
    const z = this.crossZ;
    const { fx, world } = this.ctx.host.view;
    const y = world.surface(x, z);
    const o = this.ctx.options(own ? 0.8 : 0.45, 0.45, own ? FROST : SKY);
    o.alpha = own ? 1 : 0.6;
    fx.spawn('frostchime', x, y + 0.7, z, o, own ? FX_RESERVED : FX_DECOR);
    if (own) {
      const ring = this.ctx.options(1.1, 0.35, FROST);
      ring.ground = true;
      fx.spawn('frostring', x, y + 0.08, z, ring, FX_NORMAL);
      this.chips(x, y + 0.4, z, fx.low ? 2 : 4, FROST, FX_DECOR);
    }
    if (own) {
      if (time - this.chimeCue < CHIME_GAP) return;
      this.chimeCue = time;
    } else {
      if (time - this.otherCue < OTHER_GAP) return;
      this.otherCue = time;
    }
    this.ctx.host.cue('frost:cross', x, z, own, own ? 0.6 : 0.3);
  }

  /** The hero stepped into an enemy's line. */
  private caught(time: number): void {
    const x = this.crossX;
    const z = this.crossZ;
    const { fx, world } = this.ctx.host.view;
    fx.spawn('frostchime', x, world.surface(x, z) + 0.8, z, this.ctx.options(1.1, 0.5, RED), FX_RESERVED);
    this.chips(x, world.surface(x, z) + 0.5, z, 5, RED, FX_NORMAL);
    if (time - this.caughtCue < CAUGHT_GAP) return;
    this.caughtCue = time;
    this.ctx.host.cue('frost:caught', x, z, true, 1);
  }

  /** A line is drawn: chalk dust at both ends, and the chalk on slate. */
  private laid(m: EmberMark, kind: number): void {
    const own = kind === LINE_OWN;
    const { fx } = this.ctx.host.view;
    fx.dust(m.fx, m.y0, m.fz, own ? 3 : 1, WHITE);
    fx.dust(m.tx, m.y1, m.tz, own ? 3 : 1, WHITE);
    if (this.ctx.now - this.laidCue < 0.15) return;
    this.laidCue = this.ctx.now;
    this.ctx.host.cue('frost:line', (m.fx + m.tx) / 2, (m.fz + m.tz) / 2, own, 0.5);
  }

  /** A line went out before its time: struck by Line-Break, gone off (its Blast follows), or replaced. */
  private took(m: EmberMark, kind: number): void {
    const now = this.ctx.now;
    const i = this.takenNo;
    this.takenNo = (i + 1) % TAKEN;
    this.takenBy[i] = m.actor;
    this.takenX[i] = (m.fx + m.tx) / 2;
    this.takenZ[i] = (m.fz + m.tz) / 2;
    this.takenAt[i] = now;
    if (m.actor < AVATARS && now >= (this.strikeFrom[m.actor] as number) && now <= (this.strikeTo[m.actor] as number))
      this.broke(m, kind);
    else this.crumble(m, kind, 4);
  }

  /** A struck line shatters along its length. */
  private broke(m: EmberMark, kind: number): void {
    const own = kind === LINE_OWN;
    const { fx } = this.ctx.host.view;
    const n = Math.max(2, Math.min(fx.low ? 3 : 6, Math.round(length(m) / 1.4)));
    for (let i = 0; i < n; i++) {
      const f = (i + 0.5) / n;
      const x = m.fx + (m.tx - m.fx) * f;
      const z = m.fz + (m.tz - m.fz) * f;
      const o = this.ctx.options(own ? 0.9 : 0.6, 0.45 + 0.04 * i, kind === LINE_FOE ? RED : FROST);
      o.alpha = kind === LINE_OTHER ? 0.6 : 1;
      fx.spawn('frostshatter', x, m.ym + 0.45, z, o, own ? FX_RESERVED : FX_NORMAL);
      this.chips(x, m.ym + 0.2, z, own ? 3 : 1, WHITE, FX_DECOR);
    }
    if (own) fx.shake(0.06);
    if (this.ctx.now - this.struckCue < 0.15) return;
    this.struckCue = this.ctx.now;
    this.ctx.host.cue('frost:strike', (m.fx + m.tx) / 2, (m.fz + m.tz) / 2, own, 0.8);
  }

  private crumble(m: EmberMark, kind: number, n: number): void {
    const { fx } = this.ctx.host.view;
    for (let i = 0; i < (kind === LINE_OTHER ? 1 : n); i++) {
      const f = (i + 0.5) / n;
      fx.dust(m.fx + (m.tx - m.fx) * f, m.ym, m.fz + (m.tz - m.fz) * f, 1, WHITE);
    }
  }

  /** Snap Frost: the ice cracks round the middle of the line. */
  private snap(actor: number, x: number, z: number, r: number): void {
    const own = actor === this.ctx.ownId;
    const foe = !own && this.ctx.marks.hostile(actor, this.ctx.now);
    const { fx, world } = this.ctx.host.view;
    const y = world.surface(x, z);
    const color = foe ? RED : FROST;
    const o = this.ctx.options(r * 1.1, 1.1, color);
    o.ground = true;
    o.alpha = own || foe ? 1 : 0.65;
    o.rot = (x + z) % 6;
    fx.spawn('frostcrack', x, y + 0.09, z, o, own || foe ? FX_RESERVED : FX_NORMAL);
    fx.spawn('frostshatter', x, y + 0.8, z, this.ctx.options(own || foe ? 1.3 : 0.8, 0.5, color), FX_NORMAL);
    this.chips(x, y + 0.3, z, own || foe ? 8 : 3, WHITE, FX_DECOR);
    if (own) {
      fx.light(x, y + 1, z, 5, 0.25);
      fx.shake(0.07);
    }
    this.ctx.host.cue('frost:snap', x, z, own, foe ? 1 : 0.7);
  }

  private chips(x: number, y: number, z: number, n: number, color: typeof FROST, band: number): void {
    for (let i = 0; i < n; i++) {
      const o = this.ctx.options(0.09, 0.4, color);
      const turn = (i * Math.PI * 2) / n + x;
      o.vx = Math.cos(turn) * 2.2;
      o.vz = Math.sin(turn) * 2.2;
      o.vy = 2.4;
      o.gravity = 9;
      o.rot = turn;
      this.ctx.host.view.fx.spawn('bit', x, y, z, o, band);
    }
  }

  private styleOf(m: EmberMark, kind: number, fresh: boolean): number {
    let style = 0;
    if (m.skill === RULE) {
      const own = kind === LINE_OWN;
      const p = own ? this.ctx.params(m.skill) : null;
      const fork = this.fork[m.actor] ?? 0;
      if (p ? (p['snapFreeze'] ?? 0) > 0 : fork === 1) style |= FROST_SNAP;
      if (p ? (p['crossbar'] ?? 0) > 0 : fork === 2) style |= FROST_PAIR;
    }
    if (fresh && kind === LINE_OWN && this.ctx.now < this.iceTo) style |= FROST_ICE;
    return style;
  }

  /** Whether an own mark before `at` was laid by the same cast: the other arm of a Crossbar. */
  private twin(m: EmberMark, at: number): boolean {
    const list = this.ctx.marks.list;
    for (let i = 0; i < at; i++) {
      const o = list[i] as EmberMark;
      if (o.used && o.actor === m.actor && o.skill === m.skill && Math.abs(o.until - m.until) < 0.01) return true;
    }
    return false;
  }
}

const length = (m: EmberMark): number => Math.sqrt((m.tx - m.fx) ** 2 + (m.tz - m.fz) ** 2);

/** The squared distance from (x, z) to the line of a mark. */
function distance2(m: EmberMark, x: number, z: number): number {
  const dx = m.tx - m.fx;
  const dz = m.tz - m.fz;
  const long2 = dx * dx + dz * dz;
  const t = long2 > 0 ? Math.max(0, Math.min(1, ((x - m.fx) * dx + (z - m.fz) * dz) / long2)) : 0;
  return (x - m.fx - dx * t) ** 2 + (z - m.fz - dz * t) ** 2;
}
