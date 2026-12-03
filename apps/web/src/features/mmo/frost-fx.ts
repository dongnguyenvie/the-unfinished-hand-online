// Frost-Ink (docs/content/skill-effects.md §4.10): cold lines, the count toward a Freeze, vented Heat that waits.
import type { EmberContext, EmberPart } from './ember-kit';

export class FrostFx implements EmberPart {
  constructor(protected readonly ctx: EmberContext) {}

  reset(): void {}

  draw(): void {}
}
