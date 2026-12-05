// What a Storm-Nib reads off the screen's edge (docs/content/skill-effects.md §4.11): the plate under the own frame
// (`nibHud`), whether Ruled Bolt gains from standing still, whether Back to the Nib has a nib to go to, and the moment
// the Living Storm's triangle is about to strike. A new plate value is built only when something in it changed.
import { content } from '@repo/contract';
import type { PencilEntity } from '@repo/renderer-three/pencil';

import type { EmberContext } from '../ember/ember-kit';
import { nibHud } from '../ember/ember-hud';
import { type EmberMark, MARK_NIB } from '../ember/ember-marks';
import { RULED } from './nib-bolt';

const BACK = content.SKILL.back_to_nib;
/** How far apart two nibs may stand and still be joined: the reach of `rodLink`, `rodFork` and `rodBounce`. */
const LINK = 12;
/** The share of full Heat from which the triangle is about to strike. */
const NEARLY = 0.8;
/** The hero counts as moved past this, metres; and as still this much after the content's time, for the wire. */
const MOVED = 0.03;
const MARGIN_S = 0.1;
/** Seconds an answer of the bar's about Ruled Bolt holds: it is asked once an owner frame. */
const ASKED_S = 0.5;
/** Back to the Nib's reach when the content names none. */
const BACK_REACH = 14;

export class NibRead {
  /** The own nibs in the ground, the older first, and how many. */
  first: EmberMark | null = null;
  second: EmberMark | null = null;
  count = 0;
  /** The Living Storm: 0 none, 1 armed, 2 about to strike. */
  triangle = 0;
  private hero: PencilEntity | null = null;
  private atX = 0;
  private atZ = 0;
  private stillFrom = 0;
  /** The percent Ruled Bolt would gain if cast now. */
  private gain = 0;
  private ready = false;
  private askedAt = -1e9;
  private shown = -1;

  constructor(private readonly ctx: EmberContext) {}

  reset(): void {
    this.hero = null;
    this.first = null;
    this.second = null;
    this.count = 0;
    this.triangle = 0;
    this.gain = 0;
    this.ready = false;
    this.askedAt = -1e9;
    this.shown = -1;
  }

  /** How far from one nib of `actor` another is joined to it. */
  reach(actor: number): number {
    if (actor !== this.ctx.ownId) return LINK;
    const told = Math.max(this.ctx.learned('rodLink'), this.ctx.learned('rodFork'));
    if (told > 0) return told;
    // The Living Storm's sides have no length.
    return this.living() ? Infinity : LINK;
  }

  living(): boolean {
    return this.ctx.learned('key:livingstorm') > 0;
  }

  /** Looks for the own nibs: once a frame, before they are drawn. */
  look(): void {
    let first: EmberMark | null = null;
    let second: EmberMark | null = null;
    let count = 0;
    const list = this.ctx.marks.list;
    for (let i = 0; i < list.length; i++) {
      const m = list[i] as EmberMark;
      if (!m.used || m.form !== MARK_NIB || m.actor !== this.ctx.ownId) continue;
      count++;
      // The two newest: the pair the sim takes.
      if (!second || m.until > second.until) {
        first = second;
        second = m;
      } else if (!first || m.until > first.until) first = m;
    }
    this.first = first ?? second;
    this.second = first ? second : null;
    this.count = Math.min(2, count);
    const was = this.triangle;
    const o = this.ctx.owner;
    const near = o.maxHeat > 0 && o.heat >= NEARLY * o.maxHeat;
    this.triangle = this.living() && this.count >= 2 ? (near ? 2 : 1) : 0;
    const e = this.hero;
    if (e && this.triangle === 2 && was === 1) this.ctx.host.cue('nib:armed', e.x, e.z, true, 1);
  }

  /** One frame: how long the hero has stood, and the plate. */
  write(hero: PencilEntity, time: number): void {
    this.hero = hero;
    if ((hero.x - this.atX) ** 2 + (hero.z - this.atZ) ** 2 > MOVED * MOVED) {
      this.atX = hero.x;
      this.atZ = hero.z;
      this.stillFrom = time;
    }
    this.gain = this.stands(hero, time);
    if (hero.dead || (this.ctx.branch !== content.BRANCH.storm_nib && this.count === 0)) {
      if (nibHud.peek()) nibHud.value = null;
      return;
    }
    const first = tenths(this.first, time);
    const second = tenths(this.second, time);
    const a = this.first;
    const b = this.second;
    let pair = 0;
    if (a && b) pair = (a.fx - b.fx) ** 2 + (a.fz - b.fz) ** 2 <= this.reach(a.actor) ** 2 ? 1 : 2;
    const steady = this.ready && time - this.askedAt < ASKED_S ? this.gain : 0;
    const triangle = this.triangle;
    const key = first + 16 * (second + 16 * (pair + 4 * (triangle + 4 * steady)));
    if (key === this.shown && nibHud.peek()) return;
    this.shown = key;
    nibHud.value = { first, second, pair, steady, triangle };
  }

  /** Ruled Bolt's slot: whether it is ready and gains now. */
  glows(skill: number, ready: boolean): boolean {
    if (skill !== RULED) return false;
    this.ready = ready;
    this.askedAt = this.ctx.now;
    return ready && this.gain > 0;
  }

  /** Back to the Nib flies to a nib: without one in its reach the cast does nothing. */
  blocked(skill: number): boolean {
    const e = this.hero;
    if (skill !== BACK || !e) return false;
    const p = this.ctx.params(skill);
    if ((p['toRod'] ?? 0) <= 0) return false;
    return !this.near(e, p['distance'] ?? BACK_REACH);
  }

  /** The percent a Ruled Bolt cast now gains for standing: still long enough, or beside a Grounded Nib. */
  private stands(hero: PencilEntity, time: number): number {
    const p = this.ctx.params(RULED);
    const more = p['stillMore'] ?? 0;
    if (more <= 0) return 0;
    const still = time - this.stillFrom >= (p['stillFor'] ?? 1) + MARGIN_S;
    const beside = this.ctx.learned('stillRod');
    return still || (beside > 0 && this.near(hero, beside)) ? Math.round(more * 100) : 0;
  }

  /** Whether an own nib stands within `r` of the hero. */
  private near(hero: PencilEntity, r: number): boolean {
    const list = this.ctx.marks.list;
    for (let i = 0; i < list.length; i++) {
      const m = list[i] as EmberMark;
      if (!m.used || m.form !== MARK_NIB || m.actor !== this.ctx.ownId) continue;
      if ((m.fx - hero.x) ** 2 + (m.fz - hero.z) ** 2 <= r * r) return true;
    }
    return false;
  }
}

/** The tenths of its time a nib has left, 1 to 10; 0 without a nib. */
const tenths = (m: EmberMark | null, time: number): number =>
  m ? Math.max(1, Math.min(10, Math.ceil(((m.until - time) / m.total) * 10))) : 0;
