// The Sketch-Guard's marks (docs/content/skill-effects.md §4.10).
import type { PencilEntity, SkillCastFx } from '@repo/renderer-three/pencil';

import type { GlossKit } from './gloss-kit';

export class SketchGuard {
  constructor(private readonly kit: GlossKit) {}

  reset(): void {}

  /** One owner frame: the own formation (0 none, 1 Wall, 2 Volley), Wet Ink and its maximum. */
  owner(_formation: number, _resource: number, _max: number): void {}

  cast(_c: SkillCastFx, _skill: number, _key: string, _fork: number): void {}

  blast(_actor: number, _x: number, _z: number, _r: number): boolean {
    return false;
  }

  /** A new frame: no companion seen yet. */
  frame(): void {}

  soldier(_slot: number, _e: PencilEntity, _def: number, _owner: number, _life: number, _action: number): void {}

  draw(_hero: PencilEntity, _drying: boolean): void {}
}
