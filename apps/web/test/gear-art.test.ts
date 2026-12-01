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
type Values = typeof import('../src/features/mmo/item-values.ts');

let server: ViteDevServer;
let gear: Gear;
let icons: Icons;
let content: Content;
let values: Values;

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
  values = (await server.ssrLoadModule('/src/features/mmo/item-values.ts')) as Values;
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

/** The forms of the mount slot. */
const MOUNT_FORMS = new Set(['steed', 'stag', 'quillbird']);

test('no two bases share a silhouette', () => {
  const seen = new Map<string, string>();
  content.ITEM_BASE_KEYS.forEach((key, base) => {
    const art = gear.itemArt({ base, unique: -1, tier: 0 })!;
    // A mount is a colour variant of its figure (docs/content/variety.md): it must differ in outline or pencils.
    const mount = MOUNT_FORMS.has(content.ITEM_BASE_ART[base]!.form);
    const shape = mount ? JSON.stringify(art) : outline(art);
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

test('percent affixes read as percentages, in the language’s way of writing them', () => {
  const affix = (key: string) => (content.AFFIX as Readonly<Record<string, number>>)[key]!;
  assert.equal(values.affixValue(affix('critChance'), 0.034, 'en'), '3.4%');
  assert.equal(values.affixValue(affix('critChance'), 0.034, 'vi'), '3,4%');
  assert.equal(values.affixValue(affix('lifePct'), 0.12, 'en'), '12%');
  assert.equal(values.affixValue(affix('might'), 14, 'en'), '14');
  assert.equal(values.affixValue(affix('lifeRegen'), 1.25, 'en'), '1.3');
  assert.equal(values.affixValue(affix('life'), 1500, 'en'), '1500');
  // Every affix content scales as a percentage has values below 1 at level 1: a fraction.
  content.AFFIX_PCT.forEach((pct, i) => {
    if (pct) assert.match(values.affixValue(i, 0.05, 'en'), /%$/, content.AFFIX_KEYS[i]);
  });
});

// The same cases as `a_unique_power_value_follows_its_roll_and_level` (rb_sim_world tests/item_variety.rs).
test('a unique power value follows its roll and level, as the sim computes it', () => {
  const unique = (key: string) => (content.UNIQUE as Readonly<Record<string, number>>)[key]!;
  const at = (key: string, roll: number | null, ilvl: number) => values.uniquePower(unique(key), roll, ilvl)!;
  const close = (a: number, b: number) => assert.ok(Math.abs(a - b) < 1e-4, `${a} is not ${b}`);
  close(at('redline', 0, 1).value, 0.7);
  close(at('redline', 65_535, 51).value, 1.44);
  close(at('redline', null, 51).value, 1.140005);
  assert.equal(at('kitebreaker', 65_535, 60).value, 2);
  assert.equal(at('kitebreaker', 0, 60).value, 1);
  assert.equal(at('redline', 0, 1).format, 'pct');
  const seconds = (n: string) => `${n} s`;
  assert.equal(values.formatValue(0.84, 'pct', 'en', seconds), '84%');
  assert.equal(values.formatValue(0.3, 'sec', 'en', seconds), '0.3 s');
  assert.equal(values.uniquePower(9999, null, 1), null);
});

test('every look tessellates into a mesh the pass can draw', () => {
  const refs = [
    ...content.ITEM_BASE_KEYS.map((_, base) => ({ base, unique: -1 })),
    ...content.UNIQUE_KEYS.map((_, unique) => ({ base: -1, unique })),
  ];
  let most = 0;
  let count = 0;
  const from = performance.now();
  for (const ref of refs) {
    for (let tier = 0; tier < gear.TIERS; tier++) {
      const art = gear.itemArt({ ...ref, tier })!;
      const mesh = gear.gearMesh(art);
      const vertices = mesh.vertices.length / gear.VERTEX_FLOATS;
      // Drawn with 16-bit indices.
      assert.ok(vertices > 0 && vertices < 65_536, `${vertices} vertices`);
      assert.ok(mesh.indices.length > 0 && mesh.indices.length % 3 === 0);
      assert.ok(mesh.indices.every((i) => i < vertices));
      assert.ok(mesh.vertices.every(Number.isFinite));
      most = Math.max(most, vertices);
      count++;
    }
  }
  const each = (performance.now() - from) / count;
  console.log(`# ${count} looks, at most ${most} vertices, ${each.toFixed(2)} ms to tessellate one (with checks)`);
});
