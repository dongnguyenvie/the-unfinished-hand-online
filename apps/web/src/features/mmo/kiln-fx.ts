// The Kiln (docs/content/skill-effects.md §4.10): Heat that holds, and the shell of Crackle Glaze.
import type { EmberContext, EmberPart } from './ember-kit';

export class KilnFx implements EmberPart {
  constructor(protected readonly ctx: EmberContext) {}

  reset(): void {}

  draw(): void {}
}
