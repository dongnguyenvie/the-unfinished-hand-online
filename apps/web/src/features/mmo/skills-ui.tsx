// The skill tree (K): the class tree by cluster with the bar, and the mastery boards. The tree is procedural-rpg
// src/ui/skilltree.tsx (MIT, THIRD_PARTY_NOTICES.md): the same markup and classes, so the vendored styles apply. The
// server holds the ranks; a button asks it for a change.
import { content, story } from '@repo/contract';
import { useState } from 'preact/hooks';

import { t, type MessageKey } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { fillSkillParams } from '../../shared/skill-params';
import { BranchScreen, branchName } from './branch-ui';
import { basicNode, branchesOf, choiceWaits, freePoints, lentOnBar } from './branch-rules';
import type { Economy } from './economy';
import { Loadouts } from './character-ui';
import { Btn } from './economy-ui';
import { SketchRoster } from './roster-ui';
import { barIcon, barName } from './companion-orders';
import { Tabs } from './pencil-panel';
import { buildsOf } from './skill-builds';
import { arcDegrees, nodeChanges, paramsAround, paramUnit } from './skill-change';
import { SageWay } from './sage-ui';
import { skillPreview } from './skill-preview';
import {
  BRANCHES,
  paramsAtRank,
  pointsAbove,
  pointsEarned,
  pointsSpent,
  RANK_STEP,
  rankScaled,
  refusal,
  type Refusal,
  type TreeNode,
} from './skill-rules';
import { text } from './story-text';
import { rowIcon, skillColor, skillIcon } from './skill-icons';
import { touchMode, touchSettings } from './touch-mode';

/** Hotbar slots the web casts from (keys 1 to 6). */
const BAR_KEYS = ['1', '2', '3', '4', '5', '6'] as const;

const skillKey = (id: number): string => content.SKILL_KEYS[id] ?? '';
const skillName = (c: ContentText, id: number): string => text(c, `skill.${skillKey(id)}.name`);

/** A skill's line with its params at tree rank `rank` (rank 0 reads as rank 1). */
function skillText(c: ContentText, id: number, rank: number): string {
  return fillSkillParams(text(c, `skill.${skillKey(id)}.desc`), paramsAtRank(story.SKILLS[id]?.params ?? {}, rank));
}

function nodeName(c: ContentText, n: TreeNode): string {
  if (n.kind === 'passive') return text(c, `passive.${content.PASSIVE_KEYS[n.id] ?? ''}.name`);
  if (n.kind === 'key') return text(c, `key_passive.${content.KEY_PASSIVE_KEYS[n.id] ?? ''}.name`);
  if (n.kind === 'upgrade') return text(c, `skill.${skillKey(n.id)}.upgrade.${n.branch}.name`);
  const name = skillName(c, n.id);
  return n.kind === 'enhance' ? t('skills.enhanced', { name }) : name;
}

function nodeDesc(c: ContentText, n: TreeNode, rank: number): string {
  if (n.kind === 'passive') return text(c, `passive.${content.PASSIVE_KEYS[n.id] ?? ''}.desc`);
  if (n.kind === 'key') return text(c, `key_passive.${content.KEY_PASSIVE_KEYS[n.id] ?? ''}.desc`);
  if (n.kind === 'upgrade') return text(c, `skill.${skillKey(n.id)}.upgrade.${n.branch}.desc`);
  if (n.kind === 'enhance') return text(c, `skill.${skillKey(n.id)}.enhance`);
  return skillText(c, n.id, rank);
}

interface RankRow {
  name: string;
  now: string;
  next: string;
}

const pct = (v: number): string => `${Math.round(v * 1000) / 10}%`;

/** A skill's rank-scaled params at `rank` and one rank up. */
function skillRows(id: number, rank: number): RankRow[] {
  const base = story.SKILLS[id]?.params ?? {};
  const now = paramsAtRank(base, rank);
  const next = paramsAtRank(base, rank + 1);
  return Object.keys(base)
    .filter(rankScaled)
    .map((k) => ({
      name: t(`skills.param.${k}` as MessageKey),
      now: rank > 0 ? pct(now[k] ?? 0) : '—',
      next: pct(next[k] ?? 0),
    }));
}

/** A passive's stat bonuses at `rank` and one rank up (the build adds each once per rank). */
function passiveRows(c: ContentText, id: number, rank: number): RankRow[] {
  return (story.PASSIVE_EFFECTS[id] ?? []).map((fx) => {
    const show = (r: number): string => {
      const v = fx.value * r;
      return `+${fx.value < 1 ? pct(v) : Math.round(v * 10) / 10}${fx.more ? ' (×)' : ''}`;
    };
    return { name: text(c, `stat.${fx.stat}.name`), now: rank > 0 ? show(rank) : '—', next: show(rank + 1) };
  });
}

/** What the next point on a multi-rank node adds: each number now and after it. */
function PerRank({ c, n, rank }: { c: ContentText; n: TreeNode; rank: number }) {
  if (n.max <= 1) return null;
  const rows = n.kind === 'skill' ? skillRows(n.id, rank) : n.kind === 'passive' ? passiveRows(c, n.id, rank) : [];
  if (rows.length === 0) return null;
  const top = rank >= n.max;
  return (
    <div class="sheet small" data-testid="per-rank">
      <div class="label">{top ? t('skills.perRank.max') : t('skills.perRank.next', { rank: rank + 1 })}</div>
      {rows.map((r) => (
        <div key={r.name}>
          <span>{r.name}</span>
          {top ? r.now : `${r.now} → ${r.next}`}
        </div>
      ))}
      <div class="dim">
        {n.kind === 'skill'
          ? t('skills.perRank.skill', { pct: Math.round(RANK_STEP * 100) })
          : t('skills.perRank.passive')}
      </div>
    </div>
  );
}

/** A param's value as the change lines write it; `—` for one the skill does not have. */
function paramValue(key: string, v: number | undefined): string {
  if (v === undefined) return '—';
  const unit = paramUnit(key);
  if (unit === 'pct') return pct(v);
  if (unit === 'flag') return t(v > 0 ? 'skills.change.yes' : 'skills.change.no');
  if (unit === 'degrees') return `${arcDegrees(v)}°`;
  if (unit === 'radians') return `${Math.round((v * 180) / Math.PI)}°`;
  const n = Math.round(v * 100) / 100;
  if (unit === 'seconds') return t('skills.seconds', { n });
  return unit === 'metres' ? t('skills.metres', { n }) : String(n);
}

/** The rows of an enhancement or upgrade: each number without it and with it, and the effects it adds. */
function changeRows(c: ContentText, tree: readonly TreeNode[], ranks: readonly number[], at: number): RankRow[] {
  const node = tree[at];
  const around = node && paramsAround(tree, ranks, at);
  if (!node || !around) return [];
  const rows: RankRow[] = [];
  const seen = new Set<string>();
  for (const fx of nodeChanges(node)) {
    if (fx.kind === 'param') {
      // A brace shelters as long as it holds: its `shelter` is a switch, not a time, and `allies` says the rest.
      if (seen.has(fx.key) || (fx.key === 'shelter' && content.SKILL_INFO[node.id]?.[2] === 'brace')) continue;
      seen.add(fx.key);
      rows.push({
        name: t(`skills.param.${fx.key}` as MessageKey),
        now: paramValue(fx.key, around.before[fx.key]),
        next: paramValue(fx.key, around.after[fx.key]),
      });
    } else if (fx.kind === 'stat') {
      const v = fx.value < 1 ? pct(fx.value) : String(fx.value);
      rows.push({ name: text(c, `stat.${fx.stat}.name`), now: '—', next: `+${v}` });
    } else {
      const name = t(`skills.trigger.${fx.on}` as MessageKey);
      if (!rows.some((r) => r.name === name)) rows.push({ name, now: '—', next: t('skills.trigger.added') });
    }
  }
  return rows;
}

/** The before → after lines of an enhancement, an upgrade or a one-rank passive (`PerRank` covers the others). */
function Change(props: TreeProps & { at: number }) {
  const { e, c, tree, at } = props;
  const n = tree[at];
  if (!n) return null;
  const ranks = e.tree.value;
  const rows =
    n.kind === 'passive' && n.max <= 1 ? passiveRows(c, n.id, ranks[at] ?? 0) : changeRows(c, tree, ranks, at);
  if (rows.length === 0) return null;
  return (
    <div class="sheet small" data-testid="node-change">
      <div class="label">{t('skills.change.title')}</div>
      {rows.map((r) => (
        <div key={r.name}>
          <span>{r.name}</span>
          {n.kind === 'passive' && (ranks[at] ?? 0) > 0 ? r.now : `${r.now} → ${r.next}`}
        </div>
      ))}
    </div>
  );
}

/** Where the node sits: the clusters down to its own, then for a skill's node the skill, its enhancement and the two
 *  upgrades side by side. */
function ClusterPath(props: TreeProps & { at: number; onSel(at: number): void }) {
  const { e, c, tree, at, onSel } = props;
  const n = tree[at];
  if (!n) return null;
  const ranks = e.tree.value;
  const clusters = [...new Set(tree.map((x) => x.cluster))].filter((i) => i <= n.cluster).sort((a, b) => a - b);
  const grouped = n.kind === 'skill' || n.kind === 'enhance' || n.kind === 'upgrade';
  const root = grouped ? tree.findIndex((x) => x.kind === 'skill' && x.id === n.id) : -1;
  const step = (i: number, label: string) => (
    <Btn
      class={`step ${i === at ? 'here' : ''} ${(ranks[i] ?? 0) > 0 ? 'has' : ''}`}
      title={tree[i] ? nodeName(c, tree[i]) : undefined}
      aria-current={i === at ? 'step' : undefined}
      data-step={i}
      onClick={() => onSel(i)}
    >
      {label}
    </Btn>
  );
  return (
    <div class="skill-path" data-testid="cluster-path">
      <div class="clusters">
        {clusters.map((ci) => {
          const cluster = story.CLUSTERS[ci];
          if (!cluster) return null;
          const open = pointsAbove(tree, ranks, ci) >= cluster.req;
          return (
            <span key={ci} class={`${ci === n.cluster ? 'here' : ''} ${open ? 'open' : 'shut'}`}>
              {text(c, `cluster.${cluster.key}.name`)}
            </span>
          );
        })}
      </div>
      {root >= 0 && (
        <div class="forks">
          {step(root, skillName(c, n.id))}
          <i aria-hidden="true">›</i>
          {step(root + 1, '+')}
          <i aria-hidden="true">›</i>
          {[2, 3].map((o) => {
            const up = tree[root + o];
            return up ? step(root + o, `${o === 2 ? 'A' : 'B'} · ${nodeName(c, up)}`) : null;
          })}
        </div>
      )}
    </div>
  );
}

/** A skill's picture with its shape in words, and the builds a skill or key passive belongs to. */
function About({ n }: { n: TreeNode }) {
  if (n.kind === 'passive') return null;
  const isKey = n.kind === 'key';
  const builds = buildsOf(isKey ? 'key' : 'skill', (isKey ? content.KEY_PASSIVE_KEYS[n.id] : skillKey(n.id)) ?? '');
  const info = isKey ? undefined : content.SKILL_INFO[n.id];
  const art = info ? skillPreview(info[2], skillColor(n.id)) : '';
  if (!art && builds.length === 0) return null;
  return (
    <div class="skill-about">
      {art && info && (
        <figure data-testid="skill-preview" data-shape={info[2]}>
          <span dangerouslySetInnerHTML={{ __html: art }} />
          <figcaption>{t(`skills.shape.${info[2]}` as MessageKey)}</figcaption>
        </figure>
      )}
      {builds.length > 0 && (
        <ul class="builds" aria-label={t('skills.builds')} data-testid="build-tags">
          {builds.map((b) => (
            <li key={b.id} data-build={b.id}>
              <b>{t(`skills.build.${b.id}.name`)}</b> <small>{t(`skills.build.${b.id}.play`)}</small>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

/** The bar and what changes a build: swap two slots, the saved loadouts, and how points come back. */
function Flow({ e, c }: { e: Economy; c: ContentText }) {
  const [from, setFrom] = useState(-1);
  const bar = e.bar.value;
  const pick = (i: number): void => {
    if (from < 0 || from === i) {
      setFrom(from === i ? -1 : i);
      return;
    }
    // The server swaps two slots when the skill it is given is already on the bar; an empty slot is filled from the
    // other one.
    const a = bar[from] ?? -1;
    const b = bar[i] ?? -1;
    if (a >= 0) e.setBar(i, a);
    else if (b >= 0) e.setBar(from, b);
    setFrom(-1);
  };
  return (
    <details class="skill-flow" data-testid="skill-flow">
      <summary>{t('skills.flow.title')}</summary>
      <div class="label">{t('skills.flow.swap')}</div>
      <div class="swap-row">
        {BAR_KEYS.map((key, i) => {
          const on = bar[i] ?? -1;
          const isAtk = touchMode.value && i === 0;
          const hidden = touchMode.value && i > touchSettings.value.skillButtons;
          return (
            <Btn
              key={key}
              class={`btn slotswap ${from === i ? 'on' : ''} ${hidden ? 'no-btn' : ''}`}
              aria-pressed={from === i}
              data-swap={i}
              data-attack-button={isAtk ? '1' : undefined}
              data-no-button={hidden ? '1' : undefined}
              onClick={() => pick(i)}
            >
              <b>{key}</b>
              <span>{on >= 0 ? barName(on, skillName(c, on)) : '—'}</span>
              {isAtk && <em class="slot-hidden">{t('skills.attackButton')}</em>}
              {hidden && <em class="slot-hidden">{t('skills.noButton')}</em>}
            </Btn>
          );
        })}
      </div>
      <p class="dim small">{t('skills.flow.respec')}</p>
      <p class="dim small">{t('skills.flow.loadouts')}</p>
      <Loadouts e={e} c={c} />
    </details>
  );
}

function nodeIcon(n: TreeNode): string {
  if (n.kind === 'passive') return rowIcon(content.PASSIVE_KEYS[n.id], story.PASSIVE_ICONS[n.id] ?? 'star', '#e2bc82');
  if (n.kind === 'key')
    return rowIcon(content.KEY_PASSIVE_KEYS[n.id], story.KEY_PASSIVE_ICONS[n.id] ?? 'star', '#d64634');
  return skillIcon(n.id);
}

function refusalLine(c: ContentText, tree: readonly TreeNode[], r: Refusal): string {
  if (r.why === 'noPoints') return t('zone.op.noPoints');
  if (r.why === 'maxRank') return t('zone.op.maxRank');
  if (r.why === 'unchosen') return t('skills.branch.locked.unchosen', { n: BRANCHES.rules.choose });
  if (r.why === 'other') return t('skills.branch.locked.other');
  if (r.why === 'lends') return t('skills.branch.locked.lends');
  if (r.why === 'level') return t('skills.branch.locked.level', { n: r.level });
  if (r.why === 'cluster') return t('skills.locked.cluster', { count: r.needed });
  const other = tree[r.node];
  const name = other ? nodeName(c, other) : '';
  return t(r.why === 'requires' ? 'skills.locked.requires' : 'skills.locked.exclusive', { name });
}

interface TreeProps {
  e: Economy;
  c: ContentText;
  tree: readonly TreeNode[];
  left: number;
}

function NodeButton(props: TreeProps & { at: number; sel: number; onSel(at: number): void; big?: boolean }) {
  const { e, c, tree, at, sel } = props;
  const n = tree[at];
  if (!n) return null;
  const rank = e.tree.value[at] ?? 0;
  const can = refusal(tree, e.tree.value, at, props.left, e.branches.value, e.level.value) === null;
  const tag = n.kind === 'enhance' ? '+' : n.kind === 'upgrade' ? (n.branch === 0 ? 'A' : 'B') : '';
  return (
    <Btn
      class={`node k-${n.kind} ${props.big ? 'big' : ''} ${rank > 0 ? 'has' : ''} ${can ? 'can' : ''} ${sel === at ? 'sel' : ''}`}
      aria-label={t('skills.node', { name: nodeName(c, n), rank, max: n.max })}
      aria-pressed={sel === at}
      title={nodeName(c, n)}
      data-node={at}
      data-key={nodeName(c, n)}
      onClick={() => {
        if (sel === at && can) e.learnSkill(at);
        else props.onSel(at);
      }}
    >
      <span class="ico" aria-hidden="true" dangerouslySetInnerHTML={{ __html: nodeIcon(n) }} />
      {tag && <span class="tag">{tag}</span>}
      {n.max > 1 && (
        <span class="rank">
          {rank}/{n.max}
        </span>
      )}
    </Btn>
  );
}

function Detail(props: TreeProps & { at: number; onSel(at: number): void }) {
  const { e, c, tree, at, left } = props;
  const n = tree[at];
  if (!n) return null;
  const rank = e.tree.value[at] ?? 0;
  const no = refusal(tree, e.tree.value, at, left, e.branches.value, e.level.value);
  // The main branch's basic attack keeps its first rank.
  const kept = rank === 1 && at === basicNode(BRANCHES, tree, e.branches.value);
  const params = n.kind === 'skill' ? story.SKILLS[n.id]?.params : undefined;
  const resource = text(c, `class.${e.classKey}.resource`);
  const bar = e.bar.value;
  return (
    <div class="node-detail" data-testid="node-detail">
      <h3>{nodeName(c, n)}</h3>
      <div class="dim">
        {t(`skills.kind.${n.kind}`)}
        {n.max > 1 ? ` · ${t('skills.rankOf', { rank, max: n.max })}` : rank ? ` · ${t('skills.learned')}` : ''}
      </div>
      <ClusterPath {...props} />
      <p>{nodeDesc(c, n, rank)}</p>
      <PerRank c={c} n={n} rank={rank} />
      <Change {...props} />
      <About n={n} />
      {params && (
        <div class="sheet small">
          {params['cost'] !== undefined && (
            <div>
              <span>{t('skills.costs')}</span>
              {params['cost']} {resource}
            </div>
          )}
          {params['generate'] !== undefined && (
            <div>
              <span>{t('skills.gives')}</span>
              {params['generate']} {resource}
            </div>
          )}
          {params['cooldown'] !== undefined && (
            <div>
              <span>{t('skills.cooldown')}</span>
              {t('skills.seconds', { n: params['cooldown'] })}
            </div>
          )}
        </div>
      )}
      <div class="pair">
        <Btn class="btn primary" data-act="learn" disabled={no !== null} onClick={() => e.learnSkill(at)}>
          {t(rank ? 'skills.addPoint' : 'skills.learn')}
        </Btn>
        <Btn
          class="btn"
          data-act="refund"
          disabled={!e.sage.value || rank === 0 || kept}
          title={e.sage.value ? (kept ? t('skills.branch.keeps') : undefined) : t('skills.refundAtSage')}
          onClick={() => e.refundSkill(at)}
        >
          {t('skills.refund')}
        </Btn>
      </div>
      {no && <p class="dim small">{refusalLine(c, tree, no)}</p>}
      {n.kind === 'skill' && rank > 0 && (
        <>
          <div class="label">{t('skills.onBar')}</div>
          <div class="bar-slots">
            {BAR_KEYS.map((key, i) => {
              const on = bar[i] ?? -1;
              const isAtk = touchMode.value && i === 0;
              const hidden = touchMode.value && i > touchSettings.value.skillButtons;
              return (
                <Btn
                  key={key}
                  class={`btn slotpick ${on === n.id ? 'on' : ''} ${hidden ? 'no-btn' : ''}`}
                  data-act="bar"
                  data-slot={i}
                  data-attack-button={isAtk ? '1' : undefined}
                  data-no-button={hidden ? '1' : undefined}
                  onClick={() => e.setBar(i, n.id)}
                >
                  <b>{key}</b>
                  {/* The slot's skill as on the hotbar: shown upright only (mmo.css), where the name is small print. */}
                  {on >= 0 && <i class="ico" aria-hidden="true" dangerouslySetInnerHTML={{ __html: barIcon(on) }} />}
                  <span>{on >= 0 ? barName(on, skillName(c, on)) : '—'}</span>
                  {isAtk && <em class="slot-hidden">{t('skills.attackButton')}</em>}
                  {hidden && <em class="slot-hidden">{t('skills.noButton')}</em>}
                </Btn>
              );
            })}
          </div>
        </>
      )}
    </div>
  );
}

/** The clusters that hold nodes of one owner (`BRANCHES` row, -1 the trunk)). A class without
 *  branches has a trunk only. */
function Clusters(props: TreeProps & { owner: number; sel: number; onSel(at: number): void }) {
  const { c, tree, e, owner } = props;
  const ranks = e.tree.value;
  return (
    <>
      {story.CLUSTERS.map((cluster, ci) => {
        const nodes = tree.map((n, i) => [n, i] as const).filter(([n]) => n.cluster === ci && n.owner === owner);
        if (nodes.length === 0) return null;
        const short = cluster.req - pointsAbove(tree, ranks, ci);
        const name = text(c, `cluster.${cluster.key}.name`);
        return (
          <section class={`branch ${short <= 0 ? 'open' : 'shut'}`} aria-label={name} key={cluster.key}>
            <h3>
              {name}
              {short > 0 && <small> · {t('skills.locked.cluster', { count: short })}</small>}
            </h3>
            <div class="nodes">
              {nodes
                .filter(([n]) => n.kind === 'skill')
                .map(([, at]) => (
                  <div class="skill-group" key={at}>
                    <NodeButton {...props} at={at} big />
                    <div class="subs">
                      {[at + 1, at + 2, at + 3].map((sub) => (
                        <NodeButton key={sub} {...props} at={sub} />
                      ))}
                    </div>
                  </div>
                ))}
              {nodes
                .filter(([n]) => n.kind === 'passive' || n.kind === 'key')
                .map(([, at]) => (
                  <NodeButton key={at} {...props} at={at} />
                ))}
            </div>
          </section>
        );
      })}
    </>
  );
}

/** A branched class's tree: the trunk, then the chosen branches, then the others (folded once a main is chosen). */
function Grouped(props: TreeProps & { sel: number; onSel(at: number): void }) {
  const { c, e, tree } = props;
  const now = e.branches.value;
  const rank = (row: number): number => (row === now.main ? 0 : row === now.second ? 1 : 2);
  const rows = branchesOf(BRANCHES, e.classRow).sort((a, b) => rank(a) - rank(b));
  const second = BRANCHES.rules.secondSlots;
  return (
    <>
      <details class="tree-group" open data-testid="tree-trunk">
        <summary>{t('skills.branch.trunk')}</summary>
        <Clusters {...props} owner={-1} />
      </details>
      {rows.map((row) => {
        const chosen = row === now.main || row === now.second;
        return (
          <details
            class="tree-group"
            // Opened afresh when the choice changes.
            key={`${row}:${now.main}:${now.second}`}
            open={chosen || now.main < 0}
            data-testid="tree-branch"
            data-branch={row}
          >
            <summary>
              {branchName(c, row)}
              {row === now.main && <small> · {t('skills.branch.main')}</small>}
              {row === now.second && (
                <small>
                  {' '}
                  · {t('skills.branch.second')} ·{' '}
                  {t('skills.branch.onBar', { n: lentOnBar(tree, e.bar.value, now), max: second })}
                </small>
              )}
            </summary>
            <Clusters {...props} owner={row} />
          </details>
        );
      })}
    </>
  );
}

function Tree(props: TreeProps) {
  const { c, e } = props;
  const [sel, setSel] = useState(0);
  return (
    <div class="tree-layout">
      <div class="branches">
        <SketchRoster e={e} c={c} tree={props.tree} />
        <Flow e={e} c={c} />
        {branchesOf(BRANCHES, e.classRow).length > 0 ? (
          <Grouped {...props} sel={sel} onSel={setSel} />
        ) : (
          <Clusters {...props} owner={-1} sel={sel} onSel={setSel} />
        )}
      </div>
      <aside class="detail" aria-live="polite">
        <Detail {...props} at={sel} onSel={setSel} />
      </aside>
    </div>
  );
}

function Mastery({ e, c }: { e: Economy; c: ContentText }) {
  const ranks = e.ranks.value;
  const info = content.MASTERY_NODE_INFO;
  const level = e.masteryLevel.value;
  const spent = ranks.reduce((sum, r) => sum + r, 0);
  return (
    <div class="body mmo-mastery" data-testid="mastery">
      <p class="dim">{level > 0 ? t('economy.mastery.title', { n: level }) : t('skills.mastery.closed')}</p>
      {content.MASTERY_BOARD_KEYS.map((board, b) => {
        // A board may belong to one class: the others are not shown, and the server refuses them.
        const owner = content.MASTERY_BOARD_CLASS[b] ?? -1;
        return owner >= 0 && owner !== e.classRow ? null : (
          <div class="mmo-list" key={board} data-board={board}>
            <div class="label">{text(c, `mastery_board.${board}.name`)}</div>
            {content.MASTERY_NODE_KEYS.flatMap((key, node) => {
              const row = info[node];
              if (!row || row[0] !== b) return [];
              const rank = ranks[node] ?? 0;
              return [
                <div class="offer" key={key}>
                  <strong>{text(c, `mastery_node.${key}.name`)}</strong>
                  <small>
                    {rank}/{row[1]}
                    {row[2] > 0 ? ` · ${t('economy.mastery.needs', { n: row[2] })}` : ''}
                  </small>
                  <Btn
                    class="btn small"
                    data-act="mastery"
                    data-node={node}
                    disabled={rank >= row[1] || spent >= level}
                    onClick={() => e.spendMastery(node)}
                  >
                    +
                  </Btn>
                </div>,
              ];
            })}
          </div>
        );
      })}
    </div>
  );
}

type SkillTab = 'tree' | 'branch' | 'mastery';

export function SkillsPanel({ e, c }: { e: Economy; c: ContentText }) {
  const classId = (content.CLASS_KEYS as readonly string[]).indexOf(e.classKey);
  const branched = branchesOf(BRANCHES, classId).length > 0;
  const waits = choiceWaits(BRANCHES, classId, e.level.value, e.branches.value);
  // A waiting choice opens first.
  const [tab, setTab] = useState<SkillTab>(waits ? 'branch' : 'tree');
  const tree = story.SKILL_TREES[classId] ?? [];
  const spent = pointsSpent(tree, e.tree.value);
  const left = pointsEarned(e.level.value, e.bonusPoints.value + freePoints(e.branches.value)) - spent;
  const title = t('skills.title', { name: text(c, `class.${e.classKey}.name`) });
  const ids: readonly SkillTab[] = branched ? ['tree', 'branch', 'mastery'] : ['tree', 'mastery'];
  const tabs = ids.map((id) => [id, t(`skills.tab.${id}`)] as const);
  return (
    <section class="overlay plate skilltree" role="dialog" aria-label={title} data-testid="panel-skills">
      <header>
        <h2>{title}</h2>
        <div class="head-actions">
          <Tabs tabs={tabs} value={tab} label={title} onChange={setTab} />
          <span class={left > 0 ? 'points' : 'dim'} aria-live="polite" data-testid="skill-points" data-left={left}>
            {left > 0 ? t('skills.points', { count: left }) : t('skills.spent', { count: spent })}
          </span>
          {e.sage.value && e.npc.value >= 0 && (
            <Btn class="btn small" data-testid="skills-back-sage" onClick={() => e.backToSage()}>
              {t('sage.backTo')}
            </Btn>
          )}
          {e.sage.value && tab !== 'branch' && (
            <Btn class="btn small" onClick={() => e.respec(tab === 'tree' ? 'skills' : 'mastery')}>
              {t(tab === 'tree' ? 'skills.refundAll' : 'economy.respec.mastery')}
            </Btn>
          )}
          <Btn class="x" aria-label={t('social.close')} data-act="close" onClick={() => e.close()}>
            ×
          </Btn>
        </div>
      </header>
      {tab === 'tree' && e.treeRefunded.value && (
        <p class="respec-note" role="status" data-testid="free-respec">
          {t('skills.respec.free')}
        </p>
      )}
      {(tab !== 'branch' || e.branches.value.main >= 0) && <SageWay e={e} />}
      {tab === 'tree' && waits && (
        <p class="respec-note" role="status" data-testid="branch-waits">
          {t('skills.branch.waits')}{' '}
          <Btn class="btn small" onClick={() => setTab('branch')}>
            {t('skills.branch.choose')}
          </Btn>
        </p>
      )}
      {tab === 'tree' && <Tree e={e} c={c} tree={tree} left={left} />}
      {tab === 'branch' && <BranchScreen e={e} c={c} tree={tree} />}
      {tab === 'mastery' && <Mastery e={e} c={c} />}
    </section>
  );
}
