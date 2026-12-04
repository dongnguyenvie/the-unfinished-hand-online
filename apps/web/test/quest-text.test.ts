// `pnpm --filter web test:quests`: every objective of the shipped quests is phrased in the journal
// (features/mmo/story-text.ts), in both languages; none falls through to "Carry on". Needs `pnpm generate`. Vite loads
// the TypeScript.
import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { fileURLToPath } from 'node:url';

import { createServer, type ViteDevServer } from 'vite';

type Text = typeof import('../src/features/mmo/story-text.ts');
type Story = typeof import('@repo/contract').story;

let server: ViteDevServer;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL('..', import.meta.url)),
    logLevel: 'error',
    server: { middlewareMode: true, hmr: false },
    appType: 'custom',
    optimizeDeps: { noDiscovery: true, include: [] },
  });
});

after(() => server.close());

for (const lang of ['en', 'vi'] as const) {
  test(`every shipped objective has its own line (${lang})`, async () => {
    // The language is read from the page's address once per module graph.
    Object.assign(globalThis, {
      location: new URL(`http://localhost/play/?lang=${lang}`),
      document: { documentElement: {} },
    });
    server.moduleGraph.invalidateAll();
    const words = (await server.ssrLoadModule('/src/features/mmo/story-text.ts')) as Text;
    const { story } = (await server.ssrLoadModule('@repo/contract')) as { story: Story };
    const i18n = (await server.ssrLoadModule('/src/shared/i18n/index.ts')) as typeof import('../src/shared/i18n');
    const content = (await server.ssrLoadModule(`/../../content/text/${lang}.json`)) as {
      default: Record<string, string>;
    };
    assert.equal(i18n.lang, lang);
    const other = i18n.t('quest.obj.other');
    const fallen: string[] = [];
    for (const [id, quest] of story.QUESTS.entries()) {
      for (const stage of quest.stages) {
        for (const o of stage.objectives) {
          const line = words.objectiveLine(content.default, o);
          // A raw key or an unfilled slot is no line either.
          if (line.includes(other) || /\{|\.name\b/.test(line)) {
            fallen.push(`${words.questKey(id)}/${stage.id} ${o.kind}: ${line}`);
          }
        }
      }
    }
    assert.deepEqual(fallen, []);

    // Every box of the Register names its rewards: an unknown key here left the whole tab empty.
    const register = (await server.ssrLoadModule(
      '/src/features/mmo/register-text.ts',
    )) as typeof import('../src/features/mmo/register-text.ts');
    for (const box of [...story.REGISTER.firstSheet, ...story.REGISTER.repeatSheet]) {
      for (const level of [1, 99]) {
        const lines = register.registerRewardLines(content.default, box.rewards, level);
        assert.ok(lines.length > 0);
        for (const line of lines) assert.doesNotMatch(line, /^$|\{|undefined|\.name\b/);
      }
    }
  });
}

test('a count nobody reaches is not shown', async () => {
  const words = (await server.ssrLoadModule('/src/features/mmo/story-text.ts')) as Text;
  assert.equal(words.countText(1, 3), ' (1/3)');
  assert.equal(words.countText(0, 1), '');
  assert.equal(words.countText(12, 65535), '');
});
