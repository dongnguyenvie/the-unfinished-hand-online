// The marks of the Glossator's branches that last longer than a cast (docs/content/skill-effects.md §4.10): the
// Red-Pen's corrections (gloss-red.ts), the Sketch-Guard's formations and erasing (gloss-guard.ts) and the Blank Page's
// Words for the party (gloss-blank.ts). The zone hands everything to this one, which also tells when Wet Ink dries.
// What a skill is, its key and params say. All records are made in the constructors: a frame or an event allocates
// nothing but a short text that rises.
import { content, story } from '@repo/contract';
import type { PencilEntity, SkillCastFx } from '@repo/renderer-three/pencil';

import { hud } from '../world/hud-store';
import { BlankPage } from './gloss-blank';
import { SketchGuard } from './gloss-guard';
import { GlossKit, type GlossHost } from './gloss-kit';
import { RedPen } from './gloss-red';

/** Wet Ink dries after so long without a cast (`decay.after`), a little less for the frame's delay. */
const DRY_AFTER = 2.3;
/** The most it loses between two owner words while drying; more is a spend or a smaller inkwell. */
const DRY_STEP = 4;
/** Seconds the drying shows after the last loss. */
const DRY_SHOWN = 0.5;

export class GlossFx {
  readonly kit: GlossKit;
  readonly red: RedPen;
  readonly guard: SketchGuard;
  readonly page: BlankPage;
  private readonly inked: boolean;
  private resource = 0;
  private max = 0;
  private castAt = 0;
  private dryTo = 0;

  constructor(host: GlossHost, heroClass: string) {
    this.inked = heroClass === 'glossator';
    this.kit = new GlossKit(host);
    this.red = new RedPen(this.kit);
    this.guard = new SketchGuard(this.kit);
    this.page = new BlankPage(this.kit);
    hud.resDry.value = false;
  }

  /** The hero's class branch (`BRANCHES` row): the Blank Page's drying ink soaks into its Words. */
  setBranch(main: number): void {
    this.page.setBranch(main);
  }

  /** A new place: nothing of the old one is left. */
  reset(): void {
    this.kit.reset();
    this.red.reset();
    this.guard.reset();
    this.page.reset();
    this.resource = 0;
    this.dryTo = 0;
  }

  own(slot: number): void {
    this.kit.ownId = slot;
  }

  /** One owner frame: `w` its words, Wet Ink and its maximum, and the Barrier. */
  owner(w: Uint32Array, resource: number, max: number, barrier: number, formation: number): void {
    this.red.owner(w);
    this.guard.owner(formation, resource, max);
    this.page.owner(barrier);
    if (!this.inked) return;
    const lost = this.resource - resource;
    // A soldier more takes from the maximum, and what stood over it goes with it: that is no drying.
    if (lost > 0 && lost <= DRY_STEP && max === this.max && this.kit.now > this.castAt + DRY_AFTER) {
      this.dryTo = this.kit.now + DRY_SHOWN;
      this.page.dried(lost);
    }
    this.resource = resource;
    this.max = max;
  }

  /** Whether the hero's ink is drying right now. */
  drying(): boolean {
    return this.kit.now < this.dryTo;
  }

  /** Any avatar's cast of `skill` (fork 0, 1 `:a` or 2 `:b`) at `target`, null for none. */
  cast(c: SkillCastFx, skill: number, fork: number): void {
    if (!story.SKILLS[skill]) return;
    this.kit.cast(c, skill, fork);
    if (c.own) {
      this.castAt = this.kit.now + c.delay;
      this.dryTo = 0;
    }
    const key = content.SKILL_KEYS[skill] ?? '';
    this.red.cast(c, skill, key, fork);
    this.guard.cast(c, skill, key, fork);
    this.page.cast(c, skill, key, fork);
  }

  /** Event kind 50 of a mark that is one of ours; false leaves it to the others. */
  placed(actor: number, skill: number, x: number, z: number, a: number, b: number, value: number, hz: number): boolean {
    return this.red.placed(actor, skill, x, z, a, b, value, hz);
  }

  /** A blast of `actor` that is no written Word. True when it is drawn here, in place of the plain ring. */
  blast(actor: number, x: number, z: number, r: number, element: number): boolean {
    return this.red.blast(actor, x, z, r, element) || this.guard.blast(actor, x, z, r);
  }

  /** A written Word of `actor` goes off. */
  word(actor: number, x: number, z: number, element: number): void {
    this.page.word(actor, x, z, element);
  }

  /** A new frame, before the figures in view are told. */
  frame(): void {
    this.guard.frame();
  }

  /** A companion in view: its content row, its owner's slot, its life 0 to 1 and what it is doing. */
  companion(slot: number, e: PencilEntity, def: number, owner: number, life: number, action: number): void {
    this.guard.soldier(slot, e, def, owner, life, action);
  }

  /** Whether `skill` on the hero's bar is worth casting right now: its slot glows. */
  ready(skill: number): boolean {
    this.guard.ready(skill);
    return this.red.ready(skill, this.resource);
  }

  /** One frame, after the view has packed its particles: `hero` is the player's own figure. */
  draw(hero: PencilEntity, time: number): void {
    this.kit.now = time;
    const dry = time < this.dryTo;
    if (dry !== hud.resDry.peek()) hud.resDry.value = dry;
    this.red.draw(hero);
    this.guard.draw(hero);
    this.page.draw(hero, dry);
  }
}
