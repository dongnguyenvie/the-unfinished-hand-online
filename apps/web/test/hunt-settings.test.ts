// `pnpm --filter web test`: the auto hunt's settings (`hunt-settings.ts`) and the monsters they leave alone.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { huntPick, huntTimeUp } from '../src/features/mmo/auto-hunt.ts';
import { DEFAULT_HUNT, huntAvoids, parseHuntSettings } from '../src/features/mmo/hunt-settings.ts';
import { Foes } from '../src/features/mmo/target-pick.ts';

test('stored settings are read back field by field', () => {
  assert.deepEqual(parseHuntSettings(null), DEFAULT_HUNT);
  assert.deepEqual(parseHuntSettings('not json'), DEFAULT_HUNT);
  const s = parseHuntSettings(JSON.stringify({ range: 'far', hpAt: 0.5, manaAt: 0.33, skills: 0xff, avoid: 'x' }));
  assert.equal(s.range, 'far');
  assert.equal(s.hpAt, 0.5);
  assert.equal(s.manaAt, DEFAULT_HUNT.manaAt);
  assert.equal(s.skills, 0b111110);
  assert.equal(s.avoid, DEFAULT_HUNT.avoid);
});

test('bosses, elites and monsters far above are left alone as set', () => {
  const s = { ...DEFAULT_HUNT, avoid: 'boss' as const, levelGap: 5 };
  assert.equal(huntAvoids(s, 2, 10, 10), true);
  assert.equal(huntAvoids(s, 1, 10, 10), false);
  assert.equal(huntAvoids({ ...s, avoid: 'elite' }, 1, 10, 10), true);
  assert.equal(huntAvoids({ ...s, avoid: 'none' }, 2, 10, 10), false);
  assert.equal(huntAvoids(s, 0, 16, 10), true);
  assert.equal(huntAvoids(s, 0, 15, 10), false);
  assert.equal(huntAvoids({ ...s, levelGap: 0 }, 0, 60, 10), false);
});

test('the pick skips a monster left alone', () => {
  const foes = new Foes(8);
  foes.add(3, 2, 0);
  foes.add(5, 6, 0);
  const avoid = new Uint8Array(8);
  assert.equal(huntPick(foes, 0, 0, 0, 0, 18, avoid), 3);
  avoid[3] = 1;
  assert.equal(huntPick(foes, 0, 0, 0, 0, 18, avoid), 5);
});

test('after a death and the timer are read back, and the timer runs out', () => {
  const s = parseHuntSettings(JSON.stringify({ afterDeath: 'return', timer: 60 }));
  assert.equal(s.afterDeath, 'return');
  assert.equal(s.timer, 60);
  const bad = parseHuntSettings(JSON.stringify({ afterDeath: 'fly', timer: 45 }));
  assert.equal(bad.afterDeath, DEFAULT_HUNT.afterDeath);
  assert.equal(bad.timer, DEFAULT_HUNT.timer);
  assert.equal(huntTimeUp(0, 0, 1e9), false);
  assert.equal(huntTimeUp(30, 1000, 1000 + 30 * 60_000 - 1), false);
  assert.equal(huntTimeUp(30, 1000, 1000 + 30 * 60_000), true);
});
