// The roster of the one Sketch button (docs/content/class-branches.md): which companions it draws. Only a hero who
// learned a skill of the button (`sketchButton`) sees it. The server decides (`ProgressOp::SetRoster`).
import { content, story } from '@repo/contract';

import { t } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import type { Economy } from './economy';
import type { TreeNode } from './skill-rules';
import { text } from './story-text';

export function SketchRoster({ e, c, tree }: { e: Economy; c: ContentText; tree: readonly TreeNode[] }) {
  const ranks = e.tree.value;
  const pets: number[] = [];
  tree.forEach((n, at) => {
    if (n.kind !== 'skill' || (ranks[at] ?? 0) < 1) return;
    const skill = story.SKILLS[n.id];
    if (skill && (skill.params['sketchButton'] ?? 0) > 0 && !pets.includes(skill.pet)) pets.push(skill.pet);
  });
  if (pets.length === 0) return null;
  const roster = e.roster.value;
  const choose = (slot: number, pet: number): void => e.setRoster(roster.map((p, i) => (i === slot ? pet : p)));
  return (
    <div class="sketch-roster" data-testid="sketch-roster">
      <span class="label">{t('skills.roster')}</span>
      <div class="picks">
        {roster.map((pick, slot) => (
          <select
            key={slot}
            data-slot={slot}
            aria-label={t('skills.roster.slot', { n: slot + 1 })}
            value={String(pick)}
            onChange={(ev) => choose(slot, Number(ev.currentTarget.value))}
          >
            <option value="-1">{t('skills.roster.none')}</option>
            {pets.map((p) => (
              <option key={p} value={String(p)}>
                {text(c, `pet.${content.PET_KEYS[p] ?? ''}.name`)}
              </option>
            ))}
          </select>
        ))}
      </div>
      <span class="dim small">{t('skills.roster.hint')}</span>
    </div>
  );
}
