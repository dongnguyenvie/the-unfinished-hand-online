// `pnpm --filter web test:targets`: which monster an action fights (`target-pick.ts`, no DOM).
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { Foes, keepOrPick, PICK_RANGE_DEFAULT, pvpLevels } from '../src/features/mmo/target-pick.ts';

/** The hero stands at the origin; slot `i` stands `at[i]` along x. `unseen` are off the screen. */
function foes(at: Record<number, number>, unseen: number[] = []): Foes {
  const f = new Foes(8);
  for (const [slot, x] of Object.entries(at)) f.add(Number(slot), x, 0);
  f.markSeen((x) => !unseen.some((slot) => at[slot] === x));
  return f;
}

/** An action picking within `PICK_RANGE_DEFAULT` with a skill of range `reach`. */
const pick = (f: Foes, keep: number, touch = false, reach = 1.7): number =>
  keepOrPick(f, 0, 0, PICK_RANGE_DEFAULT, reach, keep, touch);

test('a kept target past the leash gives way to a near one', () => {
  assert.equal(pick(foes({ 1: 30, 2: 8 }), 1), 2);
  assert.equal(pick(foes({ 1: 13, 2: 8 }), 1, true), 2);
});

test('a kept target past the reach gives way to a foe within it', () => {
  assert.equal(pick(foes({ 1: 6, 2: 1.5 }), 1), 2);
});

test('a near kept target is kept', () => {
  // In reach, with a nearer one beside it.
  assert.equal(pick(foes({ 1: 2.5, 2: 1 }), 1), 1);
  // Out of reach, inside the leash, with no other in reach.
  assert.equal(pick(foes({ 1: 13, 2: 8 }), 1), 1);
  assert.equal(pick(foes({ 1: 11, 2: 8 }), 1, true), 1);
});

test('past the leash with no other in range the old target is kept', () => {
  assert.equal(pick(foes({ 1: 30, 2: 20 }), 1), 1);
  assert.equal(pick(foes({ 1: 30 }), 1, true), 1);
});

test('touch ignores a monster off the screen', () => {
  assert.equal(pick(foes({ 1: 2, 2: 6 }, [1]), -1, true), 2);
  assert.equal(pick(foes({ 1: 2 }, [1]), -1, true), -1);
  // A kept one off the screen is not held, even near enough.
  assert.equal(pick(foes({ 1: 5, 2: 7 }, [1]), 1, true), 2);
  // Desktop picks it all the same.
  assert.equal(pick(foes({ 1: 2, 2: 6 }, [1]), -1), 1);
});

test('touch picks within a shorter range', () => {
  assert.equal(pick(foes({ 1: 10 }), -1, true), -1);
  assert.equal(pick(foes({ 1: 10 }), -1), 1);
});

test('a tapped target within the skill reach is not stolen', () => {
  assert.equal(pick(foes({ 1: 8, 2: 1 }), 1, false, 12), 1);
  assert.equal(pick(foes({ 1: 8, 2: 1 }), 1, true, 12), 1);
  // Once far, the leash applies however long the reach.
  assert.equal(pick(foes({ 1: 15, 2: 1 }), 1, false, 22), 2);
  assert.equal(pick(foes({ 1: 10, 2: 1 }), 1, true, 12), 2);
});

test('no current target, or one gone from view, picks the nearest', () => {
  assert.equal(pick(foes({ 1: 7, 2: 4 }), -1), 2);
  assert.equal(pick(foes({ 2: 4 }), 9), 2);
  assert.equal(pick(foes({}), 9), -1);
});

test('open PvP takes level 20 on both sides', () => {
  assert.equal(pvpLevels(20, 20), true);
  assert.equal(pvpLevels(60, 19), false);
  assert.equal(pvpLevels(19, 60), false);
});
