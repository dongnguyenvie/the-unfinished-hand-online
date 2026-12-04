// The class branch screen of the skill panel: three cards with the name, the line, the resource rule and the first two
// skills of each, and the choice of a main and a second branch. Only a class with `BRANCHES` rows shows it. The server
// decides (`ProgressOp::ChooseBranch`); this says before the player confirms what comes back and what it costs, and
// that a fight refuses it.
import { content, story } from '@repo/contract';
import { useState } from 'preact/hooks';

import { t } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { asMain, asSecond, branchesOf, dropSecond, needsSage, pointsBack, type BranchChoice } from './branch-rules';
import type { Economy } from './economy';
import { Btn } from './economy-ui';
import { respecCost } from './sage-rules';
import { RESPEC } from './sage-ui';
import { branchIcon, skillIcon } from './skill-icons';
import { BRANCHES, type TreeNode } from './skill-rules';
import { text } from './story-text';

const branchKey = (row: number): string => (content.BRANCH_KEYS as readonly string[])[row] ?? '';

export const branchName = (c: ContentText, row: number): string => text(c, `branch.${branchKey(row)}.name`);

function CardSkill({ c, id, label }: { c: ContentText; id: number; label: string }) {
  return (
    <li>
      <span class="ico" aria-hidden="true" dangerouslySetInnerHTML={{ __html: skillIcon(id) }} />
      <span>
        <small>{label}</small>
        {text(c, `skill.${content.SKILL_KEYS[id] ?? ''}.name`)}
      </span>
    </li>
  );
}

function Confirm(props: {
  e: Economy;
  c: ContentText;
  tree: readonly TreeNode[];
  row: number;
  to: BranchChoice;
  onDone(): void;
}) {
  const { e, c, tree, row, to, onDone } = props;
  const now = e.branches.value;
  const level = e.level.value;
  const cost = needsSage(now, to) ? respecCost(level, RESPEC) : 0;
  const back = pointsBack(BRANCHES, tree, e.tree.value, now, to, level);
  const poor = e.gold.value < cost;
  // The server refuses a choice in a fight (`OpResult::InCombat`): say so before the player confirms.
  const fight = e.inCombat.value;
  const name = branchName(c, row);
  const swap = to.main === row && to.second >= 0 && to.second !== now.second;
  const drop = to.second < 0 && now.second === row;
  const line = swap
    ? t('skills.branch.confirm.swap', { name, other: branchName(c, to.second) })
    : drop
      ? t('skills.branch.confirm.drop', { name })
      : t(to.main === row ? 'skills.branch.confirm.main' : 'skills.branch.confirm.second', { name });
  return (
    <div class="branch-confirm" role="alertdialog" data-testid="branch-confirm">
      <p>
        {line} {back > 0 && `${t('skills.branch.confirm.back', { count: back })} `}
        {cost > 0 && t(poor ? 'sage.noGold' : 'skills.branch.confirm.cost', poor ? { n: cost } : { gold: cost })}
      </p>
      {fight && (
        <p class="dim" role="status" data-testid="branch-fight">
          {t('skills.branch.confirm.fight')}
        </p>
      )}
      <div class="mmo-actions">
        <Btn
          class="btn small primary"
          data-testid="branch-yes"
          disabled={poor || fight}
          onClick={() => {
            e.chooseBranches(to);
            onDone();
          }}
        >
          {t('sage.confirm.yes')}
        </Btn>
        <Btn class="btn small" data-testid="branch-no" onClick={onDone}>
          {t('social.cancel')}
        </Btn>
      </div>
    </div>
  );
}

export function BranchScreen({ e, c, tree }: { e: Economy; c: ContentText; tree: readonly TreeNode[] }) {
  const [asking, setAsking] = useState<{ row: number; to: BranchChoice } | null>(null);
  const now = e.branches.value;
  const { choose, secondSlots } = BRANCHES.rules;
  const early = e.level.value < choose;
  const intro = early
    ? t('skills.branch.intro.early', { n: choose })
    : now.main < 0
      ? t('skills.branch.intro.main')
      : now.second < 0
        ? t('skills.branch.intro.second', { n: secondSlots })
        : t('skills.branch.intro.change', { n: RESPEC.freeBelow });
  return (
    <div class="body branch-screen" data-testid="branch-screen">
      <p>{intro}</p>
      <div class="branch-cards">
        {branchesOf(BRANCHES, e.classRow).map((row) => {
          const b = story.BRANCHES[row];
          if (!b) return null;
          const mark = branchIcon(branchKey(row));
          const isMain = row === now.main;
          const isSecond = row === now.second;
          const ask = (to: BranchChoice, label: string, act: string) => (
            <Btn
              class={`btn small ${now.main < 0 ? 'primary' : ''}`}
              data-act={act}
              disabled={needsSage(now, to) && !e.sage.value}
              title={needsSage(now, to) && !e.sage.value ? t('skills.branch.atSage') : undefined}
              onClick={() => setAsking({ row, to })}
            >
              {label}
            </Btn>
          );
          return (
            <article
              class={`branch-card ${isMain ? 'main' : isSecond ? 'second' : ''}`}
              key={row}
              data-testid="branch-card"
              data-branch={row}
            >
              <h3>
                {mark && <span class="ico" aria-hidden="true" dangerouslySetInnerHTML={{ __html: mark }} />}
                {branchName(c, row)}
                {(isMain || isSecond) && <small> · {t(isMain ? 'skills.branch.main' : 'skills.branch.second')}</small>}
              </h3>
              <p>{text(c, `branch.${branchKey(row)}.line`)}</p>
              {b.resource && (
                <p class="rule">
                  <small>{t('skills.branch.rule')}</small> {text(c, `branch.${branchKey(row)}.rule`)}
                </p>
              )}
              <ul>
                <CardSkill c={c} id={b.basic} label={t('skills.branch.basic')} />
                <CardSkill c={c} id={b.first} label={t('skills.branch.first')} />
              </ul>
              {!early &&
                (asking?.row === row ? (
                  <Confirm e={e} c={c} tree={tree} row={row} to={asking.to} onDone={() => setAsking(null)} />
                ) : (
                  <div class="mmo-actions">
                    {!isMain && ask(asMain(now, row), t('skills.branch.pick.main'), 'main')}
                    {!isMain &&
                      !isSecond &&
                      now.main >= 0 &&
                      ask(asSecond(now, row), t('skills.branch.pick.second'), 'second')}
                    {isSecond && ask(dropSecond(now), t('skills.branch.pick.drop'), 'drop')}
                  </div>
                ))}
            </article>
          );
        })}
      </div>
    </div>
  );
}
