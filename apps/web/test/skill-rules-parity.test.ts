// `pnpm --filter web test`: the sage's price and the points a branch change gives back, on the cases the sim runs too
// (`crates/sim/world/tests/skill_rules_parity.rs`). The tree of the table is made up, so shipped content can change.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { pointsBack, type BranchTables } from '../src/features/mmo/branch-rules.ts';
import { respecCost } from '../src/features/mmo/sage-rules.ts';

interface Table {
  respec: { freeBelow: number; levelSqDiv: number; level: number; cost: number }[];
  rules: { choose: number; ultimate: number; key: number };
  clusters: BranchTables['clusters'];
  branches: { basic: number; first: number }[];
  tree: Parameters<typeof pointsBack>[1];
  refunds: { name: string; level: number; ranks: [number, number][]; now: number[]; to: number[]; back: number }[];
}

const table = JSON.parse(
  readFileSync(
    new URL('../../rust-api/crates/sim/world/tests/fixtures/skill_rules_parity.json', import.meta.url),
    'utf8',
  ),
) as Table;

test('the respec price is the sim’s on every case', () => {
  for (const c of table.respec) assert.equal(respecCost(c.level, c), c.cost, `level ${c.level}`);
});

test('a branch change gives back the points the sim does on every case', () => {
  const t: BranchTables = {
    branches: table.branches.map((b) => ({ ...b, cls: 0, resource: null })),
    rules: { ...table.rules, secondSlots: 2 },
    clusters: table.clusters,
  };
  const choice = ([main = -1, second = -1]: number[]) => ({ main, second });
  for (const c of table.refunds) {
    const ranks = table.tree.map(() => 0);
    for (const [node, rank] of c.ranks) ranks[node] = rank;
    assert.equal(pointsBack(t, table.tree, ranks, choice(c.now), choice(c.to), c.level), c.back, c.name);
  }
});
