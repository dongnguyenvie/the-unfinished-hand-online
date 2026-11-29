// What the skill tree may do with a point, to dim and explain nodes (the server decides). Ported from procedural-rpg
// src/game/rules/tree.ts (`canAllocate`, `pointsAbove`, `pointsEarned`; MIT, THIRD_PARTY_NOTICES.md), which the sim's
// `rb_sim_world::rpg::tree` also follows.
import { story } from '@repo/contract';

export type TreeNode = (typeof story.SKILL_TREES)[number][number];

const START_POINTS = 2;

export const pointsEarned = (level: number, bonus: number): number => Math.max(0, level - 1) + START_POINTS + bonus;

export const pointsSpent = (tree: readonly TreeNode[], ranks: readonly number[]): number =>
  tree.reduce((sum, _, i) => sum + (ranks[i] ?? 0), 0);

/** Points in the branches above cluster `cluster` (clusters are listed top down). */
export const pointsAbove = (tree: readonly TreeNode[], ranks: readonly number[], cluster: number): number =>
  tree.reduce((sum, n, i) => sum + (n.cluster < cluster ? (ranks[i] ?? 0) : 0), 0);

export type Refusal =
  | { why: 'noPoints' }
  | { why: 'maxRank' }
  | { why: 'cluster'; needed: number }
  | { why: 'requires'; node: number }
  | { why: 'exclusive'; node: number };

/** Why a point cannot go on node `at`, or null when it can. */
export function refusal(tree: readonly TreeNode[], ranks: readonly number[], at: number, left: number): Refusal | null {
  const n = tree[at];
  if (!n) return { why: 'maxRank' };
  if ((ranks[at] ?? 0) >= n.max) return { why: 'maxRank' };
  const req = story.CLUSTERS[n.cluster]?.req ?? 0;
  const above = pointsAbove(tree, ranks, n.cluster);
  if (above < req) return { why: 'cluster', needed: req - above };
  if (n.requires >= 0 && (ranks[n.requires] ?? 0) < 1) return { why: 'requires', node: n.requires };
  if (n.group >= 0) {
    const other = tree.findIndex((o, i) => i !== at && o.group === n.group && (ranks[i] ?? 0) > 0);
    if (other >= 0) return { why: 'exclusive', node: other };
  }
  if (left <= 0) return { why: 'noPoints' };
  return null;
}
