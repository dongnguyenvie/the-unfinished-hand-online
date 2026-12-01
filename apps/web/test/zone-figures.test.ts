// The figures a zone's entry warms on ANGLE D3D11 (features/mmo/zone-figures.ts): by the instance key, every monster
// the instance can hold and no more, and the neighbours' for the compiles ahead. Needs `pnpm generate`. Vite loads the
// TypeScript, as the page does.
import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { fileURLToPath } from 'node:url';

import { createServer, type ViteDevServer } from 'vite';

type Figures = typeof import('../src/features/mmo/zone-figures.ts');
type Content = typeof import('@repo/contract').content;

let server: ViteDevServer;
let figures: Figures;
let content: Content;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL('..', import.meta.url)),
    logLevel: 'error',
    server: { middlewareMode: true, hmr: false },
    appType: 'custom',
    // Nothing is pre-bundled for a test: the scan would still run as the server closes, and report that.
    optimizeDeps: { noDiscovery: true, include: [] },
  });
  figures = (await server.ssrLoadModule('/src/features/mmo/zone-figures.ts')) as Figures;
  content = ((await server.ssrLoadModule('@repo/contract')) as { content: Content }).content;
});

after(() => server.close());

const of = (key: string, cls = 'warden'): string[] => {
  const out = figures.zoneFigures(key, cls);
  assert.ok(out, `${key} has a list`);
  return out;
};
const arch = (monster: string): string => {
  const row = (content.MONSTER_KEYS as readonly string[]).indexOf(monster);
  assert.ok(row >= 0, monster);
  return content.MONSTER_LOOK[row]![0];
};
const figureCount = (): number => new Set(content.MONSTER_LOOK.map((m) => m[0])).size;

test("a dungeon warms its theme's roster and boss, not every figure", () => {
  const crypt = of('dg:2:-1:3:0');
  for (const m of ['frame_hanger', 'inkblot', 'wisp', 'shroud_of_varnam']) assert.ok(crypt.includes(arch(m)), m);
  assert.ok(!crypt.includes(arch('the_pourer')), 'the cave boss is not in a crypt');
  const cave = of('rd:2:-1:3:1');
  for (const m of ['puffcap', 'shellsnap', 'the_pourer']) assert.ok(cave.includes(arch(m)), m);
  assert.ok(crypt.length < figureCount() / 2, `${crypt.length} of ${figureCount()} monster figures`);
});

test('a rift, whose key names no theme, warms both rosters', () => {
  for (const key of ['rf:0:0:3:99', 'wr:0:0:12:3:99']) {
    const rift = of(key);
    for (const m of ['shroud_of_varnam', 'the_pourer']) assert.ok(rift.includes(arch(m)), `${key} ${m}`);
  }
});

test('every lair warms its boss, and a summoner its summons', () => {
  const lairs = Object.keys(content.LAIR_MONSTERS).map(Number);
  assert.ok(lairs.length > 0);
  for (const boss of lairs) {
    const list = of(`lr:0:0:${boss}:7`);
    for (const row of content.LAIR_MONSTERS[boss]!) assert.ok(list.includes(content.MONSTER_LOOK[row]![0]));
  }
  assert.ok(
    lairs.some((b) => content.LAIR_MONSTERS[b]!.length > 1),
    'some lair boss calls others in',
  );
});

test('an arena has no monsters; the jail and events warm every figure', () => {
  const arena = of('ar:3');
  assert.deepEqual(arena, of('ar:1'));
  assert.ok(!arena.includes(arch('the_pourer')));
  assert.equal(figures.zoneFigures('jail', 'warden'), null);
  assert.equal(figures.zoneFigures('ev:0:0:1:2:0:8', 'warden'), null);
});

test("the neighbours' figures are those the zone does not show itself, the nearer side first", () => {
  const here = new Set(of('ow:0:0'));
  const north = figures.neighbourFigures('ow:0:0', 'warden', 0, -500);
  const east = figures.neighbourFigures('ow:0:0', 'warden', 500, 0);
  assert.ok(north.length > 0);
  assert.ok(north.every((id) => !here.has(id)));
  assert.equal(new Set(north).size, north.length);
  assert.deepEqual([...north].sort(), [...east].sort());
  const first = (key: string): string => of(key).find((id) => !here.has(id))!;
  assert.equal(north[0], first('ow:0:-1'));
  assert.equal(east[0], first('ow:1:0'));
  assert.deepEqual(figures.neighbourFigures('dg:2:-1:3:0', 'warden', 0, 0), []);
});
