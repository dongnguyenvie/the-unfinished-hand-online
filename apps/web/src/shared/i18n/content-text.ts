// Game content prose: the bundles rb_bin_content_gen writes from content/text (gitignored, `pnpm generate`). Each
// language is its own chunk, loaded when first asked for. A bundle already holds English where a line is missing.
import { content } from '@repo/contract';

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

/** The player-facing name of a zone instance key: `ow:0:0` reads "Hearthmere". Other keys come back as they are. */
export function zoneLabel(text: ContentText, key: string, fallback: string = key): string {
  const id = content.ZONE_BY_INSTANCE[key];
  return (id !== undefined ? text[`zone.${id}.name`] : undefined) ?? fallback;
}
