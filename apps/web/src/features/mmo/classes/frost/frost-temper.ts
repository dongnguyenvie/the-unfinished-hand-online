// What a Frost-Ink reads of its switches (docs/content/skill-effects.md §4.11, mmo.md §15.14): the changes of element
// counted toward the Freeze, on the plate (`temperHud`) and as chalk rings round the hero's feet; the moment the next
// change would freeze, and the moment it does; vented Heat that waits (`ventHud`); and the slots that would use either.
// A new plate value is built only when something in it changed.
import { content, story } from '@repo/contract';
import {
  FROST_PIPS_STATE,
  FROST_PIPS_TARGET,
  FX_COLORS,
  FX_RESERVED,
  type PencilEntity,
} from '@repo/renderer-three/pencil';

import type { EmberContext, EmberOwner } from '../ember/ember-kit';
import { temperHud, ventHud } from '../ember/ember-hud';
import { RULE } from './frost-lines';

const { FROST, WHITE } = FX_COLORS;
/** The rings' size on the ground. */
const PIPS = 1.6;
const RESOURCE = story.BRANCHES[content.BRANCH.frost_ink]?.resource;
const VENT_PER = RESOURCE?.ventPer ?? 0;
const VENT_MAX = RESOURCE?.ventMax ?? 0;

export class FrostTemper {
  /** The effects' time the count is lost at, the longest it was seen to have, and when the Freeze may fall again. */
  private windowTo = 0;
  private windowFull = 0;
  private readyTo = 0;
  /** The next change of element freezes. */
  private armed = false;
  /** An owner frame has come since the place was entered: what differs from it is news. */
  private seen = false;
  private shown = -1;
  private ventShown = -1;

  constructor(private readonly ctx: EmberContext) {}

  reset(): void {
    this.windowTo = 0;
    this.windowFull = 0;
    this.readyTo = 0;
    this.armed = false;
    this.seen = false;
    this.shown = -1;
    this.ventShown = -1;
  }

  /** One owner frame. True when the Freeze fell with it. */
  owner(now: Readonly<EmberOwner>, was: Readonly<EmberOwner>): boolean {
    if (now.windowEnd !== was.windowEnd) {
      const left = Math.max(0, now.windowEnd - now.tick) / now.hz;
      this.windowTo = this.ctx.now + left;
      if (left > this.windowFull) this.windowFull = left;
    }
    if (now.readyEnd !== was.readyEnd) this.readyTo = this.ctx.now + Math.max(0, now.readyEnd - now.tick) / now.hz;
    const first = !this.seen;
    this.seen = true;
    const hero = this.ctx.host.slots[this.ctx.ownId];
    if (first || !hero || now.hp <= 0) return false;
    if (was.vent > 0 && now.vent === 0) this.spent(hero, was.vent);
    if (now.target === 0 || was.target !== now.target) return false;
    // The lockout starts with the Freeze and with nothing else.
    if (now.readyEnd > now.tick && (was.readyEnd === 0 || now.readyEnd > was.readyEnd + now.hz)) {
      this.fall(hero);
      return true;
    }
    if (now.count > was.count) this.ctx.host.cue('frost:pip', hero.x, hero.z, true, now.count / now.target);
    else if (now.count < was.count) this.ctx.host.cue('frost:lapse', hero.x, hero.z, true, 0);
    return false;
  }

  draw(hero: PencilEntity, time: number): void {
    const o = this.ctx.owner;
    if (hero.dead || o.target === 0) {
      this.armed = false;
      if (temperHud.peek()) temperHud.value = null;
    } else this.temper(hero, time, o);
    this.vent(hero, o);
  }

  /** A slot that would freeze with its change of element, or use the vented Heat that waits. */
  glows(skill: number, ready: boolean): boolean {
    const o = this.ctx.owner;
    if (!ready || skill < 0 || (!this.armed && o.vent === 0)) return false;
    const element = content.SKILL_INFO[skill]?.[1] ?? 0;
    const p = this.ctx.params(skill);
    const strikes = (p['coef'] ?? 0) > 0;
    // The Freeze lands on what the cast hits; a Frost Rule's line keeps it for whoever crosses.
    if (this.armed && element !== o.element && (p['noBeat'] ?? 0) <= 0 && (strikes || skill === RULE)) return true;
    if (o.vent === 0 || o.ventElement < 0 || element === o.ventElement || !strikes) return false;
    // One that vents Heat itself would write over what waits instead of using it.
    return (p['vent'] ?? 0) <= 0 || (p['rime'] ?? 0) > 0 || o.heat < 1;
  }

  private temper(hero: PencilEntity, time: number, o: Readonly<EmberOwner>): void {
    const left = Math.max(0, this.windowTo - time);
    const counting = left > 0 && o.element >= 0;
    const cooling = Math.max(0, this.readyTo - time);
    const count = counting ? o.count : 0;
    const nearly = counting && count === o.target - 1;
    const ready = nearly && cooling <= 0;
    const held = nearly && cooling > 0;
    if (ready && !this.armed) this.ctx.host.cue('frost:ready', hero.x, hero.z, true, 1);
    this.armed = ready;
    const share = counting && this.windowFull > 0 ? Math.min(1, left / this.windowFull) : 0;
    const tenths = counting ? Math.max(1, Math.ceil(share * 10)) : 0;
    const seconds = Math.ceil(cooling);
    const last = counting ? o.element : -1;
    const state = ready ? 1 : held ? 2 : 0;
    const key = count + 16 * (o.target + 16 * (last + 1 + 8 * (tenths + 16 * (seconds + 64 * state))));
    if (key !== this.shown || !temperHud.peek()) {
      this.shown = key;
      temperHud.value = { count, target: o.target, last, ready, held, window: tenths, cooling: seconds };
    }
    if (!counting) return;
    const { fx, camera } = this.ctx.host.view;
    // The rings lie on the camera's side of the feet.
    const turn = Math.atan2(-(camera.fwd[0] as number), -(camera.fwd[2] as number));
    const code = count + FROST_PIPS_TARGET * o.target + FROST_PIPS_STATE * state;
    const part = Math.min(0.99, share);
    fx.put('frostpips', hero.x, hero.y + 0.07, hero.z, PIPS, turn, 1, FROST, 1, true, 0.4, code + part);
  }

  private vent(hero: PencilEntity, o: Readonly<EmberOwner>): void {
    if (hero.dead || o.vent === 0 || o.ventElement <= 0) {
      if (ventHud.peek()) ventHud.value = null;
      return;
    }
    const pct = Math.round(Math.min(VENT_MAX, o.vent * VENT_PER) * 100);
    const key = pct * 8 + o.ventElement;
    if (key === this.ventShown && ventHud.peek()) return;
    this.ventShown = key;
    ventHud.value = { pct, element: o.ventElement };
  }

  /** The Freeze falls: a great crystal drawn out round the hero. */
  private fall(hero: PencilEntity): void {
    const { fx } = this.ctx.host.view;
    const bloom = this.ctx.options(3.4, 1, FROST);
    bloom.ground = true;
    bloom.follow = hero;
    bloom.dy = 0.09;
    fx.spawn('frostbloom', hero.x, hero.y + 0.09, hero.z, bloom, FX_RESERVED);
    bloom.follow = null;
    const glint = this.ctx.options(1.5, 0.55, WHITE);
    fx.spawn('frostshatter', hero.x, hero.y + 1.3, hero.z, glint, FX_RESERVED);
    fx.light(hero.x, hero.y + 1.3, hero.z, 7, 0.35);
    fx.shake(0.1);
    this.ctx.host.cue('frost:freeze', hero.x, hero.z, true, 1);
  }

  /** The vented Heat went into a cast. */
  private spent(hero: PencilEntity, vent: number): void {
    const weight = Math.min(1, VENT_MAX > 0 ? (vent * VENT_PER) / VENT_MAX : 0);
    const o = this.ctx.options(0.5 + 0.5 * weight, 0.35, WHITE);
    this.ctx.host.view.fx.spawn('frostchime', hero.x, hero.y + 1.9, hero.z, o, FX_RESERVED);
    this.ctx.host.cue('frost:vented', hero.x, hero.z, true, weight);
  }
}
