// `pnpm --filter web test:i18n`: the language rules (src/shared/i18n/core.ts) under `node --test`.
import assert from 'node:assert/strict';
import { test } from 'node:test';

import { format, pickLang } from '../src/shared/i18n/core.ts';

test('?lang= beats the saved choice, which beats Vietnamese', () => {
  assert.equal(pickLang('', null), 'vi');
  assert.equal(pickLang('', 'en'), 'en');
  assert.equal(pickLang('', 'vi'), 'vi');
  assert.equal(pickLang('?lang=en', 'vi'), 'en');
  assert.equal(pickLang('?lang=en', null), 'en');
  assert.equal(pickLang('?lang=vi', 'en'), 'vi');
  assert.equal(pickLang('?lang=xx', 'en'), 'en');
  assert.equal(pickLang('?lang=xx', 'yy'), 'vi');
});

test('slots and plural forms', () => {
  const en = new Intl.PluralRules('en');
  const message = { one: '{count} foe', other: '{count} foes' };
  assert.equal(format(message, en, { count: 1 }), '1 foe');
  assert.equal(format(message, en, { count: 2 }), '2 foes');
  assert.equal(format({ other: '{count} địch' }, new Intl.PluralRules('vi'), { count: 1 }), '1 địch');
  assert.equal(format('{a} and {b}', en, { a: '$&' }), '$& and {b}');
  assert.equal(format('plain', en), 'plain');
});
