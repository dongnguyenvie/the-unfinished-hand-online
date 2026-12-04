// The skill tree fills the `{param}` slots of a skill's own line only: every other line of the skill and branch
// screens is shown as written, so a slot in one would reach the player raw.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

const AS_WRITTEN =
  /^(skill\.\w+\.(enhance|upgrade\.\d\.desc)|(passive|key_passive)\.\w+\.desc|branch\.\w+\.(line|rule))$/;

test('no line the skill and branch screens show as written holds a slot', () => {
  for (const lang of ['en', 'vi']) {
    const path = join(import.meta.dirname, `../../../content/text/${lang}.json`);
    const lines = Object.entries(JSON.parse(readFileSync(path, 'utf8')) as Record<string, string>);
    const shown = lines.filter(([key]) => AS_WRITTEN.test(key));
    assert.ok(shown.length > 500, `${lang}: only ${shown.length} lines found`);
    const slotted = shown.filter(([, line]) => /\{\w+\}/.test(line)).map(([key]) => key);
    assert.deepEqual(slotted, [], lang);
  }
});
