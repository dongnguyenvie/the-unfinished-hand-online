// `node --test test/book.test.ts`: the collection book's words decoded, its steps and progress, and its text in both
// languages (mmo.md §12.8). Vite loads the modules as the game does.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { after, before, test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { createServer, type ViteDevServer } from 'vite';

type BookModule = typeof import('../src/features/mmo/book.ts');
type Contract = typeof import('@repo/contract');
type Engine = typeof import('@repo/engine');

let server: ViteDevServer;
let book: BookModule;
let content: Contract['content'];
let W: Engine['ZONE_BOOK'];
let WORDS: number;

before(async () => {
  // The language is read from the page's address.
  Object.assign(globalThis, { location: new URL('http://localhost/play/?lang=en'), document: { documentElement: {} } });
  server = await createServer({
    root: fileURLToPath(new URL('..', import.meta.url)),
    server: { middlewareMode: true, hmr: false },
    appType: 'custom',
    logLevel: 'error',
    optimizeDeps: { noDiscovery: true, include: [] },
  });
  book = (await server.ssrLoadModule('/src/features/mmo/book.ts')) as BookModule;
  ({ content } = (await server.ssrLoadModule('@repo/contract')) as Contract);
  const engine = (await server.ssrLoadModule('@repo/engine')) as Engine;
  W = engine.ZONE_BOOK;
  WORDS = engine.ZONE_BOOK_WORDS;
});
after(() => server.close());

const row = (keys: readonly string[], key: string): number => {
  const i = keys.indexOf(key);
  assert.ok(i >= 0, key);
  return i;
};

test('the words of the server become the book', () => {
  const words = new Uint32Array(WORDS);
  const first = row(content.ACHIEVEMENT_KEYS, 'wet_ink');
  words[W.ACHIEVEMENTS + (first >>> 5)]! |= 1 << (first & 31);
  words[W.UNIQUES + 1] = 1 << 2;
  words[W.PAGES_BOSSES] = 1 | (7 << 16);
  words[W.DUELS_NEMESES] = 3 | (2 << 16);
  words[W.UPGRADE_RIFT_ZONES] = 9 | (12 << 8) | (25 << 16);
  words[W.BONDS] = 4 << 8;
  words[W.KILLS] = 25 | (200 << 16);
  words[W.KILLS + 1] = 65535 << 16;
  const b = book.readBook(words);
  assert.deepEqual([...b.achievements], [first]);
  assert.deepEqual([...b.uniques], [34]);
  assert.deepEqual([b.bosses, b.duels, b.nemeses, b.upgrade, b.rift, b.zones], [7, 3, 2, 9, 12, 25]);
  assert.deepEqual(b.bonds.slice(0, 3), [0, 4, 0]);
  assert.deepEqual(b.kills.slice(0, 5), [25, 200, 0, 65535, 0]);
  assert.equal(b.kills.length, content.MONSTER_KEYS.length);
});

test('monsters have 1 / 25 / 200 steps and bosses 1 / 5 / 20', () => {
  const inkblot = row(content.MONSTER_KEYS, 'inkblot');
  const boss = row(content.MONSTER_KEYS, content.BOSS_MONSTER_KEYS[0] ?? '');
  const steps = (m: number, kills: number[]): number[][] => kills.map((n) => Object.values(book.monsterStep(m, n)));
  assert.deepEqual(steps(inkblot, [0, 1, 25, 200]), [
    [0, 1],
    [1, 25],
    [2, 200],
    [3, 200],
  ]);
  assert.deepEqual(steps(boss, [0, 1, 5, 20]), [
    [0, 1],
    [1, 5],
    [2, 20],
    [3, 20],
  ]);
});

test('every goal kind of the content has its progress, and a reached one reads full', () => {
  const b = {
    ...book.NO_BOOK,
    kills: content.MONSTER_KEYS.map(() => 60000),
    uniques: new Set(content.UNIQUE_KEYS.keys()),
    bosses: 999,
    duels: 999,
    nemeses: 999,
    upgrade: 15,
    rift: 99,
    zones: 49,
  };
  content.ACHIEVEMENT_INFO.forEach((info, i) => {
    const key = content.ACHIEVEMENT_KEYS[i];
    assert.equal(book.achievementProgress(i, b, 99, 999), info.target, `${key}: ${info.kind}`);
    assert.equal(book.achievementProgress(i, book.NO_BOOK, 0, 0), 0, `${key}`);
    const reached = { ...book.NO_BOOK, achievements: new Set([i]) };
    assert.equal(book.achievementProgress(i, reached, 0, 0), info.target);
  });
});

test('every page title, unique title and achievement has text in both languages', () => {
  for (const lang of ['en', 'vi']) {
    const path = new URL(`../../../content/text/${lang}.json`, import.meta.url);
    const c = JSON.parse(readFileSync(path, 'utf8')) as Record<string, string>;
    const pages = book.monsterPages(c, book.NO_BOOK);
    const titles = pages.map((p) => p.title).filter(Boolean);
    assert.equal(titles.length, content.CHAPTER_KEYS.length);
    for (const key of [...titles, 'col_uniques_quarter', 'col_uniques_half', 'col_uniques_all']) {
      row(content.TITLE_KEYS, key);
      assert.ok(c[`title.${key}.name`], `${lang} ${key}`);
    }
    for (const key of content.ACHIEVEMENT_KEYS) {
      assert.ok(c[`achievement.${key}.name`] && c[`achievement.${key}.desc`], `${lang} ${key}`);
    }
  }
});
