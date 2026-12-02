// `pnpm --filter web test:npc`: which person the interact prompt names (`npc-pick.ts`, no DOM).
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { pickNpc, type Talkable } from '../src/features/mmo/npc-pick.ts';

/** Content ids: 0 and 1 have a quest for this player, 2 and 3 have none, 4 is a companion. */
const MARKS = [1, 2, 0, 0, 0];
const skip = (def: number): boolean => def === 4;

/** People standing `at[i] = [x, z]`, slot `i + 10`, content id `def[i]`. The hero is at the origin. */
const folk = (rows: [def: number, x: number, z: number][]): Talkable[] =>
  rows.map(([def, x, z], i) => ({ slot: i + 10, def, x, z }));

const pick = (npcs: Talkable[], keep = -1, hx = 0, hz = 0): number =>
  pickNpc(hx, hz, npcs, npcs.length, MARKS, skip, keep);

test('nobody in reach: no one', () => {
  assert.equal(pick([]), -1);
  assert.equal(pick(folk([[2, 4.2, 0]])), -1);
  assert.equal(pick(folk([[2, 3.8, 0]])), -1);
});

test('a lone person in reach is named, with a quest or without', () => {
  assert.equal(pick(folk([[2, 3, 0]])), 0);
  assert.equal(pick(folk([[0, 0, 3.5]])), 0);
});

test('the one with a quest comes before the nearer one with none', () => {
  assert.equal(
    pick(
      folk([
        [2, 2, 0],
        [0, 3, 0],
      ]),
    ),
    1,
  );
  assert.equal(
    pick(
      folk([
        [0, 3, 0],
        [2, 2, 0],
      ]),
    ),
    0,
  );
});

test('between two with a quest, the nearer', () => {
  assert.equal(
    pick(
      folk([
        [0, 3, 0],
        [1, 2.5, 0],
      ]),
    ),
    1,
  );
});

test('between two with none, the nearer', () => {
  assert.equal(
    pick(
      folk([
        [2, 3, 0],
        [3, 2, 0],
      ]),
    ),
    1,
  );
});

test('right beside someone with no quest, and the quest person clearly farther: the near one keeps it', () => {
  assert.equal(
    pick(
      folk([
        [2, 1, 0],
        [0, 3.6, 0],
      ]),
    ),
    0,
  );
  assert.equal(
    pick(
      folk([
        [0, 3.6, 0],
        [2, 1.4, 0],
      ]),
    ),
    1,
  );
});

test('no exception when the one with none is not right beside, or the quest person is not clearly farther', () => {
  // 2 u away is no longer "right beside".
  assert.equal(
    pick(
      folk([
        [2, 2, 0],
        [0, 3.7, 0],
      ]),
    ),
    1,
  );
  // Right beside, but the quest person is only a step farther.
  assert.equal(
    pick(
      folk([
        [2, 1, 0],
        [0, 2.2, 0],
      ]),
    ),
    1,
  );
  assert.equal(
    pick(
      folk([
        [2, 1.4, 0],
        [0, 2.8, 0],
      ]),
    ),
    1,
  );
});

test('a companion is never named, not even beside the hero, and it does not hide the others', () => {
  assert.equal(pick(folk([[4, 0.5, 0]])), -1);
  assert.equal(
    pick(
      folk([
        [4, 0.5, 0],
        [2, 3, 0],
      ]),
    ),
    1,
  );
  assert.equal(
    pick(
      folk([
        [4, 0.5, 0],
        [0, 3, 0],
        [2, 1, 0],
      ]),
    ),
    2,
  );
});

test('a figure that is no NPC is left out', () => {
  assert.equal(
    pick(
      folk([
        [-1, 0.5, 0],
        [2, 3, 0],
      ]),
    ),
    1,
  );
});

test('the one named holds a little longer in reach', () => {
  const edge = folk([[2, 3.85, 0]]);
  assert.equal(pick(edge), -1);
  assert.equal(pick(edge, 10), 0);
  assert.equal(pick(folk([[2, 3.95, 0]]), 10), -1);
});

test('two people about as near do not swap while the hero stands still', () => {
  // Two with a quest at 2.9 and 2.8: the nearer is named, then it stays named when the other edges ahead.
  const a = folk([
    [0, 2.9, 0],
    [1, 2.8, 0],
  ]);
  assert.equal(pick(a), 1);
  const b = folk([
    [0, 2.7, 0],
    [1, 2.8, 0],
  ]);
  assert.equal(pick(b), 0);
  assert.equal(pick(b, 11), 1);
  assert.equal(
    pick(
      folk([
        [0, 2.0, 0],
        [1, 2.8, 0],
      ]),
      11,
    ),
    0,
  );
});

test('the exception does not flicker on its boundary', () => {
  // The shopkeeper stands at 1.45 or 1.55 (a step of the hero), the quest person at 3.6, named last frame or not.
  const keeper = (x: number): Talkable[] =>
    folk([
      [2, x, 0],
      [0, 3.6, 0],
    ]);
  assert.equal(pick(keeper(1.45)), 0);
  assert.equal(pick(keeper(1.55)), 1);
  // Once named, each holds across the boundary.
  assert.equal(pick(keeper(1.55), 10), 0);
  assert.equal(pick(keeper(1.45), 11), 1);
});

test('the hero stands anywhere, not at the origin', () => {
  assert.equal(
    pick(
      folk([
        [2, 12, 5],
        [0, 13.5, 5],
      ]),
      -1,
      10,
      5,
    ),
    1,
  );
  assert.equal(
    pick(
      folk([
        [2, 11, 5],
        [0, 13.6, 5],
      ]),
      -1,
      10,
      5,
    ),
    0,
  );
});
