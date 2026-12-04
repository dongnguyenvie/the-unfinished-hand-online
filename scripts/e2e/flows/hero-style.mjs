// The Hero style setting (docs/specs/client.md §10.3): a hero made on the title in the new style, then walking, fighting
// and in better gear; classic and back while it stands in view; a reload that keeps the choice and draws with its strokes; `?hero=old`; a page whose
// hero file does not come (the classic hero, no error the player sees); a phone. Each page counts the hero files it asked for.
import { spawn } from '../lib/audio.mjs';
import { Account } from '../lib/api.mjs';
import { untilTrue } from '../lib/page.mjs';
import { sleep } from '../lib/stack.mjs';

const PHONE = { width: 844, height: 390, dpr: 2, touch: true };

/** Where the modelled hero's and the classic figure's meshes are on `p` (PencilView.meshFiguresInfo). */
const states = (p) =>
  p.dbg((d) => {
    const s = d.meshFiguresInfo()?.states ?? {};
    return { hero: s.hero ?? '', humanoid: s.humanoid ?? '' };
  });
const until = (p, what, test) =>
  untilTrue(what, async () => ((s) => (test(s) ? s : null))(await states(p)), { timeoutMs: 30_000 });

/** Counts the figure files a page asks for, by name; call before it opens the game. */
function files(p) {
  const got = [];
  p.page.on('request', (r) => {
    const m = /\/(hero|humanoid-\w+)(?:-[\w-]{8})?\.(?:bin|glb)/.exec(r.url());
    // Not the dev server's modules that only hold a file's address.
    if (m && r.resourceType() === 'fetch') got.push(m[1]);
  });
  return got;
}

/** The page's shaders from its next load on: how many, and how many are made with the new strokes (pencil/strokes.js). */
const watchShaders = (p) =>
  p.page.addInitScript(() => {
    const seen = (globalThis.__shaders = { all: 0, strokes: 0 });
    const set = globalThis.WebGL2RenderingContext.prototype.shaderSource;
    globalThis.WebGL2RenderingContext.prototype.shaderSource = function (shader, text) {
      seen.all++;
      if (/#define FORM_STROKES/.test(text)) seen.strokes++;
      return set.call(this, shader, text);
    };
  });
const shaders = (p) => p.page.evaluate(() => globalThis.__shaders);

async function pick(p, style) {
  await p.openPanel('settings');
  await p.page.getByTestId(`hero-style-${style}`).click();
}

export default {
  title: 'Hero style New and Classic: made, played, dressed, switched, reloaded, without its file, on a phone.',
  async run(c) {
    let p;
    let got;
    await c.step('A hero made on the title, in the new style', async ({ shot }) => {
      const name = `Ink${c.suffix}`.slice(0, 16);
      p = await c.newVisitor({ name: 'desk' });
      const account = await new Account(c.stack.apiBase, `e2e-${c.suffix}-ink@example.test`, 'en').signIn(c.debug);
      await p.page.evaluate((all) => {
        for (const [k, v] of Object.entries(all)) globalThis.localStorage.setItem(k, v);
      }, account.storage());
      p.account = account;
      got = files(p);
      await p.page.reload({ waitUntil: 'domcontentloaded' });
      await p.page.locator('.mmo-realm-card:not([disabled])').first().click({ timeout: 60_000 });
      for (const cls of ['Emberwright', 'Warden']) {
        await p.page.locator('.class-card').filter({ hasText: cls }).click();
        await p.page.locator('.name-field input').fill(name);
        await sleep(2500);
        await shot(p, `create-${cls.toLowerCase()}`);
      }
      const title = [...new Set(got)].join(', ');
      c.assert(got.includes('hero') && !got.some((f) => f.startsWith('humanoid')), `the title asked for: ${title}`);
      await p.page.locator('.title-card.create button[type=submit]').click();
      await p.page.waitForFunction(() => globalThis.__debug?.probe().tick > 0, null, { timeout: 60_000 });
      const made = await c.debug.characters(`e2e-${c.suffix}-ink@example.test`);
      p.character = (made.characters ?? made)[0];
      await p.skipCutscene(8000);
      await until(p, 'the modelled hero', (s) => s.hero === 'on');
      await sleep(1500);
      await shot(p, 'town');
      return `the title asked for ${title}; in the zone also for the townsfolk's: ${[...new Set(got)].join(', ')}`;
    });

    await c.step('It walks, fights and puts on better gear', async ({ shot }) => {
      await c.debug.op(p.id, 'god', { on: true });
      await c.debug.op(p.id, 'teleport', { x: -36, z: -64 });
      await sleep(2000);
      await p.moveTo(-28, -60);
      await sleep(700);
      await shot(p, 'walk');
      await sleep(1500);
      const m = await spawn(c, p, { monster: 'bristlehog', level: 3 }, { within: 14 });
      await p.dbg((d, s) => d.target(s, true), m.slot);
      for (let i = 0; i < 3; i++) {
        await sleep(600);
        await shot(p, `fight-${i}`);
      }
      await c.applyPreset(p, 'lvl30-geared');
      await sleep(1500);
      await shot(p, 'geared');
      return 'walked, fought a Bristlehog, then the level 30 preset';
    });

    await c.step('Classic, and New again, with the hero in view', async ({ shot }) => {
      await pick(p, 'classic');
      await shot(p, 'setting');
      await p.page.keyboard.press('Escape');
      await until(p, 'the classic hero', (s) => s.humanoid === 'on' || s.humanoid === 'none');
      await sleep(1500);
      await shot(p, 'classic');
      await pick(p, 'new');
      await p.page.keyboard.press('Escape');
      await sleep(1000);
      await shot(p, 'new-again');
      await pick(p, 'classic');
      await p.page.keyboard.press('Escape');
      return 'both ways without a reload';
    });

    await c.step('The choice is kept over a reload, and its page never asks for the other style', async ({ shot }) => {
      got.length = 0;
      await watchShaders(p);
      await p.enterGame();
      await sleep(2500);
      await shot(p, 'reload-classic');
      c.assert(!got.includes('hero'), `classic asked for: ${got.join(', ')}`);
      c.assert(
        (await p.dbg((d) => d.meshFiguresInfo()?.states.humanoid)) === 'on',
        'the classic hero is drawn as meshes',
      );
      const classic = await shaders(p);
      c.assert(classic.all > 0 && classic.strokes === 0, `classic compiled ${JSON.stringify(classic)}`);
      await pick(p, 'new');
      await p.page.keyboard.press('Escape');
      await until(p, 'the modelled hero', (s) => s.hero === 'on');
      const asked = [...new Set(got)].join(', ');
      await p.enterGame();
      await sleep(2500);
      await shot(p, 'reload-new');
      const now = await shaders(p);
      c.assert(now.all > 0 && now.strokes === now.all, `new compiled ${JSON.stringify(now)}`);
      return `after the reload: ${asked}; shaders with the new strokes: classic ${classic.strokes} of ${classic.all}, new ${now.strokes} of ${now.all}`;
    });

    await c.step('?hero=old, and a hero file that does not come', async ({ shot }) => {
      const old = await c.newPlayer({ name: 'Old', cls: 'strider', query: '&hero=old' });
      const s = await states(old);
      c.assert(s.hero === '' && s.humanoid !== 'failed', `?hero=old: ${JSON.stringify(s)}`);
      await shot(old, 'link-old');
      await old.close();
      const errors = old.consoleErrors.length;
      const lost = await c.newPlayer({
        name: 'Lost',
        cls: 'tamer',
        init: [
          () => {
            const fetch = globalThis.fetch;
            globalThis.fetch = (url, o) =>
              /\/hero(-[\w-]{8})?\.bin/.test(String(url)) ? Promise.reject(new TypeError('cut')) : fetch(url, o);
          },
        ],
      });
      const t = await until(lost, 'the hero file given up', (x) => x.hero === 'failed');
      await sleep(3000);
      await shot(lost, 'no-hero-file');
      await lost.close();
      return `?hero=old ${JSON.stringify(s)}, ${errors} errors; without the file ${JSON.stringify(t)}`;
    });

    await c.step('No meshes (as iPhones and iPads have it): the classic hero, and no setting', async ({ shot }) => {
      const o = await c.newPlayer({ name: 'March', query: '&meshfigs=0' });
      const asked = files(o);
      await o.openPanel('settings');
      await o.page.getByText('Graphics quality').waitFor();
      c.assert((await o.page.getByTestId('hero-style-new').count()) === 0, 'the setting is hidden');
      c.assert((await states(o)).hero === '' && !asked.includes('hero'), 'no hero file');
      await o.page.keyboard.press('Escape');
      await sleep(1000);
      await shot(o, 'no-meshes');
      await o.close();
      return 'the raymarched hero';
    });

    await c.step('A phone, in Vietnamese', async ({ shot }) => {
      const m = await c.newPlayer({
        name: 'Fon',
        cls: 'glossator',
        screen: PHONE,
        query: '&touch=1',
        locale: 'vi',
        preset: 'lvl30-geared',
      });
      await c.debug.op(m.id, 'teleport', { x: -36, z: -64 });
      await m.dbg((d) => d.pinHour(12));
      await until(m, 'the modelled hero', (s) => s.hero === 'on');
      await sleep(2000);
      await shot(m, 'phone');
      await m.openPanel('settings');
      await m.page.getByTestId('hero-style-classic').scrollIntoViewIfNeeded();
      await shot(m, 'phone-setting');
      await m.page.getByTestId('hero-style-classic').tap();
      await m.page.keyboard.press('Escape');
      await sleep(2500);
      await shot(m, 'phone-classic');
      return 'an 844x390 touch screen';
    });
  },
};
