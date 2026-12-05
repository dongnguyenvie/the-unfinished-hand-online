// What the skill tree may do with a point, to dim and explain nodes (the server decides). Ported from procedural-rpg
// src/game/rules/tree.ts (`canAllocate`, `pointsAbove`, `pointsEarned`; MIT, THIRD_PARTY_NOTICES.md), which the sim's
// `rb_sim_world::rpg::tree` also follows.
import { story } from '@repo/contract';

import { branchLock, NO_CHOICE, type BranchChoice, type BranchLock, type BranchTables } from './branch-rules.ts';

export type TreeNode = (typeof story.SKILL_TREES)[number][number];

/** Skill points a level 1 hero starts with: `rb_sim_content::tree::START_POINTS`, which the sim counts with. */
export const START_POINTS = story.START_POINTS;

export const BRANCHES: BranchTables = {
  branches: story.BRANCHES,
  rules: story.BRANCH_RULES,
  clusters: story.CLUSTERS,
};

export const pointsEarned = (level: number, bonus: number): number => Math.max(0, level - 1) + START_POINTS + bonus;

export const pointsSpent = (tree: readonly TreeNode[], ranks: readonly number[]): number =>
  tree.reduce((sum, _, i) => sum + (ranks[i] ?? 0), 0);

/** Points in the branches above cluster `cluster` (clusters are listed top down). */
export const pointsAbove = (tree: readonly TreeNode[], ranks: readonly number[], cluster: number): number =>
  tree.reduce((sum, n, i) => sum + (n.cluster < cluster ? (ranks[i] ?? 0) : 0), 0);

export type Refusal =
  | BranchLock
  | { why: 'noPoints' }
  | { why: 'maxRank' }
  | { why: 'cluster'; needed: number }
  | { why: 'requires'; node: number }
  | { why: 'exclusive'; node: number };

/** Why a point cannot go on node `at`, or null when it can. `choice` and `level` matter to a class with branches. */
export function refusal(
  tree: readonly TreeNode[],
  ranks: readonly number[],
  at: number,
  left: number,
  choice: BranchChoice = NO_CHOICE,
  level = 1,
): Refusal | null {
  const n = tree[at];
  if (!n) return { why: 'maxRank' };
  if ((ranks[at] ?? 0) >= n.max) return { why: 'maxRank' };
  const shut = branchLock(BRANCHES, n, choice, level);
  if (shut) return shut;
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

/** Each skill rank above 1 adds this share of the base to its damage coefficients (`PASSIVE_RANK_STEP` in
 *  `rb_sim_world::rpg::tree`). */
export const RANK_STEP = 0.1;

/** The params a skill's rank scales (`is_rank_scaled_param` in `rb_sim_world::rpg::build`). */
export const rankScaled = (key: string): boolean =>
  key.startsWith('coef') || key === 'zoneCoef' || key === 'explodeCoef';

/** A skill's params at tree rank `rank` (1 and up): the rank-scaled ones grow by `RANK_STEP` of the base per rank.
 *  Gear that adds ranks or changes params is not counted (the server's build is). */
export function paramsAtRank(params: Readonly<Record<string, number>>, rank: number): Record<string, number> {
  const grow = 1 + RANK_STEP * Math.max(0, rank - 1);
  const out: Record<string, number> = {};
  for (const [k, v] of Object.entries(params)) out[k] = rankScaled(k) ? v * grow : v;
  return out;
}
