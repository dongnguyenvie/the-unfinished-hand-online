// The Blank Page's marks (docs/content/skill-effects.md §4.10).
import type { PencilEntity, SkillCastFx } from '@repo/renderer-three/pencil';

import type { GlossKit } from './gloss-kit';

export class BlankPage {
  constructor(private readonly kit: GlossKit) {}

  reset(): void {}

  /** One owner frame: the own Barrier. */
  owner(_barrier: number): void {}

  /** `amount` of the own Wet Ink dried. */
  dried(_amount: number): void {}

  cast(_c: SkillCastFx, _skill: number, _key: string, _fork: number): void {}

  /** A written Word of `actor` goes off. */
  word(_actor: number, _x: number, _z: number, _element: number): void {}

  draw(_hero: PencilEntity, _drying: boolean): void {}
}
