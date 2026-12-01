// `pnpm --filter web test`: the sage's price and the panel rows in `sage-rules.ts`, against the server's `respec_cost`
// (progression.rs: free below `free_below_level`, then level² / `level_sq_div`, at least 1).
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { resetRow, respecCost, skillsBack } from '../src/features/mmo/sage-rules.ts';

const RULES = { freeBelow: 20, levelSqDiv: 10 };

test('free below the free level, level² / div from it', () => {
  assert.equal(respecCost(1, RULES), 0);
  assert.equal(respecCost(19, RULES), 0);
  assert.equal(respecCost(20, RULES), 40);
  assert.equal(respecCost(31, RULES), 96);
  assert.equal(respecCost(99, RULES), 980);
});

test('never below 1 gold once it costs, and a zero divisor does not divide by zero', () => {
  assert.equal(respecCost(5, { freeBelow: 1, levelSqDiv: 1000 }), 1);
  assert.equal(respecCost(10, { freeBelow: 1, levelSqDiv: 0 }), 100);
});

test("a reset gives back the points beyond the class's two starting skills", () => {
  assert.equal(skillsBack(2, 2), 0);
  assert.equal(skillsBack(14, 2), 12);
  assert.equal(skillsBack(0, 2), 0);
});

test('a row is off with nothing to take back, then with too little gold', () => {
  assert.equal(resetRow('skills', 0, 96, 1000).off, 'none');
  assert.equal(resetRow('skills', 0, 0, 0).off, 'none');
  assert.equal(resetRow('stats', 24, 96, 95).off, 'gold');
  assert.equal(resetRow('stats', 24, 96, 96).off, null);
  assert.equal(resetRow('mastery', 3, 0, 0).off, null);
});
