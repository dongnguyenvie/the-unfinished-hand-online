// The language rules with no browser or locale-file imports, so Node can test them (test/i18n.test.ts).

/** Every language the game ships. The first is the default and the source: it has every key. */
export const LANGS = ['en', 'vi'] as const;
export type Lang = (typeof LANGS)[number];
export const DEFAULT_LANG: Lang = 'en';

/** Each language in its own words, for the picker: never translated. */
export const LANG_NAMES: Record<Lang, string> = { en: 'English', vi: 'Tiếng Việt' };

/** A line, or one line per plural category of `{count}` (`Intl.PluralRules`; Vietnamese has only `other`). */
export type Message = string | (Partial<Record<Intl.LDMLPluralRule, string>> & { readonly other: string });
export type Params = Readonly<Record<string, string | number>>;

const asLang = (v: string | null): Lang | null => LANGS.find((l) => l === v) ?? null;

/** The first browser language we ship, by its primary subtag (`vi-VN` -> `vi`); null when none matches. */
export function browserLang(prefs: readonly string[]): Lang | null {
  for (const p of prefs) {
    const l = asLang(p.toLowerCase().split('-')[0] ?? null);
    if (l) return l;
  }
  return null;
}

/**
 * `?lang=` wins, then the saved choice, then the browser's languages, then the default. An unknown value is ignored.
 */
export function pickLang(search: string, saved: string | null, prefs: readonly string[] = []): Lang {
  return asLang(new URLSearchParams(search).get('lang')) ?? asLang(saved) ?? browserLang(prefs) ?? DEFAULT_LANG;
}

/**
 * The line of `message` with its `{slots}` filled. A plural message picks its form by `params.count`. A slot with no
 * parameter stays as it is. Without `params` a plain line is returned as it is, so nothing is allocated.
 */
export function format(message: Message, rules: Intl.PluralRules, params?: Params): string {
  const line =
    typeof message === 'string' ? message : (message[rules.select(Number(params?.['count'] ?? 0))] ?? message.other);
  if (!params) return line;
  return line.replace(/\{(\w+)\}/g, (slot, name: string) => {
    const v = params[name];
    return v === undefined ? slot : String(v);
  });
}
