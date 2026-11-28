// Game content prose: the bundles rb_bin_content_gen writes from content/text (gitignored, `pnpm generate`). Each
// language is its own chunk, loaded when first asked for. A bundle already holds English where a line is missing.
import type { Lang } from './core';

/** Content text by key (`monster.<id>.name`, content/README.md). */
export type ContentText = Readonly<Record<string, string | undefined>>;

const BUNDLES: Record<Lang, () => Promise<{ default: ContentText }>> = {
  en: () => import('../../../../../content/gen/text/en.json'),
  vi: () => import('../../../../../content/gen/text/vi.json'),
};

export async function loadContentText(lang: Lang): Promise<ContentText> {
  return (await BUNDLES[lang]()).default;
}
