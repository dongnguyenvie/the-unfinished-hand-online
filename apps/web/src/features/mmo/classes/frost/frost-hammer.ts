// Hammer-Tap's ice (docs/content/skill-effects.md §4.11): the ring of its hit, the brittle shatter of a Chill or a
// Freeze it eats, the foes the Temper's Freeze shuts in ice, and whether the hammer has anything to eat now. No event
// tells that a status was eaten: it is read from the figure's statuses as they stood just before the blow of a hammer.
import { C, content } from '@repo/contract';
import {
  FX_COLORS,
  FX_DECOR,
  FX_NORMAL,
  FX_RESERVED,
  type PencilEntity,
  type SkillCastFx,
} from '@repo/renderer-three/pencil';

import { type EmberContext, FROST as FROST_ELEMENT } from '../ember/ember-kit';
import type { FrostLines } from './frost-lines';

export const HAMMER = content.SKILL.hammer_tap;
const { FROST, WHITE } = FX_COLORS;
const ICE: typeof FROST = [0.84, 0.95, 1];
const CHILL = 1 << content.STATUS_KEYS.indexOf('chill');
const FREEZE = 1 << content.STATUS_KEYS.indexOf('freeze');
const AVATARS = 128;
/** A status seen this long before a blow was on the figure when it fell: the picture runs behind the events. */
const FRESH_S = 0.45;
/** Seconds after an eating in which the picture may still show what is gone. */
const GONE_S = 0.4;
/** Seconds after the Freeze fell in which a figure that turns to ice was caught by it, and how many are drawn. */
const FALL_S = 2.5;
const SHELLS = 10;
/** Of `heard`, for one swing: its ring, the shatter of a Chill and of a Freeze. */
const RANG = 1;
const CHILL_HEARD = 2;
const FREEZE_HEARD = 4;
const REACH = 4.5;
const STRIKE_REACH = 1.5;

export class FrostHammer {
  /** By wire slot: when it was last seen Chilled and Frozen, and until when what is seen of it is old. */
  private readonly chillAt = new Float64Array(C.ZONE_INSTANCE_CAP);
  private readonly frozenAt = new Float64Array(C.ZONE_INSTANCE_CAP);
  private readonly goneTo = new Float64Array(C.ZONE_INSTANCE_CAP);
  /** By avatar: when the blows of its last Hammer-Tap fall, and what of it was heard. */
  private readonly from = new Float64Array(AVATARS);
  private readonly to = new Float64Array(AVATARS);
  private readonly heard = new Uint8Array(AVATARS);
  private fallTo = 0;
  private shells = 0;
  private thawFrom = 0;
  /** A foe the own hammer would reach holds a Chill or a Freeze. */
  private edible = false;

  constructor(
    private readonly ctx: EmberContext,
    private readonly lines: FrostLines,
  ) {
    this.reset();
  }

  reset(): void {
    this.chillAt.fill(-1e9);
    this.frozenAt.fill(-1e9);
    this.goneTo.fill(0);
    this.from.fill(0);
    this.to.fill(-1);
    this.fallTo = 0;
    this.shells = 0;
    this.thawFrom = 0;
    this.edible = false;
  }

  cast(c: SkillCastFx): void {
    this.from[c.actor] = this.ctx.now + c.delay - 0.3;
    this.to[c.actor] = this.ctx.now + c.delay + 0.5;
    this.heard[c.actor] = 0;
  }

  /** The own Freeze fell: what turns to ice now is drawn shut in it. */
  fell(): void {
    this.fallTo = this.ctx.now + FALL_S;
    this.shells = 0;
  }

  /** A blow of avatar `actor`: the hammer's rings, and shatters what it ate. */
  struck(actor: number, other: number, element: number, dot: boolean): void {
    const now = this.ctx.now;
    if (actor >= AVATARS || dot || element !== FROST_ELEMENT) return;
    if (now < (this.from[actor] as number) || now > (this.to[actor] as number)) return;
    const e = this.ctx.host.slots[other];
    if (!e) return;
    const own = actor === this.ctx.ownId;
    const frozen = now - (this.frozenAt[other] as number) < FRESH_S;
    const chilled = now - (this.chillAt[other] as number) < FRESH_S;
    this.once(actor, RANG, 'frost:ring', e, own, 0.5);
    if (!frozen && !chilled) return;
    this.chillAt[other] = this.frozenAt[other] = -1e9;
    this.goneTo[other] = now + GONE_S;
    this.shatter(e, own, frozen);
    this.once(actor, frozen ? FREEZE_HEARD : CHILL_HEARD, 'frost:shatter', e, own, frozen ? 1 : 0.35);
    // Clean Break: an eaten Freeze readies the fire skills, once in a while.
    const wait = own && frozen ? (this.ctx.params(HAMMER)['thawReady'] ?? 0) : 0;
    if (wait <= 0 || now < this.thawFrom) return;
    this.thawFrom = now + wait;
    this.ctx.host.cue('frost:thaw', e.x, e.z, true, 1);
  }

  /** One frame: the statuses of the figures in view, and what the hammer could eat. */
  draw(hero: PencilEntity, time: number): void {
    const { foes, slots, bar } = this.ctx.host;
    let mine = false;
    for (let i = 0; i < bar.length; i++) mine ||= bar[i] === HAMMER;
    const p = mine ? this.ctx.params(HAMMER) : null;
    const reach = p?.['reach'] ?? REACH;
    const within = p?.['strikeLines'] ?? 0;
    const near = p?.['strikeReach'] ?? STRIKE_REACH;
    // Line-Break strikes beside the lines, with one that near, and round the hero without.
    const along = within > 0 && this.lines.anyOwn(hero, within);
    let edible = false;
    for (let i = 0; i < foes.n; i++) {
      const slot = foes.slot[i] as number;
      const e = slots[slot];
      if (!e || !this.look(slot, e, time, true) || !mine) continue;
      edible ||= along
        ? this.lines.beside(e.x, e.z, near + e.radius, hero, within)
        : (e.x - hero.x) ** 2 + (e.z - hero.z) ** 2 <= (reach + e.radius) ** 2;
    }
    for (let a = 0; a < AVATARS; a++) {
      const e = slots[a];
      if (a === this.ctx.ownId || !e || e.kind !== 'player' || e.dead) continue;
      if (!this.look(a, e, time, false) || !mine) continue;
      if ((e.x - hero.x) ** 2 + (e.z - hero.z) ** 2 > (reach + e.radius) ** 2) continue;
      edible ||= this.ctx.marks.hostile(a, time);
    }
    this.edible = edible && !hero.dead;
  }

  glows(skill: number, ready: boolean): boolean {
    return skill === HAMMER && ready && this.edible;
  }

  /** Remembers what the figure in `slot` holds. True while it has something to eat. */
  private look(slot: number, e: PencilEntity, time: number, foe: boolean): boolean {
    const s = this.ctx.host.status(slot);
    if ((s & (CHILL | FREEZE)) === 0 || time < (this.goneTo[slot] as number)) return false;
    if (s & CHILL) this.chillAt[slot] = time;
    if (s & FREEZE) {
      const turned = time - (this.frozenAt[slot] as number) > 0.5;
      if (foe && turned && time < this.fallTo && this.shells < SHELLS) this.shell(e);
      this.frozenAt[slot] = time;
    }
    return true;
  }

  /** A foe the Freeze caught. */
  private shell(e: PencilEntity): void {
    this.shells++;
    const size = Math.max(0.7, e.height * e.scale * 0.62);
    const o = this.ctx.options(size, 0.9, FROST);
    o.follow = e;
    o.dy = e.height * e.scale * 0.5 + e.lift;
    this.ctx.host.view.fx.spawn('frostshell', e.x, e.y + o.dy, e.z, o, FX_RESERVED);
    o.follow = null;
  }

  /** Brittle ice off a struck figure; an eaten Freeze is larger, whiter and lights the ground. */
  private shatter(e: PencilEntity, own: boolean, frozen: boolean): void {
    const { fx } = this.ctx.host.view;
    const y = e.y + e.height * e.scale * 0.6;
    const o = this.ctx.options(frozen ? 1.6 : 0.85, frozen ? 0.6 : 0.4, frozen ? ICE : FROST);
    o.alpha = own ? 1 : 0.6;
    fx.spawn('frostshatter', e.x, y, e.z, o, own ? FX_RESERVED : FX_NORMAL);
    const n = (frozen ? 8 : 3) >> (own && !fx.low ? 0 : 1);
    for (let i = 0; i < n; i++) {
      const chip = this.ctx.options(frozen ? 0.13 : 0.09, 0.45, frozen ? WHITE : FROST);
      const turn = (i * Math.PI * 2) / n + e.x;
      chip.vx = Math.cos(turn) * 3;
      chip.vz = Math.sin(turn) * 3;
      chip.vy = 2.8;
      chip.gravity = 10;
      chip.rot = turn;
      fx.spawn('bit', e.x, y, e.z, chip, FX_DECOR);
    }
    if (!frozen || !own) return;
    const ground = this.ctx.options(1.5, 0.8, FROST);
    ground.ground = true;
    ground.rot = e.x % 6;
    fx.spawn('frostcrack', e.x, e.y + 0.09, e.z, ground, FX_NORMAL);
    fx.light(e.x, y, e.z, 5, 0.25);
    fx.shake(0.09);
  }

  /** A sound of one swing, not one for each foe. */
  private once(actor: number, bit: number, cue: string, e: PencilEntity, own: boolean, weight: number): void {
    if ((this.heard[actor] as number) & bit) return;
    this.heard[actor] = (this.heard[actor] as number) | bit;
    this.ctx.host.cue(cue, e.x, e.z, own, weight);
  }
}
