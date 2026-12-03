// The Bramble's marks (strider-fx.ts; docs/content/skill-effects.md §4.11): thorned vines, cords and traps on the
// ground, and the venom doses waiting on a foe.
import type { PencilEntity } from '@repo/renderer-three/pencil';

import type { DoseMarks } from './branch-fx';
import type { StriderCtx, StriderPart } from './strider-fx';

export class BrambleFx implements StriderPart, DoseMarks {
  constructor(private readonly ctx: StriderCtx) {}

  reset(): void {}

  writtenBy(slot: number): boolean {
    return this.ctx.host.strider(slot);
  }

  wrote(_foe: PencilEntity, _count: number, _before: number): void {}

  popped(_foe: PencilEntity, _count: number): void {}

  mark(
    _over: PencilEntity,
    _hero: PencilEntity,
    _at: number,
    _count: number,
    _fading: boolean,
    _pop: number,
    _onMe: boolean,
  ): void {}

  draw(): void {}
}
