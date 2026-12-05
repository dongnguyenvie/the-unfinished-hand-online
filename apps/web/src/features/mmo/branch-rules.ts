// What a class branch choice opens, what it costs and which points a change gives back, for the skill panel. The rules
// are `rb_sim_world::rpg::branch` and `choose_branch` in `zone::systems::progression`; the server decides. Both sides
// run the refund cases of `crates/sim/world/tests/fixtures/skill_rules_parity.json`.
import type { story } from '@repo/contract';

/** The chosen branches (`BRANCHES` rows), -1 for none. */
export interface BranchChoice {
  main: number;
  second: number;
}

export const NO_CHOICE: BranchChoice = { main: -1, second: -1 };

/** The content tables the rules read. */
export interface BranchTables {
  branches: readonly story.StoryBranch[];
  rules: story.StoryBranchRules;
  clusters: readonly { key: string; req: number }[];
}

type Node = Pick<story.StoryTreeNode, 'kind' | 'id' | 'cluster' | 'requires' | 'owner'>;

export type BranchLock = { why: 'unchosen' } | { why: 'other' } | { why: 'lends' } | { why: 'level'; level: number };

/** The branches of class row `cls`, as `BRANCHES` rows; empty for a class without them. */
export const branchesOf = (t: BranchTables, cls: number): number[] =>
  t.branches.flatMap((b, row) => (b.cls === cls ? [row] : []));

/** Whether a hero of class row `cls` may choose a main branch now and has none. */
export const choiceWaits = (t: BranchTables, cls: number, level: number, now: BranchChoice): boolean =>
  now.main < 0 && level >= t.rules.choose && t.branches.some((b) => b.cls === cls);

/** Skill points the choice pays: the first rank of the main branch's basic attack. */
export const freePoints = (now: BranchChoice): number => (now.main >= 0 ? 1 : 0);

/** Why the branches keep node `n` shut, or null (the tree's own rules come on top). */
export function branchLock(t: BranchTables, n: Node, now: BranchChoice, level: number): BranchLock | null {
  if (n.owner < 0) return null;
  const cluster = t.clusters[n.cluster]?.key;
  if (n.owner === now.main) {
    const from = cluster === 'ultimate' ? t.rules.ultimate : cluster === 'key' ? t.rules.key : 0;
    return level < from ? { why: 'level', level: from } : null;
  }
  const lent = (n.kind === 'skill' || n.kind === 'enhance') && cluster !== 'ultimate';
  if (now.main < 0) {
    const b = t.branches[n.owner];
    return lent && (n.id === b?.basic || n.id === b?.first) ? null : { why: 'unchosen' };
  }
  if (n.owner !== now.second) return { why: 'other' };
  return lent ? null : { why: 'lends' };
}

/** The main branch's basic attack node: it keeps its first rank. -1 with no main. */
export function basicNode(t: BranchTables, tree: readonly Node[], now: BranchChoice): number {
  const basic = t.branches[now.main]?.basic;
  return basic === undefined ? -1 : tree.findIndex((n) => n.kind === 'skill' && n.id === basic);
}

/** The ranks after `to` is chosen: what it shuts, and what stood on that, is unlearned. */
export function settled(
  t: BranchTables,
  tree: readonly Node[],
  ranks: readonly number[],
  to: BranchChoice,
  level: number,
): number[] {
  const out = tree.map((_, i) => ranks[i] ?? 0);
  const basic = basicNode(t, tree, to);
  if (basic >= 0 && !out[basic]) out[basic] = 1;
  const above = (cluster: number): number =>
    tree.reduce((sum, n, i) => sum + (n.cluster < cluster ? (out[i] ?? 0) : 0), 0);
  let again = true;
  while (again) {
    again = false;
    for (const [i, n] of tree.entries()) {
      if (!out[i]) continue;
      const open =
        branchLock(t, n, to, level) === null &&
        (n.requires < 0 || (out[n.requires] ?? 0) > 0) &&
        above(n.cluster) >= (t.clusters[n.cluster]?.req ?? 0);
      if (open) continue;
      out[i] = 0;
      again = true;
    }
  }
  return out;
}

/** Points that going from `now` to `to` gives back. A main branch's basic has one rank that cost none. */
export function pointsBack(
  t: BranchTables,
  tree: readonly Node[],
  ranks: readonly number[],
  now: BranchChoice,
  to: BranchChoice,
  level: number,
): number {
  const free = (c: BranchChoice): number => (c.main >= 0 ? 1 : 0);
  const after = settled(t, tree, ranks, to, level);
  const less = after.reduce((sum, r, i) => sum + (ranks[i] ?? 0) - r, 0);
  return Math.max(0, less - free(now) + free(to));
}

/** Filling an empty place is free and can be done anywhere; replacing a branch needs a sage and the respec price. */
export const needsSage = (now: BranchChoice, to: BranchChoice): boolean =>
  (now.main >= 0 && now.main !== to.main) || (now.second >= 0 && now.second !== to.second);

/** `row` as the main branch. The second one stays; a second that becomes the main trades places with it. */
export const asMain = (now: BranchChoice, row: number): BranchChoice => ({
  main: row,
  second: now.second === row ? now.main : now.second,
});

export const asSecond = (now: BranchChoice, row: number): BranchChoice => ({ main: now.main, second: row });

/** The main branch alone: giving up the second one is a change like any other (the sage, the respec price). */
export const dropSecond = (now: BranchChoice): BranchChoice => ({ main: now.main, second: -1 });

/** Skills of the second branch on the bar. */
export const lentOnBar = (tree: readonly Node[], bar: readonly number[], now: BranchChoice): number =>
  now.second < 0
    ? 0
    : bar.filter((s) => tree.some((n) => n.kind === 'skill' && n.id === s && n.owner === now.second)).length;
