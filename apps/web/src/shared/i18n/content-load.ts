// The game content prose bundles (content-text.ts), without the content tables: small enough for the entry chunk, so
// that start.ts can ask for the page's language while the boot chunk loads (one round trip less on a first visit).
import type { Lang } from './core';

/** Content text by key (`monster.<id>.name`, content/README.md). */
export type ContentText = Readonly<Record<string, string | undefined>>;

const BUNDLES: Record<Lang, () => Promise<{ default: ContentText }>> = {
  en: () => import('../../../../../content/gen/text/en.json'),
  vi: () => import('../../../../../content/gen/text/vi.json'),
};

/** The bundle of `lang`; each is its own chunk, fetched once however often it is asked for. */
export async function loadContentText(lang: Lang): Promise<ContentText> {
  return (await BUNDLES[lang]()).default;
}
