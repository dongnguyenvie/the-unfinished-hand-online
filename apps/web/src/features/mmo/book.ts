// The achievements and the collection book of the own hero (mmo.md §12.8): the server's words (`ZONE_BOOK`) decoded, and
// what the panel shows of them. Runs when a book came or the open panel is drawn, never per frame.
import { content, story } from '@repo/contract';
import { ZONE_BOOK } from '@repo/engine';

import { t } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { text } from './story-text';

export interface Book {
  /** Rows of `achievements.json` reached. */
  achievements: ReadonlySet<number>;
  /** Rows of `uniques.json` taken at least once. */
  uniques: ReadonlySet<number>;
  /** Kills per `monsters.json` row. */
  kills: readonly number[];
  /** Bond level per `pets.json` row, 0 for one that never fought beside the hero. */
  bonds: readonly number[];
  bosses: number;
  duels: number;
  nemeses: number;
  upgrade: number;
  rift: number;
  zones: number;
}

export const NO_BOOK: Book = {
  achievements: new Set(),
  uniques: new Set(),
  kills: [],
  bonds: [],
  bosses: 0,
  duels: 0,
  nemeses: 0,
  upgrade: 0,
  rift: 0,
  zones: 0,
};

/** Kills that make a monster met, known and mastered (`MONSTER_STEPS`, `BOSS_STEPS` in the sim's `book.rs`). */
const STEPS = { monster: [1, 25, 200], boss: [1, 5, 20] } as const;

const bits = (words: Uint32Array, from: number, rows: number): Set<number> => {
  const out = new Set<number>();
  for (let i = 0; i < rows; i++) if (((words[from + (i >>> 5)] ?? 0) >>> (i & 31)) & 1) out.add(i);
  return out;
};

export function readBook(words: Uint32Array): Book {
  const at = (i: number): number => words[i] ?? 0;
  const progress = at(ZONE_BOOK.UPGRADE_RIFT_ZONES);
  return {
    achievements: bits(words, ZONE_BOOK.ACHIEVEMENTS, content.ACHIEVEMENT_KEYS.length),
    uniques: bits(words, ZONE_BOOK.UNIQUES, content.UNIQUE_KEYS.length),
    kills: content.MONSTER_KEYS.map((_, i) => (at(ZONE_BOOK.KILLS + (i >>> 1)) >>> ((i & 1) * 16)) & 0xffff),
    bonds: content.PET_KEYS.map((_, i) => (at(ZONE_BOOK.BONDS + (i >>> 2)) >>> ((i & 3) * 8)) & 0xff),
    bosses: at(ZONE_BOOK.PAGES_BOSSES) >>> 16,
    duels: at(ZONE_BOOK.DUELS_NEMESES) & 0xffff,
    nemeses: at(ZONE_BOOK.DUELS_NEMESES) >>> 16,
    upgrade: progress & 0xff,
    rift: (progress >>> 8) & 0xff,
    zones: progress >>> 16,
  };
}

/** The kill step a monster is at (0 not met … 3 mastered) and the kills the next one needs (the last one when mastered). */
export function monsterStep(monster: number, kills: number): { step: number; next: number } {
  const boss = content.BOSS_MONSTER_KEYS.includes(content.MONSTER_KEYS[monster] ?? '');
  const steps = STEPS[boss ? 'boss' : 'monster'];
  const step = steps.filter((n) => kills >= n).length;
  return { step, next: steps[Math.min(step, 2)] ?? 1 };
}

/** How far an achievement is, at most its target. One already reached reads full whatever the counts say now. */
export function achievementProgress(row: number, b: Book, level: number, questsDone: number): number {
  const info = content.ACHIEVEMENT_INFO[row];
  if (!info) return 0;
  if (b.achievements.has(row)) return info.target;
  const count = (): number => {
    switch (info.kind) {
      case 'level':
        return level;
      case 'quests_done':
        return questsDone;
      case 'monsters_killed':
        return b.kills.reduce((sum, n) => sum + n, 0);
      case 'bosses_killed':
        return b.bosses;
      case 'duels_won':
        return b.duels;
      case 'rift_depth':
        return b.rift;
      case 'nemeses_beaten':
        return b.nemeses;
      case 'upgrade_level':
        return b.upgrade;
      case 'zones_visited':
        return b.zones;
      case 'uniques_found':
        return b.uniques.size;
      case 'monsters_met':
        return b.kills.filter((n) => n > 0).length;
      case 'monsters_mastered':
        return b.kills.filter((n, i) => monsterStep(i, n).step === 3).length;
      default:
        return 0;
    }
  };
  return Math.min(info.target, count());
}

export const titleName = (c: ContentText, key: string): string => text(c, `title.${key}.name`);

/** An achievement's rewards, a line each. */
export function rewardOf(c: ContentText, row: number): string[] {
  const info = content.ACHIEVEMENT_INFO[row];
  const out: string[] = [];
  if (!info) return out;
  if (info.title >= 0) out.push(t('book.reward.title', { name: titleName(c, content.TITLE_KEYS[info.title] ?? '') }));
  if (info.gold > 0) out.push(t('book.reward.gold', { n: info.gold }));
  return out;
}

/** A page of monsters; `title` is the `titles.json` key it earns when all are met, '' for none. */
export interface MonsterPage {
  id: string;
  name: string;
  title: string;
  monsters: readonly number[];
}

const monsterRows = (keys: readonly string[]): number[] =>
  keys.map((key) => (content.MONSTER_KEYS as readonly string[]).indexOf(key)).filter((i) => i >= 0);

/** The chapters' pages, the bosses, and what else was met (quest foes: only once met, for some come only once). */
export function monsterPages(c: ContentText, b: Book): MonsterPage[] {
  const pages = content.CHAPTER_KEYS.map((key, i) => ({
    id: key as string,
    name: t('quest.journal.chapter', { n: story.CHAPTER_NUMBERS[i] ?? 0, name: text(c, `chapter.${key}.name`) }),
    title: `col_${key}`,
    monsters: monsterRows(content.CHAPTER_MONSTERS[i] ?? []),
  }));
  const bosses = monsterRows(content.BOSS_MONSTER_KEYS);
  pages.push({ id: 'bosses', name: t('book.page.bosses'), title: '', monsters: bosses });
  const listed = new Set(pages.flatMap((p) => p.monsters));
  const rest = content.MONSTER_KEYS.flatMap((_, i) => (!listed.has(i) && (b.kills[i] ?? 0) > 0 ? [i] : []));
  if (rest.length > 0) pages.push({ id: 'elsewhere', name: t('book.page.elsewhere'), title: '', monsters: rest });
  return pages;
}

/** Where a unique may come from, as far as the content says: its zones and monsters, '' for none. */
export function uniqueSource(c: ContentText, unique: number): string {
  const from = content.UNIQUE_SOURCES[unique];
  if (!from) return '';
  return [
    ...from.monsters.map((key) => text(c, `monster.${key}.name`)),
    ...from.zones.map((key) => text(c, `zone.${key}.name`)),
  ].join(', ');
}
