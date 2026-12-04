// The Pack's marks (docs/content/skill-effects.md §4.11). The host and what the branches share: tamer-kit.ts.
import type { TamerBranch, TamerKit } from './tamer-kit';

export class Pack implements TamerBranch {
  constructor(private readonly kit: TamerKit) {}

  reset(): void {}
}
