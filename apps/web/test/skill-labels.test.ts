// `pnpm --filter web test`: the text the skill panel builds its keys for from content/skills.json. A missing one throws
// while the panel draws, and the type checker cannot see it.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';
import { en } from '../src/shared/i18n/locales/en.ts';

interface Effect {
  param?: { key: string };
}
interface Skill {
  id: string;
  class: string;
  branch?: string;
  behavior: string;
  enhance?: { effects: Effect[] };
  upgrades?: { effects: Effect[] }[];
}

const skills = JSON.parse(readFileSync(join(import.meta.dirname, '../../../content/skills.json'), 'utf8')) as Skill[];

test('every shipped skill has the labels of its shape, and every branch skill those of what its forks change', () => {
  const missing = new Set<string>();
  const need = (key: string) => {
    if (!(key in en)) missing.add(key);
  };
  for (const s of skills) {
    need(`skills.shape.${s.behavior}`);
    if (!s.branch) continue;
    const effects = [...(s.enhance?.effects ?? []), ...(s.upgrades ?? []).flatMap((u) => u.effects)];
    for (const e of effects) if (e.param) need(`skills.param.${e.param.key}`);
  }
  assert.deepEqual([...missing], []);
});
