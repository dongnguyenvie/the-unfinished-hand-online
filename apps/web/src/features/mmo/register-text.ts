import type { story } from '@repo/contract';

import { t, type MessageKey } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { text } from './story-text';

const GEM_GRADE_KEYS: readonly MessageKey[] = [
  'register.gem.1',
  'register.gem.2',
  'register.gem.3',
  'register.gem.4',
  'register.gem.5',
];

function levelBand(level: number): number {
  if (level <= 20) return 1;
  if (level <= 44) return 2;
  if (level <= 69) return 3;
  if (level <= 84) return 4;
  return 5;
}

/** Formats one Register reward into a readable player-facing line. */
export function registerRewardLine(content: ContentText, rw: story.StoryRegisterReward, level: number): string {
  switch (rw.kind) {
    case 'gold': {
      const amount = rw.scaleBand ? rw.n * levelBand(level) : rw.n;
      return t('register.reward.gold', { n: amount });
    }
    case 'material': {
      const useHigh = rw.atLevel != null && level >= rw.atLevel && rw.highTarget != null && rw.highN != null;
      const key = useHigh ? (rw.highTarget ?? '') : (rw.target ?? '');
      const count = useHigh ? (rw.highN ?? 1) : rw.n;
      const name = text(content, `material.${key}.name`);
      return count > 1 ? `${name} ×${count}` : name;
    }
    case 'gem': {
      const gradeKey = GEM_GRADE_KEYS[(rw.grade ?? 1) - 1] ?? 'register.gem.1';
      const grade = t(gradeKey);
      return rw.n > 1 ? `${grade} ×${rw.n}` : grade;
    }
    case 'roll': {
      const rarity = t(`quest.rarity.${rw.rarity ?? 'rare'}` as MessageKey);
      const slot = t(`quest.slot.${rw.slot ?? 'any'}` as MessageKey);
      return t('register.reward.roll', { rarity, slot });
    }
    case 'boon':
      return text(content, `boon.${rw.target ?? ''}.name`);
    case 'title':
      return t('register.reward.title', { name: text(content, `title.${rw.target ?? ''}.name`) });
  }
}

/** Formats all rewards of a Register box as lines. */
export function registerRewardLines(
  content: ContentText,
  rewards: readonly story.StoryRegisterReward[],
  level: number,
): string[] {
  return rewards.map((rw) => registerRewardLine(content, rw, level));
}

/** One-line summary of a Register box's rewards (for toasts). */
export function registerRewardSummary(
  content: ContentText,
  rewards: readonly story.StoryRegisterReward[],
  level: number,
): string {
  return registerRewardLines(content, rewards, level).join(' · ');
}
