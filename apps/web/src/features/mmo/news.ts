// Server news payloads on `mmo:world` (mmo.md §11.1): machine text (`NEWS_TAG`, rb_game_ticket) turned into
// translated chat lines and optional non-blocking toasts.
import type { ContentText } from '../../shared/i18n/content-load.ts';

/** The tag of a World line carrying server news (`NEWS_TAG`, rb_game_ticket). Control char so no player can type it. */
export const NEWS_TAG = '\u0001news';

export type NewsItemRarity = 'legendary' | 'unique';

export type NewsMessageKey =
  | 'social.news.boss'
  | 'social.news.bossOne'
  | 'social.news.bossMany'
  | 'social.news.rare'
  | 'social.news.duel';

export type NewsTranslate = (key: NewsMessageKey, params?: Record<string, string | number>) => string;

export interface NewsLine {
  text: string;
  /** Boss kills and rare finds also flash a short toast when the setting is on. */
  toast: boolean;
  /** Item name highlighted with its rarity colour inside `text` (rare finds only). */
  item?: string;
  itemRarity?: NewsItemRarity;
}

const UINT = /^\d+$/;
const POS_INT = /^[1-9]\d*$/;

/**
 * Turns a `NEWS_TAG` machine payload into a translated line.
 * Returns `null` for an unknown or malformed payload so raw machine text never reaches chat.
 */
export function parseNews(
  name: string,
  payload: string,
  content: ContentText,
  tr: NewsTranslate,
): NewsLine | null {
  if (!name || !payload) return null;
  const parts = payload.split('|');
  const kind = parts[0];

  if (kind === 'boss') {
    const monsterKey = parts[1] ?? '';
    const helpersRaw = parts[2] ?? '';
    if (parts.length !== 3 || !monsterKey || !UINT.test(helpersRaw)) return null;
    const helpers = Number(helpersRaw);
    const boss = content[`monster.${monsterKey}.name`] ?? monsterKey;
    const text =
      helpers === 0
        ? tr('social.news.boss', { name, boss })
        : helpers === 1
          ? tr('social.news.bossOne', { name, boss })
          : tr('social.news.bossMany', { name, n: helpers, boss });
    return { text, toast: true };
  }

  if (kind === 'rare') {
    const rarity = parts[1] ?? '';
    const uniqueKey = parts[2] ?? '';
    const baseKey = parts[3] ?? '';
    if (parts.length !== 5 || (rarity !== 'legendary' && rarity !== 'unique')) return null;
    const item = uniqueKey
      ? (content[`unique.${uniqueKey}.name`] ?? uniqueKey)
      : baseKey
        ? (content[`item_base.${baseKey}.name`] ?? baseKey)
        : '';
    if (!item) return null;
    return {
      text: tr('social.news.rare', { name, item }),
      toast: true,
      item,
      itemRarity: rarity,
    };
  }

  if (kind === 'duel') {
    const streakRaw = parts[1] ?? '';
    if (parts.length !== 2 || !POS_INT.test(streakRaw)) return null;
    return {
      text: tr('social.news.duel', { name, n: Number(streakRaw) }),
      toast: false,
    };
  }

  return null;
}
