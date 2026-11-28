// The web client's text (docs/specs/mmo.md §18.4). The language is fixed for the life of the page, so every string can
// be resolved while the UI is built; a new choice reloads the page. Do not call `t` with parameters in per-frame code:
// it allocates.
import { format, pickLang, type Lang, type Message, type Params } from './core';
import { en, type MessageKey } from './locales/en';
import { vi } from './locales/vi';

export { LANG_NAMES, LANGS, type Lang } from './core';
export type { MessageKey } from './locales/en';

const STORAGE_KEY = 'game.lang';
const TABLES: Record<Lang, Partial<Record<MessageKey, Message>>> = { en, vi };

function saved(): string | null {
  try {
    return localStorage.getItem(STORAGE_KEY);
  } catch {
    return null;
  }
}

function browserPrefs(): readonly string[] {
  if (typeof navigator === 'undefined') return [];
  return navigator.languages?.length ? navigator.languages : navigator.language ? [navigator.language] : [];
}

export const lang: Lang = pickLang(location.search, saved(), browserPrefs());
const table = TABLES[lang];
const rules = new Intl.PluralRules(lang);
document.documentElement.lang = lang;

/** The line of `key` in the page's language; English when the language lacks it. */
export function t(key: MessageKey, params?: Params): string {
  return format(table[key] ?? en[key], rules, params);
}

/** Saves the player's choice and reloads in that language. A `?lang=` in the URL is dropped, or it would win. */
export function chooseLang(next: Lang): void {
  const url = new URL(location.href);
  url.searchParams.delete('lang');
  try {
    localStorage.setItem(STORAGE_KEY, next);
  } catch {
    // Storage is off (private mode): the URL carries the choice.
    url.searchParams.set('lang', next);
  }
  location.replace(url.href);
}
