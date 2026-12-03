// What a skill's learned enhancement and upgrade make of its numbers, for the tree's before/after lines and the
// bar's cost. The server's build (`rb_sim_world::rpg::build`) is the truth; gear is not counted here.
import { story } from '@repo/contract';

import { PCT_PARAMS } from '../../shared/skill-params';
import { paramsAtRank, type TreeNode } from './skill-rules';

type StorySkillChange = story.StorySkillChange;

const OPS = ['set', 'add', 'mul'] as const;

/** The effects of an enhancement or upgrade node; none for the other kinds. */
export function nodeChanges(n: TreeNode): readonly StorySkillChange[] {
  if (n.kind === 'enhance') return story.SKILLS[n.id]?.enhance ?? [];
  if (n.kind === 'upgrade') return story.SKILLS[n.id]?.upgrades[n.branch] ?? [];
  return [];
}

/** `base` under `changes`, applied as the build does: every `set`, then every `add`, then every `mul`. */
export function applyChanges(
  base: Readonly<Record<string, number>>,
  changes: readonly StorySkillChange[],
): Record<string, number> {
  const out: Record<string, number> = { ...base };
  for (const op of OPS) {
    for (const c of changes) {
      if (c.kind !== 'param' || c.op !== op) continue;
      const cur = out[c.key] ?? (op === 'mul' ? 1 : 0);
      out[c.key] = op === 'set' ? c.value : op === 'add' ? cur + c.value : cur * c.value;
    }
  }
  return out;
}

/** The changes of `skill`'s learned enhancement and upgrade nodes that `keep` allows. */
function learnedChanges(
  tree: readonly TreeNode[],
  ranks: readonly number[],
  skill: number,
  keep: (n: TreeNode) => boolean,
): StorySkillChange[] {
  return tree.flatMap((n, i) => (n.id === skill && (ranks[i] ?? 0) > 0 && keep(n) ? nodeChanges(n) : []));
}

/** `skill`'s params with its learned enhancement and upgrade. */
export function learnedParams(
  tree: readonly TreeNode[],
  ranks: readonly number[],
  skill: number,
): Record<string, number> {
  return applyChanges(
    story.SKILLS[skill]?.params ?? {},
    learnedChanges(tree, ranks, skill, () => true),
  );
}

/** What a cast of `skill` asks of the resource, with its learned nodes: the `cost` it pays and the least that must be
 *  there (`minUnit`, a fill's spender); the server checks both (`resource::affordable`). */
export function learnedNeeds(
  tree: readonly TreeNode[],
  ranks: readonly number[],
  skill: number,
): { cost: number; min: number } {
  const params = learnedParams(tree, ranks, skill);
  const whole = (key: string): number => Math.max(0, Math.round(params[key] ?? 0));
  return { cost: whole('cost'), min: whole('minUnit') };
}

/** A skill's params without and with node `at` (an enhancement or upgrade), the other learned nodes kept. The other
 *  upgrade of the same skill is left out of both: only one of the two can be held. */
export function paramsAround(
  tree: readonly TreeNode[],
  ranks: readonly number[],
  at: number,
): { before: Record<string, number>; after: Record<string, number> } | null {
  const node = tree[at];
  if (!node || (node.kind !== 'enhance' && node.kind !== 'upgrade')) return null;
  const base = story.SKILLS[node.id]?.params ?? {};
  const rank = tree.reduce((r, n, i) => (n.kind === 'skill' && n.id === node.id ? (ranks[i] ?? 0) : r), 0);
  const others = learnedChanges(
    tree,
    ranks,
    node.id,
    (n) => n !== node && !(node.kind === 'upgrade' && n.kind === 'upgrade'),
  );
  return {
    before: paramsAtRank(applyChanges(base, others), rank),
    after: paramsAtRank(applyChanges(base, [...others, ...nodeChanges(node)]), rank),
  };
}

/** How a param's value reads: a percent, seconds, metres, degrees of arc, an angle held in radians, a yes/no switch
 *  or a plain number. */
export type ParamUnit = 'pct' | 'seconds' | 'metres' | 'degrees' | 'radians' | 'flag' | 'count';

const MORE_PCT = new Set([
  'bounceMult',
  'forkMult',
  'stillMore',
  'stillLess',
  'rodCrit',
  'heatMore',
  'sameElementLess',
  'moreVsSlowed',
  'more',
  'moreVsCC',
  'moreVsChilled',
  'moreVsVulnerable',
  'zoneSlow',
  'implodeCoef',
  'perUnit',
  'trailHaste',
  'toughness',
  'inkBurst',
  'barrierPerUnit',
  'eyeMore',
  'nightSlow',
  'trailSlow',
  'blind',
  'perOut',
  'petMore',
  'pileOn',
  'share',
  'soakMore',
  'waveVsBurning',
  'cashBackShare',
  'cash',
  'kindFirstLess',
  'pullNone',
  'setHaste',
  'finalHeal',
  'deepenMore',
  'readStep',
  'echoShare',
  'warmRead',
  'mendPerFoe',
  'mendPerFoeMax',
  'wordMend',
  'wordStrike',
  'eraseHeal',
  'wallTough',
  'volleyCost',
  'volleyMin',
]);
const SECONDS = new Set([
  'castTime',
  'snapFreeze',
  'altCd',
  'thawReady',
  'returnAfter',
  'returnStill',
  'keepBarrier',
  'gap',
  'lastStun',
  'life',
  'cooldown',
  'shelter',
  'taunt',
  'chaseFree',
  'duration',
  'zoneDur',
  'barrierDur',
  'bleedDur',
  'burnDur',
  'poisonDur',
  'hasteDur',
  'slowDur',
  'delay',
  'stun',
  'freeze',
  'freezeChilled',
  'invuln',
  'stagger',
  'tick',
  'vuln',
  'glyphLife',
  'arm',
  'nightVuln',
  'wordFreeze',
  'root',
  'trailDur',
  'point',
  'pounceStun',
  'tallyLife',
  'heldCut',
  'layAgain',
  'soakWindow',
  'waveStun',
  'lineDur',
  'tallyGrow',
  'setOn',
  'setOnEvery',
  'tetherTurn',
  'tetherKeepTurn',
  'tallyLife',
  'kindStay',
  'kindReady',
  'kindTrim',
  'setHasteDur',
  'wallTauntDur',
  'wallTauntEvery',
  'volleyEvery',
  'veilDur',
  'openNext',
  'slip',
  'slipReady',
  'slipOpen',
  'slipIdle',
  'openReady',
  'openReadyEvery',
  'openBack',
  'openBackSafe',
]);
const METRES = new Set([
  'rodLink',
  'rodBounce',
  'rodSnap',
  'eachRod',
  'eachRadius',
  'rodFork',
  'stillRod',
  'rodCritReach',
  'snapRadius',
  'strikeLines',
  'strikeReach',
  'loadRun',
  'allies',
  'column',
  'eye',
  'line',
  'reflectRadius',
  'radius',
  'reach',
  'width',
  'length',
  'distance',
  'scatter',
  'jumpRange',
  'knock',
  'pull',
  'explode',
  'lunge',
  'trail',
  'quickAt',
  'haul',
  'tallySpill',
  'tetherBreak',
  'tetherPvpBreak',
  'tetherSlack',
  'tetherReach',
  'tetherNear',
  'tetherSplashRange',
  'tetherGather',
  'tetherOver',
  'tetherPass',
  'setOnPackRange',
  'fanRadius',
  'chaseRadius',
  'strokeJump',
  'finalReach',
  'tallyRange',
  'lineWidth',
  'deepenReach',
  'leastLife',
  'echoReach',
  'mendReach',
  'readReach',
  'wallBreak',
  'wallTaunt',
  'tallySplit',
  'splashRange',
  'snagPull',
  'eachLaid',
  'eachRadius',
  'layUnder',
  'layDoseRange',
  'focusNext',
  'through',
]);
const FLAGS = new Set([
  'rodRestrike',
  'asTrap',
  'toRod',
  'rodSwap',
  'rodBring',
  'asBeam',
  'ownCross',
  'crossbar',
  'frozenSplit',
  'follow',
  'stopFirst',
  'readySwap',
  'sketchButton',
  'zoneFire',
  'implode',
  'carry',
  'cleanse',
  'undying',
  'consumeDot',
  'explodeBurning',
  'explodeChilled',
  'rime',
  'step',
  'dogEar',
  'annotate',
  'linger',
  'atFeet',
  'explodePoisoned',
  'reel',
  'petFollow',
  'tetherLeap',
  'onTether',
  'tetherAlly',
  'tetherOneWay',
  'setOnSnap',
  'kindTwice',
  'kindClear',
  'kindKeep',
  'selfRing',
  'finalOne',
  'lineStand',
  'crossStay',
  'tallyShed',
  'noWrite',
  'wordCleanse',
  'wordCycle',
  'formation',
  'erase',
  'wallAnchor',
  'volleyFocus',
  'word',
  'kindMissing',
  'crossBack',
  'springHeld',
  'tallyHeld',
  'openFocus',
  'openOnly',
]);

export function paramUnit(key: string): ParamUnit {
  if (/coef$/i.test(key) || PCT_PARAMS.has(key) || MORE_PCT.has(key)) return 'pct';
  if (SECONDS.has(key)) return 'seconds';
  if (METRES.has(key)) return 'metres';
  if (FLAGS.has(key)) return 'flag';
  if (key === 'spread') return 'radians';
  return key === 'arc' ? 'degrees' : 'count';
}

/** The width of an `arc` param, the least cosine of the half angle that still hits. */
export const arcDegrees = (dot: number): number =>
  Math.round((Math.acos(Math.max(-1, Math.min(1, dot))) * 360) / Math.PI);
