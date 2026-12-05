// The Sage's panel (a click on a sage): the three resets in one place (attributes, skills, mastery) with what each
// gives back and what it costs, a confirm before paying, and the way to the skill tree for single refunds. Away from a
// sage, `SageWay` points the player to one. Prices come from `sage-rules.ts`; the server decides (`ProgressOp::Respec*`).
import { content, story } from '@repo/contract';
import { useState } from 'preact/hooks';

import { t, type MessageKey } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { basicNode } from './branch-rules';
import type { Economy } from './economy';
import { Btn, EPanel } from './economy-ui';
import { respecCost, resetRow, skillsBack, type ResetKind, type RespecRules } from './sage-rules';
import { BRANCHES, pointsSpent } from './skill-rules';

const [FREE_BELOW, LEVEL_SQ_DIV] = content.RESPEC_RULES;
export const RESPEC: RespecRules = { freeBelow: FREE_BELOW, levelSqDiv: LEVEL_SQ_DIV };

const KINDS: readonly ResetKind[] = ['stats', 'skills', 'mastery'];
const sum = (xs: readonly number[]): number => xs.reduce((a, b) => a + b, 0);

export function SagePanel({ e }: { e: Economy; c: ContentText }) {
  const [asking, setAsking] = useState<ResetKind | null>(null);
  const level = e.level.value;
  const gold = e.gold.value;
  const cost = respecCost(level, RESPEC);
  const classId = (content.CLASS_KEYS as readonly string[]).indexOf(e.classKey);
  const tree = story.SKILL_TREES[classId] ?? [];
  // The main branch's own basic attack stays learned, like the starting skills.
  const basic = tree[basicNode(BRANCHES, tree, e.branches.value)];
  const starting = content.CLASS_INFO[classId]?.start.length ?? 0;
  const kept = starting + (basic && basic.owner >= 0 ? 1 : 0);
  const back: Record<ResetKind, number> = {
    stats: sum(e.attrs.value),
    skills: skillsBack(pointsSpent(tree, e.tree.value), kept),
    mastery: sum(e.ranks.value),
  };
  return (
    <EPanel e={e} title={e.npcName() || t('sage.title')} id="sage">
      <p class="mmo-hint" data-testid="sage-line">
        {t('sage.line')}
      </p>
      {KINDS.map((kind) => {
        const row = resetRow(kind, back[kind], cost, gold);
        const confirming = asking === kind && row.off === null;
        return (
          <div class="offer mmo-quest" key={kind} data-testid={`sage-row-${kind}`} data-back={row.back}>
            <strong>{t(`sage.row.${kind}` as MessageKey)}</strong>
            <small>{t('sage.back', { n: row.back })}</small>
            {confirming ? (
              <div data-testid="sage-confirm" data-kind={kind} role="alertdialog">
                <p>
                  {t(`sage.confirm.${kind}.${cost > 0 ? 'paid' : 'free'}` as MessageKey, { n: row.back, gold: cost })}
                </p>
                <div class="mmo-actions">
                  <Btn
                    class="btn small primary"
                    data-testid="sage-confirm-yes"
                    onClick={() => {
                      setAsking(null);
                      e.respec(kind);
                    }}
                  >
                    {t('sage.confirm.yes')}
                  </Btn>
                  <Btn class="btn small" data-testid="sage-confirm-no" onClick={() => setAsking(null)}>
                    {t('sage.confirm.no')}
                  </Btn>
                </div>
              </div>
            ) : (
              <div class="mmo-actions">
                <Btn
                  class="btn small"
                  data-testid={`sage-reset-${kind}`}
                  disabled={row.off !== null}
                  onClick={() => setAsking(kind)}
                >
                  {t(cost > 0 ? 'sage.reset' : 'sage.reset.free')}
                </Btn>
                {row.off && (
                  <small class="dim" data-testid={`sage-off-${kind}`}>
                    {t(row.off === 'none' ? 'sage.none' : 'sage.noGold', { n: cost })}
                  </small>
                )}
              </div>
            )}
            {kind === 'skills' && (
              <div class="mmo-actions">
                <small class="dim">{t('sage.tree.or')}</small>
                <Btn class="btn small" data-testid="sage-open-tree" onClick={() => e.openSkillsAtSage()}>
                  {t('sage.tree.open')}
                </Btn>
              </div>
            )}
          </div>
        );
      })}
      <p class="mmo-hint" data-testid="sage-price">
        {cost > 0 ? t('sage.price.cost', { level, gold: cost }) : t('sage.price.free', { n: FREE_BELOW })}
      </p>
    </EPanel>
  );
}

/** Away from a sage: where refunds are, and a button that shows the way. Nothing at a sage. */
export function SageWay({ e }: { e: Economy }) {
  if (e.sage.value) return null;
  return (
    <p class="dim small sage-way" data-testid="sage-way">
      {t('sage.way.line')}{' '}
      <Btn class="btn small" data-testid="sage-way-go" onClick={() => e.findSage()}>
        {t('sage.way.go')}
      </Btn>
    </p>
  );
}
