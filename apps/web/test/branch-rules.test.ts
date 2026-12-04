// `pnpm --filter web test`: the branch choice in `branch-rules.ts`, against the sim's `rpg::branch` (its own tests are
// `crates/sim/world/tests/branches.rs`). Class 0 has the branches 0 to 2.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  asMain,
  branchLock,
  choiceWaits,
  dropSecond,
  lentOnBar,
  needsSage,
  pointsBack,
  settled,
  type BranchTables,
} from '../src/features/mmo/branch-rules.ts';

const T: BranchTables = {
  branches: [0, 1, 2].map((b) => ({ cls: 0, basic: 10 * (b + 1), first: 10 * (b + 1) + 1, resource: null })),
  rules: { choose: 15, ultimate: 30, key: 40, secondSlots: 2 },
  clusters: [
    { key: 'basic', req: 0 },
    { key: 'core', req: 1 },
    { key: 'mastery', req: 3 },
    { key: 'ultimate', req: 3 },
    { key: 'key', req: 3 },
  ],
};
const node = (
  kind: 'skill' | 'enhance' | 'upgrade' | 'passive' | 'key',
  id: number,
  cluster: number,
  owner: number,
) => ({
  kind,
  id,
  cluster,
  owner,
  requires: -1,
});
const TREE = [
  node('skill', 1, 0, -1),
  node('skill', 10, 0, 0),
  node('skill', 11, 1, 0),
  { ...node('upgrade', 11, 1, 0), requires: 2 },
  node('skill', 12, 1, 0),
  node('skill', 20, 0, 1),
  node('skill', 21, 1, 1),
  node('passive', 0, 2, 1),
  node('skill', 13, 3, 0),
  node('key', 0, 4, 0),
  node('passive', 1, 2, -1),
];
const NONE = { main: -1, second: -1 };
const why = (at: number, now: typeof NONE, level: number) => {
  const n = TREE[at];
  return n ? (branchLock(T, n, now, level)?.why ?? null) : 'missing';
};

test('before the choice: the trunk, and each basic and first skill without its upgrades', () => {
  assert.deepEqual(
    TREE.map((_, i) => why(i, NONE, 14)),
    [null, null, null, 'unchosen', 'unchosen', null, null, 'unchosen', 'unchosen', 'unchosen', null],
  );
});

test('the main branch opens whole, its ultimate and key passive by level; the second lends skills', () => {
  const now = { main: 0, second: 1 };
  assert.equal(why(4, now, 15), null);
  assert.equal(why(8, now, 29), 'level');
  assert.equal(why(8, now, 30), null);
  assert.equal(why(9, now, 39), 'level');
  assert.equal(why(6, now, 15), null);
  assert.equal(why(7, now, 50), 'lends');
  assert.equal(why(6, { main: 0, second: 2 }, 50), 'other');
});

test('a choice gives back what it shuts and what stood on that, and pays the basic', () => {
  const ranks = [1, 0, 0, 0, 0, 1, 2, 0, 0, 0, 1];
  // Branch 0: the three points of branch 1 come back, and the trunk passive whose gate they held.
  assert.deepEqual(settled(T, TREE, ranks, { main: 0, second: -1 }, 15), [1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
  // The rank of branch 1's basic cost nothing while that was the main one, so it is no point that comes back.
  const now = { main: 1, second: -1 };
  assert.equal(pointsBack(T, TREE, ranks, now, { main: 0, second: -1 }, 15), 3);
  assert.equal(pointsBack(T, TREE, ranks, now, now, 15), 0);
  assert.equal(pointsBack(T, TREE, [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], NONE, { main: 0, second: -1 }, 15), 0);
});

test('an empty place is free to fill, a taken one needs the sage, and main and second trade places', () => {
  assert.equal(choiceWaits(T, 0, 14, NONE), false);
  assert.equal(choiceWaits(T, 0, 15, NONE), true);
  assert.equal(choiceWaits(T, 1, 15, NONE), false);
  assert.equal(needsSage(NONE, { main: 0, second: -1 }), false);
  assert.equal(needsSage({ main: 0, second: -1 }, { main: 0, second: 2 }), false);
  assert.equal(needsSage({ main: 0, second: 1 }, { main: 0, second: 2 }), true);
  assert.deepEqual(asMain({ main: 0, second: 1 }, 1), { main: 1, second: 0 });
  assert.deepEqual(asMain({ main: 0, second: 1 }, 2), { main: 2, second: 1 });
  assert.equal(lentOnBar(TREE, [1, 20, 21, -1], { main: 0, second: 1 }), 2);
});

test('giving up the second branch needs the sage and gives back its lent points', () => {
  const now = { main: 0, second: 1 };
  assert.deepEqual(dropSecond(now), { main: 0, second: -1 });
  assert.equal(needsSage(now, dropSecond(now)), true);
  // The main branch's basic and two points lent by branch 1 (its basic and first skill).
  const ranks = [1, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0];
  assert.equal(pointsBack(T, TREE, ranks, now, dropSecond(now), 50), 2);
});
