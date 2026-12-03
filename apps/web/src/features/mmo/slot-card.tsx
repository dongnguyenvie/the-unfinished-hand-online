// The card a long press on a bar slot opens in touch mode: what the slot's skill does and costs, and the quick swap
// (every learned skill, one tap puts it in the slot; the server swaps two slots when it is on the bar already).
import { content, story } from '@repo/contract';
import { signal } from '@preact/signals';

import { t } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { fillSkillParams } from '../../shared/skill-params';
import type { Economy } from './economy';
import { Btn } from './economy-ui';
import { barIcon, barName, isSketchSkill } from './companion-orders';
import { learnedNeeds } from './skill-change';
import { paramsAtRank } from './skill-rules';
import { text } from './story-text';

/** The bar slot whose card is open, -1 for none. */
export const heldSlot = signal(-1);

export function SlotCard({ e, c }: { e: Economy; c: ContentText }) {
  const slot = heldSlot.value;
  if (slot < 0) return null;
  const tree = story.SKILL_TREES[e.classRow] ?? [];
  const ranks = e.tree.value;
  const on = e.bar.value[slot] ?? -1;
  const nameOf = (id: number): string => text(c, `skill.${content.SKILL_KEYS[id] ?? ''}.name`);
  const rank = tree.reduce((r, n, i) => (n.kind === 'skill' && n.id === on ? (ranks[i] ?? 0) : r), 0);
  const params = on < 0 ? {} : paramsAtRank(story.SKILLS[on]?.params ?? {}, rank);
  const { cost, min } = on < 0 ? { cost: 0, min: 0 } : learnedNeeds(tree, ranks, on);
  const learned = tree.filter((n, i) => n.kind === 'skill' && (ranks[i] ?? 0) > 0);
  const title = on < 0 ? t('skills.card.empty') : barName(on, nameOf(on));
  // The Sketch button's skills share one bar slot: one of them is offered, the one on this slot if it is theirs.
  const button = learned.find((n) => n.id === on && isSketchSkill(n.id)) ?? learned.find((n) => isSketchSkill(n.id));
  const choices = learned.filter((n) => !isSketchSkill(n.id) || n === button);
  const close = (): void => {
    heldSlot.value = -1;
  };
  return (
    <section class="slot-card plate" role="dialog" aria-label={title} data-testid="slot-card" data-slot={slot}>
      <header>
        <h3>{title}</h3>
        <Btn class="x" aria-label={t('social.close')} data-act="close" onClick={close}>
          ×
        </Btn>
      </header>
      {on >= 0 && (
        <>
          <p>{fillSkillParams(text(c, `skill.${content.SKILL_KEYS[on] ?? ''}.desc`), params)}</p>
          <div class="sheet small">
            {cost > 0 && (
              <div>
                <span>{t('skills.costs')}</span>
                {cost} {text(c, `class.${e.classKey}.resource`)}
              </div>
            )}
            {min > 0 && (
              <div>
                <span>{t('skills.param.minUnit')}</span>
                {min} {text(c, `class.${e.classKey}.resource`)}
              </div>
            )}
            {params['cooldown'] !== undefined && (
              <div>
                <span>{t('skills.cooldown')}</span>
                {t('skills.seconds', { n: params['cooldown'] })}
              </div>
            )}
          </div>
        </>
      )}
      <div class="label">{t(learned.length > 0 ? 'skills.card.putHere' : 'skills.card.none')}</div>
      <div class="choices">
        {choices.map((n) => (
          <Btn
            key={n.id}
            class={`btn ${n.id === on ? 'on' : ''}`}
            data-act="swap"
            data-skill={n.id}
            onClick={() => {
              if (n.id !== on) e.setBar(slot, n.id);
              close();
            }}
          >
            <i aria-hidden="true" dangerouslySetInnerHTML={{ __html: barIcon(n.id) }} />
            <span>{barName(n.id, nameOf(n.id))}</span>
          </Btn>
        ))}
      </div>
    </section>
  );
}
