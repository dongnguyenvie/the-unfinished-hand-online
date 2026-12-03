// The Storm-Nib (docs/content/skill-effects.md §4.10): nibs in the ground, the line between them, Ruled Bolt.
import type { EmberContext, EmberPart } from './ember-kit';

export class NibFx implements EmberPart {
  constructor(protected readonly ctx: EmberContext) {}

  reset(): void {}

  draw(): void {}
}
