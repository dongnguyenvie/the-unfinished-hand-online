// `pnpm --filter web test:words`: the Glossator's page as the client keeps it (issue 288): which Word a Word blast
// sets off, and what an evade or a death during a wind-up leaves.
import assert from 'node:assert/strict';
import { test } from 'node:test';

import { INK_ELEMENT, type Word, WordPage } from '../src/features/mmo/word-page.ts';

const NIGHT = 0;
const RED = 1;

/** Puts a Word in slot `slot`, written at `from`. */
function put(page: WordPage, slot: number, x: number, ink: number, from: number, step = false): Word {
  const w = page.words[slot] as Word;
  Object.assign(w, { used: true, x, z: 0, ink, step, from, until: from + 20, reads: 0, keep: false });
  return w;
}

const down = (page: WordPage): number[] => page.words.filter((w) => w.used).map((w) => w.x);

test('a Word blast takes the nearest read Word of its ink', () => {
  const page = new WordPage();
  put(page, 0, 0, NIGHT, 0).reads = 1;
  put(page, 1, 1, NIGHT, 0).reads = 1;
  put(page, 2, 1.1, RED, 0).reads = 1;
  assert.equal(page.setOff(1.2, 0, INK_ELEMENT[NIGHT], 1)?.x, 1);
  assert.deepEqual(down(page), [0, 1.1]);
  assert.equal(page.setOff(9, 0, INK_ELEMENT[NIGHT], 1), null, 'none that near');
});

test('a cast cut short before its release writes nothing and gives back the Word it displaced', () => {
  const page = new WordPage();
  put(page, 0, 3, NIGHT, 0);
  page.begin(10.3);
  put(page, 0, 7, RED, 10.3);
  page.cutShort(10.1);
  assert.deepEqual(down(page), [3]);
});

test('a reading cut short leaves the page unread', () => {
  const page = new WordPage();
  const w = put(page, 0, 3, NIGHT, 0);
  page.begin(10.3);
  w.reads = 1;
  w.until = 14.3;
  page.cutShort(10.1);
  assert.equal(w.reads, 0);
  assert.equal(w.until, 20);
});

test('an evade after the release changes nothing', () => {
  const page = new WordPage();
  page.begin(10.3);
  put(page, 0, 7, RED, 10.3);
  page.cutShort(10.3);
  assert.deepEqual(down(page), [7]);
});

test('a Word set off during a wind-up stays gone, and one not yet written is never set off', () => {
  const page = new WordPage();
  put(page, 0, 3, NIGHT, 0, true);
  page.begin(10.3);
  put(page, 1, 3.2, NIGHT, 10.3, true);
  assert.equal(page.setOff(3.2, 0, INK_ELEMENT[NIGHT], 10.1)?.x, 3);
  page.cutShort(10.2);
  assert.deepEqual(down(page), []);
});
