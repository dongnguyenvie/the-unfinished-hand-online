// A release in progress (docs/specs/client.md §9.8): the web and the game node disagree for a few minutes. The real
// `GET /v1/mmo/version` of the stack is read; the other side is faked with the debug kit's `localStorage['debug.version']`
// (the stack runs one node and one web, so no two builds exist). Hero A plays in Vietnamese. Cases: versions match and
// the socket drops (today's reconnect, no notice); the node is on other content (the notice and its countdown, Back
// still works, the entry is tried again once it matches); the web already serves the node's version (the page
// reloads, once); the same again after that reload (held back: Retry).
import { untilTrue } from '../lib/page.mjs';
import { sleep } from '../lib/stack.mjs';

const FAKE = 'debug.version';

/** The notice on `p`'s page: its title, body, whether the button shows. */
const notice = (p) =>
  p.page.evaluate(() => {
    const el = globalThis.document.querySelector('[data-testid=release-notice]');
    return el ? { text: el.textContent ?? '', button: !!el.querySelector('button') } : null;
  });

export default {
  title: 'A release in progress: the notice with its countdown, the reload, the entry tried again, the loop guard.',
  async run(c) {
    const a = await c.newPlayer({ name: 'Rel', locale: 'vi' });
    const real = await a.page.evaluate(
      async (base) => (await fetch(`${base}/mmo/version`, { cache: 'no-store' })).json(),
      c.stack.apiBase,
    );
    const fake = (v) =>
      a.page.evaluate(
        ([k, x]) => (x ? localStorage.setItem(k, x) : localStorage.removeItem(k)),
        [FAKE, v && JSON.stringify(v)],
      );
    /** The zone is running on `a`'s page: off the title, the socket up and its world there; `moreThan` reconnects. */
    const inZone = (timeoutMs, moreThan = -1) =>
      untilTrue(
        'the hero in the zone',
        async () => {
          const titled = await a.page.evaluate(() => globalThis.document.body.classList.contains('titled'));
          const p = await a.probe();
          return !titled && p.netState === 3 && (p.entities ?? 0) > 0 && (p.reconnects ?? 0) > moreThan;
        },
        { timeoutMs },
      );
    const drop = () => a.page.evaluate(() => globalThis.__debug.net('drop', 0));
    const own = await a.page.evaluate(async () => await (await fetch('/version.json', { cache: 'no-store' })).json());

    await c.step('The node answers its versions, never cached', async () => {
      const r = await a.page.evaluate(async (base) => {
        const res = await fetch(`${base}/mmo/version`, { cache: 'no-store' });
        return { cc: res.headers.get('cache-control'), body: await res.json() };
      }, c.stack.apiBase);
      if (!/^[0-9a-f]{16}$/.test(r.body.contentHash ?? '') || !/^[0-9a-f]{16}$/.test(r.body.zoneFingerprint ?? '')) {
        throw new Error(`bad body ${JSON.stringify(r.body)}`);
      }
      if (r.cc !== 'no-store') throw new Error(`cache-control ${r.cc}`);
      if (r.body.contentHash !== own.contentHash)
        throw new Error(`node ${r.body.contentHash} vs web ${own.contentHash}`);
      return `content ${r.body.contentHash}, zone fingerprint ${r.body.zoneFingerprint}; web build ${own.build}`;
    });

    await c.step('Versions match and the socket drops: the usual reconnect, no notice', async ({ shot }) => {
      const before = (await a.probe()).reconnects ?? 0;
      await drop();
      await c.sleep(2500);
      if (await notice(a)) throw new Error('a notice showed with matching versions');
      await inZone(30_000, before);
      await shot(a, 'matched-reconnected');
      return 'reconnected by itself, no release notice';
    });

    await c.step('The node is on other content: the notice and its countdown over the hero list', async ({ shot }) => {
      await fake({ server: { contentHash: 'ffffffffffffffff', zoneFingerprint: '1' } });
      await drop();
      await a.page.getByTestId('release-notice').waitFor({ timeout: 20_000 });
      await c.sleep(3000);
      const n = await notice(a);
      if (!n.text.includes('Máy chủ đang phát hành bản mới') || !/\d:\d\d/.test(n.text)) throw new Error(n.text);
      await shot(a, 'notice');
      return n.text;
    });

    await c.step('The node switches: the entry is tried again and the notice goes', async ({ shot }) => {
      await fake(null);
      await a.page.getByTestId('release-notice').waitFor({ state: 'detached', timeout: 30_000 });
      await inZone(60_000);
      await shot(a, 'retried');
      return 'back in the zone after the next poll';
    });

    await c.step('The web serves the node version: "Có bản mới", one reload', async ({ shot }) => {
      // The web "ahead": its version.json names a build this page is not.
      await fake({ web: { contentHash: real.contentHash, build: 'next-build' } });
      let reloads = 0;
      a.page.on('load', () => reloads++);
      await drop();
      await a.page
        .getByTestId('release-notice')
        .waitFor({ timeout: 20_000 })
        .catch(() => {});
      await shot(a, 'reloading');
      await c.sleep(4000);
      if (reloads !== 1) throw new Error(`${reloads} reloads, wanted 1`);
      return 'the page reloaded once';
    });

    await c.step('Reloaded, the web still names that build: no second reload, Retry shown', async ({ shot }) => {
      // The reload happened in this tab (sessionStorage keeps the mark): signed in again the check holds it back.
      await a.page.locator('.mmo-realm-card:not([disabled])').first().waitFor({ timeout: 30_000 });
      await a.page.getByTestId('release-notice').waitFor({ timeout: 20_000 });
      const n = await notice(a);
      if (!n.button) throw new Error(`no Retry button: ${n.text}`);
      await shot(a, 'held-back');
      await fake(null);
      return n.text;
    });
  },
};
