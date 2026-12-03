// The Red-Pen's marks (docs/content/skill-effects.md §4.10).
import type { PencilEntity, SkillCastFx } from '@repo/renderer-three/pencil';

import type { GlossKit } from './gloss-kit';

export class RedPen {
  constructor(private readonly kit: GlossKit) {}

  reset(): void {}

  /** One owner frame: the tally from `ZONE_OWNER.TALLY`. */
  owner(_w: Uint32Array): void {}

  cast(_c: SkillCastFx, _skill: number, _key: string, _fork: number): void {}

  placed(
    _actor: number,
    _skill: number,
    _x: number,
    _z: number,
    _a: number,
    _b: number,
    _value: number,
    _hz: number,
  ): boolean {
    return false;
  }

  blast(_actor: number, _x: number, _z: number, _r: number, _element: number): boolean {
    return false;
  }

  /** Whether `skill`, on the bar, has something to finish. */
  ready(_skill: number, _ink: number): boolean {
    return false;
  }

  draw(_hero: PencilEntity): void {}
}
