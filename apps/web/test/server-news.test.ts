// `node --test test/server-news.test.ts`: server news parsing (mmo.md §11.1) for known and unknown payloads.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { NEWS_TAG, parseNews, type NewsTranslate } from '../src/features/mmo/news.ts';
import { format } from '../src/shared/i18n/core.ts';
import { en } from '../src/shared/i18n/locales/en.ts';
import { vi } from '../src/shared/i18n/locales/vi.ts';

const CONTENT = {
  'monster.ashen_warden.name': 'Ashen Warden',
  'item_base.iron_blade.name': 'Iron Blade',
  'unique.cinderbrand.name': 'Cinderbrand',
};

const trEn: NewsTranslate = (key, params) => format(en[key], new Intl.PluralRules('en'), params);
const trVi: NewsTranslate = (key, params) => format(vi[key] ?? en[key], new Intl.PluralRules('vi'), params);

test('NEWS_TAG starts with a control character', () => {
  assert.equal(NEWS_TAG, '\u0001news');
});

test('parses boss kills (solo, one helper, multiple helpers) in English and Vietnamese', () => {
  assert.deepEqual(parseNews('Alin', 'boss|ashen_warden|0', CONTENT, trEn), {
    text: 'Alin slew Ashen Warden.',
    toast: true,
  });
  assert.deepEqual(parseNews('Alin', 'boss|ashen_warden|1', CONTENT, trEn), {
    text: 'Alin and 1 other slew Ashen Warden.',
    toast: true,
  });
  assert.deepEqual(parseNews('Alin', 'boss|ashen_warden|3', CONTENT, trEn), {
    text: 'Alin and 3 others slew Ashen Warden.',
    toast: true,
  });

  assert.equal(parseNews('Alin', 'boss|ashen_warden|0', CONTENT, trVi)?.text, 'Alin vừa hạ gục Ashen Warden.');
  assert.equal(
    parseNews('Alin', 'boss|ashen_warden|2', CONTENT, trVi)?.text,
    'Alin cùng 2 người khác vừa hạ gục Ashen Warden.',
  );
});

test('parses legendary and unique rare finds with item name and rarity colour', () => {
  assert.deepEqual(parseNews('Bram', 'rare|legendary||iron_blade|ember_edge', CONTENT, trEn), {
    text: 'Bram found Iron Blade.',
    toast: true,
    item: 'Iron Blade',
    itemRarity: 'legendary',
  });
  assert.deepEqual(parseNews('Bram', 'rare|unique|cinderbrand|iron_blade|', CONTENT, trEn), {
    text: 'Bram found Cinderbrand.',
    toast: true,
    item: 'Cinderbrand',
    itemRarity: 'unique',
  });

  const v = parseNews('Bram', 'rare|unique|cinderbrand|iron_blade|', CONTENT, trVi);
  assert.equal(v?.text, 'Bram vừa nhặt được Cinderbrand.');
  assert.equal(v?.toast, true);
  assert.equal(v?.item, 'Cinderbrand');
  assert.equal(v?.itemRarity, 'unique');
});

test('parses duel streaks without toast', () => {
  assert.deepEqual(parseNews('Cora', 'duel|5', CONTENT, trEn), {
    text: 'Cora won 5 duels in a row.',
    toast: false,
  });
  assert.deepEqual(parseNews('Cora', 'duel|10', CONTENT, trVi), {
    text: 'Cora vừa thắng 10 trận tỉ thí liên tiếp.',
    toast: false,
  });
});

test('unknown or malformed news tag text returns null cleanly', () => {
  assert.equal(parseNews('Alin', 'unknown|foo|bar', CONTENT, trEn), null);
  assert.equal(parseNews('Alin', 'boss|ashen_warden|-1', CONTENT, trEn), null);
  assert.equal(parseNews('Alin', 'boss|ashen_warden', CONTENT, trEn), null);
  assert.equal(parseNews('Alin', 'rare|common||iron_blade|', CONTENT, trEn), null);
  assert.equal(parseNews('Alin', 'rare|legendary|||', CONTENT, trEn), null);
  assert.equal(parseNews('Alin', 'duel|0', CONTENT, trEn), null);
  assert.equal(parseNews('Alin', 'duel|abc', CONTENT, trEn), null);
  assert.equal(parseNews('', 'duel|5', CONTENT, trEn), null);
  assert.equal(parseNews('Alin', '', CONTENT, trEn), null);
});
