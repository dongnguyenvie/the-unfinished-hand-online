// The language rules with no browser or locale-file imports, so Node can test them (test/i18n.test.ts).

/** Every language the game ships. */
export const LANGS = ['en', 'vi'] as const;
export type Lang = (typeof LANGS)[number];
/** The language every key is written in; a line another language lacks shows in it. The site serves it at `/`. */
export const SOURCE_LANG: Lang = 'en';
/** What a reader who has chosen nothing is shown. */
export const DEFAULT_LANG: Lang = 'vi';

/** Each language in its own words, for the picker: never translated. */
export const LANG_NAMES: Record<Lang, string> = { en: 'English', vi: 'Tiếng Việt' };

/** A line, or one line per plural category of `{count}` (`Intl.PluralRules`; Vietnamese has only `other`). */
export type Message = string | (Partial<Record<Intl.LDMLPluralRule, string>> & { readonly other: string });
export type Params = Readonly<Record<string, string | number>>;

const asLang = (v: string | null): Lang | null => LANGS.find((l) => l === v) ?? null;

/** `?lang=` wins, then the saved choice, then the default. An unknown value is ignored. Nothing is guessed. */
export function pickLang(search: string, saved: string | null): Lang {
  return asLang(new URLSearchParams(search).get('lang')) ?? asLang(saved) ?? DEFAULT_LANG;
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
