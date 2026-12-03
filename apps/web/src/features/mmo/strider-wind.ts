// The Wind-Bow's marks (strider-fx.ts; docs/content/skill-effects.md §4.10): folded paper and moving air.
import type { StriderCtx, StriderPart } from './strider-fx';

export class WindFx implements StriderPart {
  constructor(readonly ctx: StriderCtx) {}

  reset(): void {}

  draw(): void {}
}
