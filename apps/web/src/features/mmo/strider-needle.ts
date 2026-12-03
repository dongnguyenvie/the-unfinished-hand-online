// The Needle's marks (strider-fx.ts; docs/content/skill-effects.md §4.10): thread, needle and stitches through a foe.
import type { StriderCtx, StriderPart } from './strider-fx';

export class NeedleFx implements StriderPart {
  constructor(readonly ctx: StriderCtx) {}

  reset(): void {}

  draw(): void {}
}
