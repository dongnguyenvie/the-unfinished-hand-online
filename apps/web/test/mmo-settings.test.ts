// `pnpm --filter web test:settings`: the stored settings' Graphics default and its one-time migration
// (docs/decisions.md, "Graphics default Low"), with a stand-in localStorage.
import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';

const store = new Map<string, string>();
Object.defineProperty(globalThis, 'localStorage', {
  configurable: true,
  value: {
    getItem: (k: string) => store.get(k) ?? null,
    setItem: (k: string, v: string) => void store.set(k, String(v)),
    removeItem: (k: string) => void store.delete(k),
    clear: () => store.clear(),
  },
});

const { loadSettings, saveSettings } = await import('../src/features/mmo/mmo-settings.ts');

const KEY = 'mmo.settings.v1';
const put = (v: object): void => void store.set(KEY, JSON.stringify(v));

beforeEach(() => store.clear());

test('a fresh install gets Low', () => {
  assert.equal(loadSettings().graphics, 'low');
  assert.equal(loadSettings('u1').graphics, 'low');
});

test("a stored 'auto' without the mark becomes 'low'", () => {
  put({ graphics: 'auto', frameRate: 60 });
  assert.equal(loadSettings().graphics, 'low');
  store.set('mmo.settings.acct.u1', JSON.stringify({ graphics: 'auto' }));
  assert.equal(loadSettings('u1').graphics, 'low');
});

test("a stored 'high', 'medium' or 'low' stays", () => {
  for (const g of ['high', 'medium', 'low'] as const) {
    put({ graphics: g });
    assert.equal(loadSettings().graphics, g);
  }
});

test("'auto' with the mark stays 'auto'", () => {
  put({ graphics: 'auto', graphicsDefault: 2 });
  assert.equal(loadSettings().graphics, 'auto');
});

test('a choice saved after the migration is kept', () => {
  put({ graphics: 'auto' });
  const s = loadSettings();
  assert.equal(s.graphics, 'low');
  saveSettings({ ...s, graphics: 'auto' });
  assert.equal(loadSettings().graphics, 'auto');
  saveSettings({ ...s, graphics: 'high' }, 'u1');
  assert.equal(loadSettings('u1').graphics, 'high');
  assert.equal(loadSettings().graphics, 'high');
});

test('settings from before Graphics (quality) load as Low', () => {
  put({ quality: 'high' });
  assert.equal(loadSettings().graphics, 'low');
  put({ quality: 'lite' });
  assert.equal(loadSettings().graphics, 'low');
});

test("the Scrapers' taunts show until they are hidden, and stay hidden once saved", () => {
  assert.equal(loadSettings().hideScraperTaunts, false, 'off by default');
  put({ hideScraperTaunts: 'yes' });
  assert.equal(loadSettings().hideScraperTaunts, false, 'anything but true is off');
  const s = loadSettings();
  saveSettings({ ...s, hideScraperTaunts: true }, 'u1');
  assert.equal(loadSettings('u1').hideScraperTaunts, true);
  assert.equal(loadSettings().hideScraperTaunts, true, 'saved for the browser too');
});

test('world news banners are on by default and stay off once saved', () => {
  assert.equal(loadSettings().newsToasts, true, 'on by default');
  put({ newsToasts: 'no' });
  assert.equal(loadSettings().newsToasts, true, 'anything but false is on');
  const s = loadSettings();
  saveSettings({ ...s, newsToasts: false }, 'u2');
  assert.equal(loadSettings('u2').newsToasts, false);
  assert.equal(loadSettings().newsToasts, false, 'saved for the browser too');
});
