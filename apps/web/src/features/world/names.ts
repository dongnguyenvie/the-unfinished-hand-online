// The words the pencil renderer's world generator makes in English (hours, townsfolk roles, site names), in the page's
// language. The generator is vendored from procedural-rpg, so it is translated here instead of changed. Proper names
// (Hearthmere, the countries, the townsfolk) stay as they are.
import { t, type MessageKey } from '../../shared/i18n';

/** By `hourName`'s word; read every frame, so built once. */
export const HOUR_TEXT: Readonly<Record<string, string>> = {
  Dawn: t('hour.dawn'),
  Morning: t('hour.morning'),
  Midday: t('hour.midday'),
  Afternoon: t('hour.afternoon'),
  Dusk: t('hour.dusk'),
  Night: t('hour.night'),
};

/** By `NPC_LOOKS` role. */
export const NPC_TITLES: Readonly<Record<string, string>> = {
  alchemist: t('npc.title.alchemist'),
  warden: t('npc.title.warden'),
  smith: t('npc.title.smith'),
  stash: t('npc.title.stash'),
  tinker: t('npc.title.tinker'),
  sage: t('npc.title.sage'),
};

/** The site names of vendor/world/sites.js that hold English words; the captured part is the proper name. */
const SITE_NAMES: readonly (readonly [RegExp, MessageKey])[] = [
  [/^Ruins of (.+)$/, 'place.ruins'],
  [/^Crypt of (.+)$/, 'place.crypt'],
  [/^Caves of (.+)$/, 'place.caves'],
  [/^(.+) Shrine$/, 'place.shrine'],
  [/^(.+) Camp$/, 'place.camp'],
  [/^(.+) Farm$/, 'place.farm'],
  [/^(.+) Hollow$/, 'place.hollow'],
];

/** A site's or a country's name. Allocates: call it when the place changes. */
export function placeName(raw: string): string {
  for (const [pattern, key] of SITE_NAMES) {
    const name = pattern.exec(raw)?.[1];
    if (name !== undefined) return t(key, { name });
  }
  return raw;
}

/** A townsperson's name; a camp's tinker is named "… the Tinker". */
export function npcName(raw: string): string {
  const name = /^(.+) the Tinker$/.exec(raw)?.[1];
  return name === undefined ? raw : t('npc.theTinker', { name });
}
