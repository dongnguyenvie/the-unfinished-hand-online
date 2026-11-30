// `pnpm --filter web test:drops`: the grouping of drop labels (issue 238) in `drop-groups.ts`, which has no DOM.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { DropGroups, KIND_ITEM, LOOT_MAGNET, MERGE_DIST } from '../src/features/mmo/drop-groups.ts';

interface Row {
  slot: number;
  kind: number;
  def: number;
  amount: number;
  n: number;
}

/** Groups the drops at `(x, z)`: one row per group, in order. */
function label(...drops: [kind: number, def: number, amount: number, x: number, z: number][]): Row[] {
  const g = new DropGroups(64);
  drops.forEach(([kind, def, amount, x, z], slot) => {
    assert.ok(g.push(slot, kind, def, amount, x, z, x / 100, z / 100));
  });
  const out: Row[] = [];
  const one = { slot: 0, kind: 0, amount: 0, n: 0, sx: 0, sy: 0 };
  for (let i = 0; i < g.gather(); i++) out.push({ ...g.group(i, one) });
  return out;
}

const TONIC = 3;
const GOLD = 0;
const MATERIAL = 2;

test('six tonics in a pack share one label that counts them', () => {
  const drops = Array.from({ length: 6 }, (_, i): [number, number, number, number, number] => [
    TONIC,
    0,
    1,
    i * 0.8,
    0,
  ]);
  assert.deepEqual(label(...drops), [{ slot: 0, kind: TONIC, amount: 6, n: 6, sx: 0, sy: 0 }]);
});

test('drops of one kind farther apart than MERGE_DIST keep their own labels', () => {
  const far = MERGE_DIST + 0.1;
  assert.equal(label([TONIC, 0, 1, 0, 0], [TONIC, 0, 1, far, 0]).length, 2);
  assert.equal(label([TONIC, 0, 1, 0, 0], [TONIC, 0, 1, 0, far]).length, 2);
});

test('gold sums its amounts; materials group per material', () => {
  const rows = label(
    [GOLD, 0, 30, 0, 0],
    [GOLD, 0, 12, 1, 0],
    [MATERIAL, 4, 2, 0, 0],
    [MATERIAL, 4, 3, 1, 1],
    [MATERIAL, 5, 1, 0, 1],
  );
  assert.deepEqual(
    rows.map(({ kind, amount, n }) => [kind, amount, n]),
    [
      [GOLD, 42, 2],
      [MATERIAL, 5, 2],
      [MATERIAL, 1, 1],
    ],
  );
  assert.deepEqual(
    rows.map((r) => r.slot),
    [0, 2, 4],
    'the first drop of each group carries the label',
  );
});

test('kinds never mix, and a gear item always has its own label', () => {
  const rows = label(
    [TONIC, 0, 1, 0, 0],
    [GOLD, 0, 5, 0.5, 0],
    [MATERIAL, 0, 1, 0.5, 0],
    [KIND_ITEM, 7, 1, 0.5, 0],
    [KIND_ITEM, 7, 1, 0.6, 0],
  );
  assert.equal(rows.length, 5);
});

test('the magnet radius mirrors the Rust MAGNET of zone/systems/loot.rs', () => {
  assert.equal(LOOT_MAGNET, 4);
});

test('a frame forgets the last one, and stops at its capacity', () => {
  const g = new DropGroups(3);
  assert.ok(g.push(10, TONIC, 0, 1, 0, 0, 0, 0));
  assert.equal(g.gather(), 1);
  g.reset();
  assert.equal(g.gather(), 0);
  assert.ok(
    g.push(1, TONIC, 0, 1, 0, 0, 0, 0) && g.push(2, TONIC, 0, 1, 1, 0, 0, 0) && g.push(3, TONIC, 0, 1, 9, 0, 0, 0),
  );
  assert.equal(g.push(4, TONIC, 0, 1, 20, 0, 0, 0), false);
  assert.equal(g.gather(), 2);
});
