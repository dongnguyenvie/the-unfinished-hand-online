// `pnpm --filter web test`: the floating number of a blow (`damage-label.ts`, no DOM).
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { COMPANION_NUMBER_GAP, companionNumberDue, damageText } from '../src/features/mmo/damage-label.ts';

const soaked = (n: number): string => `Absorbed ${n}`;

test('a blow that takes life shows the life taken', () => {
  assert.equal(damageText(37, 0, soaked), '37');
  // A hit that broke through a barrier shows what got through.
  assert.equal(damageText(12, 30, soaked), '12');
});

test('a blow a barrier took whole says what it absorbed, never 0', () => {
  assert.equal(damageText(0, 40, soaked), 'Absorbed 40');
  assert.equal(damageText(0, 12.6, soaked), 'Absorbed 13');
  // The last sliver of a barrier.
  assert.equal(damageText(0, 0.2, soaked), 'Absorbed 1');
});

test('nothing taken and nothing absorbed draws no number', () => {
  assert.equal(damageText(0, 0, soaked), null);
});

test("the companion's numbers are spaced out", () => {
  assert.ok(companionNumberDue(10, -Infinity));
  assert.ok(!companionNumberDue(10, 10), 'the second blow of a sweep');
  assert.ok(!companionNumberDue(10 + COMPANION_NUMBER_GAP / 2, 10));
  assert.ok(companionNumberDue(10 + COMPANION_NUMBER_GAP, 10));
  assert.ok(companionNumberDue(1, 500), 'a new scene starts its clock again');
});
