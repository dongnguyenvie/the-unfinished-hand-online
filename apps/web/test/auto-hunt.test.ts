// `pnpm --filter web test`: the auto hunt's picks (`auto-hunt.ts`).
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { HUNT_RADIUS, HuntLoot, huntKeeps, huntPick, xpPerHour } from '../src/features/mmo/auto-hunt.ts';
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

/** One drop seen with the hero and the spot at the origin, a radius of 18, magic and better kept, a magnet of 4. */
function see(l: HuntLoot, slot: number, id: number, x: number, z: number, kind: number, cls = 1): void {
  l.see(slot, id, x, z, kind, cls, 0, 0, 0, 0, HUNT_RADIUS, 1, 4);
}

test('the hunt goes for the nearest drop worth it', () => {
  const l = new HuntLoot();
  l.reset();
  see(l, 1, 11, 10, 0, 0); // gold, outside the magnet
  see(l, 2, 12, 6, 0, 1); // magic gear, nearer
  see(l, 3, 13, 5, 0, 1, 0); // common gear: the filter hides it
  see(l, 4, 14, 2, 0, 0); // gold in the magnet: on its way in
  see(l, 5, 15, 30, 0, 1); // past the radius
  see(l, 6, 0, 1, 0, 1); // no info yet
  assert.equal(l.slot, 2);
  assert.equal(l.id, 12);
  assert.equal(l.item, true);
});

test('a full bag leaves gear, a drop given up on is left', () => {
  const l = new HuntLoot();
  l.reset();
  l.bagFull = true;
  see(l, 2, 12, 6, 0, 1);
  assert.equal(l.slot, -1);
  see(l, 1, 11, 10, 0, 0);
  assert.equal(l.id, 11);
  l.skip(11);
  l.begin();
  see(l, 1, 11, 10, 0, 0);
  assert.equal(l.slot, -1);
  l.reset();
  see(l, 2, 12, 6, 0, 1);
  assert.equal(l.slot, 2);
});

test('experience an hour waits for half a minute', () => {
  assert.equal(xpPerHour(500, 10_000), 0);
  assert.equal(xpPerHour(500, 60_000), 30_000);
});
