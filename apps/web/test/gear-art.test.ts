// `pnpm --filter web test:gear`: the item art rules (docs/content/variety.md) over the generated content: every
// base and unique draws, every tier changes the outline, the parts fit the shader's row, and icons follow.
// Needs `pnpm generate`. Vite loads the TypeScript, as the page does.
import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { fileURLToPath } from 'node:url';

import { createServer, type ViteDevServer } from 'vite';

type Gear = typeof import('@repo/renderer-three/gear');
type Icons = typeof import('../src/features/world/icons');
type Content = typeof import('@repo/contract').content;

let server: ViteDevServer;
let gear: Gear;
let icons: Icons;
let content: Content;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL('..', import.meta.url)),
    logLevel: 'error',
    server: { middlewareMode: true, hmr: false },
    appType: 'custom',
  });
  gear = (await server.ssrLoadModule('@repo/renderer-three/gear')) as Gear;
  icons = (await server.ssrLoadModule('/src/features/world/icons.ts')) as Icons;
  content = ((await server.ssrLoadModule('@repo/contract')) as { content: Content }).content;
});

after(() => server.close());

/** The outline only: where the parts are and how big, not their pencils. */
const outline = (parts: ReturnType<Gear['itemArt']> & object): string =>
  JSON.stringify(parts.parts.map((p) => [p.k, p.ax, p.ay, p.bx, p.by, p.r1, p.r2, p.mirror]));

test('every base draws at every tier, and each tier has its own silhouette', () => {
  content.ITEM_BASE_KEYS.forEach((key, base) => {
    const seen = new Set<string>();
    for (let tier = 0; tier < gear.TIERS; tier++) {
      const art = gear.itemArt({ base, unique: -1, tier });
      assert.ok(art, key);
      assert.ok(art.parts.length > 0 && art.parts.length <= gear.MAX_PARTS, `${key} tier ${tier}`);
      for (const p of art.parts) {
        assert.ok([p.ax, p.ay, p.bx, p.by, p.r1, p.r2, p.z].every(Number.isFinite), `${key} tier ${tier}`);
      }
      seen.add(outline(art));
    }
    assert.equal(seen.size, gear.TIERS, `${key}: tiers look the same`);
  });
});

test('no two bases share a silhouette', () => {
  const seen = new Map<string, string>();
  content.ITEM_BASE_KEYS.forEach((key, base) => {
    const shape = outline(gear.itemArt({ base, unique: -1, tier: 0 })!);
    assert.equal(seen.get(shape), undefined, `${key} looks like ${seen.get(shape)}`);
    seen.set(shape, key);
  });
});

test('a unique adds its ornament to its base and keeps within the row', () => {
  content.UNIQUE_KEYS.forEach((key, unique) => {
    const { base } = content.UNIQUE_ART[unique]!;
    for (let tier = 0; tier < gear.TIERS; tier++) {
      const plain = gear.itemArt({ base, unique: -1, tier })!;
      const own = gear.itemArt({ base: -1, unique, tier })!;
      // The ornament fits whole: nothing was cut to fit the row.
      assert.ok(own.parts.length > plain.parts.length, `${key} tier ${tier}`);
      assert.ok(own.parts.length < gear.MAX_PARTS, `${key} tier ${tier}: ${own.parts.length} parts`);
    }
  });
});

test('item levels fall into the five tiers', () => {
  assert.deepEqual([1, 9, 10, 22, 36, 55, 99].map(gear.tierOf), [0, 0, 1, 2, 3, 4, 4]);
});

test('an appearance word names its row, tier and rarity', () => {
  assert.equal(gear.decodePiece(gear.NO_PIECE), null);
  assert.deepEqual(gear.decodePiece(7 | (3 << 10) | (2 << 13)), { base: 7, unique: -1, tier: 3, rarity: 2 });
  assert.deepEqual(gear.decodePiece(5 | 0x200 | (1 << 10) | (4 << 13)), { base: -1, unique: 5, tier: 1, rarity: 4 });
});

test('rarity changes the icon, and every item has one', () => {
  const icon = (base: number, rarity: number) => icons.itemIcon({ base, unique: -1, tier: 2 }, rarity);
  content.ITEM_BASE_KEYS.forEach((key, base) => {
    const drawn = [0, 1, 2, 3].map((r) => icon(base, r));
    assert.ok(drawn[0]!.startsWith('<svg'), key);
    assert.ok(!drawn[0]!.includes('NaN') && !drawn[0]!.includes('Infinity'), key);
    assert.equal(new Set(drawn).size, 4, `${key}: rarities look the same`);
  });
  content.UNIQUE_KEYS.forEach((key, unique) => {
    const art = content.UNIQUE_ART[unique]!;
    assert.ok(icons.itemIcon({ base: art.base, unique, tier: 2 }, 4).startsWith('<svg'), key);
    const set = art.set >= 0;
    assert.equal(gear.rarityClass(4, unique) === gear.RarityClass.set, set, key);
  });
});
