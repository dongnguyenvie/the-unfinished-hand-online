// Frost-Ink (docs/content/skill-effects.md §4.11): pale blue chalk lines ruled over cold ink, thin ice, and the count
// toward a Freeze. The lines and who crosses them are `frost-lines.ts`, the Temper and vented Heat `frost-temper.ts`,
// Hammer-Tap's ice `frost-hammer.ts`.
import type { PencilEntity, SkillCastFx } from '@repo/renderer-three/pencil';

import { type EmberContext, type EmberOwner, type EmberPart, FROST } from '../ember/ember-kit';
import type { EmberMark, MarkNews } from '../ember/ember-marks';
import { FrostHammer } from './frost-hammer';
import { FrostLines, RULE } from './frost-lines';
import { FrostTemper } from './frost-temper';

export class FrostFx implements EmberPart {
  private readonly lines: FrostLines;
  private readonly temper: FrostTemper;
  private readonly hammer: FrostHammer;

  constructor(ctx: EmberContext) {
    this.lines = new FrostLines(ctx);
    this.temper = new FrostTemper(ctx);
    this.hammer = new FrostHammer(ctx, this.lines);
  }

  reset(): void {
    this.lines.reset();
    this.temper.reset();
    this.hammer.reset();
  }

  owner(now: Readonly<EmberOwner>, was: Readonly<EmberOwner>): void {
    if (!this.temper.owner(now, was)) return;
    this.lines.freezeFell();
    this.hammer.fell();
  }

  mark(m: EmberMark, news: MarkNews): void {
    this.lines.mark(m, news);
  }

  cast(c: SkillCastFx, _skill: number, key: string, fork: number): void {
    if (key === 'frost_rule') this.lines.ruled(c.actor, fork);
    else if (key === 'hammer_tap') {
      this.hammer.cast(c);
      if (fork === 2) this.lines.strikes(c.actor, c.delay);
    }
  }

  struck(actor: number, other: number, element: number, dot: boolean): void {
    this.hammer.struck(actor, other, element, dot);
  }

  blast(actor: number, x: number, z: number, r: number, element: number): boolean {
    return element === FROST && this.lines.blast(actor, x, z, r);
  }

  glows(skill: number, ready: boolean): boolean {
    return this.temper.glows(skill, ready) || this.hammer.glows(skill, ready);
  }

  /** The own rules on the ground, over Frost Rule's slot. */
  badge(skill: number): number {
    return skill === RULE ? this.lines.ownRules : -1;
  }

  draw(hero: PencilEntity, time: number): void {
    this.lines.draw(hero, time);
    this.temper.draw(hero, time);
    this.hammer.draw(hero, time);
  }
}
