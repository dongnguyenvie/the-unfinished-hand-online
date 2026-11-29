// `pnpm --filter web test:site`: the crafting and upgrade rates page (/rates/, /vi/rates/) against the game data.
// It renders the page the way the build does, reads every number back from its `data-k` cells, and compares the whole
// set with values worked out here from content/gen/site-rates.json (the sim's own tables, `rb_bin_site_rates`) and
// content/recipes.json and gems.json. A missing, extra or different number fails, in either language.
// Needs `pnpm generate` (content/gen) first.
import assert from 'node:assert/strict';
import { test } from 'node:test';

import { LANGS, type Lang } from '../src/shared/i18n/core.ts';
import { loadSiteData, type Mats, type SiteData } from '../src/site/build/data.ts';
import { pageAt, pageUrl } from '../src/site/pages.ts';
import { renderPage } from '../src/site/render/index.ts';
import { SITE_TEXT } from '../src/site/render/layout.ts';
import { RARITIES } from '../src/site/render/rates.ts';

const data = loadSiteData();
const ASSETS = { script: '/site.js', css: [], origin: '' };

type Want = number | string;

/** Every `data-k` key of the page and the value the data says it must show. */
function expected(d: SiteData, lang: Lang): Map<string, Want> {
  const w = new Map<string, Want>();
  const r = d.rates;
  const mats = (prefix: string, list: readonly Mats[]): void => {
    for (const m of list) w.set(`${prefix}.${m.material}`, m.count);
  };

  w.set('upgrade.stat_pct', r.upgrade.stat_pct);
  w.set('upgrade.max', r.upgrade.max);
  w.set('upgrade.drop_at', r.upgrade.drop_at);
  assert.equal(r.upgrade.levels.length, r.upgrade.max, 'one upgrade row per level');
  for (const l of r.upgrade.levels) {
    w.set(`upgrade.${l.to}.to`, l.to);
    w.set(`upgrade.${l.to}.chance`, l.chance);
    w.set(`upgrade.${l.to}.fail`, l.drops_on_fail ? SITE_TEXT[lang].rates.dropsOne : SITE_TEXT[lang].rates.stays);
    assert.equal(
      l.drops_on_fail,
      l.to - 1 >= r.upgrade.drop_at,
      `+${l.to}: a fail drops a level from +${r.upgrade.drop_at}`,
    );
    assert.equal(l.gold.length, r.ilvls.length);
    l.gold.forEach((g, i) => w.set(`upgrade.${l.to}.gold.${i}`, g));
    mats(`upgrade.${l.to}.mat`, l.materials);
  }

  const s = r.sockets;
  w.set('socket.max', s.max);
  w.set('socket.combine_count', s.combine_count);
  for (const x of s.slots) w.set(`socket.slot.${x.slot}`, x.sockets);
  s.add_gold.forEach((g, i) => w.set(`socket.add.${i}`, g));
  s.unsocket_gold.forEach((g, i) => w.set(`socket.unsocket.${i + 1}`, g));

  for (const g of d.gems) {
    w.set(`gem.${g.id}.grade`, g.grade);
    for (const where of ['weapon', 'armor', 'jewelry'] as const) {
      const v = g[where].value;
      w.set(`gem.${g.id}.${where}`, v < 1 ? Math.round(v * 1000) / 10 : v);
    }
    if (g.next) w.set(`gem.${g.id}.combine`, g.combine_gold);
  }

  for (const x of r.imprint) {
    x.gold.forEach((g, i) => w.set(`imprint.${x.rarity}.gold.${i}`, g));
    x.materials.forEach((list, i) => mats(`imprint.${x.rarity}.mat.${i}`, list));
  }
  for (const x of r.reroll) {
    x.gold.forEach((g, i) => w.set(`reroll.${x.rarity}.gold.${i}`, g));
    x.second_gold.forEach((g, i) => w.set(`reroll.${x.rarity}.again.${i}`, g));
    mats(`reroll.${x.rarity}.mat`, x.materials);
    mats(`reroll.${x.rarity}.again.mat`, x.materials);
  }

  const q = r.rarity;
  w.set('drops.full_ilvl', q.ilvls[q.ilvls.length - 1] ?? 1);
  w.set('drops.boss_unique', q.boss_unique_pct);
  w.set('drops.smart_loot', q.smart_loot_pct);
  for (const x of q.drops) {
    w.set(`drops.${x.rank}.sure`, x.sure);
    w.set(`drops.${x.rank}.extra`, x.extra_pct);
  }
  for (const x of q.rows) {
    let sum = 0;
    for (const id of RARITIES) {
      const v = x.pct[id] ?? 0;
      sum += v;
      w.set(`rarity.${x.min_ilvl}.${x.rank}.${x.tier}.${id}`, v);
    }
    assert.ok(Math.abs(sum - 100) < 0.1, `rarity ${x.min_ilvl}/${x.rank}/${x.tier} sums to ${sum}%`);
  }

  for (const x of d.recipes) {
    w.set(`recipe.${x.id}.ilvl.0`, x.ilvl[0]);
    w.set(`recipe.${x.id}.ilvl.1`, x.ilvl[1]);
    w.set(`recipe.${x.id}.gold`, x.gold);
    mats(`recipe.${x.id}.mat`, x.materials);
  }
  return w;
}

const unescape = (s: string): string =>
  s
    .replace(/&quot;/g, '"')
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&amp;/g, '&');

/** The page's keyed cells; a key used twice fails. */
function shown(html: string): Map<string, string> {
  const out = new Map<string, string>();
  for (const m of html.matchAll(/<span data-k="([^"]+)">([^<]*)<\/span>/g)) {
    const key = unescape(m[1] ?? '');
    assert.ok(!out.has(key), `${key} is shown twice`);
    out.set(key, unescape(m[2] ?? ''));
  }
  return out;
}

/** `1,164` / `1.164` / `13,29%` -> a number, by the page's number style; null when it is not one. */
function parse(text: string, lang: Lang): number | null {
  let t = text.replace(/[%+\s\u00a0]/g, '');
  t = lang === 'vi' ? t.replace(/\./g, '').replace(',', '.') : t.replace(/,/g, '');
  return /^-?\d+(\.\d+)?$/.test(t) ? Number(t) : null;
}

for (const lang of LANGS) {
  test(`the ${lang} rates page shows exactly the game's numbers`, () => {
    const page = pageAt(pageUrl(lang, 'rates'));
    assert.deepEqual(page, { lang, id: 'rates' });
    const got = shown(renderPage(lang, 'rates', data, ASSETS));
    const want = expected(data, lang);
    assert.ok(want.size > 300, `only ${want.size} numbers expected: is content/gen/site-rates.json complete?`);

    const missing = [...want.keys()].filter((k) => !got.has(k));
    const extra = [...got.keys()].filter((k) => !want.has(k));
    assert.deepEqual(missing, [], 'numbers the data has and the page does not show');
    assert.deepEqual(extra, [], 'numbers the page shows that the data does not explain');

    for (const [key, value] of want) {
      const text = got.get(key) ?? '';
      if (typeof value === 'string') {
        assert.equal(text, value, key);
        continue;
      }
      const n = parse(text, lang);
      assert.ok(n !== null, `${key}: "${text}" is not a number`);
      // Pages print up to three decimals (toLocaleString).
      assert.ok(
        Math.abs(n - value) < 0.0005 + Math.abs(value) * 1e-9,
        `${key}: page shows "${text}", data has ${value}`,
      );
    }
  });
}

test('every keyed cell of the English page is keyed the same in Vietnamese', () => {
  const en = shown(renderPage('en', 'rates', data, ASSETS));
  const vi = shown(renderPage('vi', 'rates', data, ASSETS));
  assert.deepEqual([...vi.keys()].sort(), [...en.keys()].sort());
});
