// `pnpm --filter web test`: the auto hunt's picks (`auto-hunt.ts`).
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { HUNT_RADIUS, huntKeeps, huntPick } from '../src/features/mmo/auto-hunt.ts';
import { Foes } from '../src/features/mmo/target-pick.ts';

const foes = (...at: [number, number, number][]): Foes => {
  const f = new Foes(8);
  for (const [s, x, z] of at) f.add(s, x, z);
  return f;
};

test('the nearest to the hero among those near the spot', () => {
  const f = foes([1, 10, 0], [2, 4, 0], [3, 30, 0]);
  assert.equal(huntPick(f, 0, 0, 0, 0, HUNT_RADIUS), 2);
  // The hero walked off towards 3, but 3 is beyond the spot's radius.
  assert.equal(huntPick(f, 29, 0, 0, 0, HUNT_RADIUS), 1);
});

test('none near the spot: none', () => {
  assert.equal(huntPick(foes([1, 40, 0]), 0, 0, 0, 0, HUNT_RADIUS), -1);
  assert.equal(huntPick(foes(), 0, 0, 0, 0, HUNT_RADIUS), -1);
});

test('a target is kept while it is a live monster near the spot', () => {
  const f = foes([1, HUNT_RADIUS + 2, 0], [2, HUNT_RADIUS + 5, 0]);
  assert.equal(huntKeeps(f, 1, 0, 0, HUNT_RADIUS), true);
  assert.equal(huntKeeps(f, 2, 0, 0, HUNT_RADIUS), false);
  assert.equal(huntKeeps(f, 7, 0, 0, HUNT_RADIUS), false);
  assert.equal(huntKeeps(f, -1, 0, 0, HUNT_RADIUS), false);
});
