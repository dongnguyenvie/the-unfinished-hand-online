// `pnpm --filter web test:drops`: the timer rule of the drop labels (issue 303) in `drop-visibility.ts`, which has
// no DOM, renderer or i18n import. The settings' choice is driven through the real Settings panel by `pnpm e2e
// drop-labels`.
import assert from 'node:assert/strict';
import { test } from 'node:test';

import { DropGroups } from '../src/features/mmo/drop-groups.ts';
import { DropTimes, FADE, labelFading, labelShown, SHOW_FOR } from '../src/features/mmo/drop-visibility.ts';

const AUTO = 'auto';
const ALWAYS = 'always';
const HOLD = 'hold';

/** The latest first-seen time over the drops pushed to `g` (as `DropLabels.foldTimes` does). */
function latestOf(t: DropTimes, g: DropGroups): number {
  let latest = -1;
  for (let i = 0; i < g.pushedCount; i++) latest = t.latest(g.slotAt(i), latest);
  return latest;
}

test('a label shows by itself for SHOW_FOR after its drop was seen, then fades over FADE', () => {
  const t = new DropTimes(4);
  t.see(1, 100);
  const until = DropTimes.until(t.latest(1, -1));
  assert.equal(until, 100 + SHOW_FOR);
  assert.equal(SHOW_FOR >= 5 && SHOW_FOR <= 10, true, "SHOW_FOR is in the issue's 5 to 10 s band");
  assert.equal(labelShown(until, 100, false, AUTO), true);
  assert.equal(labelShown(until, until - 0.001, false, AUTO), true);
  assert.equal(labelShown(until, until, false, AUTO), false, 'the showing ends at until');
  assert.equal(labelFading(until, until - 0.001), false, 'not fading while shown');
  assert.equal(labelFading(until, until), true);
  assert.equal(labelFading(until, until + FADE / 2), true);
  assert.equal(labelFading(until, until + FADE), false, 'the fade is over');
});

test('a drop seen again keeps its first time; a forgotten slot starts again', () => {
  const t = new DropTimes(4);
  assert.equal(t.latest(0, -1), -1, 'never seen');
  t.see(0, 10);
  t.see(0, 50);
  assert.equal(t.latest(0, -1), 10);
  t.forget(0);
  assert.equal(t.latest(0, -1), -1);
  t.see(0, 90);
  assert.equal(t.latest(0, -1), 90);
});

test("a drop that joins a group later starts the group's time again", () => {
  const t = new DropTimes(4);
  const g = new DropGroups(8);
  const first = 100;
  const late = first + SHOW_FOR - 1;
  t.see(0, first);
  t.see(1, first);
  g.push(0, 3, 0, 1, 0, 0, 0.5, 0.5);
  g.push(1, 3, 0, 1, 0.5, 0, 0.5, 0.5);
  assert.equal(g.gather(), 1);
  let until = DropTimes.until(latestOf(t, g));
  assert.equal(labelShown(until, first + SHOW_FOR - 0.5, false, AUTO), true);
  assert.equal(labelShown(until, first + SHOW_FOR + 0.5, false, AUTO), false);
  // The third tonic lands a moment before the pack's time is up.
  t.see(2, late);
  g.reset();
  g.push(0, 3, 0, 1, 0, 0, 0.5, 0.5);
  g.push(1, 3, 0, 1, 0.5, 0, 0.5, 0.5);
  g.push(2, 3, 0, 1, 1, 0, 0.5, 0.5);
  assert.equal(g.gather(), 1, 'still one pack');
  until = DropTimes.until(latestOf(t, g));
  assert.equal(labelShown(until, first + SHOW_FOR + 0.5, false, AUTO), true, 'the pack shows again');
  assert.equal(labelShown(until, late + SHOW_FOR + 0.5, false, AUTO), false);
});

test('asking for labels (the key, the touch row, a hover) shows a hidden label and keeps a shown one', () => {
  const until = 50;
  assert.equal(labelShown(until, 49, true, AUTO), true);
  assert.equal(labelShown(until, 500, true, AUTO), true);
  assert.equal(labelShown(until, 500, false, AUTO), false);
});

test('Always keeps every label on; Hold shows one only while asked', () => {
  const until = 50;
  assert.equal(labelShown(until, 10_000, false, ALWAYS), true);
  assert.equal(labelShown(until, 10, false, HOLD), false, 'not even in the first seconds');
  assert.equal(labelShown(until, 10, true, HOLD), true);
  assert.equal(labelShown(until, 10_000, true, HOLD), true);
});
